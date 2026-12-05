import { ChangelogSection } from "@/components/sections/changelog/section";
import { FrontierSection } from "@/components/sections/frontier/section";
import { HeroSection } from "@/components/sections/hero/section";
import { LogosSection } from "@/components/sections/logos/section";
import { QuestionsSection } from "@/components/sections/questions/section";
import { StructuredData } from "@/components/seo/structured";
import { questionsData } from "@/lib/seo/structured";
import { ShowcaseSection } from "@/components/sections/showcase/section";

export default function Home() {
  return (
    <>
      <HeroSection />
      <LogosSection />
      <ShowcaseSection />
      <FrontierSection />
      <QuestionsSection />
      <ChangelogSection />
      <StructuredData data={questionsData} />
    </>
  );
}
