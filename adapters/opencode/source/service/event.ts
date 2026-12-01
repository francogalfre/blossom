export interface QuestionOfAForm {
  key: string;
  text: string;
  options: { value: string; label: string }[];
}

export type ServiceEvent =
  | {
      kind: "created";
      sessionIdentifier: string;
      parentIdentifier: string | undefined;
      directory: string | undefined;
    }
  | { kind: "started"; sessionIdentifier: string }
  | { kind: "succeeded"; sessionIdentifier: string }
  | { kind: "failed"; sessionIdentifier: string }
  | { kind: "interrupted"; sessionIdentifier: string }
  | { kind: "deleted"; sessionIdentifier: string }
  | { kind: "toolStarted"; sessionIdentifier: string; toolIdentifier: string; toolName: string }
  | { kind: "toolEnded"; sessionIdentifier: string; toolIdentifier: string; hasSucceeded: boolean }
  | {
      kind: "permissionAsked";
      sessionIdentifier: string;
      requestIdentifier: string;
      action: string;
      resources: string[];
    }
  | { kind: "permissionReplied"; sessionIdentifier: string; requestIdentifier: string }
  | {
      kind: "formCreated";
      sessionIdentifier: string;
      formIdentifier: string;
      question: QuestionOfAForm | undefined;
    }
  | { kind: "formClosed"; sessionIdentifier: string; formIdentifier: string };
