import type { Metadata } from "next";
import { ReleasesSection } from "@/components/sections/download/releases";
import { SurfacesSection } from "@/components/sections/download/surfaces";

export const metadata: Metadata = {
  title: "Download",
  description: "Download Blossom for macOS or install with Homebrew.",
  alternates: { canonical: "/download" },
};

export default function DownloadPage() {
  return (
    <>
      <SurfacesSection />
      <ReleasesSection />
    </>
  );
}
