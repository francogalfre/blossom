import { Flipbook } from "@/components/ui/flipbook";
import { Sprite } from "@/components/ui/sprite";
import { bee } from "@/lib/sprites/bee";
import { butterfly } from "@/lib/sprites/butterfly";
import { cloud } from "@/lib/sprites/cloud";
import { tulip } from "@/lib/sprites/tulip";

const stripes = [
  "h-6 bg-bloom-300 lg:h-8",
  "h-6 bg-bloom-400 lg:h-8",
  "h-6 bg-bloom-500 lg:h-8",
  "h-8 bg-bloom-700 lg:h-10",
];

const clouds = [
  "top-4 w-20 lg:w-28 [animation-delay:-25s] [animation-duration:120s]",
  "top-20 w-12 lg:w-16 [animation-delay:-81s] [animation-duration:150s]",
  "top-8 w-16 lg:w-20 [animation-delay:-104s] [animation-duration:135s]",
];

const fliers = [
  {
    frames: butterfly,
    path: "top-16 [animation-delay:-18s] [animation-duration:60s]",
    motion: "w-7 animate-buzz [animation-duration:6s] lg:w-8",
  },
  {
    frames: bee,
    path: "top-28 lg:top-36 [animation-delay:-33s] [animation-duration:50s]",
    motion: "w-7 animate-hover [animation-duration:2.4s] lg:w-9",
  },
  {
    frames: butterfly,
    path: "top-24 lg:top-28 [animation-delay:-66s] [animation-duration:75s]",
    motion: "w-5 animate-buzz [animation-duration:7s] lg:w-6",
  },
];

const tulips = [
  "left-[6%] w-6 lg:w-8",
  "left-[11%] w-4 lg:w-5 [animation-delay:-1.4s]",
  "left-[38%] w-5 lg:w-6 [animation-delay:-3.1s]",
  "left-[71%] w-4 lg:w-5 [animation-delay:-0.8s]",
  "left-[89%] w-6 lg:w-8 [animation-delay:-2.3s]",
];

export function Garden() {
  return (
    <div aria-hidden="true" className="relative overflow-hidden">
      <div className="relative h-52 lg:h-64">
        {clouds.map((position) => (
          <span key={position} className={`absolute left-0 animate-fly ${position}`}>
            <Sprite art={cloud} className="w-full" />
          </span>
        ))}
        {fliers.map((flier) => (
          <span key={flier.path} className={`absolute left-0 animate-fly ${flier.path}`}>
            <Flipbook frames={flier.frames} className={flier.motion} />
          </span>
        ))}
        {tulips.map((position) => (
          <span
            key={position}
            className={`absolute bottom-0 origin-bottom animate-sway [animation-duration:4s] ${position}`}
          >
            <Sprite art={tulip} className="block w-full" />
          </span>
        ))}
      </div>
      {stripes.map((stripe) => (
        <div key={stripe} className={stripe} />
      ))}
    </div>
  );
}
