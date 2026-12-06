import type { StaticImageData } from "next/image";
import adaptersIllustration from "../../../public/docs/adapters.jpg";
import architectureIllustration from "../../../public/docs/architecture.jpg";
import catalogIllustration from "../../../public/docs/catalog.jpg";
import commandCapture from "../../../public/docs/command.png";
import designIllustration from "../../../public/docs/design.jpg";
import detailCapture from "../../../public/docs/detail.png";
import gardenIllustration from "../../../public/docs/garden.jpg";
import homeIllustration from "../../../public/docs/home.jpg";
import installationIllustration from "../../../public/docs/installation.jpg";
import modesIllustration from "../../../public/docs/modes.jpg";
import peekCapture from "../../../public/docs/peek.png";
import permissionsIllustration from "../../../public/docs/permissions.jpg";
import pipelineRecording from "../../../public/docs/pipeline.gif";
import pluginsCapture from "../../../public/docs/plugins.png";
import privacyIllustration from "../../../public/docs/privacy.jpg";
import protocolIllustration from "../../../public/docs/protocol.jpg";
import requestCapture from "../../../public/docs/request.png";
import sandboxIllustration from "../../../public/docs/sandbox.jpg";
import tilesIllustration from "../../../public/docs/tiles.jpg";
import troubleshootingIllustration from "../../../public/docs/troubleshooting.jpg";
import visionIllustration from "../../../public/docs/vision.jpg";
import worktreesIllustration from "../../../public/docs/worktrees.jpg";

export const docsImages = {
  "adapters.jpg": adaptersIllustration,
  "architecture.jpg": architectureIllustration,
  "catalog.jpg": catalogIllustration,
  "command.png": commandCapture,
  "design.jpg": designIllustration,
  "detail.png": detailCapture,
  "garden.jpg": gardenIllustration,
  "home.jpg": homeIllustration,
  "installation.jpg": installationIllustration,
  "modes.jpg": modesIllustration,
  "peek.png": peekCapture,
  "permissions.jpg": permissionsIllustration,
  "pipeline.gif": pipelineRecording,
  "plugins.png": pluginsCapture,
  "privacy.jpg": privacyIllustration,
  "protocol.jpg": protocolIllustration,
  "request.png": requestCapture,
  "sandbox.jpg": sandboxIllustration,
  "tiles.jpg": tilesIllustration,
  "troubleshooting.jpg": troubleshootingIllustration,
  "vision.jpg": visionIllustration,
  "worktrees.jpg": worktreesIllustration,
} satisfies Record<string, StaticImageData>;

type DocsImageName = keyof typeof docsImages;

export function docsImage(source: string): StaticImageData | undefined {
  const name = source.replace(/^\/docs\//, "");
  return name in docsImages ? docsImages[name as DocsImageName] : undefined;
}
