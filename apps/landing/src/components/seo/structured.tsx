export function StructuredData({ data }: { data: object }) {
  return (
    <script type="application/ld+json">{JSON.stringify(data).replaceAll("<", "\\u003c")}</script>
  );
}
