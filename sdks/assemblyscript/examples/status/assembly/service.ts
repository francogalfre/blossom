const STATUS_PATH = "/api/v2/status.json";

export class Service {
  name: string;
  host: string;

  constructor(name: string, host: string) {
    this.name = name;
    this.host = host;
  }

  address(): string {
    return "https://" + this.host + STATUS_PATH;
  }

  page(): string {
    return "https://" + this.host;
  }
}

export const SERVICES: Service[] = [
  new Service("GitHub", "www.githubstatus.com"),
  new Service("Claude", "status.claude.com"),
  new Service("OpenAI", "status.openai.com"),
];
