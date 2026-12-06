import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ImageResponse } from "next/og";
import { notFound } from "next/navigation";
import { SocialCard, type SocialCardProps } from "@/components/seo/card";
import { docsSource } from "@/lib/docs/source";

type SocialRouteProps = {
  params: Promise<{ slug: string[] }>;
};

const size = { width: 1200, height: 630 };

async function file(path: string): Promise<Buffer> {
  return readFile(join(process.cwd(), path));
}

async function picture(path: string, type: string): Promise<string> {
  return `data:${type};base64,${(await file(path)).toString("base64")}`;
}

async function cardOf(slug: readonly string[]): Promise<SocialCardProps | undefined> {
  const [section, ...rest] = slug;
  if (section === "home") {
    return {
      title: "Every coding agent you run, one glance away.",
      description: "Claude Code, Codex and 25 more agents, answered from the notch.",
      backdrop: await picture("public/art/waiting.jpg", "image/jpeg"),
    };
  }
  if (section === "download") {
    return {
      eyebrow: "Download",
      title: "Blossom for macOS",
      description: "Free and open source. Linux and Windows soon.",
      picture: await picture("public/branding/icon.png", "image/png"),
    };
  }
  if (section === "docs") {
    const page = docsSource.getPage(rest);
    if (page === undefined) {
      return undefined;
    }
    return {
      eyebrow: "Documentation",
      title: page.data.title,
      description:
        page.data.description ?? "Connect your agents, write plugins, read the protocol.",
      backdrop: await picture("public/art/bridge.jpg", "image/jpeg"),
    };
  }
  return undefined;
}

export async function generateStaticParams() {
  return [
    { slug: ["home"] },
    { slug: ["download"] },
    ...docsSource.generateParams().map(({ slug }) => ({ slug: ["docs", ...(slug ?? [])] })),
  ];
}

export async function GET(_request: Request, { params }: SocialRouteProps) {
  const card = await cardOf((await params).slug);
  if (card === undefined) {
    notFound();
  }
  const [regular, semibold, geist] = await Promise.all([
    file("src/lib/seo/fonts/bricolage/regular.ttf"),
    file("src/lib/seo/fonts/bricolage/semibold.ttf"),
    file("src/lib/seo/fonts/geist.ttf"),
  ]);
  return new ImageResponse(<SocialCard {...card} />, {
    ...size,
    fonts: [
      { name: "Bricolage", data: regular, weight: 400 },
      { name: "Bricolage", data: semibold, weight: 600 },
      { name: "Geist", data: geist, weight: 400 },
    ],
  });
}
