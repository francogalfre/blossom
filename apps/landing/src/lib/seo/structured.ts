import { agents } from "@/lib/data/adapters";
import type { Question } from "@/lib/data/questions";
import type { Release } from "@/lib/github";
import { repository } from "@/lib/links";
import { author, siteDescription, siteName, siteUrl, socialImage } from "@/lib/seo/site";

type Article = {
  title: string;
  description: string | undefined;
  url: string;
  image: string;
};

const context = "https://schema.org";

const person = {
  "@type": "Person",
  "@id": `${siteUrl}/#author`,
  name: author.name,
  url: author.url,
  sameAs: [author.url, "https://github.com/galfrevn"],
};

function crumbName(segment: string): string {
  return segment === "docs" ? "Documentation" : segment.charAt(0).toUpperCase() + segment.slice(1);
}

function absolute(path: string): string {
  return new URL(path, siteUrl).href;
}

export function siteDataFor(release: Release | undefined) {
  return {
    "@context": context,
    "@graph": [
      {
        "@type": "WebSite",
        "@id": `${siteUrl}/#website`,
        name: siteName,
        url: siteUrl,
        description: siteDescription,
        inLanguage: "en",
        publisher: { "@id": `${siteUrl}/#author` },
      },
      person,
      {
        "@type": "SoftwareApplication",
        "@id": `${siteUrl}/#application`,
        name: siteName,
        alternateName: "Blossom for Mac",
        description: siteDescription,
        url: siteUrl,
        downloadUrl: absolute("/download"),
        image: absolute(socialImage.url),
        screenshot: absolute(socialImage.url),
        operatingSystem: "macOS 14 or later",
        processorRequirements: "Apple silicon",
        applicationCategory: "DeveloperApplication",
        applicationSubCategory: "AI coding agent monitor",
        ...(release
          ? { softwareVersion: release.version, datePublished: release.publishedAt }
          : {}),
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
        license: "https://opensource.org/licenses/MIT",
        author: { "@id": `${siteUrl}/#author` },
        sameAs: [repository],
        keywords: [
          "MacBook notch",
          "AI coding agents",
          "Claude Code notifications",
          "permission requests",
          ...agents.map((agent) => agent.name),
        ].join(", "),
        featureList: [
          `Sessions of ${agents.map((agent) => agent.name).join(", ")} next to the notch`,
          "A toast when a session is done, fails or needs you",
          "Permission requests and questions answered from the notch without taking the keyboard",
          "Runs of GitHub Actions with their jobs as stages",
          "Plugins in Rust, JavaScript or AssemblyScript in a WebAssembly sandbox",
        ],
      },
      {
        "@type": "SoftwareSourceCode",
        "@id": `${siteUrl}/#source`,
        name: siteName,
        codeRepository: repository,
        programmingLanguage: ["Rust", "Swift", "TypeScript"],
        license: "https://opensource.org/licenses/MIT",
        author: { "@id": `${siteUrl}/#author` },
        targetProduct: { "@id": `${siteUrl}/#application` },
      },
    ],
  };
}

export function questionsDataFor(questions: readonly Question[]) {
  return {
    "@context": context,
    "@type": "FAQPage",
    mainEntity: questions.map((item) => ({
      "@type": "Question",
      name: item.question,
      acceptedAnswer: { "@type": "Answer", text: item.answer },
    })),
  };
}

export function articleData({ title, description, url, image }: Article) {
  const segments = url.split("/").filter((segment) => segment.length > 0);
  return {
    "@context": context,
    "@graph": [
      {
        "@type": "TechArticle",
        headline: title,
        description,
        url: absolute(url),
        image: absolute(image),
        inLanguage: "en",
        author: { "@id": `${siteUrl}/#author` },
        publisher: { "@id": `${siteUrl}/#author` },
        isPartOf: { "@id": `${siteUrl}/#website` },
        about: { "@id": `${siteUrl}/#application` },
      },
      {
        "@type": "BreadcrumbList",
        itemListElement: [
          { "@type": "ListItem", position: 1, name: siteName, item: siteUrl },
          ...segments.map((segment, index) => ({
            "@type": "ListItem",
            position: index + 2,
            name: index === segments.length - 1 ? title : crumbName(segment),
            item: absolute(`/${segments.slice(0, index + 1).join("/")}`),
          })),
        ],
      },
    ],
  };
}
