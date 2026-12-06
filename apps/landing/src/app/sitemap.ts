import type { MetadataRoute } from "next";
import { docsSource } from "@/lib/docs/source";
import { lastChanged } from "@/lib/seo/changed";
import { siteUrl } from "@/lib/seo/site";

export default function sitemap(): MetadataRoute.Sitemap {
  const landing = lastChanged("apps/landing/src");
  const docsEntries: MetadataRoute.Sitemap = docsSource.getPages().map((page) => ({
    url: `${siteUrl}${page.url}`,
    lastModified: lastChanged(page.data.repositoryPath) ?? landing,
    changeFrequency: "weekly",
    priority: page.url === "/docs" ? 0.8 : 0.6,
    images: [`${siteUrl}${["/api/social", ...page.url.split("/").filter(Boolean)].join("/")}`],
  }));

  return [
    {
      url: siteUrl,
      lastModified: landing,
      changeFrequency: "weekly",
      priority: 1,
      images: [`${siteUrl}/api/social/home`],
    },
    {
      url: `${siteUrl}/download`,
      lastModified: landing,
      changeFrequency: "weekly",
      priority: 0.9,
      images: [`${siteUrl}/api/social/download`],
    },
    ...docsEntries,
  ];
}
