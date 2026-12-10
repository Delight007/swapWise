import type { NextConfig } from "next";

/**
 * Proxy same-origin `/api/v1/*` calls to the Rust API so the browser never
 * talks to providers directly and no CORS/API key exposure occurs.
 * Override with SWAPWISE_API_URL (default http://localhost:8080).
 */
const apiUrl = process.env.SWAPWISE_API_URL ?? "http://localhost:8080";

const nextConfig: NextConfig = {
  async rewrites() {
    return [
      {
        source: "/api/v1/:path*",
        destination: `${apiUrl}/api/v1/:path*`,
      },
    ];
  },
};

export default nextConfig;
