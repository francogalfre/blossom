import {
  DocsBody,
  DocsDescription,
  DocsPage,
  DocsTitle,
  EditOnGitHub,
  MarkdownCopyButton,
  ViewOptionsPopover,
} from "fumadocs-ui/layouts/notebook/page";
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
import { adapterDirectoryEntries, docsSource } from "@/lib/docs/source";
import { file } from "@/lib/links";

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
    title: page.data.title,
    description: page.data.description,
    alternates: { canonical: page.url },
  };
}

async function DocsArticle({ params }: DocsPageRouteProps) {
  const { slug } = await params;
  const page = docsSource.getPage(slug);
  if (!page) {
    notFound();
  }

  const slugPath = slug?.join("/") ?? "";
  const markdownUrl = slugPath ? `/api/markdown/${slugPath}` : "/api/markdown";
  const githubUrl = page.data.repositoryPath.endsWith(".md")
    ? file(page.data.repositoryPath)
    : undefined;
  const isAdaptersDirectory = page.url === "/docs/adapters";
  const body = isAdaptersDirectory
    ? null
    : await renderMarkdown(page.data.content, page.data.repositoryPath);

  return (
    <DocsPage toc={page.data.toc}>
      <DocsTitle>{page.data.title}</DocsTitle>
      {page.data.description ? <DocsDescription>{page.data.description}</DocsDescription> : null}
      <div className="not-prose mb-6 flex flex-wrap items-center gap-2 border-b border-line pb-5">
        <MarkdownCopyButton markdownUrl={markdownUrl} />
        <ViewOptionsPopover
          markdownUrl={markdownUrl}
          {...(githubUrl !== undefined ? { githubUrl } : {})}
        />
        <a href="/api/llms" className="ml-auto text-caption text-ink-secondary hover:text-accent">
          llms.txt
        </a>
      </div>
      <DocsBody>
        {page.url === "/docs" ? <DocsOverview /> : null}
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
        {isAdaptersDirectory ? <AdapterDirectory entries={adapterDirectoryEntries} /> : body}
      </DocsBody>
      {githubUrl ? (
        <div className="pt-4">
          <EditOnGitHub href={githubUrl} />
        </div>
      ) : null}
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
