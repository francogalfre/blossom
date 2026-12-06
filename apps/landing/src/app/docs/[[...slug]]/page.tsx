import { DocsBody, DocsPage, DocsTitle } from "fumadocs-ui/layouts/notebook/page";
import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { Suspense } from "react";
import { AdapterBanner } from "@/components/docs/banner";
import { AdapterDirectory } from "@/components/docs/directory";
import { NotchGallery, PluginStarter } from "@/components/docs/gallery";
import { AdapterStrip, PrivacySummary } from "@/components/docs/highlights";
import { InstallationGuide } from "@/components/docs/installation";
import { DocsOverview } from "@/components/docs/overview";
import { renderMarkdown } from "@/lib/docs/render";
import { sharing } from "@/lib/seo/social";
import { articleData } from "@/lib/seo/structured";
import { StructuredData } from "@/components/seo/structured";
import { adapterDirectoryEntries, docsSource } from "@/lib/docs/source";

function socialImageOf(slug: readonly string[] | undefined): string {
  return ["/api/social/docs", ...(slug ?? [])].join("/");
}

type DocsPageRouteProps = {
  params: Promise<{ slug?: string[] }>;
};

export async function generateStaticParams() {
  return docsSource.generateParams();
}

export async function generateMetadata({ params }: DocsPageRouteProps): Promise<Metadata> {
  const { slug } = await params;
  const page = docsSource.getPage(slug);
  if (!page) {
    notFound();
  }

  return {
    title: { absolute: `Blossom: documentation | ${page.data.title}` },
    description: page.data.description,
    alternates: { canonical: page.url, types: { "text/markdown": `${page.url}.md` } },
    ...sharing(
      `Blossom: documentation | ${page.data.title}`,
      page.data.description ?? "",
      page.url,
      socialImageOf(slug),
    ),
  };
}

async function DocsArticle({ params }: DocsPageRouteProps) {
  const { slug } = await params;
  const page = docsSource.getPage(slug);
  if (!page) {
    notFound();
  }

  const isAdaptersDirectory = page.url === "/docs/adapters";
  const body = await renderMarkdown(page.data.content, page.data.repositoryPath);

  return (
    <DocsPage toc={page.data.toc}>
      <StructuredData
        data={articleData({
          title: page.data.title,
          description: page.data.description,
          url: page.url,
          image: socialImageOf(slug),
        })}
      />
      <DocsTitle>{page.data.title}</DocsTitle>
      <DocsBody>
        {page.url === "/docs/installation" ? <InstallationGuide /> : null}
        {page.url === "/docs/privacy" || page.url === "/docs/permissions" ? (
          <PrivacySummary />
        ) : null}
        {page.url === "/docs/architecture/adapters" ? <AdapterStrip /> : null}
        {page.url === "/docs/product/notch" ? <NotchGallery /> : null}
        {page.url === "/docs/plugins" ? <PluginStarter /> : null}
        {page.data.adapterIdentifier && page.data.connectionKind ? (
          <AdapterBanner
            identifier={page.data.adapterIdentifier}
            title={page.data.title}
            connection={page.data.connectionKind}
          />
        ) : null}
        {body}
        {page.url === "/docs" ? <DocsOverview /> : null}
        {isAdaptersDirectory ? <AdapterDirectory entries={adapterDirectoryEntries} /> : null}
      </DocsBody>
    </DocsPage>
  );
}

function DocsFallback() {
  return (
    <DocsPage>
      <div className="flex flex-col gap-4 py-2">
        <div className="h-9 w-2/3 rounded-card bg-card" />
        <div className="h-5 w-1/2 rounded-card bg-card" />
        <div className="mt-4 h-40 w-full rounded-card bg-card" />
      </div>
    </DocsPage>
  );
}

export default function Page({ params }: DocsPageRouteProps) {
  return (
    <Suspense fallback={<DocsFallback />}>
      <DocsArticle params={params} />
    </Suspense>
  );
}
