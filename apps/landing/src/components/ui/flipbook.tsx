import { Sprite, type SpriteArt } from "@/components/ui/sprite";

const frame = "col-start-1 row-start-1 w-full animate-flip";

type FlipbookProps = {
  frames: readonly [SpriteArt, SpriteArt];
  className?: string;
};

export function Flipbook({ frames, className }: FlipbookProps) {
  return (
    <span className={`inline-grid ${className ?? ""}`}>
      <Sprite art={frames[0]} className={frame} />
      <Sprite art={frames[1]} className={`${frame} [animation-delay:-0.5s] motion-reduce:hidden`} />
    </span>
  );
}
