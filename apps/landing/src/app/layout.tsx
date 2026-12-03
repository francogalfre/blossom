import { SchemeProvider } from "@/components/scheme/provider";
import { StructuredData } from "@/components/seo/structured";
import { geistMono, inter } from "@/styles/fonts";
import "@/styles/globals.css";

export { metadata } from "@/lib/seo/metadata";

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" suppressHydrationWarning className={`${inter.variable} ${geistMono.variable}`}>
      <body>
        <StructuredData />
        <SchemeProvider>{children}</SchemeProvider>
      </body>
    </html>
  );
}
