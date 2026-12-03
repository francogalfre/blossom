import { Fragment } from "react";
import { Logo } from "@/components/ui/logo";
import { findAdapter } from "@/lib/data/adapters";

const named = ["claude", "codex", "gemini"];

export function NamedAgents() {
  return named.map((identifier, index) => {
    const adapter = findAdapter(identifier);

    if (adapter === undefined) {
      return null;
    }

    return (
      <Fragment key={adapter.identifier}>
        {index === 0 ? null : " "}
        <span className="inline-flex items-center gap-[0.3em] align-bottom whitespace-nowrap">
          <Logo
            name={adapter.name}
            logo={adapter.logo}
            colors={adapter.colors}
            picture={adapter.picture}
            className="size-[1.1em] rounded"
          />
          {adapter.name},
        </span>
      </Fragment>
    );
  });
}
