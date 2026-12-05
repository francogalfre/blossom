import { rehypeCode } from "fumadocs-core/mdx-plugins/rehype-code";
import { remarkHeading } from "fumadocs-core/mdx-plugins/remark-heading";
import { Callout, type CalloutType } from "fumadocs-ui/components/callout";
import { CodeBlock, Pre } from "fumadocs-ui/components/codeblock";
import defaultMdxComponents from "fumadocs-ui/mdx";
import { toJsxRuntime } from "hast-util-to-jsx-runtime";
import Link from "next/link";
import type { ComponentPropsWithoutRef, ReactElement } from "react";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import remarkGfm from "remark-gfm";
import remarkParse from "remark-parse";
import remarkRehype from "remark-rehype";
import { unified } from "unified";
import { ZoomImage } from "@/components/docs/zoom";
import { resolveDocsRepositoryPath } from "./source";

type HastNode = {
  type: string;
  tagName?: string;
  value?: string;
  properties?: Record<string, unknown>;
  children?: HastNode[];
};

type MarkdownNode = {
  type: string;
  value?: string;
  data?: { hName?: string };
  children?: MarkdownNode[];
};

type HeadingTag = "h1" | "h2" | "h3" | "h4" | "h5" | "h6";

const admonitionTypes: Record<string, { type: CalloutType; title: string }> = {
  NOTE: { type: "info", title: "Note" },
  TIP: { type: "idea", title: "Tip" },
  IMPORTANT: { type: "info", title: "Important" },
  WARNING: { type: "warn", title: "Warning" },
  CAUTION: { type: "error", title: "Caution" },
};

