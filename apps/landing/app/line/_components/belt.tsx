import { Flipbook } from "../../_components/flipbook";
import { Sprite } from "../../_components/sprite";
import { crate } from "../../_sprites/crate";
import { gear } from "../../_sprites/gear";

const rollers = Array.from({ length: 160 }, (_, roller) => roller);
const crates = Array.from({ length: 16 }, (_, position) => position);

const track = "absolute left-0 flex w-max animate-marquee [animation-direction:reverse]";

export function Belt() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none absolute inset-x-0 top-0 hidden h-44 overflow-hidden md:block"
    >
      <div className={`bottom-3 ${track}`}>
        {crates.map((position) => (
          <span key={position} className="w-60 shrink-0">
            <Sprite art={crate} className="block w-7" />
          </span>
        ))}
      </div>
      <div className="absolute inset-x-0 bottom-0 h-3 overflow-hidden border-y border-line-strong bg-surface-secondary">
        <div className={`inset-y-0 ${track}`}>
          {rollers.map((roller) => (
            <span key={roller} className="w-6 shrink-0 border-r border-line-strong" />
          ))}
        </div>
      </div>
      <Flipbook frames={gear} className="absolute -bottom-2 left-3 w-7" />
      <Flipbook frames={gear} className="absolute right-3 -bottom-2 w-7" />
    </div>
  );
}
