import { Footer } from "@/components/layout/footer";
import { Navbar } from "@/components/layout/navbar";
import { SkipLink } from "@/components/layout/skip";
import { LogoSymbols } from "@/components/ui/symbols";
import { MotionPreferences } from "@/components/ui/preferences";

export default function MarketingLayout({ children }: LayoutProps<"/">) {
  return (
    <MotionPreferences>
      <SkipLink />
      <LogoSymbols />
      <Navbar />
      <main id="content">{children}</main>
      <Footer />
    </MotionPreferences>
  );
}
