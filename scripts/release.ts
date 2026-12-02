import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";

interface Project {
  version: string;
  build: number;
  minimumSystem: string;
  sparkle: string;
  feed: string;
  publicKey: string;
}

interface Section {
  date: string | undefined;
  notes: string;
}

interface Item {
  version: string;
  build: number;
  minimumSystem: string;
  notes: string;
  address: string;
  length: number;
}

const repositoryRoot = resolve(import.meta.dir, "..");
const projectFile = "apps/macos/project.yml";
const changelogFile = "documentation/changelog.md";
const keysFile = "crates/infrastructure/src/catalog/keys.rs";
const unreleased = "Unreleased";
const architecture = "arm64";
const selftestPatience = 120_000;

export function versionOf(tag: string): string | undefined {
  return /^v((?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*))$/.exec(tag)?.[1];
}

export function readProject(text: string): Project {
  const setting = (name: string): string => {
    const value = new RegExp(`^\\s+${name}: "?([^"\\n]+)"?$`, "m").exec(text)?.[1];
    if (value === undefined) {
      fail(`${projectFile} has no ${name}`);
    }
    return value;
  };
  const build = Number(setting("CURRENT_PROJECT_VERSION"));
  if (!Number.isSafeInteger(build) || build < 1) {
    fail(`CURRENT_PROJECT_VERSION in ${projectFile} is not a whole number above zero`);
  }
  return {
    version: setting("MARKETING_VERSION"),
    build,
    minimumSystem: setting("macOS"),
    sparkle: setting("exactVersion"),
    feed: setting("SUFeedURL"),
    publicKey: setting("SUPublicEDKey"),
  };
}

export function sectionOf(changelog: string, version: string): Section | undefined {
  const lines = changelog.split("\n");
  const heading = new RegExp(`^## \\[${version.replaceAll(".", "\\.")}\\](?: - (\\S+))?$`);
  const start = lines.findIndex((line) => heading.test(line));
  if (start === -1) {
    return undefined;
  }
  const date = heading.exec(lines[start] ?? "")?.[1];
  const rest = lines.slice(start + 1);
  const end = rest.findIndex((line) => line.startsWith("## ") || /^\[[^\]]+\]: /.test(line));
  const notes = (end === -1 ? rest : rest.slice(0, end)).join("\n").trim();
  return { date, notes };
}

export function hasLink(changelog: string, version: string): boolean {
  return changelog.split("\n").some((line) => line.startsWith(`[${version}]: `));
}

export function isDate(text: string, today: string): boolean {
  const isCalendarDate =
    /^\d{4}-\d{2}-\d{2}$/.test(text) &&
    new Date(`${text}T00:00:00Z`).toISOString().startsWith(text);
  return isCalendarDate && text <= today;
}

export function trustsTheMarker(keys: string): boolean {
  const trusted = /pub const KEYS: \[&str; \d+\] = \[([^\]]*)\]/.exec(keys)?.[1];
  return (
    trusted === undefined || /\bMARKER\b|the-public-key-of-the-maintainer-goes-here/.test(trusted)
  );
}

export function isUpdateKey(key: string): boolean {
  const bytes = Buffer.from(key, "base64");
  return bytes.length === 32 && bytes.toString("base64") === key;
}

export function feedOf(item: Item): string {
  const escaped = item.notes
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
  return `<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Blossom</title>
    <item>
      <title>Blossom ${item.version}</title>
      <sparkle:version>${item.build}</sparkle:version>
      <sparkle:shortVersionString>${item.version}</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>${item.minimumSystem}</sparkle:minimumSystemVersion>
      <sparkle:hardwareRequirements>${architecture}</sparkle:hardwareRequirements>
      <description sparkle:format="markdown">${escaped}</description>
      <enclosure url="${item.address}" length="${item.length}" type="application/octet-stream" sparkle:edSignature=""/>
    </item>
  </channel>
</rss>
`;
}

function fail(reason: string): never {
  console.error(`release: ${reason}`);
  process.exit(1);
}

function run(command: string[], patience?: number): string {
  const result = Bun.spawnSync(command, {
    cwd: repositoryRoot,
    stderr: "pipe",
    ...(patience === undefined ? {} : { timeout: patience }),
  });
  if (result.exitCode !== 0) {
    fail(`${command.join(" ")} failed\n${result.stdout.toString()}${result.stderr.toString()}`);
  }
  return result.stdout.toString().trim();
}

function succeeds(command: string[]): boolean {
  return Bun.spawnSync(command, { cwd: repositoryRoot, stderr: "ignore" }).exitCode === 0;
}

function digest(content: string | Buffer): string {
  return createHash("sha256").update(content).digest("hex");
}

function read(path: string): string {
  return readFileSync(join(repositoryRoot, path), "utf8");
}

function notesFor(project: Project, tag: string | undefined): string {
  const changelog = read(changelogFile);
  if (tag === undefined) {
    const section = sectionOf(changelog, project.version);
    const notes =
      section?.date === undefined ? sectionOf(changelog, unreleased)?.notes : section.notes;
    if (!notes) {
      fail(`${changelogFile} has no section for ${project.version} and no Unreleased section`);
    }
    return notes;
  }
  const section = sectionOf(changelog, project.version);
  const today = new Date().toISOString().slice(0, 10);
  if (section?.date === undefined || !isDate(section.date, today)) {
    fail(
      `${changelogFile} needs a section "## [${project.version}] - YYYY-MM-DD" dated today or earlier`,
    );
  }
  if (section.notes === "") {
    fail(`the section of ${project.version} in ${changelogFile} has no line`);
  }
  if (!hasLink(changelog, project.version)) {
    fail(`${changelogFile} needs a link "[${project.version}]: " at its end`);
  }
  return section.notes;
}

