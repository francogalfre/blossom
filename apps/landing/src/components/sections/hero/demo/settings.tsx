import Image from "next/image";
import { Switch } from "@/components/ui/switch";
import type { Preferences } from "./preferences";

type SettingsProps = {
  preferences: Preferences;
  onChange: (preferences: Preferences) => void;
};

type Row = {
  key: keyof Preferences;
  label: string;
  detail: string;
};

const groups: readonly { title: string; rows: readonly Row[] }[] = [
  {
    title: "Notch",
    rows: [
      {
        key: "hidesUntilNeeded",
        label: "Hide until something needs you",
        detail: "Working agents leave the notch plain.",
      },
      {
        key: "showsWhatRequestsDo",
        label: "Show what a request would do",
        detail: "The diff or the command, before you answer.",
      },
    ],
  },
  {
    title: "General",
    rows: [
      {
        key: "opensAtLogin",
        label: "Open Blossom at login",
        detail: "It waits in the notch from the start.",
      },
    ],
  },
];

export function Settings({ preferences, onChange }: SettingsProps) {
  return (
    <div className="flex flex-col gap-3 bg-card px-3.5 pt-3 pb-4">
      <div className="flex items-center gap-3 px-1">
        <Image
          src="/branding/icon.png"
          alt=""
          width={48}
          height={48}
          unoptimized
          className="-m-1 size-12"
        />
        <span className="flex flex-col">
          <span className="text-product-large font-semibold text-ink">Blossom</span>
          <span className="text-product-small text-ink-tertiary">
            Version 0.1 · Your agents, in the notch
          </span>
        </span>
      </div>
      {groups.map((group) => (
        <div key={group.title} className="flex flex-col gap-1.5">
          <p className="px-1 text-product-small font-semibold text-ink-secondary">{group.title}</p>
          <ul className="divide-y divide-line-soft rounded-panel border border-line-subtle bg-surface">
            {group.rows.map((row) => (
              <li key={row.key} className="flex items-center gap-3 px-3 py-2.5">
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="text-product-large text-ink">{row.label}</span>
                  <span className="text-product-small text-ink-tertiary">{row.detail}</span>
                </span>
                <Switch
                  isOn={preferences[row.key]}
                  label={row.label}
                  onChange={(isOn) => onChange({ ...preferences, [row.key]: isOn })}
                />
              </li>
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
}
