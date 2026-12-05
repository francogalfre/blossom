import { docsSource } from "@/lib/docs/source";
import { siteDescription, siteName, siteUrl } from "@/lib/seo/site";

async function buildLlmsIndex(): Promise<string> {
  "use cache";

  const lines = docsSource.getPages().map((page) => {
    const suffix = page.data.description ? `: ${page.data.description}` : "";
    return `- [${page.data.title}](${siteUrl}${page.url})${suffix}`;
  });

  return [
    `# ${siteName} Documentation`,
    "",
    `> ${siteDescription}`,
    "",
    "## Pages",
    "",
    ...lines,
  ].join("\n");
}

export async function GET() {
  const body = await buildLlmsIndex();

  return new Response(body, {
    headers: {
      "Content-Type": "text/plain; charset=utf-8",
    },
  });
}
