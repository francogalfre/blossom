import { docsSource } from "@/lib/docs/source";
import { siteDescription, siteName, siteUrl } from "@/lib/seo/site";

async function buildFullDocumentation(): Promise<string> {
  "use cache";

  const pages = docsSource
    .getPages()
    .map((page) =>
      [`# ${page.data.title}`, `Source: ${siteUrl}${page.url}`, "", page.data.content].join("\n"),
    );

  return [`# ${siteName}`, "", `> ${siteDescription}`, "", ...pages].join("\n\n");
}

export async function GET() {
  return new Response(await buildFullDocumentation(), {
    headers: { "Content-Type": "text/plain; charset=utf-8" },
  });
}
