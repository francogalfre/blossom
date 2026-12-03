import { AgentsSection } from "@/components/sections/agents/section";
import { ClosingSection } from "@/components/sections/closing/section";
import { DemoSection } from "@/components/sections/demo/section";
import { FeaturesSection } from "@/components/sections/features/section";
import { HeroSection } from "@/components/sections/hero/section";
import { InstallSection } from "@/components/sections/install/section";
import { IntroSection } from "@/components/sections/intro/section";
import { QuestionsSection } from "@/components/sections/questions/section";

export default function Home() {
  return (
    <>
      <HeroSection />
      <DemoSection />
      <IntroSection />
      <FeaturesSection />
      <AgentsSection />
      <InstallSection />
      <QuestionsSection />
      <ClosingSection />
    </>
  );
}
