import type { Metadata } from "next";
import { Inter, Sora } from "next/font/google";
import { Providers } from "./providers";
import "./globals.css";

const inter = Inter({
  subsets: ["latin"],
  variable: "--font-inter",
});
const sora = Sora({
  subsets: ["latin"],
  variable: "--font-sora",
});
export const metadata: Metadata = {
  title: "SwapWise — Research Smarter. Trade Safer.",
  description: "Evidence-based Solana token research and investigation.",
};
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className={`${inter.variable} ${sora.variable}`}>
      <body>
        <Providers>{children}</Providers>
      </body>
    </html>
  );
}
