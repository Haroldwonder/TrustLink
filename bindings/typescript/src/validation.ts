/**
 * TrustLink SDK - Input Validation
 *
 * Client-side validation helpers to catch invalid inputs before RPC calls.
 */

import { xdr } from "@stellar/stellar-sdk";

// ─── Error Classes ───────────────────────────────────────────────────────────

/**
 * Base error class for TrustLink SDK errors.
 */
export class TrustLinkError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "TrustLinkError";
  }
}

/**
 * Error thrown when an address format is invalid.
 */
export class InvalidAddressError extends TrustLinkError {
  constructor(address: string, reason?: string) {
    super(
      `Invalid Stellar address: "${address}"${reason ? ` (${reason})` : ""}`
    );
    this.name = "InvalidAddressError";
  }
}

/**
 * Error thrown when a claim type is invalid.
 */
export class InvalidClaimTypeError extends TrustLinkError {
  constructor(claimType: string, reason?: string) {
    super(
      `Invalid claim type: "${claimType}"${reason ? ` (${reason})` : ""}`
    );
    this.name = "InvalidClaimTypeError";
  }
}

/**
 * Error thrown when a numeric value is out of valid range.
 */
export class InvalidNumericValueError extends TrustLinkError {
  constructor(value: number | bigint, field: string, reason?: string) {
    super(
      `Invalid ${field}: ${value}${reason ? ` (${reason})` : ""}`
    );
    this.name = "InvalidNumericValueError";
  }
}

/**
 * Error thrown when a jurisdiction code is invalid.
 */
export class InvalidJurisdictionError extends TrustLinkError {
  constructor(code: string, reason?: string) {
    super(
      `Invalid jurisdiction code: "${code}"${reason ? ` (${reason})` : ""}`
    );
    this.name = "InvalidJurisdictionError";
  }
}

// ─── Validation Helpers ─────────────────────────────────────────────────────

// Stellar address pattern: starts with G, followed by 56 chars from the
// Stellar base32 alphabet (A-Z and 2-7). Case-sensitive to match strkey rules.
const STELLAR_ADDRESS_REGEX = /^G[A-Z2-7]{55}$/;

// Contract address pattern: starts with C, followed by 56 chars from the
// Stellar base32 alphabet (A-Z and 2-7). Case-sensitive to match strkey rules.
const CONTRACT_ADDRESS_REGEX = /^C[A-Z2-7]{55}$/;

/**
 * Validates a Stellar address format (G... address).
 * @param addr - The address string to validate
 * @throws InvalidAddressError if the address is invalid
 */
export function validateAddress(addr: string): void {
  if (!addr || typeof addr !== "string") {
    throw new InvalidAddressError(String(addr), "address is required");
  }

  const trimmed = addr.trim();

  if (trimmed.length === 0) {
    throw new InvalidAddressError(addr, "address cannot be empty");
  }

  if (!STELLAR_ADDRESS_REGEX.test(trimmed)) {
    // Also accept contract addresses (C...)
    if (!CONTRACT_ADDRESS_REGEX.test(trimmed)) {
      throw new InvalidAddressError(
        addr,
        "must be a valid Stellar address (G... or C...)"
      );
    }
  }
}

/**
 * Validates a claim type string.
 * @param claimType - The claim type to validate
 * @throws InvalidClaimTypeError if the claim type is invalid
 */
export function validateClaimType(claimType: string): void {
  if (!claimType || typeof claimType !== "string") {
    throw new InvalidClaimTypeError(String(claimType), "claim type is required");
  }

  const trimmed = claimType.trim();

  if (trimmed.length === 0) {
    throw new InvalidClaimTypeError(claimType, "cannot be empty");
  }

  // Claim types should be UPPER_SNAKE_CASE typically
  // Allow alphanumeric and underscore, must start with letter
  if (!/^[a-zA-Z][a-zA-Z0-9_]*$/.test(trimmed)) {
    throw new InvalidClaimTypeError(
      claimType,
      "must start with a letter and contain only letters, numbers, and underscores"
    );
  }

  // Warn about lowercase (convention is UPPER_SNAKE_CASE)
  if (trimmed !== trimmed.toUpperCase()) {
    console.warn(
      `Warning: Claim type "${claimType}" should typically be UPPER_SNAKE_CASE`
    );
  }
}

/**
 * Validates a non-negative numeric value.
 * @param value - The numeric value to validate
 * @param fieldName - Name of the field for error messages
 * @throws InvalidNumericValueError if the value is invalid
 */
export function validateNonNegative(value: number | bigint, fieldName: string): void {
  if (typeof value === "number") {
    if (isNaN(value)) {
      throw new InvalidNumericValueError(value, fieldName, "is NaN");
    }
    if (!isFinite(value)) {
      throw new InvalidNumericValueError(value, fieldName, "is not finite");
    }
    if (value < 0) {
      throw new InvalidNumericValueError(value, fieldName, "must be non-negative");
    }
  } else if (typeof value === "bigint") {
    if (value < 0n) {
      throw new InvalidNumericValueError(value, fieldName, "must be non-negative");
    }
  }
}

/**
 * Validates a positive numeric value.
 * @param value - The numeric value to validate
 * @param fieldName - Name of the field for error messages
 * @throws InvalidNumericValueError if the value is invalid
 */
export function validatePositive(value: number | bigint, fieldName: string): void {
  if (typeof value === "number") {
    if (isNaN(value)) {
      throw new InvalidNumericValueError(value, fieldName, "is NaN");
    }
    if (!isFinite(value)) {
      throw new InvalidNumericValueError(value, fieldName, "is not finite");
    }
    if (value <= 0) {
      throw new InvalidNumericValueError(value, fieldName, "must be positive");
    }
  } else if (typeof value === "bigint") {
    if (value <= 0n) {
      throw new InvalidNumericValueError(value, fieldName, "must be positive");
    }
  }
}

/**
 * Validates an attestation ID format.
 * @param id - The attestation ID to validate
 * @throws TrustLinkError if the ID is invalid
 */
export function validateAttestationId(id: string): void {
  if (!id || typeof id !== "string") {
    throw new TrustLinkError(`Invalid attestation ID: ${id}`);
  }

  const trimmed = id.trim();
  if (!/^(?:[0-9a-f]{32}|[0-9a-f]{64})$/.test(trimmed)) {
    throw new TrustLinkError(
      "Attestation ID must be 32 or 64 lowercase hexadecimal characters"
    );
  }
}

// ISO 3166-1 alpha-2 jurisdiction code pattern: exactly two uppercase letters.
const JURISDICTION_REGEX = /^[A-Z]{2}$/;

/**
 * Validates an ISO 3166-1 alpha-2 jurisdiction code.
 * @param code - The jurisdiction code to validate (e.g. "US", "DE")
 * @throws InvalidJurisdictionError if the code is invalid
 */
export function validateJurisdiction(code: string): void {
  if (!code || typeof code !== "string") {
    throw new InvalidJurisdictionError(String(code), "jurisdiction code is required");
  }

  if (code.length === 0) {
    throw new InvalidJurisdictionError(code, "cannot be empty");
  }

  if (!JURISDICTION_REGEX.test(code)) {
    throw new InvalidJurisdictionError(
      code,
      "must be a two-letter uppercase ISO 3166-1 alpha-2 code"
    );
  }
}