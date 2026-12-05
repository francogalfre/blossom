export const guideFolder = "guide/";

export const referenceFiles = new Set([
  "changelog.md",
  "contributing.md",
  "technologies.md",
  "quality.md",
  "licenses.md",
  "forks.md",
  "trademarks.md",
  "product/glossary.md",
  "architecture/pipeline.md",
  "design/README.md",
  "design/tokens.md",
  "design/notch.md",
  "design/panels.md",
  "design/components.md",
  "design/settings.md",
  "design/logos.md",
  "design/icon.md",
  "decisions/plugins.md",
  "decisions/javascript.md",
  "decisions/catalog.md",
]);

const internalFolders = ["decisions/", "roadmap/"];

export function isPublished(relativeToDocumentation: string): boolean {
  return (
    referenceFiles.has(relativeToDocumentation) ||
    !internalFolders.some((folder) => relativeToDocumentation.startsWith(folder))
  );
}
