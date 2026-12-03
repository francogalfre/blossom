import { Footer } from "@/components/layout/footer";
import { Navbar } from "@/components/layout/navbar";
import { MotionPreferences } from "@/components/ui/preferences";

export default function MarketingLayout({ children }: LayoutProps<"/">) {
  return (
    <MotionPreferences>
      <Navbar />
      <main>{children}</main>
      <Footer />
    </MotionPreferences>
  );
}
