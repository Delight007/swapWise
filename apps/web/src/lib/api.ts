import axios, { AxiosError } from "axios";

import type { ApiErrorEnvelope } from "@swapwise/api-contracts";

/**
 * Typed API client for the SwapWise Rust backend.
 * All market data must flow through this client — never call providers
 * directly from the browser (docs/02 §4, docs/08).
 */
export const apiClient = axios.create({
  baseURL: process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080",
  timeout: 30_000,
  headers: { "Content-Type": "application/json" },
});

export interface ApiRequestError {
  code: string;
  message: string;
  requestId?: string;
  retryable: boolean;
}

/** Normalises any failure into the standard error contract shape. */
export function toApiRequestError(error: unknown): ApiRequestError {
  if (axios.isAxiosError(error)) {
    const axiosError = error as AxiosError<ApiErrorEnvelope>;
    const envelope = axiosError.response?.data?.error;
    if (envelope) {
      return {
        code: envelope.code,
        message: envelope.message,
        requestId: envelope.requestId,
        retryable: envelope.retryable,
      };
    }
    if (axiosError.code === "ECONNABORTED" || axiosError.code === "ETIMEDOUT") {
      return {
        code: "PROVIDER_TIMEOUT",
        message: "The request timed out. Please try again.",
        retryable: true,
      };
    }
    if (!axiosError.response) {
      return {
        code: "PROVIDER_UNAVAILABLE",
        message: "Unable to reach the SwapWise API.",
        retryable: true,
      };
    }
  }
  return {
    code: "INTERNAL_ERROR",
    message: "An unexpected error occurred.",
    retryable: false,
  };
}
