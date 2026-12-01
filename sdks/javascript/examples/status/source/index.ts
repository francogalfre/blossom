import {
  CONTRACT_VERSION,
  type Block,
  type Indicator,
  type Panel,
  type PluginManifest,
  type Row,
  plugin,
} from "@blossom/javascript";

import { Health, hasAnIncident, healthOf, isUnknown, statusOf } from "./health";
import { SERVICES } from "./service";

const NAME = "Status";
const REFRESH = "refresh";
const REFRESH_TITLE = "Refresh";

let checked: Health[] | null = null;

function check(): Health[] {
  checked = SERVICES.map((service) => healthOf(service));
  return checked;
}

function manifest(): PluginManifest {
  return {
    contractVersion: CONTRACT_VERSION,
    displayName: NAME,
    contributions: {
      indicator: true,
      commands: [{ commandId: REFRESH, title: REFRESH_TITLE }],
      panel: true,
    },
    permissions: { network: { hosts: SERVICES.map((service) => service.host) } },
  };
}

function indicated(): Indicator {
  return { label: NAME, value: summary(check()) };
}

function refreshed(commandIdentifier: string): Panel | null {
  if (commandIdentifier !== REFRESH) {
    return null;
  }
  check();
  return shown();
}

function shown(): Panel {
  const healths = checked ?? check();
  const rows: Row[] = SERVICES.map((service, index) => {
    const health = healths[index] ?? Health.notChecked;
    return {
      title: service.name,
      subtitle: service.host,
      value: health,
      status: statusOf(health),
    };
  });
  const isChecked = !healths.includes(Health.notChecked);
  const blocks: Block[] = [{ block: "rows", rows }];
  if (isChecked) {
    blocks.push({
      block: "links",
      links: SERVICES.map((service) => ({
        label: `The status page of ${service.name}`,
        url: service.page(),
      })),
    });
  }
  blocks.push({ block: "buttons", buttons: [{ label: REFRESH_TITLE, commandId: REFRESH }] });
  return {
    title: NAME,
    subtitle: isChecked
      ? "From the public status pages"
      : "Turn on its network in Settings to check",
    blocks,
  };
}

function summary(healths: Health[]): string {
  const withIncidents = healths.filter(hasAnIncident).length;
  const unknown = healths.filter(isUnknown).length;
  const inMaintenance = healths.filter((health) => health === Health.maintenance).length;
  if (healths.includes(Health.notChecked)) {
    return "Needs the network";
  }
  if (withIncidents === 1) {
    return "1 with an incident";
  }
  if (withIncidents > 1) {
    return `${withIncidents} with incidents`;
  }
  if (unknown > 0) {
    return `${unknown} unknown`;
  }
  if (inMaintenance > 0) {
    return `${inMaintenance} in maintenance`;
  }
  return "All operational";
}

export const { describe, indicator, command, panel } = plugin({
  describe: manifest,
  indicator: indicated,
  command: refreshed,
  panel: shown,
});
