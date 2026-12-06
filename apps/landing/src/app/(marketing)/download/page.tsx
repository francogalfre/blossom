import type { Metadata } from "next";
import { sharing } from "@/lib/seo/social";
import { ReleasesSection } from "@/components/sections/download/releases";
import { SurfacesSection } from "@/components/sections/download/surfaces";

export const metadata: Metadata = {
  title: "Download",
  description: "Download Blossom for macOS or install with Homebrew.",
  alternates: { canonical: "/download" },
  ...sharing(
    "Download Blossom",
    "Download Blossom for macOS or install with Homebrew.",
    "/download",
    "/api/social/download",
  ),
};

export default function DownloadPage() {
  return (
    <>
      <SurfacesSection />
      <ReleasesSection />
    </>
  );
}
