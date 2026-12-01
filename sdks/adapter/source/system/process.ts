import { isRecord } from "../value/record.ts";

const signalThatIsNeverSent = 0;
const errorOfAProcessThatIsGone = "ESRCH";

export function processExists(processIdentifier: number): boolean {
  try {
    process.kill(processIdentifier, signalThatIsNeverSent);
    return true;
  } catch (error) {
    return !(isRecord(error) && error.code === errorOfAProcessThatIsGone);
  }
}
