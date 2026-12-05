import { StarIcon } from "@/components/ui/icons";
import { formatStars, getRepositoryStars } from "@/lib/github";

export async function RepositoryStars() {
  const count = await getRepositoryStars();
  if (count === null) {
    return null;
  }

  return (
    <span className="inline-flex items-center gap-1 border-l border-line pl-2 text-caption text-ink-secondary tabular-nums">
      <StarIcon className="size-3.5 text-ink-mid" />
      <span>{formatStars(count)}</span>
    </span>
  );
}
