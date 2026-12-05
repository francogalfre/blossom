import { type ClassValue, clsx } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

const mergeClasses = extendTailwindMerge({
  extend: {
    theme: {
      text: [
        "caption",
        "small",
        "body",
        "lead",
        "title",
        "hero",
        "display",
        "closing",
        "closing-large",
        "product-small",
        "product",
        "product-large",
      ],
      radius: ["card", "panel", "window"],
      shadow: ["window"],
    },
  },
});

export function cn(...inputs: ClassValue[]): string {
  return mergeClasses(clsx(inputs));
}
