import { ChangelogSection } from "@/components/sections/changelog/section";
import { ClosingSection } from "@/components/sections/closing/section";
import { FrontierSection } from "@/components/sections/frontier/section";
import { HeroSection } from "@/components/sections/hero/section";
import { HighlightsSection } from "@/components/sections/highlights/section";
import { LogosSection } from "@/components/sections/logos/section";
import { ShowcaseSection } from "@/components/sections/showcase/section";

export default function Home() {
  return (
    <>
      <HeroSection />
      <LogosSection />
      <ShowcaseSection />
      <FrontierSection />
      <ChangelogSection />
      <HighlightsSection />
      <ClosingSection />
    </>
  );
}
