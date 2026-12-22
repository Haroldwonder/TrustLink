import { Account, Contract, Keypair, Networks, TransactionBuilder, BASE_FEE, nativeToScVal, rpc, scValToNative, xdr } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../../bindings/typescript/src/client";
function required(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`Set ${name}`);
  return value;
}
const contractId = required("CONTRACT_ID");
const rpcUrl = required("RPC_URL");
const networkPassphrase = process.env.NETWORK_PASSPHRASE ?? Networks.TESTNET;
const client = new TrustLinkClient({ contractId, rpcUrl, networkPassphrase });
const server = new rpc.Server(rpcUrl, { allowHttp: rpcUrl.startsWith("http://") });
const address = (value: string) => nativeToScVal(value, { type: "address" });
const string = (value: string) => nativeToScVal(value, { type: "string" });
async function read(method: string, args: xdr.ScVal[], source: string): Promise<any> {
  const tx = new TransactionBuilder(new Account(source, "0"), { fee: BASE_FEE, networkPassphrase })
    .addOperation(new Contract(contractId).call(method, ...args)).setTimeout(30).build();
  const result = await server.simulateTransaction(tx);
  if (rpc.Api.isSimulationError(result)) throw new Error(result.error);
  if (!rpc.Api.isSimulationSuccess(result) || !result.result) throw new Error("Simulation returned no value");
  return scValToNative(result.result.retval);
}
async function returned(hash: string): Promise<any> {
  // invoke waits for confirmation; its return value is a transaction hash.
  const result = await server.getTransaction(hash);
  if (result.status !== rpc.Api.GetTransactionStatus.SUCCESS || !result.returnValue)
    throw new Error(`No successful return value for ${hash}`);
  return scValToNative(result.returnValue);
}

async function main() {
  const subject = Keypair.fromSecret(required("SUBJECT_SECRET"));
  const issuer = Keypair.fromSecret(required("ISSUER_SECRET"));
  const evidenceHex = required("EVIDENCE_HASH");
  if (!/^[a-f0-9]{64}$/i.test(evidenceHex)) throw new Error("EVIDENCE_HASH must contain 32 bytes in hex");
  const evidence = nativeToScVal(Buffer.from(evidenceHex, "hex"), { type: "bytes" });
  const claims = required("CLAIM_TYPES").split(",").map((s) => s.trim());
  if (claims.length !== 3 || new Set(claims).size !== 3 || claims.some((s) => !s))
    throw new Error("CLAIM_TYPES must list three distinct permitted claim types");
  const request = async (claim: string) => returned(await client.invoke("request_attestation", [
    address(subject.publicKey()), address(issuer.publicKey()), string(claim), evidence,
  ], subject)) as Promise<string>;
  const first = await request(claims[0]!);
  try {
    await request(claims[0]!);
    throw new Error("Expected DuplicateRequest but duplicate succeeded");
  } catch (error) {
    // Contract Error::DuplicateRequest; RPC may render it as its numeric contract code.
    if (String(error).includes("duplicate succeeded")) throw error;
    console.log("Duplicate request rejected (expected Error::DuplicateRequest):", String(error));
  }
  const second = await request(claims[1]!);
  const third = await request(claims[2]!);
  console.log("Pending requests", await read("get_pending_requests", [address(issuer.publicKey()), nativeToScVal(0, { type: "u32" }), nativeToScVal(20, { type: "u32" })], issuer.publicKey()));
  console.log("Fulfilled attestation", await returned(await client.invoke("fulfill_request", [address(issuer.publicKey()), string(first), xdr.ScVal.scvVoid()], issuer)));
  await client.invoke("reject_request", [address(issuer.publicKey()), string(second), string("Evidence needs review")], issuer);
  await client.invoke("cancel_request", [address(subject.publicKey()), string(third)], subject);
}
main().catch((error) => { console.error(error); process.exitCode = 1; });
