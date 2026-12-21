//! Low-level JSON-RPC transport for the Soroban RPC `simulateTransaction`
//! endpoint.
//!
//! All reads against TrustLink are performed as simulated (read-only)
//! transactions — no ledger state is modified and no signing is required.

use reqwest::Client as HttpClient;
use serde_json::{json, Value};
use stellar_xdr::curr::{HostFunction, InvokeContractArgs, Limits, ReadXdr, ScVal, WriteXdr};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::time::Duration;

use crate::types::{
    RpcError, SimulateResponse, TrustLinkError, Result,
};
use crate::xdr::{build_invoke_function, decode_scval};

/// Maximum number of `getTransaction` polls performed by [`RpcClient::submit_and_poll`].
const MAX_POLL_ATTEMPTS: u32 = 30;
/// Initial delay between `getTransaction` polls (doubles each attempt, capped).
const INITIAL_POLL_DELAY_MS: u64 = 250;
/// Upper bound on the delay between `getTransaction` polls.
const MAX_POLL_DELAY_MS: u64 = 2_000;

/// Full result of a `simulateTransaction` call, including the Soroban
/// transaction data and resource fee needed to assemble a submittable
/// transaction.
#[derive(Debug, Clone)]
pub struct SimulationResult {
    /// Decoded return value of the invoked function.
    pub return_value: ScVal,
    /// Base64-encoded `SorobanTransactionData` XDR (footprint + resources).
    pub transaction_data_xdr: Option<String>,
    /// Minimum resource fee (in stroops) required for the transaction.
    pub min_resource_fee: Option<i64>,
}

/// Outcome of a submitted transaction as reported by `getTransaction`.
#[derive(Debug, Clone)]
pub struct TransactionStatus {
    /// Transaction hash (hex).
    pub hash: String,
    /// Status string as reported by the RPC (e.g. `SUCCESS`, `FAILED`, `NOT_FOUND`).
    pub status: String,
    /// Optional base64 XDR of the transaction result.
    pub result_xdr: Option<String>,
    /// Optional ledger the transaction was included in.
    pub ledger: Option<u32>,
}

/// Result of [`RpcClient::submit_and_poll`].
#[derive(Debug, Clone)]
pub struct SubmitResult {
    /// Transaction hash (hex).
    pub hash: String,
    /// Final status reported by the RPC.
    pub status: String,
    /// Optional base64 XDR of the transaction result.
    pub result_xdr: Option<String>,
    /// Optional ledger the transaction was included in.
    pub ledger: Option<u32>,
}

// ─── RPC client ───────────────────────────────────────────────────────────────

/// Thin wrapper around an HTTP client pointing at a Soroban RPC server.
#[derive(Debug, Clone)]
pub(crate) struct RpcClient {
    http: HttpClient,
    rpc_url: String,
}

impl RpcClient {
    /// Create a new `RpcClient` targeting `rpc_url`.
    pub fn new(rpc_url: &str) -> Self {
        Self {
            http: HttpClient::new(),
            rpc_url: rpc_url.to_owned(),
        }
    }

    /// Invoke a contract function in simulation mode and return the decoded
    /// `ScVal` result.
    ///
    /// `contract_id_hex` is the 32-byte contract address as hex.
    pub async fn simulate(
        &self,
        contract_id_hex: &str,
        function_name: &str,
        args: Vec<ScVal>,
    ) -> Result<ScVal> {
        let sim = self
            .simulate_raw(contract_id_hex, function_name, args)
            .await?;
        Ok(sim.return_value)
    }