function transformAdmonition(node: HastNode): void {
  if (node.type !== "element" || node.tagName !== "blockquote" || !node.children) {
    return;
  }

  const firstParagraph = node.children.find(
    (child) => child.type === "element" && child.tagName === "p",
  );
  const firstText = firstParagraph?.children?.[0];
  if (!firstParagraph || !firstText || firstText.type !== "text" || !firstText.value) {
    return;
  }

  const match = /^\[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*/.exec(firstText.value);
  const kind = match?.[1];
  if (!kind) {
    return;
  }

  const config = admonitionTypes[kind];
  if (!config) {
    return;
  }

  firstText.value = firstText.value.slice(match[0].length);
  node.properties = {
    ...node.properties,
    "data-callout-type": config.type,
    "data-callout-title": config.title,
  };
}

function isStandaloneImageParagraph(node: HastNode): HastNode | null {
  if (node.type !== "element" || node.tagName !== "p" || !node.children) {
    return null;
  }

  const meaningful = node.children.filter(
    (child) => !(child.type === "text" && (!child.value || child.value.trim() === "")),
  );

  if (
    meaningful.length === 1 &&
    meaningful[0]?.type === "element" &&
    meaningful[0].tagName === "img"
  ) {
    return meaningful[0];
  }

  return null;
}

function remarkKeys() {
  return (tree: MarkdownNode) => {
    joinKeys(tree);
  };
}

function joinKeys(node: MarkdownNode): void {
  if (!node.children) {
    return;
  }

  const joined: MarkdownNode[] = [];
  for (let index = 0; index < node.children.length; index++) {
    const opening = node.children[index];
    const content = node.children[index + 1];
    const closing = node.children[index + 2];
    if (
      opening?.type === "html" &&
      opening.value === "<kbd>" &&
      content?.type === "text" &&
      closing?.type === "html" &&
      closing.value === "</kbd>"
    ) {
      joined.push({ type: "key", data: { hName: "kbd" }, children: [content] });
      index += 2;
      continue;
    }
    if (opening) {
      joinKeys(opening);
      joined.push(opening);
    }
  }
  node.children = joined;
}

function transformHastTree(node: HastNode, repositoryPath: string): void {
  if (node.type === "element") {
    transformAdmonition(node);

    if (node.tagName === "a" && node.properties) {
      const href = node.properties.href;
      if (
        typeof href === "string" &&
        !href.startsWith("http://") &&
        !href.startsWith("https://") &&
        !href.startsWith("mailto:") &&
        !href.startsWith("#") &&
        !href.startsWith("/")
      ) {
        node.properties.href = resolveDocsRepositoryPath(repositoryPath, href);
      }
    }
  }

  if (node.children) {
    node.children = node.children.map((child) => {
      const standaloneImage = isStandaloneImageParagraph(child);
      if (standaloneImage) {
        standaloneImage.properties = {
          ...standaloneImage.properties,
          "data-block-image": "true",
        };
        return standaloneImage;
      }
      return child;
    });

    for (const child of node.children) {
      transformHastTree(child, repositoryPath);
    }
  }
}

function DocsLink({ href = "", className, title, children }: ComponentPropsWithoutRef<"a">) {
  if (href.startsWith("/")) {
    return (
      <Link
        href={href}
        {...(className !== undefined ? { className } : {})}
        {...(title !== undefined ? { title } : {})}
      >
        {children}
      </Link>
    );
  }

  if (href.startsWith("http://") || href.startsWith("https://")) {
    return (
      <a
        href={href}
        target="_blank"
        rel="noopener noreferrer"
        {...(className !== undefined ? { className } : {})}
        {...(title !== undefined ? { title } : {})}
      >
        {children}
      </a>
    );
  }

  return (
    <a
      href={href}
      {...(className !== undefined ? { className } : {})}
      {...(title !== undefined ? { title } : {})}
    >
      {children}
    </a>
  );
}

function DocsPre({ children, ...props }: ComponentPropsWithoutRef<"pre">) {
  return (
    <CodeBlock {...props}>
      <Pre>{children}</Pre>
    </CodeBlock>
  );
}

type DocsBlockquoteProps = ComponentPropsWithoutRef<"blockquote"> & {
  "data-callout-type"?: CalloutType;
  "data-callout-title"?: string;
};

function DocsBlockquote({
  "data-callout-type": calloutType,
  "data-callout-title": calloutTitle,
  children,
  ...props
}: DocsBlockquoteProps) {
  if (calloutType) {
    return (
      <Callout type={calloutType} title={calloutTitle}>
        {children}
      </Callout>
    );
  }

  return <blockquote {...props}>{children}</blockquote>;
}

type DocsImageProps = ComponentPropsWithoutRef<"img"> & {
  "data-block-image"?: string;
};

function DocsImage({ src, alt = "", "data-block-image": isBlockImage }: DocsImageProps) {
  if (typeof src !== "string" || src.length === 0) {
    return null;
  }

  if (isBlockImage !== "true") {
    return (
      <ZoomImage
        src={src}
        alt={alt}
        width={960}
        height={540}
        unoptimized={src.endsWith(".gif") || src.endsWith(".svg")}
        className="inline-block h-auto max-w-full rounded-panel"
      />
    );
  }

  return (
    <figure className="not-prose my-6 overflow-hidden rounded-window border border-line bg-card p-2.5">
      <ZoomImage
        src={src}
        alt={alt}
        width={960}
        height={540}
        unoptimized={src.endsWith(".gif") || src.endsWith(".svg")}
        className="h-auto w-full rounded-panel"
      />
      {alt ? (
        <figcaption className="mt-2 text-center text-caption text-ink-secondary">{alt}</figcaption>
      ) : null}
    </figure>
  );
}

function DocsTable({ children, ...props }: ComponentPropsWithoutRef<"table">) {
  return (
    <div
      data-slot="docs-table"
      className="not-prose my-6 overflow-x-auto rounded-card border border-line bg-surface"
    >
      <table {...props}>{children}</table>
    </div>
  );
}

function createHeading(tag: HeadingTag) {
  const Tag = tag;

  return function DocsHeading({
    id,
    className = "",
    children,
    ...props
  }: ComponentPropsWithoutRef<HeadingTag>) {
    return (
      <Tag id={id} className={`group/heading scroll-m-28 ${className}`} {...props}>
        {children}
        {id ? (
          <a
            href={`#${id}`}
            aria-label="Link to section"
            className="ml-2 font-normal text-ink-tertiary no-underline opacity-0 transition-opacity group-hover/heading:opacity-100 focus-visible:opacity-100"
          >
            #
          </a>
        ) : null}
      </Tag>
    );
  };
}

const headingComponents = {
  h1: createHeading("h1"),
  h2: createHeading("h2"),
  h3: createHeading("h3"),
  h4: createHeading("h4"),
  h5: createHeading("h5"),
  h6: createHeading("h6"),
};

export async function renderMarkdown(
  content: string,
  repositoryPath: string,
): Promise<ReactElement> {
  "use cache";

  const processor = unified()
    .use(remarkParse)
    .use(remarkGfm)
    .use(remarkHeading)
    .use(remarkKeys)
    .use(remarkRehype)
    .use(rehypeCode, {
      themes: {
        light: "github-light",
        dark: "github-light",
      },
    });

  const mdast = processor.parse(content);
  const hast = (await processor.run(mdast)) as HastNode;
  transformHastTree(hast, repositoryPath);

  return toJsxRuntime(hast as never, {
    Fragment,
    jsx,
    jsxs,
    components: {
      ...defaultMdxComponents,
      ...headingComponents,
      a: DocsLink,
      blockquote: DocsBlockquote,
      img: DocsImage,
      pre: DocsPre,
      table: DocsTable,
    },
  }) as ReactElement;
}
