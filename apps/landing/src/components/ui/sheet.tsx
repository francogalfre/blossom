"use client";

import * as SheetPrimitive from "@radix-ui/react-dialog";
import { X } from "lucide-react";
import type { ComponentProps } from "react";
import { cn } from "@/lib/classes";

export function Sheet(properties: ComponentProps<typeof SheetPrimitive.Root>) {
  return <SheetPrimitive.Root data-slot="sheet" {...properties} />;
}

export function SheetTrigger(properties: ComponentProps<typeof SheetPrimitive.Trigger>) {
  return <SheetPrimitive.Trigger data-slot="sheet-trigger" {...properties} />;
}

export function SheetClose(properties: ComponentProps<typeof SheetPrimitive.Close>) {
  return <SheetPrimitive.Close data-slot="sheet-close" {...properties} />;
}

export function SheetTitle({
  className,
  ...properties
}: ComponentProps<typeof SheetPrimitive.Title>) {
  return (
    <SheetPrimitive.Title
      data-slot="sheet-title"
      className={cn("text-small text-ink", className)}
      {...properties}
    />
  );
}

export function SheetContent({
  className,
  children,
  ...properties
}: ComponentProps<typeof SheetPrimitive.Content>) {
  return (
    <SheetPrimitive.Portal>
      <SheetPrimitive.Overlay data-slot="sheet-overlay" className="fixed inset-0 z-50 bg-surface" />
      <SheetPrimitive.Content
        data-slot="sheet-content"
        className={cn("fixed inset-0 z-50 flex flex-col bg-surface px-5", className)}
        {...properties}
      >
        {children}
        <SheetPrimitive.Close
          aria-label="Close menu"
          className="absolute top-2.5 right-5 inline-flex size-9 items-center justify-center rounded-card text-ink-secondary hover:text-ink"
        >
          <X aria-hidden="true" className="size-5" strokeWidth={1.5} />
        </SheetPrimitive.Close>
      </SheetPrimitive.Content>
    </SheetPrimitive.Portal>
  );
}
