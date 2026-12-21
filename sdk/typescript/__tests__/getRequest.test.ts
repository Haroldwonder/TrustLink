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
