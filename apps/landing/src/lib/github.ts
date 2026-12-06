import { cacheLife } from "next/cache";

const repositoryEndpoint = "https://api.github.com/repos/galfrevn/blossom";

type RepositoryPayload = {
  stargazers_count?: unknown;
};

type ReleasePayload = {
  tag_name?: unknown;
  html_url?: unknown;
  published_at?: unknown;
  assets?: unknown;
};

type AssetPayload = {
  name?: unknown;
  browser_download_url?: unknown;
  size?: unknown;
};

export type Release = {
  version: string;
  page: string;
  publishedAt: string;
  archive: { name: string; url: string; size: number } | undefined;
};

async function readGitHub<Payload>(path: string): Promise<Payload | null> {
  try {
    const headers: Record<string, string> = {
      Accept: "application/vnd.github+json",
      "User-Agent": "blossom-landing",
    };

    const token = process.env.GITHUB_TOKEN;
    if (token) {
      headers.Authorization = `Bearer ${token}`;
    }

    const response = await fetch(`${repositoryEndpoint}${path}`, { headers });
    if (!response.ok) {
      return null;
    }

    return (await response.json()) as Payload;
  } catch {
    return null;
  }
}

function archiveOf(assets: unknown): Release["archive"] {
  if (!Array.isArray(assets)) {
    return undefined;
  }

  const archive = (assets as AssetPayload[]).find(
    (asset) => typeof asset.name === "string" && /^Blossom-.+\.zip$/.test(asset.name),
  );
  if (
    typeof archive?.name !== "string" ||
    typeof archive.browser_download_url !== "string" ||
    typeof archive.size !== "number"
  ) {
    return undefined;
  }

  return { name: archive.name, url: archive.browser_download_url, size: archive.size };
}

export async function getRepositoryStars(): Promise<number | null> {
  "use cache";
  cacheLife("hours");

  const payload = await readGitHub<RepositoryPayload>("");
  return typeof payload?.stargazers_count === "number" ? payload.stargazers_count : null;
}

export async function getLatestRelease(): Promise<Release | undefined> {
  "use cache";
  cacheLife("release");

  const payload = await readGitHub<ReleasePayload>("/releases/latest");
  if (
    typeof payload?.tag_name !== "string" ||
    typeof payload.html_url !== "string" ||
    typeof payload.published_at !== "string"
  ) {
    return undefined;
  }

  return {
    version: payload.tag_name.replace(/^v/, ""),
    page: payload.html_url,
    publishedAt: payload.published_at,
    archive: archiveOf(payload.assets),
  };
}

const releaseDateFormat = new Intl.DateTimeFormat("en", {
  month: "long",
  day: "numeric",
  year: "numeric",
  timeZone: "UTC",
});

export function releaseDate(release: Release): string {
  return releaseDateFormat.format(new Date(release.publishedAt));
}

export function formatStars(count: number): string {
  if (count >= 1000) {
    const rounded = Math.round((count / 1000) * 10) / 10;
    return `${rounded}k`;
  }

  return String(count);
}
