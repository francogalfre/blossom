import { AgentsSection } from "@/components/sections/agents/section";
import { DeeperSection } from "@/components/sections/deeper/section";
import { FeaturesSection } from "@/components/sections/features/section";
import { HeroSection } from "@/components/sections/hero/section";
import { HubSection } from "@/components/sections/hub/section";
import { InstallSection } from "@/components/sections/install/section";
import { LineSection } from "@/components/sections/line/section";
import { ToolsSection } from "@/components/sections/tools/section";

export default function Home() {
  return (
    <>
      <HeroSection />
      <ToolsSection />
      <HubSection />
      <LineSection />
      <FeaturesSection />
      <AgentsSection />
      <InstallSection />
      <DeeperSection />
    </>
  );
}