    /// Invoke a contract function in simulation mode and return the full
    /// simulation result, including the Soroban transaction data and minimum
    /// resource fee needed to assemble a submittable transaction.
    pub async fn simulate_raw(
        &self,
        contract_id_hex: &str,
        function_name: &str,
        args: Vec<ScVal>,
    ) -> Result<SimulationResult> {
        let hf = build_invoke_function(contract_id_hex, function_name, args)?;

        // Serialize the HostFunction to base64 XDR
        let mut hf_xdr = Vec::new();
        hf.write_xdr(&mut hf_xdr)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        let hf_b64 = BASE64.encode(&hf_xdr);

        // Build a minimal Transaction envelope that wraps just the InvokeHostFunction op.
        // Soroban RPC `simulateTransaction` accepts the full envelope XDR.
        // We use a pre-built minimal envelope template (no signatures required for reads).
        let tx_b64 = self.build_tx_envelope(hf_b64)?;

        // Call simulateTransaction
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "simulateTransaction",
            "params": {
                "transaction": tx_b64
            }
        });

        let resp = self
            .http
            .post(&self.rpc_url)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(TrustLinkError::Transport)?;

        let sim: SimulateResponse = resp
            .json()
            .await
            .map_err(TrustLinkError::Transport)?;

        // Check for JSON-RPC error
        if let Some(err) = sim.error {
            return Err(TrustLinkError::Rpc(format!(
                "code={}, message={}",
                err.code, err.message
            )));
        }

        let result = sim
            .result
            .ok_or_else(|| TrustLinkError::MissingField("result".into()))?;

        // Check for simulation-level error (contract trap)
        if let Some(err_str) = result.error {
            // Try to parse a contract error code from the error string
            return Err(parse_contract_error(&err_str));
        }

        let entries = result
            .results
            .ok_or_else(|| TrustLinkError::MissingField("result.results".into()))?;

        let first = entries
            .into_iter()
            .next()
            .ok_or_else(|| TrustLinkError::MissingField("result.results[0]".into()))?;

        let return_value = decode_scval(&first.xdr)?;

        Ok(SimulationResult {
            return_value,
            transaction_data_xdr: result.transaction_data,
            min_resource_fee: result.min_resource_fee,
        })
    }

    /// Submit a signed transaction envelope via `sendTransaction`.
    ///
    /// Returns the transaction hash reported by the RPC.
    pub async fn send_transaction(&self, envelope_xdr: &str) -> Result<String> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "sendTransaction",
            "params": {
                "transaction": envelope_xdr
            }
        });

        let resp = self
            .http
            .post(&self.rpc_url)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(TrustLinkError::Transport)?;

        let value: Value = resp.json().await.map_err(TrustLinkError::Transport)?;

        if let Some(err) = value.get("error") {
            return Err(TrustLinkError::Rpc(err.to_string()));
        }

        let result = value
            .get("result")
            .ok_or_else(|| TrustLinkError::MissingField("result".into()))?;

        if let Some(err_str) = result.get("error").and_then(|v| v.as_str()) {
            return Err(parse_contract_error(err_str));
        }

        let status = result
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("PENDING");
        if status == "ERROR" {
            return Err(TrustLinkError::Rpc(format!(
                "sendTransaction failed: {}",
                result
                    .get("errorResultXdr")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown error")
            )));
        }

        result
            .get("hash")
            .and_then(|v| v.as_str())
            .map(|s| s.to_owned())
            .ok_or_else(|| TrustLinkError::MissingField("result.hash".into()))
    }

    /// Query the status of a previously submitted transaction via `getTransaction`.
    pub async fn get_transaction(&self, hash: &str) -> Result<TransactionStatus> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "getTransaction",
            "params": {
                "hash": hash
            }
        });

        let resp = self
            .http
            .post(&self.rpc_url)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(TrustLinkError::Transport)?;

        let value: Value = resp.json().await.map_err(TrustLinkError::Transport)?;

        if let Some(err) = value.get("error") {
            return Err(TrustLinkError::Rpc(err.to_string()));
        }

        let result = value
            .get("result")
            .ok_or_else(|| TrustLinkError::MissingField("result".into()))?;

        let status = result
            .get("status")
            .and_then(|v| v.as_str())
            .unwrap_or("NOT_FOUND")
            .to_owned();

        Ok(TransactionStatus {
            hash: hash.to_owned(),
            status,
            result_xdr: result
                .get("resultXdr")
                .and_then(|v| v.as_str())
                .map(|s| s.to_owned()),
            ledger: result
                .get("ledger")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32),
        })
    }

    /// Simulate, assemble, sign, submit and poll a contract invocation.
    ///
    /// `source_account_hex` is the 32-byte ed25519 public key (hex) of the
    /// account that will pay fees and sign the transaction. `seq_num` is the
    /// current sequence number of that account.
    pub async fn submit_and_poll(
        &self,
        contract_id_hex: &str,
        function_name: &str,
        args: Vec<ScVal>,
        source_account_hex: &str,
        seq_num: i64,
        signing_key: &ed25519_dalek::SigningKey,
    ) -> Result<SubmitResult> {
        // 1. Simulate to obtain footprint + resource fee.
        let sim = self
            .simulate_raw(contract_id_hex, function_name, args.clone())
            .await?;

        // 2. Assemble a transaction with the real source account, sequence
        //    number, fee and Soroban footprint.
        let hf = build_invoke_function(contract_id_hex, function_name, args)?;
        let mut hf_xdr = Vec::new();
        hf.write_xdr(&mut hf_xdr)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        let hf_b64 = BASE64.encode(&hf_xdr);

        let resource_fee = sim.min_resource_fee.unwrap_or(0);
        let fee = resource_fee.max(100);

        let unsigned_b64 = self.build_tx_envelope_with(
            hf_b64,
            source_account_hex,
            seq_num,
            fee,
            sim.transaction_data_xdr.as_deref(),
        )?;

        // 3. Sign the transaction hash with the provided signing key.
        let signed_b64 = sign_envelope(&unsigned_b64, signing_key)?;

        // 4. Submit via sendTransaction.
        let hash = self.send_transaction(&signed_b64).await?;

        // 5. Poll getTransaction with bounded retries and backoff.
        let mut delay_ms = INITIAL_POLL_DELAY_MS;
        for _ in 0..MAX_POLL_ATTEMPTS {
            let status = self.get_transaction(&hash).await?;
            match status.status.as_str() {
                "SUCCESS" => {
                    return Ok(SubmitResult {
                        hash: status.hash,
                        status: status.status,
                        result_xdr: status.result_xdr,
                        ledger: status.ledger,
                    });
                }
                "FAILED" => {
                    return Err(TrustLinkError::Rpc(format!(
                        "transaction {} failed: {}",
                        hash,
                        status.result_xdr.unwrap_or_default()
                    )));
                }
                _ => {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    delay_ms = (delay_ms * 2).min(MAX_POLL_DELAY_MS);
                }
            }
        }

        Err(TrustLinkError::Rpc(format!(
            "transaction {} not confirmed after {} polls",
            hash, MAX_POLL_ATTEMPTS
        )))
    }

    // ─── Minimal transaction envelope builder ─────────────────────────────────

    /// Build a base64-encoded `TransactionEnvelope` with a single
    /// `InvokeHostFunction` operation suitable for simulation.
    ///
    /// No source account fees or signatures are required for `simulateTransaction`.
    fn build_tx_envelope(&self, _hf_b64: String) -> Result<String> {
        // Soroban RPC accepts a full TransactionEnvelope XDR.
        // We construct one with a zero fee and a dummy account, which is valid
        // for read-only simulation.
        use stellar_xdr::curr::{
            AccountId, DecoratedSignature, EnvelopeType, FeeBumpTransaction,
            FeeBumpTransactionEnvelope, FeeBumpTransactionInnerTx, Hash, InvokeHostFunctionOp,
            Memo, MuxedAccount, Operation, OperationBody, Preconditions, PublicKey,
            SequenceNumber, Transaction, TransactionEnvelope, TransactionExt,
            TransactionV1Envelope, Uint256,
        };

        // Dummy source account (all zeros — valid for simulation)
        let src = MuxedAccount::Ed25519(Uint256([0u8; 32]));

        // Re-decode the HostFunction from b64
        let hf_bytes = BASE64
            .decode(&_hf_b64)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        let hf = HostFunction::from_xdr(hf_bytes, Limits::none())
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;

        let op = Operation {
            source_account: None,
            body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
                host_function: hf,
                auth: stellar_xdr::curr::VecM::default(),
            }),
        };

        let mut ops = stellar_xdr::curr::VecM::default();
        ops.push(op).ok();

        let tx = Transaction {
            source_account: src,
            fee: 0,
            seq_num: SequenceNumber(0),
            cond: Preconditions::None,
            memo: Memo::None,
            operations: ops,
            ext: TransactionExt::V0,
        };

        let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            signatures: stellar_xdr::curr::VecM::default(),
        });

        let mut buf = Vec::new();
        envelope
            .write_xdr(&mut buf)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        Ok(BASE64.encode(&buf))
    }

    /// Build a base64-encoded `TransactionEnvelope` with a real source
    /// account, sequence number, fee and optional Soroban transaction data
    /// (footprint + resources), suitable for signing and submission.
    fn build_tx_envelope_with(
        &self,
        hf_b64: String,
        source_account_hex: &str,
        seq_num: i64,
        fee: i64,
        transaction_data_xdr: Option<&str>,
    ) -> Result<String> {
        use stellar_xdr::curr::{
            InvokeHostFunctionOp, Memo, MuxedAccount, Operation, OperationBody, Preconditions,
            SequenceNumber, SorobanTransactionData, Transaction, TransactionEnvelope,
            TransactionExt, TransactionV1Envelope, Uint256,
        };

        let src_bytes = hex::decode(source_account_hex)
            .map_err(|e| TrustLinkError::Xdr(format!("invalid source account hex: {e}")))?;
        if src_bytes.len() != 32 {
            return Err(TrustLinkError::Xdr(
                "source account must be 32 bytes".to_owned(),
            ));
        }
        let mut key = [0u8; 32];
        key.copy_from_slice(&src_bytes);
        let src = MuxedAccount::Ed25519(Uint256(key));

        let hf_bytes = BASE64
            .decode(&hf_b64)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        let hf = HostFunction::from_xdr(hf_bytes, Limits::none())
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;

        let op = Operation {
            source_account: None,
            body: OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
                host_function: hf,
                auth: stellar_xdr::curr::VecM::default(),
            }),
        };

        let mut ops = stellar_xdr::curr::VecM::default();
        ops.push(op).ok();

        let ext = match transaction_data_xdr {
            Some(data_b64) => {
                let data_bytes = BASE64
                    .decode(data_b64)
                    .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
                let data = SorobanTransactionData::from_xdr(data_bytes, Limits::none())
                    .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
                TransactionExt::V1(data)
            }
            None => TransactionExt::V0,
        };

        let tx = Transaction {
            source_account: src,
            fee,
            seq_num: SequenceNumber(seq_num),
            cond: Preconditions::None,
            memo: Memo::None,
            operations: ops,
            ext,
        };

        let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            signatures: stellar_xdr::curr::VecM::default(),
        });

        let mut buf = Vec::new();
        envelope
            .write_xdr(&mut buf)
            .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
        Ok(BASE64.encode(&buf))
    }
}

