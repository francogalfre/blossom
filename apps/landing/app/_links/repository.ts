export const repository = "https://github.com/galfrevn/blossom";

export function file(path: string): string {
  return `${repository}/blob/main/${path}`;
}

export function documentation(path: string): string {
  return file(`documentation/${path}`);
}
