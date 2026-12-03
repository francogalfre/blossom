import type { Metadata } from "next";
import { Geist_Mono, Inter } from "next/font/google";
import { SchemeProvider } from "./_scheme/provider";
import "./globals.css";

const inter = Inter({ variable: "--font-inter", subsets: ["latin"], axes: ["opsz"] });

const geistMono = Geist_Mono({ variable: "--font-geist-mono", subsets: ["latin"] });

export const metadata: Metadata = {
  title: "Blossom, the notch for devs",
  description:
    "Blossom turns the MacBook notch into a control center for your coding agents, your CI pipelines and your own plugins.",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en" suppressHydrationWarning className={`${inter.variable} ${geistMono.variable}`}>
      <body>
        <SchemeProvider>{children}</SchemeProvider>
      </body>
    </html>
  );
}
