import { describe, expect, it } from "vitest";

import { ERROR_CODES } from "../src/index";
import errorCodesJson from "../error-codes.json" with { type: "json" };
import errorValidation from "../fixtures/error.validation.json" with { type: "json" };
import errorProviderUnavailable from "../fixtures/error.provider-unavailable.json" with { type: "json" };
import errorNotFound from "../fixtures/error.not-found.json" with { type: "json" };
import healthOk from "../fixtures/health.ok.json" with { type: "json" };
import readyOk from "../fixtures/ready.ok.json" with { type: "json" };
import readyDegraded from "../fixtures/ready.degraded.json" with { type: "json" };

/**
 * Contract tests: the canonical error-code registry and response fixtures in
 * this package must stay consistent with the serialisable types the
 * frontend consumes, and with the Rust backend's error codes.
 */
describe("error code registry", () => {
  it("ERROR_CODES matches error-codes.json exactly", () => {
    expect([...ERROR_CODES].sort()).toEqual([...errorCodesJson].sort());
  });

  it("contains no duplicates", () => {
    expect(new Set(ERROR_CODES).size).toBe(ERROR_CODES.length);
  });
});

describe("fixtures conform to contract shapes", () => {
  it("error fixtures match the ApiErrorEnvelope shape", () => {
    const fixtures = [errorValidation, errorProviderUnavailable, errorNotFound];
    for (const fixture of fixtures) {
      const error = fixture.error;
      expect(typeof error.code).toBe("string");
      expect(ERROR_CODES).toContain(error.code);
      expect(typeof error.message).toBe("string");
      expect(typeof error.requestId).toBe("string");
      expect(typeof error.retryable).toBe("boolean");
      expect("details" in error).toBe(true);
    }
  });

  it("health fixture matches the HealthResponse shape", () => {
    expect(healthOk.status).toBe("ok");
    expect(healthOk.service).toBe("swapwise-api");
    expect(typeof healthOk.version).toBe("string");
    expect(typeof healthOk.timestamp).toBe("string");
  });

  it("readiness fixtures match the ReadinessResponse shape", () => {
    expect(readyOk.status).toBe("ready");
    expect(readyOk.checks.database).toBe("ok");
    expect(readyDegraded.status).toBe("degraded");
    expect(readyDegraded.checks.database).toBe("unavailable");
    expect(typeof readyOk.timestamp).toBe("string");
  });
});
