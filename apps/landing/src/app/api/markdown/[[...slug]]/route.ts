import { docsSource } from "@/lib/docs/source";

type MarkdownRouteProps = {
  params: Promise<{ slug?: string[] }>;
};

export async function generateStaticParams() {
  return docsSource.generateParams();
}

export async function GET(_request: Request, { params }: MarkdownRouteProps) {
  const { slug } = await params;
  const page = docsSource.getPage(slug);
  if (!page) {
    return new Response("Not found", { status: 404 });
  }

  return new Response(page.data.raw, {
    headers: {
      "Content-Type": "text/markdown; charset=utf-8",
    },
  });
}
