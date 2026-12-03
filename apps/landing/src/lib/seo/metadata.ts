import type { Metadata } from "next";
import { author, siteDescription, siteName, siteTitle, siteUrl, socialImage } from "@/lib/seo/site";

const siteKeywords = [
  "Blossom",
  "MacBook notch app",
  "macOS app for developers",
  "AI coding agents",
  "Claude Code notifications",
  "Codex",
  "Gemini CLI",
  "Cursor CLI",
  "GitHub Actions status",
  "open source",
];

export const metadata: Metadata = {
  metadataBase: new URL(siteUrl),
  title: { default: siteTitle, template: `%s | ${siteName}` },
  description: siteDescription,
  keywords: siteKeywords,
  applicationName: siteName,
  authors: [author],
  creator: author.name,
  category: "technology",
  alternates: { canonical: "/" },
  icons: {
    icon: [
      { url: "/favicon.ico", sizes: "16x16 32x32" },
      { url: "/icon.svg", type: "image/svg+xml" },
    ],
    apple: "/branding/touch.png",
  },
  openGraph: {
    type: "website",
    siteName,
    locale: "en_US",
    title: siteTitle,
    description: siteDescription,
    url: "/",
    images: [socialImage],
  },
  twitter: {
    card: "summary_large_image",
    title: siteTitle,
    description: siteDescription,
    images: [socialImage],
  },
  robots: {
    index: true,
    follow: true,
    googleBot: { "max-image-preview": "large", "max-snippet": -1, "max-video-preview": -1 },
  },
};