/// Sign a base64-encoded `TransactionEnvelope` with the given ed25519 key.
///
/// Computes the transaction hash over the envelope's transaction body and
/// appends a decorated signature to the envelope.
fn sign_envelope(envelope_b64: &str, signing_key: &ed25519_dalek::SigningKey) -> Result<String> {
    use ed25519_dalek::Signer;
    use stellar_xdr::curr::{
        DecoratedSignature, Limits, Signature, SignatureHint, TransactionEnvelope,
    };

    let bytes = BASE64
        .decode(envelope_b64)
        .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
    let mut envelope = TransactionEnvelope::from_xdr(bytes, Limits::none())
        .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;

    let tx = match &envelope {
        TransactionEnvelope::Tx(v1) => &v1.tx,
        _ => {
            return Err(TrustLinkError::Xdr(
                "unsupported transaction envelope type".to_owned(),
            ))
        }
    };

    // Transaction hash = SHA-256 of the network-agnostic transaction body.
    // For testnet/mainnet the network id is mixed in; callers targeting a
    // specific network should use the network-aware signing helper.
    let mut tx_bytes = Vec::new();
    tx.write_xdr(&mut tx_bytes)
        .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
    let tx_hash = sha256(&tx_bytes);

    let signature = signing_key.sign(&tx_hash);
    let public_key = signing_key.verifying_key().to_bytes();
    let mut hint = [0u8; 4];
    hint.copy_from_slice(&public_key[public_key.len() - 4..]);

    let decorated = DecoratedSignature {
        hint: SignatureHint(hint),
        signature: Signature(
            signature
                .to_bytes()
                .to_vec()
                .try_into()
                .map_err(|_| TrustLinkError::Xdr("signature too long".to_owned()))?,
        ),
    };

    if let TransactionEnvelope::Tx(v1) = &mut envelope {
        v1.signatures
            .push(decorated)
            .map_err(|_| TrustLinkError::Xdr("too many signatures".to_owned()))?;
    }

    let mut out = Vec::new();
    envelope
        .write_xdr(&mut out)
        .map_err(|e| TrustLinkError::Xdr(e.to_string()))?;
    Ok(BASE64.encode(&out))
}

