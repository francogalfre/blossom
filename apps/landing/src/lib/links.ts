import { isPublished } from "./docs/published";

export const repository = "https://github.com/galfrevn/blossom";

export function file(path: string): string {
  return `${repository}/blob/main/${path}`;
}

export function documentation(path: string): string {
  const [page = "", anchor] = path.split("#");
  if (!isPublished(page)) {
    return file(`documentation/${path}`);
  }
  const route = page.replace(/README\.md$/, "").replace(/\.md$/, "");
  const segments = route.split("/").filter((segment) => segment.length > 0);
  const suffix = anchor ? `#${anchor}` : "";
  return ["/docs", ...segments].join("/") + suffix;
}
