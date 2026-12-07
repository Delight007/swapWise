import { describe, expect, it } from "vitest";

import { cn } from "./utils";
import { toApiRequestError } from "./api";
import { AxiosError } from "axios";

describe("cn", () => {
  it("joins classes and drops falsy values", () => {
    expect(cn("a", false, null, undefined, "b")).toBe("a b");
    expect(cn()).toBe("");
  });
});

describe("toApiRequestError", () => {
  it("maps the standard error envelope", () => {
    const err = new AxiosError("fail");
    err.response = {
      status: 400,
      data: {
        error: {
          code: "VALIDATION_ERROR",
          message: "bad",
          requestId: "r1",
          retryable: false,
          details: null,
        },
      },
    } as never;
    const mapped = toApiRequestError(err);
    expect(mapped.code).toBe("VALIDATION_ERROR");
    expect(mapped.requestId).toBe("r1");
  });

  it("maps network failures to PROVIDER_UNAVAILABLE", () => {
    const err = new AxiosError("net");
    expect(toApiRequestError(err).code).toBe("PROVIDER_UNAVAILABLE");
  });

  it("maps unknown errors to INTERNAL_ERROR", () => {
    expect(toApiRequestError(new Error("x")).code).toBe("INTERNAL_ERROR");
  });
});
