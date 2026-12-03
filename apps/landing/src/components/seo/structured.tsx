import { structuredData } from "@/lib/seo/structured";

export function StructuredData() {
  return <script type="application/ld+json">{JSON.stringify(structuredData)}</script>;
}
