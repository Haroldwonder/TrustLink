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
  const admin = Keypair.fromSecret(required("ADMIN_SECRET"));
  const issuer = Keypair.fromSecret(required("ISSUER_SECRET"));
  const endorser = Keypair.fromSecret(required("ENDORSER_SECRET"));
  const subject = required("SUBJECT_ADDRESS");
  for (const key of [issuer, endorser]) {
    if (!(await client.isIssuer(key.publicKey()))) await client.registerIssuer(admin, key.publicKey());
  }
  const attestationId = await returned(await client.createAttestation(issuer, subject, required("CLAIM_TYPE"))) as string;
  const snapshot = async () => ({
    endorsements: await client.getEndorsementCount(attestationId),
    confidence: await read("get_confidence_score", [string(attestationId)], subject),
  });
  console.log("Before endorsement", await snapshot());
  await client.endorseAttestation(endorser, attestationId);
  console.log("After endorsement", await snapshot());
}
main().catch((error) => { console.error(error); process.exitCode = 1; });
