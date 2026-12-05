import { ImageZoom } from "fumadocs-ui/components/image-zoom";
import type { StaticImageData } from "next/image";

type ZoomImageProps = {
  image: StaticImageData;
  alt: string;
  className?: string;
};

export function ZoomImage({ image, alt, className }: ZoomImageProps) {
  return (
    <div className="w-full [&_span[role=button]]:block [&_span[role=button]]:w-full">
      <ImageZoom
        src={image}
        alt={alt}
        width={image.width}
        height={image.height}
        className={className}
      />
    </div>
  );
}
