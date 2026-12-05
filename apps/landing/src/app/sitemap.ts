import type { MetadataRoute } from "next";
import { docsSource } from "@/lib/docs/source";
import { siteUrl } from "@/lib/seo/site";

export default function sitemap(): MetadataRoute.Sitemap {
  const docsEntries: MetadataRoute.Sitemap = docsSource.getPages().map((page) => ({
    url: `${siteUrl}${page.url}`,
    changeFrequency: "weekly",
    priority: 0.7,
  }));

  return [
    { url: siteUrl, changeFrequency: "weekly", priority: 1 },
    { url: `${siteUrl}/download`, changeFrequency: "weekly", priority: 0.9 },
    ...docsEntries,
  ];
}
