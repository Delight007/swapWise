"use client";

import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { useEffect, useState, type ReactNode } from "react";
import { AuthProvider, useAuth } from "@/lib/auth";
import { setAuthToken } from "@/lib/api";

function AuthTokenSync() {
  const { accessToken } = useAuth();
  useEffect(() => {
    setAuthToken(accessToken);
  }, [accessToken]);
  return null;
}

export function Providers({ children }: { children: ReactNode }) {
  const [client] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: { refetchOnWindowFocus: false },
        },
      }),
  );
  return (
    <QueryClientProvider client={client}>
      <AuthProvider>
        <AuthTokenSync />
        {children}
      </AuthProvider>
    </QueryClientProvider>
  );
}