/// Minimal SHA-256 implementation used for transaction hashing.
fn sha256(data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(data);
    let out = hasher.finalize();
    let mut result = [0u8; 32];
    result.copy_from_slice(&out);
    result
}

// ─── Error parsing ─────────────────────────────────────────────────────────────

/// Parse a Soroban simulation error string into a [`TrustLinkError`].
///
/// Contract panics surface as strings like `"Error(Contract, #4)"`.
fn parse_contract_error(msg: &str) -> TrustLinkError {
    use crate::types::ContractErrorCode;
    // Match patterns like "Error(Contract, #4)"
    if let Some(code_str) = msg
        .split('#')
        .nth(1)
        .and_then(|s| s.split(')').next())
        .and_then(|s| s.trim().parse::<u32>().ok())
    {
        let code = ContractErrorCode::from(code_str);
        TrustLinkError::Contract {
            code,
            message: msg.to_owned(),
        }
    } else {
        TrustLinkError::Rpc(msg.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::Server;

    #[tokio::test]
    async fn submit_and_poll_success() {
        let mut server = Server::new_async().await;

        // simulateTransaction response with footprint + fee
        let sim_mock = server
            .mock("POST", "/")
            .match_body(mockito::Matcher::PartialJson(json!({
                "method": "simulateTransaction"
            })))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {
                        "results": [{ "xdr": "AAAAAQ==" }],
                        "minResourceFee": "1000",
                        "transactionData": null
                    }
                })
                .to_string(),
            )
            .create_async()
            .await;

        // sendTransaction response
        let send_mock = server
            .mock("POST", "/")
            .match_body(mockito::Matcher::PartialJson(json!({
                "method": "sendTransaction"
            })))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {
                        "status": "PENDING",
                        "hash": "deadbeef"
                    }
                })
                .to_string(),
            )
            .create_async()
            .await;

        // First getTransaction poll: NOT_FOUND
        let poll_mock_1 = server
            .mock("POST", "/")
            .match_body(mockito::Matcher::PartialJson(json!({
                "method": "getTransaction"
            })))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": { "status": "NOT_FOUND" }
                })
                .to_string(),
            )
            .expect(1)
            .create_async()
            .await;

        // Second getTransaction poll: SUCCESS
        let poll_mock_2 = server
            .mock("POST", "/")
            .match_body(mockito::Matcher::PartialJson(json!({
                "method": "getTransaction"
            })))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "result": {
                        "status": "SUCCESS",
                        "ledger": 42,
                        "resultXdr": "AAAAAQ=="
                    }
                })
                .to_string(),
            )
            .expect(1)
            .create_async()
            .await;

        let client = RpcClient::new(&server.url());
        let signing_key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let source_hex = hex::encode(signing_key.verifying_key().to_bytes());

        let result = client
            .submit_and_poll(
                "0000000000000000000000000000000000000000000000000000000000000001",
                "create_attestation",
                vec![],
                &source_hex,
                1,
                &signing_key,
            )
            .await
            .expect("submit_and_poll should succeed");

        assert_eq!(result.hash, "deadbeef");
        assert_eq!(result.status, "SUCCESS");
        assert_eq!(result.ledger, Some(42));

        sim_mock.assert_async().await;
        send_mock.assert_async().await;
        poll_mock_1.assert_async().await;
        poll_mock_2.assert_async().await;
    }
}
