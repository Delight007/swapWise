import { describe, expect, it } from "vitest";
import { parseInvestigationParams } from "./investigation-params";

const MINT = "So11111111111111111111111111111111111111112";
const POOL = "Czfq3xZZDmsdGdUyrNLtRhGc47cXcZtLG4crryfu44zE";

const get = (params: Record<string, string>) => (key: string) => params[key] ?? null;

describe("parseInvestigationParams", () => {
  it("extracts valid mint and pool", () => {
    expect(parseInvestigationParams(get({ mint: MINT, pool: POOL }))).toEqual({
      mint: MINT,
      pool: POOL,
    });
  });

  it("handles mint only", () => {
    expect(parseInvestigationParams(get({ mint: MINT }))).toEqual({ mint: MINT });
  });

  it("returns empty for missing params", () => {
    expect(parseInvestigationParams(get({}))).toEqual({});
    expect(parseInvestigationParams(get({ mint: "", pool: "" }))).toEqual({});
  });

  it("drops invalid addresses", () => {
    expect(parseInvestigationParams(get({ mint: "not a mint!!", pool: "0x1234" }))).toEqual({});
    expect(parseInvestigationParams(get({ mint: "abc" }))).toEqual({});
  });

  it("drops pool but keeps valid mint", () => {
    expect(parseInvestigationParams(get({ mint: MINT, pool: "bad pool!" }))).toEqual({
      mint: MINT,
    });
  });

  it("rejects non-base58 characters (0, O, I, l)", () => {
    const bad = "0OIl" + "1".repeat(40);
    expect(parseInvestigationParams(get({ mint: bad }))).toEqual({});
  });
});
