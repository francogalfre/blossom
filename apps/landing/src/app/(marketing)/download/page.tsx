import type { Metadata } from "next";
import { DownloadHero } from "@/components/sections/download/hero";
import { LaunchSection } from "@/components/sections/download/launch";
import { WaysSection } from "@/components/sections/download/ways";
import { getLatestRelease } from "@/lib/github";
import { sharing } from "@/lib/seo/social";

const description =
  "Get Blossom for Mac with Homebrew, as a download or from source. Free and open source, for Apple silicon and macOS 14 or later.";

export const metadata: Metadata = {
  title: "Download",
  description,
  alternates: { canonical: "/download" },
  ...sharing("Download Blossom", description, "/download", "/api/social/download"),
};

export default async function DownloadPage() {
  const release = await getLatestRelease();
  return (
    <>
      <DownloadHero release={release} />
      <WaysSection release={release} />
      <LaunchSection />
    </>
  );
}
