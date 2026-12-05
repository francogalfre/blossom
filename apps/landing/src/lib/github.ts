import { cacheLife } from "next/cache";

const repositoryEndpoint = "https://api.github.com/repos/galfrevn/blossom";

type RepositoryPayload = {
  stargazers_count?: unknown;
};

export async function getRepositoryStars(): Promise<number | null> {
  "use cache";
  cacheLife("hours");

  try {
    const headers: Record<string, string> = {
      Accept: "application/vnd.github+json",
      "User-Agent": "blossom-landing",
    };

    const token = process.env.GITHUB_TOKEN;
    if (token) {
      headers.Authorization = `Bearer ${token}`;
    }

    const response = await fetch(repositoryEndpoint, { headers });
    if (!response.ok) {
      return null;
    }

    const payload = (await response.json()) as RepositoryPayload;
    if (typeof payload.stargazers_count !== "number") {
      return null;
    }

    return payload.stargazers_count;
  } catch {
    return null;
  }
}

export function formatStars(count: number): string {
  if (count >= 1000) {
    const rounded = Math.round((count / 1000) * 10) / 10;
    return `${rounded}k`;
  }

  return String(count);
}
