import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: {
    default: "SwapWise — Understand before you swap",
    template: "%s | SwapWise",
  },
  description:
    "Solana token investigation and transaction intelligence. Verify identity, inspect security and market data, and evaluate swaps with evidence.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body className="min-h-screen bg-sw-bg font-sans text-sw-text antialiased">
        {children}
      </body>
    </html>
  );
}
