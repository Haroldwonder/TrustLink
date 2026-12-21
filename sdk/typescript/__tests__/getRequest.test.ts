import { TrustLinkClient } from "../src/client";
import type { AttestationRequest } from "../src/types";

describe("TrustLinkClient.getRequest", () => {
  const CONTRACT_ID = "CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526";

  test("delegates to getAttestationRequest", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const requestId = "request-123";
    const request: AttestationRequest = {
      id: requestId,
      subject: "subject",
      issuer: "issuer",
      claim_type: "KYC_PASSED",
      timestamp: 1n,
      expires_at: 2n,
      status: "Pending",
      rejection_reason: null,
    };
    const getAttestationRequest = jest
      .spyOn(client, "getAttestationRequest")
      .mockResolvedValue(request);

    await expect(client.getRequest(requestId)).resolves.toBe(request);
    expect(getAttestationRequest).toHaveBeenCalledWith(requestId);
  });
});

describe("TrustLinkClient claim-type registry methods", () => {
  const CONTRACT_ID = "CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526";

  type SimulateFn = (fnName: string, args: unknown[]) => Promise<unknown>;

  function makeClient(simulate: SimulateFn) {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const spy = jest
      .spyOn(client as unknown as { simulate: SimulateFn }, "simulate")
      .mockImplementation(simulate);
    return { client, spy };
  }

  test("getRequireRegisteredClaimType calls get_registered_claim_type with no arguments", async () => {
    const { client, spy } = makeClient(async () => true);

    await expect(client.getRequireRegisteredClaimType()).resolves.toBe(true);

    expect(spy).toHaveBeenCalledTimes(1);
    expect(spy).toHaveBeenCalledWith("get_registered_claim_type", []);
  });

  test("getRequireRegisteredClaimType returns false when registry enforcement is off", async () => {
    const { client, spy } = makeClient(async () => false);

    await expect(client.getRequireRegisteredClaimType()).resolves.toBe(false);

    expect(spy).toHaveBeenCalledWith("get_registered_claim_type", []);
  });

  test("getRegisteredClaimType calls get_claim_type_description with the claim type argument", async () => {
    const { client, spy } = makeClient(async () => "Some description");

    await expect(client.getRegisteredClaimType("KYC_PASSED")).resolves.toBe(true);

    expect(spy).toHaveBeenCalledTimes(1);
    expect(spy).toHaveBeenCalledWith("get_claim_type_description", ["KYC_PASSED"]);
  });

  test("getRegisteredClaimType returns false when description is null", async () => {
    const { client, spy } = makeClient(async () => null);

    await expect(client.getRegisteredClaimType("UNKNOWN_TYPE")).resolves.toBe(false);

    expect(spy).toHaveBeenCalledWith("get_claim_type_description", ["UNKNOWN_TYPE"]);
  });
});