const requestNames = ["question", "command", "plan", "edit", "questions"] as const;
const defaultAgentCount = 2;
const firstRequestDelayMilliseconds = 3_000;
const firstFlag = "--first=";
const waitingFlag = "--waiting";
const withoutCancelFlag = "--without-cancel";

type RequestName = (typeof requestNames)[number];

export class Opening {
  readonly agentCount: number;
  readonly leavesSeveralWaiting: boolean;
  readonly declaresCancel: boolean;
  readonly waitingDelayMilliseconds = firstRequestDelayMilliseconds;
  private readonly first: RequestName | undefined;

  constructor(argumentList: readonly string[]) {
    const count = argumentList.find((argument) => /^\d+$/.test(argument));
    this.agentCount = count === undefined ? defaultAgentCount : Number(count);
    const named = argumentList
      .find((argument) => argument.startsWith(firstFlag))
      ?.slice(firstFlag.length);
    this.first = requestNames.find((name) => name === named);
    this.leavesSeveralWaiting = argumentList.includes(waitingFlag);
    this.declaresCancel = !argumentList.includes(withoutCancelFlag);
  }

  delayOf(name: RequestName, scheduledMilliseconds: number): number {
    return name === this.first ? firstRequestDelayMilliseconds : scheduledMilliseconds;
  }
}
