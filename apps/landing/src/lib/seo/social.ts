import type { Metadata } from "next";

export function sharing(
  title: string,
  description: string,
  path: string,
  image: string,
): Pick<Metadata, "openGraph" | "twitter"> {
  const images = [{ url: image, width: 1200, height: 630, alt: title }];
  return {
    openGraph: { type: "website", siteName: "Blossom", title, description, url: path, images },
    twitter: { card: "summary_large_image", title, description, images },
  };
}
