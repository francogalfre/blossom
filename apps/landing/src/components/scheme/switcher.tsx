"use client";

import type { ColorSchemeValue } from "@ui-sdk/core";
import { usePreference } from "@ui-sdk/react/preferences";
import {
  SegmentedControl,
  SegmentedControlIndicator,
  SegmentedControlItem,
} from "@ui-sdk/react/segmented-control";
import { Sprite } from "@/components/ui/sprite";
import { moon, screen, sun } from "@/lib/sprites/icons";
import { colorScheme } from "@/lib/preference";

const choices = [
  { value: "system", label: "Follow the system", art: screen },
  { value: "light", label: "Light", art: sun },
  { value: "dark", label: "Dark", art: moon },
] as const;

export function SchemeSwitcher() {
  const { value } = usePreference(colorScheme);

  return (
    <SegmentedControl<ColorSchemeValue>
      aria-label="Color scheme"
      value={value}
      onValueChange={(next) => {
        if (next !== null) {
          colorScheme.set(next);
        }
      }}
      className="relative isolate inline-flex gap-1 rounded-lg border border-line p-1"
    >
      <SegmentedControlIndicator className="absolute top-(--segmented-control-indicator-top) left-(--segmented-control-indicator-left) -z-10 h-(--segmented-control-indicator-height) w-(--segmented-control-indicator-width) rounded-md bg-action-strong transition-[left] duration-200 not-data-visible:hidden data-[activation-direction=none]:transition-none" />
      {choices.map((choice) => (
        <SegmentedControlItem
          key={choice.value}
          value={choice.value}
          aria-label={choice.label}
          className="grid size-8 place-content-center rounded-md text-ink-muted hover:text-ink data-checked:text-ink"
        >
          <Sprite art={choice.art} className="w-4" />
        </SegmentedControlItem>
      ))}
    </SegmentedControl>
  );
}
