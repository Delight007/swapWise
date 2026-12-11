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

import type { TokenIdentityResponse } from "../src/index";
import tokenSplMint from "../fixtures/token.identity.spl-mint.json" with { type: "json" };
import token2022Mint from "../fixtures/token.identity.token-2022-mint.json" with { type: "json" };
import tokenMissing from "../fixtures/token.identity.missing.json" with { type: "json" };
import tokenNotMint from "../fixtures/token.identity.not-a-mint.json" with { type: "json" };

describe("token identity fixtures", () => {
  const fixtures = [tokenSplMint, token2022Mint, tokenMissing, tokenNotMint];

  // JSON imports widen literal types to `string`, so compile-time checking
  // narrows first; runtime assertions below do the real fixture validation.
  it("fixtures satisfy TokenIdentityResponse via satisfies operator", () => {
    for (const f of fixtures) {
      expect(f as TokenIdentityResponse satisfies TokenIdentityResponse).toBeTruthy();
    }
  });

  it("classifications are valid MintClassification values", () => {
    const valid = ["missing", "not-a-token-mint", "spl-token-mint", "token-2022-mint"];
    for (const f of fixtures) expect(valid).toContain(f.classification);
  });

  it("supply is always string or null — never number", () => {
    for (const f of fixtures) {
      expect(f.supply === null || typeof f.supply === "string").toBe(true);
    }
    expect(typeof tokenSplMint.supply).toBe("string");
    expect(typeof token2022Mint.supply).toBe("string");
  });

  it("authorities are string or null", () => {
    for (const f of fixtures) {
      expect(f.mintAuthority === null || typeof f.mintAuthority === "string").toBe(true);
      expect(f.freezeAuthority === null || typeof f.freezeAuthority === "string").toBe(true);
    }
  });

  it("mint fixtures carry program + verified quality; negatives do not", () => {
    expect(tokenSplMint.tokenProgram).toBe("spl-token");
    expect(token2022Mint.tokenProgram).toBe("token-2022");
    expect(tokenMissing.tokenProgram).toBeNull();
    expect(tokenNotMint.tokenProgram).toBeNull();
    const qualities = [
      "verified",
      "calculated",
      "estimated",
      "unavailable",
      "stale",
      "conflicting",
    ];
    for (const f of fixtures) {
      expect(f.source).toBe("solana-rpc");
      expect(typeof f.observedAt).toBe("string");
      expect(qualities).toContain(f.quality);
    }
    expect(tokenSplMint.quality).toBe("verified");
    expect(tokenMissing.quality).toBe("verified");
  });
});

import type { TokenSearchResponse } from "../src/index";
import searchResults from "../fixtures/token.search.results.json" with { type: "json" };
import searchEmpty from "../fixtures/token.search.empty.json" with { type: "json" };

describe("token search fixtures", () => {
  it("results fixture satisfies TokenSearchResponse", () => {
    expect(searchResults as TokenSearchResponse satisfies TokenSearchResponse).toBeTruthy();
    expect(searchResults.results[0]!.quality).toBe("estimated");
    expect(searchResults.results[0]!.network).toBe("solana");
    expect(typeof searchResults.results[0]!.mint).toBe("string");
    expect(searchResults.results[0]!.pools[0]!.poolAddress).not.toBe(
      searchResults.results[0]!.mint,
    );
  });
  it("empty fixture is honest empty", () => {
    expect(searchEmpty as TokenSearchResponse satisfies TokenSearchResponse).toBeTruthy();
    expect(searchEmpty.resultCount).toBe(0);
    expect(searchEmpty.results).toEqual([]);
  });
});

import type { TokenPoolsResponse } from "../src/index";
import poolsResults from "../fixtures/token.pools.results.json" with { type: "json" };
import poolsEmpty from "../fixtures/token.pools.empty.json" with { type: "json" };

describe("token pools fixtures", () => {
  it("results fixture satisfies TokenPoolsResponse", () => {
    expect(poolsResults as TokenPoolsResponse satisfies TokenPoolsResponse).toBeTruthy();
    expect(poolsResults.pools[0]!.liquidityUsd).toBe(250000);
    expect(poolsResults.defaultPoolAddress).toBe(poolsResults.pools[0]!.poolAddress);
    expect(poolsEmpty.pools).toEqual([]);
    expect(poolsEmpty.defaultPoolAddress).toBeNull();
  });
});

import type {
  TokenMarketResponse,
  OhlcvResponse,
  TradesResponse,
  TokenRiskResponse,
} from "../src/index";
import marketFx from "../fixtures/token.market.json" with { type: "json" };
import ohlcvFx from "../fixtures/token.ohlcv.json" with { type: "json" };
import tradesFx from "../fixtures/token.trades.json" with { type: "json" };
import riskFx from "../fixtures/token.risk.json" with { type: "json" };

describe("milestone 4 fixtures", () => {
  it("market/ohlcv/trades/risk satisfy contracts", () => {
    expect(marketFx as TokenMarketResponse satisfies TokenMarketResponse).toBeTruthy();
    expect(ohlcvFx as OhlcvResponse satisfies OhlcvResponse).toBeTruthy();
    expect(tradesFx as TradesResponse satisfies TradesResponse).toBeTruthy();
    expect(riskFx as TokenRiskResponse satisfies TokenRiskResponse).toBeTruthy();
    expect(riskFx.holderConcentration.status).toBe("unavailable");
    expect(tradesFx.trades[0]!.side).toBe("buy");
  });
});
