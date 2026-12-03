import { AgentIcon } from "@/components/ui/agent";

const previewed = ["hermes", "vibe", "qwen", "kimi"];

type MoreAgentsProps = {
  className: string;
};

export function MoreAgents({ className }: MoreAgentsProps) {
  return (
    <p className={className}>
      <span className="flex shrink-0">
        {previewed.map((identifier) => (
          <AgentIcon
            key={identifier}
            identifier={identifier}
            className="size-6 rounded-md not-first:-ml-1.5 max-lg:last:hidden lg:size-7 lg:rounded-lg"
          />
        ))}
      </span>
      <span className="min-w-0 leading-tight">And more...</span>
    </p>
  );
}
