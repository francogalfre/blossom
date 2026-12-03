import { Footer } from "./_components/footer";
import { Navbar } from "./_components/navbar";
import { AgentsSection } from "./agents/section";
import { DeeperSection } from "./deeper/section";
import { FeaturesSection } from "./features/section";
import { HubSection } from "./hub/section";
import { HeroSection } from "./hero/section";
import { InstallSection } from "./install/section";
import { LineSection } from "./line/section";
import { ToolsSection } from "./tools/section";

export default function Home() {
  return (
    <>
      <Navbar />
      <main>
        <HeroSection />
        <ToolsSection />
        <HubSection />
        <LineSection />
        <FeaturesSection />
        <AgentsSection />
        <InstallSection />
        <DeeperSection />
      </main>
      <Footer />
    </>
  );
}
