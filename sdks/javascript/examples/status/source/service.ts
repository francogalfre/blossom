const STATUS_PATH = "/api/v2/status.json";

export class Service {
  constructor(
    readonly name: string,
    readonly host: string,
  ) {}

  address(): string {
    return `https://${this.host}${STATUS_PATH}`;
  }

  page(): string {
    return `https://${this.host}`;
  }
}

export const SERVICES: Service[] = [
  new Service("GitHub", "www.githubstatus.com"),
  new Service("Claude", "status.claude.com"),
  new Service("OpenAI", "status.openai.com"),
];
