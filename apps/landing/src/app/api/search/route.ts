import { createFromSource } from "fumadocs-core/search/server";
import { docsSource } from "@/lib/docs/source";

const searchApi = createFromSource(docsSource);

async function getSearchIndex(): Promise<string> {
  "use cache";
  const data = await searchApi.export();
  return JSON.stringify(data);
}

export async function GET() {
  const payload = await getSearchIndex();

  return new Response(payload, {
    headers: {
      "Content-Type": "application/json",
    },
  });
}
