import { StructuredData } from "@/components/seo/structured";
import { siteData } from "@/lib/seo/structured";
import { bricolageGrotesque, ebGaramond, geist, geistMono } from "@/styles/fonts";
import "@/styles/globals.css";

export { metadata } from "@/lib/seo/metadata";

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html
      lang="en"
      data-scroll-behavior="smooth"
      className={`${geist.variable} ${bricolageGrotesque.variable} ${geistMono.variable} ${ebGaramond.variable}`}
    >
      <body>
        <StructuredData data={siteData} />
        {children}
      </body>
    </html>
  );
}
