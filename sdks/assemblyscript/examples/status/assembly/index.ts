import {
  Block,
  Button,
  Command,
  Indicator,
  Link,
  NetworkPermission,
  Panel,
  Plugin,
  PluginManifest,
  Row,
  register,
} from "@blossom/assemblyscript";

import { Health, hasAnIncident, healthOf, isUnknown, labelOf, statusOf } from "./health";
import { SERVICES, Service } from "./service";

export { command, describe, indicator, panel } from "@blossom/assemblyscript";

const NAME = "Status";
const REFRESH = "refresh";
const REFRESH_TITLE = "Refresh";

class Status extends Plugin {
  checked: Health[] | null = null;

  describe(): PluginManifest {
    const refresh = new Command();
    refresh.commandId = REFRESH;
    refresh.title = REFRESH_TITLE;
    const network = new NetworkPermission();
    network.hosts = SERVICES.map<string>((service) => service.host);
    const manifest = new PluginManifest();
    manifest.displayName = NAME;
    manifest.contributions.indicator = true;
    manifest.contributions.commands = [refresh];
    manifest.contributions.panel = true;
    manifest.permissions.network = network;
    return manifest;
  }

  indicator(): Indicator | null {
    const indicator = new Indicator();
    indicator.label = NAME;
    indicator.value = summary(this.check());
    return indicator;
  }

  command(commandIdentifier: string): Panel | null {
    if (commandIdentifier != REFRESH) {
      return null;
    }
    this.check();
    return this.panel();
  }

  panel(): Panel | null {
    let healths = this.checked;
    if (healths === null) {
      healths = this.check();
    }
    const rows = new Array<Row>();
    for (let index = 0; index < SERVICES.length && index < healths.length; index++) {
      const row = new Row();
      row.title = SERVICES[index].name;
      row.subtitle = SERVICES[index].host;
      row.value = labelOf(healths[index]);
      row.status = statusOf(healths[index]);
      rows.push(row);
    }
    const refresh = new Button();
    refresh.label = REFRESH_TITLE;
    refresh.commandId = REFRESH;
    const isChecked = !healths.includes(Health.NotChecked);
    const panel = new Panel();
    panel.title = NAME;
    panel.subtitle = isChecked
      ? "From the public status pages"
      : "Turn on its network in Settings to check";
    panel.blocks = [Block.rows(rows)];
    if (isChecked) {
      panel.blocks.push(Block.links(SERVICES.map<Link>((service) => pageLink(service))));
    }
    panel.blocks.push(Block.buttons([refresh]));
    return panel;
  }

  private check(): Health[] {
    const healths = SERVICES.map<Health>((service) => healthOf(service));
    this.checked = healths;
    return healths;
  }
}

function pageLink(service: Service): Link {
  const link = new Link();
  link.label = "The status page of " + service.name;
  link.url = service.page();
  return link;
}

function summary(healths: Health[]): string {
  let withIncidents = 0;
  let unknown = 0;
  let inMaintenance = 0;
  for (let index = 0; index < healths.length; index++) {
    if (hasAnIncident(healths[index])) {
      withIncidents++;
    }
    if (isUnknown(healths[index])) {
      unknown++;
    }
    if (healths[index] == Health.Maintenance) {
      inMaintenance++;
    }
  }
  if (healths.includes(Health.NotChecked)) {
    return "Needs the network";
  }
  if (withIncidents == 1) {
    return "1 with an incident";
  }
  if (withIncidents > 1) {
    return withIncidents.toString() + " with incidents";
  }
  if (unknown > 0) {
    return unknown.toString() + " unknown";
  }
  if (inMaintenance > 0) {
    return inMaintenance.toString() + " in maintenance";
  }
  return "All operational";
}

register(new Status());
