import { ImageZoom } from "fumadocs-ui/components/image-zoom";
import type { ComponentProps } from "react";

type ZoomImageProps = ComponentProps<typeof ImageZoom> & {
  unoptimized?: boolean;
};

export function ZoomImage(props: ZoomImageProps) {
  return (
    <div className="w-full [&_img]:w-full [&_span[role=button]]:block [&_span[role=button]]:w-full">
      <ImageZoom {...(props as ComponentProps<typeof ImageZoom>)} />
    </div>
  );
}
