import type { Adapter } from "@/lib/data/adapters";
import { Permission } from "./permission";
import type { Frame, Script } from "./script";
import { Sessions } from "./sessions";
import { Stages } from "./stages";
import { Steps } from "./steps";
import { Waiting } from "./waiting";

type FrameViewProps = {
  adapter: Adapter;
  script: Script;
  frame: Frame;
  choice: string | null;
  onAnswer: (choice: string) => void;
};

export function FrameView({ adapter, script, frame, choice, onAnswer }: FrameViewProps) {
  const { view } = frame;

  switch (view.kind) {
    case "steps":
      return <Steps steps={script.steps} finished={view.finished} subagents={view.subagents} />;
    case "sessions":
      return (
        <Sessions
          adapter={adapter}
          sessions={[{ title: script.title, status: frame.status }, view.other]}
        />
      );
    case "waiting":
      return <Waiting title={view.title} detail={view.detail} />;
    case "request":
      return <Permission request={view.request} reply={null} onAnswer={onAnswer} />;
    case "answer": {
      const replies = view.request.replies;
      const reply = replies[choice ?? ""] ?? Object.values(replies)[0] ?? null;

      return <Permission request={view.request} reply={reply} onAnswer={onAnswer} />;
    }
    case "stages":
      return <Stages stages={script.steps} finished={view.finished} status={frame.status} />;
  }
}
