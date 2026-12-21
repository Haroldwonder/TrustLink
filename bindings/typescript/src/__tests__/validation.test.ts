import { describe, it, expect } from "vitest";
import {
  validateAddress,
  validateClaimType,
  validateNonNegative,
  validatePositive,
  validateAttestationId,
  validateJurisdiction,
  InvalidAddressError,
  InvalidClaimTypeError,
  InvalidNumericValueError,
  InvalidJurisdictionError,
  TrustLinkError,
} from "../validation";

const VALID_G_ADDR = "G" + "A".repeat(55);
const VALID_C_ADDR = "C" + "A".repeat(55);

describe("validateAddress", () => {
  it("accepts a valid G... address", () => {
    expect(() => validateAddress(VALID_G_ADDR)).not.toThrow();
  });

  it("accepts a valid C... contract address", () => {
    expect(() => validateAddress(VALID_C_ADDR)).not.toThrow();
  });

  it("rejects an empty address", () => {
    expect(() => validateAddress("")).toThrow(InvalidAddressError);
  });

  it("rejects a malformed address", () => {
    expect(() => validateAddress("not-an-address")).toThrow(InvalidAddressError);
  });

  it("rejects lowercase addresses", () => {
    const lower = "g" + "A".repeat(55);
    expect(() => validateAddress(lower)).toThrow(InvalidAddressError);
  });

  it("rejects invalid base32 characters", () => {
    const invalid = "G" + "0".repeat(55);
    expect(() => validateAddress(invalid)).toThrow(InvalidAddressError);
  });
});

describe("validateClaimType", () => {
  it("accepts a valid UPPER_SNAKE_CASE claim type", () => {
    expect(() => validateClaimType("KYC_PASSED")).not.toThrow();
  });

  it("rejects an empty claim type", () => {
    expect(() => validateClaimType("")).toThrow(InvalidClaimTypeError);
  });

  it("rejects a claim type starting with a digit", () => {
    expect(() => validateClaimType("1BAD")).toThrow(InvalidClaimTypeError);
  });
});

describe("validateNonNegative", () => {
  it("accepts zero and positive numbers", () => {
    expect(() => validateNonNegative(0, "field")).not.toThrow();
    expect(() => validateNonNegative(5, "field")).not.toThrow();
  });

  it("rejects negative numbers", () => {
    expect(() => validateNonNegative(-1, "field")).toThrow(InvalidNumericValueError);
  });

  it("rejects NaN", () => {
    expect(() => validateNonNegative(NaN, "field")).toThrow(InvalidNumericValueError);
  });

  it("accepts non-negative bigint and rejects negative bigint", () => {
    expect(() => validateNonNegative(0n, "field")).not.toThrow();
    expect(() => validateNonNegative(-1n, "field")).toThrow(InvalidNumericValueError);
  });
});

describe("validatePositive", () => {
  it("accepts positive numbers", () => {
    expect(() => validatePositive(1, "field")).not.toThrow();
  });

  it("rejects zero and negative numbers", () => {
    expect(() => validatePositive(0, "field")).toThrow(InvalidNumericValueError);
    expect(() => validatePositive(-1, "field")).toThrow(InvalidNumericValueError);
  });
});

describe("validateAttestationId", () => {
  it("accepts legacy and full SHA-256 IDs", () => {
    expect(() => validateAttestationId("a".repeat(32))).not.toThrow();
    expect(() => validateAttestationId("b".repeat(64))).not.toThrow();
  });

  it("rejects malformed IDs", () => {
    expect(() => validateAttestationId("")).toThrow(TrustLinkError);
    expect(() => validateAttestationId("abc123")).toThrow(TrustLinkError);
    expect(() => validateAttestationId("A".repeat(32))).toThrow(TrustLinkError);
  });
});

describe("validateJurisdiction", () => {
  it("accepts valid uppercase ISO 3166-1 alpha-2 codes", () => {
    expect(() => validateJurisdiction("US")).not.toThrow();
    expect(() => validateJurisdiction("GB")).not.toThrow();
    expect(() => validateJurisdiction("DE")).not.toThrow();
  });

  it("rejects lowercase codes", () => {
    expect(() => validateJurisdiction("us")).toThrow(InvalidJurisdictionError);
  });

  it("rejects three-letter codes", () => {
    expect(() => validateJurisdiction("USA")).toThrow(InvalidJurisdictionError);
  });

  it("rejects empty strings", () => {
    expect(() => validateJurisdiction("")).toThrow(InvalidJurisdictionError);
  });

  it("rejects non-strings", () => {
    expect(() => validateJurisdiction(123 as unknown as string)).toThrow(InvalidJurisdictionError);
    expect(() => validateJurisdiction(null as unknown as string)).toThrow(InvalidJurisdictionError);
    expect(() => validateJurisdiction(undefined as unknown as string)).toThrow(InvalidJurisdictionError);
  });

  it("rejects codes with digits or symbols", () => {
    expect(() => validateJurisdiction("U1")).toThrow(InvalidJurisdictionError);
    expect(() => validateJurisdiction("U$")).toThrow(InvalidJurisdictionError);
    expect(() => validateJurisdiction("U-")).toThrow(InvalidJurisdictionError);
  });
});