function projectFor(tag: string | undefined): Project {
  const project = readProject(read(projectFile));
  if (tag !== undefined) {
    const version = versionOf(tag);
    if (version === undefined) {
      fail(`${tag} is not a tag of a release, such as v1.2.3`);
    }
    if (version !== project.version) {
      fail(`${tag} is not the version of ${projectFile}, ${project.version}`);
    }
  }
  return project;
}

function checkHistory(project: Project): void {
  if (!succeeds(["git", "merge-base", "--is-ancestor", "HEAD", "origin/main"])) {
    fail("the commit of the tag is not on main");
  }
  const previous = Bun.spawnSync(
    ["git", "describe", "--tags", "--abbrev=0", "--match", "v*", "HEAD^"],
    { cwd: repositoryRoot, stderr: "ignore" },
  );
  if (previous.exitCode !== 0) {
    return;
  }
  const tag = previous.stdout.toString().trim();
  const before = readProject(run(["git", "show", `${tag}:${projectFile}`]));
  if (project.build <= before.build) {
    fail(`CURRENT_PROJECT_VERSION must be higher than ${before.build}, the one of ${tag}`);
  }
}

function checkKeys(project: Project): void {
  if (trustsTheMarker(read(keysFile))) {
    fail(`${keysFile} trusts the marker; a release needs the key of the catalog`);
  }
  if (!isUpdateKey(project.publicKey)) {
    fail(`SUPublicEDKey in ${projectFile} is not the public key of Sparkle, 32 bytes in base64`);
  }
}

function check(tag: string | undefined, sparkle: string): void {
  const project = projectFor(tag);
  if (project.sparkle !== sparkle) {
    fail(`${projectFile} pins Sparkle ${project.sparkle} and the workflow signs with ${sparkle}`);
  }
  if (tag === undefined) {
    console.error(
      "release: a rehearsal skips the tag, the history, the dated section and the keys",
    );
  } else {
    checkHistory(project);
    checkKeys(project);
  }
  const notes = notesFor(project, tag);
  console.log(`version=${project.version}`);
  console.log(`notes=${digest(notes)}`);
}

function verify(application: string, project: Project): void {
  run(["codesign", "--verify", "--deep", "--strict", application]);
  for (const executable of ["Contents/MacOS/Blossom", "Contents/Helpers/bun"]) {
    const architectures = run(["lipo", "-archs", join(application, executable)]);
    if (architectures !== architecture) {
      fail(`${executable} is built for ${architectures}, not ${architecture} alone`);
    }
  }
  const information = join(application, "Contents/Info.plist");
  const shortVersion = run([
    "plutil",
    "-extract",
    "CFBundleShortVersionString",
    "raw",
    information,
  ]);
  const bundleVersion = run(["plutil", "-extract", "CFBundleVersion", "raw", information]);
  if (shortVersion !== project.version || bundleVersion !== String(project.build)) {
    fail(
      `the app says ${shortVersion} (${bundleVersion}), not ${project.version} (${project.build})`,
    );
  }
  run([join(application, "Contents/MacOS/Blossom"), "--selftest"], selftestPatience);
}

function pack(built: string, folder: string, tag: string | undefined): void {
  const project = projectFor(tag);
  const notes = notesFor(project, tag);
  const name = `Blossom-${project.version}.zip`;
  const archive = join(folder, name);
  mkdirSync(folder, { recursive: true });
  run(["ditto", "-c", "-k", "--keepParent", resolve(built), archive]);
  const unpacked = mkdtempSync(join(tmpdir(), "release."));
  try {
    run(["ditto", "-x", "-k", archive, unpacked]);
    verify(join(unpacked, basename(built)), project);
  } finally {
    rmSync(unpacked, { recursive: true, force: true });
  }
  const address = project.feed.replace(
    /latest\/download\/appcast\.xml$/,
    `download/v${project.version}/${name}`,
  );
  const feed = feedOf({
    version: project.version,
    build: project.build,
    minimumSystem: project.minimumSystem,
    notes,
    address,
    length: statSync(archive).size,
  });
  writeFileSync(join(folder, "appcast.xml"), feed);
  writeFileSync(join(folder, "notes.md"), `${notes}\n`);
  const sums = [name, "appcast.xml", "notes.md"]
    .map((file) => `${digest(readFileSync(join(folder, file)))}  ${file}\n`)
    .join("");
  writeFileSync(join(folder, "sums.txt"), sums);
  console.log(`notes=${digest(notes)}`);
  console.log(`sums=${digest(sums)}`);
}

if (import.meta.main) {
  const [command, ...rest] = process.argv.slice(2);
  const sparkleOption = rest.indexOf("--sparkle");
  const sparkle = sparkleOption === -1 ? undefined : rest[sparkleOption + 1];
  const positional = sparkleOption === -1 ? rest : rest.toSpliced(sparkleOption, 2);
  if (command === "check" && sparkle !== undefined && positional.length <= 1) {
    check(positional[0], sparkle);
  } else if (command === "pack" && positional.length >= 2 && positional.length <= 3) {
    pack(positional[0] ?? "", positional[1] ?? "", positional[2]);
  } else {
    fail("usage: release.ts check [<tag>] --sparkle <version> | pack <app> <folder> [<tag>]");
  }
}
