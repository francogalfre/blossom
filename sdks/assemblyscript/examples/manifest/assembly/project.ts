export class Project {
  label: string;
  name: string | null;
  version: string | null;

  constructor(label: string, name: string | null, version: string | null) {
    this.label = label;
    this.name = name;
    this.version = version;
  }
}
