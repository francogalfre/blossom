import { listings } from "@/lib/data/adapters";
import { repository } from "@/lib/links";
import { author, siteDescription, siteName, siteUrl, socialImage } from "@/lib/seo/site";

const person = { "@type": "Person", ...author };

const agents = listings
  .filter((listing) => listing.identifier !== "actions")
  .map((listing) => listing.name);

export const structuredData = {
  "@context": "https://schema.org",
  "@graph": [
    {
      "@type": "WebSite",
      name: siteName,
      url: siteUrl,
      description: siteDescription,
      inLanguage: "en",
    },
    {
      "@type": "SoftwareApplication",
      name: siteName,
      description: siteDescription,
      url: siteUrl,
      image: new URL(socialImage.url, siteUrl).href,
      operatingSystem: "macOS 14 or later",
      processorRequirements: "Apple silicon",
      applicationCategory: "DeveloperApplication",
      isAccessibleForFree: true,
      offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
      license: "https://opensource.org/licenses/MIT",
      sameAs: [repository],
      author: person,
      featureList: [
        `Sessions of ${agents.join(", ")} next to the notch`,
        "Permission requests and questions of agents that support them, answered from the notch",
        "Runs of GitHub Actions with their jobs as stages",
        "Plugins in a WebAssembly sandbox",
        "A command bar opened with a global shortcut",
      ],
    },
  ],
};
