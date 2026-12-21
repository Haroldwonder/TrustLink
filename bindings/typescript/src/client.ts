import { Address, Contract, SorobanRpc, nativeToScVal, scValToNative } from 'soroban-client';

/**
 * Template management data structure
 */
export interface AttestationTemplate {
  templateId: string;
  issuer: string;
  claimType: string;
  metadata?: Record<string, any>;
  createdAt: number;
}

/**
 * Council operation types
 */
export enum CouncilOperation {
  UpdateTimelockDelay = 0,
  TransferAdmin = 1,
  RevokeIssuer = 2,
  RegisterIssuer = 3,
}

/**
 * Council proposal data structure
 */
export interface CouncilProposal {
  proposalId: string;
  proposer: string;
  operation: CouncilOperation;
  createdAt: number;
  executed: boolean;
  approvals: number;
}

/**
 * TrustLink TypeScript Client
 * 
 * Provides bindings to interact with the TrustLink Soroban smart contract
 */
export class TrustLinkClient {
  private contractId: string;
  private contract: Contract;
  private server: SorobanRpc.Server;

  constructor(contractId: string, server: SorobanRpc.Server) {
    this.contractId = contractId;
    this.server = server;
    this.contract = new Contract(contractId);
  }

  // ========== Template Management (Issue #1890) ==========

  /**
   * Create a new attestation template
   * 
   * @param issuer - The issuer address creating the template
   * @param templateId - Unique identifier for the template
   * @param template - Template data (claim type, metadata, etc.)
   * @returns Transaction envelope
   */
  async createTemplate(
    issuer: Address | string,
    templateId: string,
    template: AttestationTemplate
  ): Promise<string> {
    this.validateTemplateId(templateId);
    
    const issuerAddr = typeof issuer === 'string' ? Address.fromString(issuer) : issuer;
    
    return this.invokeContract('create_template', [
      nativeToScVal(issuerAddr),
      nativeToScVal(templateId),
      nativeToScVal(template),
    ]);
  }

  /**
   * Update an existing attestation template
   * 
   * @param issuer - The issuer address that owns the template
   * @param templateId - ID of the template to update
   * @param template - Updated template data
   * @returns Transaction envelope
   */
  async updateTemplate(
    issuer: Address | string,
    templateId: string,
    template: AttestationTemplate
  ): Promise<string> {
    this.validateTemplateId(templateId);
    
    const issuerAddr = typeof issuer === 'string' ? Address.fromString(issuer) : issuer;
    
    return this.invokeContract('update_template', [
      nativeToScVal(issuerAddr),
      nativeToScVal(templateId),
      nativeToScVal(template),
    ]);
  }

  /**
   * Get a specific attestation template
   * 
   * @param issuer - The issuer address
   * @param templateId - ID of the template to retrieve
   * @returns The attestation template
   */
  async getTemplate(
    issuer: Address | string,
    templateId: string
  ): Promise<AttestationTemplate> {
    const issuerAddr = typeof issuer === 'string' ? Address.fromString(issuer) : issuer;
    
    const result = await this.invokeContract('get_template', [
      nativeToScVal(issuerAddr),
      nativeToScVal(templateId),
    ]);
    
    return scValToNative(result) as AttestationTemplate;
  }

  /**
   * List all templates for an issuer
   * 
   * @param issuer - The issuer address
   * @param start - Pagination start index
   * @param limit - Pagination limit
   * @returns List of template IDs
   */
  async listTemplates(
    issuer: Address | string,
    start: number = 0,
    limit: number = 50
  ): Promise<string[]> {
    const issuerAddr = typeof issuer === 'string' ? Address.fromString(issuer) : issuer;
    
    const result = await this.invokeContract('list_templates', [
      nativeToScVal(issuerAddr),
      nativeToScVal(start),
      nativeToScVal(limit),
    ]);
    
    return scValToNative(result) as string[];
  }

  /**
   * Create an attestation from a template
   * 
   * @param issuer - The issuer address
   * @param templateId - ID of the template to use
   * @param subject - The subject address for the attestation
   * @param expirationOverride - Optional override for template expiration
   * @param metadataOverride - Optional override for template metadata
   * @returns The created attestation ID
   */
  async createAttestationFromTemplate(
    issuer: Address | string,
    templateId: string,
    subject: Address | string,
    expirationOverride?: number,
    metadataOverride?: Record<string, any>
  ): Promise<string> {
    const issuerAddr = typeof issuer === 'string' ? Address.fromString(issuer) : issuer;
    const subjectAddr = typeof subject === 'string' ? Address.fromString(subject) : subject;
    
    return this.invokeContract('create_attestation_from_template', [
      nativeToScVal(issuerAddr),
      nativeToScVal(templateId),
      nativeToScVal(subjectAddr),
      nativeToScVal(expirationOverride || null),
      nativeToScVal(metadataOverride || null),
    ]);
  }

  // ========== Dispute Workflow (Issue #1891) ==========

  /**
   * Dispute an attestation
   * 
   * @param subject - The subject address disputing the attestation
   * @param attestationId - ID of the attestation to dispute
   * @param reason - Reason for the dispute (max length validated client-side)
   * @returns Transaction envelope
   */
  async disputeAttestation(
    subject: Address | string,
    attestationId: string,
    reason: string
  ): Promise<string> {
    if (reason.length > 500) {
      throw new Error('Dispute reason must be 500 characters or less');
    }
    
    const subjectAddr = typeof subject === 'string' ? Address.fromString(subject) : subject;
    
    return this.invokeContract('dispute_attestation', [
      nativeToScVal(subjectAddr),
      nativeToScVal(attestationId),
      nativeToScVal(reason),
    ]);
  }

  /**
   * Resolve a dispute
   * 
   * @param resolver - The resolver address (issuer or admin)
   * @param attestationId - ID of the disputed attestation
   * @param note - Optional resolution note
   * @returns Transaction envelope
   */
  async resolveDispute(
    resolver: Address | string,
    attestationId: string,
    note?: string
  ): Promise<string> {
    const resolverAddr = typeof resolver === 'string' ? Address.fromString(resolver) : resolver;
    
    return this.invokeContract('resolve_dispute', [
      nativeToScVal(resolverAddr),
      nativeToScVal(attestationId),
      nativeToScVal(note || null),
    ]);
  }

  // ========== Admin-Council Proposal Methods (Issue #1892) ==========

  /**
   * Create a council proposal
   * 
   * @param proposer - The proposer address
   * @param operation - The operation to propose (as CouncilOperation enum)
   * @returns The proposal ID
   */
  async createCouncilProposal(
    proposer: Address | string,
    operation: CouncilOperation
  ): Promise<string> {
    const proposerAddr = typeof proposer === 'string' ? Address.fromString(proposer) : proposer;
    
    return this.invokeContract('create_council_proposal', [
      nativeToScVal(proposerAddr),
      nativeToScVal(this.encodeCouncilOperation(operation)),
    ]);
  }

  /**
   * Approve a council proposal
   * 
   * @param approver - The approver address
   * @param proposalId - ID of the proposal to approve
   * @returns Transaction envelope
   */
  async approveCouncilProposal(
    approver: Address | string,
    proposalId: string
  ): Promise<string> {
    const approverAddr = typeof approver === 'string' ? Address.fromString(approver) : approver;
    
    return this.invokeContract('approve_council_proposal', [
      nativeToScVal(approverAddr),
      nativeToScVal(proposalId),
    ]);
  }

  /**
   * Execute a council action
   * 
   * @param executor - The executor address
   * @param proposalId - ID of the proposal to execute
   * @returns Transaction envelope
   */
  async executeCouncilAction(
    executor: Address | string,
    proposalId: string
  ): Promise<string> {
    const executorAddr = typeof executor === 'string' ? Address.fromString(executor) : executor;
    
    return this.invokeContract('execute_council_action', [
      nativeToScVal(executorAddr),
      nativeToScVal(proposalId),
    ]);
  }

  /**
   * Get council proposal details
   * 
   * @param proposalId - ID of the proposal
   * @returns The proposal details
   */
  async getCouncilProposal(proposalId: string): Promise<CouncilProposal> {
    const result = await this.invokeContract('get_council_proposal', [
      nativeToScVal(proposalId),
    ]);
    
    return scValToNative(result) as CouncilProposal;
  }

  /**
   * Get the current council timelock delay
   * 
   * @returns Timelock delay in seconds
   */
  async getCouncilTimelockDelay(): Promise<number> {
    const result = await this.invokeContract('get_council_timelock_delay', []);
    return scValToNative(result) as number;
  }

  /**
   * Set the council timelock delay (admin only)
   * 
   * @param admin - The admin address
   * @param seconds - New timelock delay in seconds
   * @returns Transaction envelope
   */
  async setCouncilTimelockDelay(
    admin: Address | string,
    seconds: number
  ): Promise<string> {
    const adminAddr = typeof admin === 'string' ? Address.fromString(admin) : admin;
    
    return this.invokeContract('set_council_timelock_delay', [
      nativeToScVal(adminAddr),
      nativeToScVal(seconds),
    ]);
  }

  /**
   * Encode a CouncilOperation enum as ScVal for contract invocation
   * 
   * @param operation - The CouncilOperation to encode
   * @returns Encoded ScVal representation
   */
  private encodeCouncilOperation(operation: CouncilOperation): any {
    // This helper encodes the enum value as a Soroban contract type
    // The actual encoding depends on how the Soroban contract defines the enum
    switch (operation) {
      case CouncilOperation.UpdateTimelockDelay:
        return { tag: 'UpdateTimelockDelay' };
      case CouncilOperation.TransferAdmin:
        return { tag: 'TransferAdmin' };
      case CouncilOperation.RevokeIssuer:
        return { tag: 'RevokeIssuer' };
      case CouncilOperation.RegisterIssuer:
        return { tag: 'RegisterIssuer' };
      default:
        throw new Error(`Unknown CouncilOperation: ${operation}`);
    }
  }

  // ========== Two-Step Admin Transfer (Issue #1893) ==========

  /**
   * Propose an admin transfer
   * 
   * @param currentAdmin - The current admin address
   * @param newAdmin - The proposed new admin address
   * @returns Transaction envelope
   */
  async proposeAdminTransfer(
    currentAdmin: Address | string,
    newAdmin: Address | string
  ): Promise<string> {
    const currentAdminAddr = typeof currentAdmin === 'string' ? Address.fromString(currentAdmin) : currentAdmin;
    const newAdminAddr = typeof newAdmin === 'string' ? Address.fromString(newAdmin) : newAdmin;
    
    return this.invokeContract('propose_admin_transfer', [
      nativeToScVal(currentAdminAddr),
      nativeToScVal(newAdminAddr),
    ]);
  }

  /**
   * Accept an admin transfer proposal
   * 
   * @param newAdmin - The proposed new admin address (must authorize)
   * @returns Transaction envelope
   */
  async acceptAdminTransfer(newAdmin: Address | string): Promise<string> {
    const newAdminAddr = typeof newAdmin === 'string' ? Address.fromString(newAdmin) : newAdmin;
    
    return this.invokeContract('accept_admin_transfer', [
      nativeToScVal(newAdminAddr),
    ]);
  }

  /**
   * Cancel an admin transfer proposal
   * 
   * @param currentAdmin - The current admin address
   * @returns Transaction envelope
   */
  async cancelAdminTransfer(currentAdmin: Address | string): Promise<string> {
    const currentAdminAddr = typeof currentAdmin === 'string' ? Address.fromString(currentAdmin) : currentAdmin;
    
    return this.invokeContract('cancel_admin_transfer', [
      nativeToScVal(currentAdminAddr),
    ]);
  }

  /**
   * Get pending admin transfer details
   * 
   * @returns Pending admin transfer info or null if none
   */
  async getPendingAdminTransfer(): Promise<{ currentAdmin: string; newAdmin: string; proposedAt: number } | null> {
    const result = await this.invokeContract('get_pending_admin_transfer', []);
    return scValToNative(result) as any;
  }

  /**
   * @deprecated Use proposeAdminTransfer + acceptAdminTransfer instead for safer two-step flow
   * 
   * Transfer admin to a new address (one-step, less safe)
   * 
   * @param currentAdmin - The current admin address
   * @param newAdmin - The new admin address
   * @returns Transaction envelope
   */
  async transferAdmin(
    currentAdmin: Address | string,
    newAdmin: Address | string
  ): Promise<string> {
    console.warn(
      'transferAdmin is deprecated. Use proposeAdminTransfer + acceptAdminTransfer instead for the safer two-step flow.'
    );
    
    const currentAdminAddr = typeof currentAdmin === 'string' ? Address.fromString(currentAdmin) : currentAdmin;
    const newAdminAddr = typeof newAdmin === 'string' ? Address.fromString(newAdmin) : newAdmin;
    
    return this.invokeContract('transfer_admin', [
      nativeToScVal(currentAdminAddr),
      nativeToScVal(newAdminAddr),
    ]);
  }

  // ========== Validation ==========

  /**
   * Validate template ID follows contract rules
   * Template IDs must be non-empty, alphanumeric with underscores, and ≤ 64 chars
   * 
   * @param templateId - The template ID to validate
   * @throws Error if templateId is invalid
   */
  private validateTemplateId(templateId: string): void {
    if (!templateId || templateId.length === 0) {
      throw new Error('Template ID cannot be empty');
    }
    
    if (templateId.length > 64) {
      throw new Error('Template ID must be 64 characters or less');
    }
    
    if (!/^[a-zA-Z0-9_]+$/.test(templateId)) {
      throw new Error('Template ID must contain only alphanumeric characters and underscores');
    }
  }

  // ========== Internal Helpers ==========

  /**
   * Invoke a contract method
   * 
   * @param method - The method name
   * @param args - Method arguments as ScVal
   * @returns Raw result from contract invocation
   */
  private async invokeContract(method: string, args: any[]): Promise<any> {
    // This is a placeholder implementation
    // In production, this would use soroban-client to build, simulate, and submit transactions
    throw new Error(
      `Contract method invocation not fully implemented. Method: ${method}, Args: ${JSON.stringify(args)}`
    );
  }
}

export default TrustLinkClient;
/**
 * TrustLink Contract — TypeScript client
 *
 * Auto-generated from src/lib.rs.
 * Do NOT edit by hand — run `make bindings` to regenerate.
 */

import {
  Account,
  Contract,
  Keypair,
  Networks,
  rpc,
  Transaction,
  TransactionBuilder,
  xdr,
  BASE_FEE,
  nativeToScVal,
  scValToNative,
} from "@stellar/stellar-sdk";

import {
  Attestation,
  AttestationStatus,
  AuditEntry,
  ClaimTypeInfo,
  ContractConfig,
  ContractMetadata,
  Delegation,
  Endorsement,
  FeeConfig,
  GlobalStats,
  HealthStatus,
  IssuerMetadata,
  IssuerStats,
  IssuerTier,
  MultiSigProposal,
  TtlConfig,
  CONTRACT_ERRORS,
} from "./types";

import {
  validateAddress,
  validateClaimType,
  validateJurisdiction,
  validateNonNegative,
  validatePositive,
  validateAttestationId,
  validateEvidenceHash,
  TrustLinkError,
} from "./validation";

import {
  CircuitBreaker,
  withRetry,
  type RetryOptions,
  type CircuitBreakerOptions,
  type ResilienceConfig,
} from "./resilience";

export type { Attestation, AttestationStatus, AuditEntry, ClaimTypeInfo,
  ContractConfig, ContractMetadata, Delegation, Endorsement, FeeConfig, GlobalStats,
  HealthStatus, IssuerMetadata, IssuerStats, IssuerTier, MultiSigProposal,
  TtlConfig, RevocationList, RevocationListFormat, AttestationRequest, RequestStatus };

// ─── Attestation variant options ──────────────────────────────────────────────

/** Options for `createAttestationValidFrom` (time-locked attestations). */
export interface CreateAttestationValidFromOptions {
  /** Unix timestamp (seconds) from which the attestation is valid. */
  validFrom: bigint;
  /** Optional Unix timestamp (seconds) at which the attestation expires. */
  expiration?: bigint;
  /** Optional metadata string. */
  metadata?: string;
}

/** Options for `createAttestationVersioned`. */
export interface CreateAttestationVersionedOptions {
  /** Optional Unix timestamp (seconds) at which the attestation expires. */
  expiration?: bigint;
  /** Optional metadata string. */
  metadata?: string;
  /** Schema/version identifier for the attestation payload. */
  version: number;
}

/** Options for `createAttestationJurisdiction`. */
export interface CreateAttestationJurisdictionOptions {
  /** ISO 3166-1 alpha-2 jurisdiction code (e.g. "US", "DE"). */
  jurisdiction: string;
  /** Optional Unix timestamp (seconds) at which the attestation expires. */
  expiration?: bigint;
  /** Optional metadata string. */
  metadata?: string;
}

// ─── Client options ───────────────────────────────────────────────────────────

export interface TrustLinkClientOptions {
  /** Deployed contract address (C…). */
  contractId: string;
  /** Stellar RPC server URL. */
  rpcUrl: string;
  /** Network passphrase. Defaults to testnet. */
  networkPassphrase?: string;
  /** Fine-grained retry configuration for transient RPC failures. */
  retry?: RetryOptions;
  /** Fine-grained circuit breaker configuration. */
  circuitBreaker?: CircuitBreakerOptions;
  /** Simplified resilience configuration (used if `retry`/`circuitBreaker` are not given). */
  resilience?: ResilienceConfig;
}

// ─── Internal helpers ─────────────────────────────────────────────────────────

function str(s: string): xdr.ScVal {
  return nativeToScVal(s, { type: "string" });
}

function addr(a: string): xdr.ScVal {
  return nativeToScVal(a, { type: "address" });
}

function u64(n: bigint): xdr.ScVal {
  return nativeToScVal(n, { type: "u64" });
}

function u32(n: number): xdr.ScVal {
  return nativeToScVal(n, { type: "u32" });
}

function bool(b: boolean): xdr.ScVal {
  return nativeToScVal(b, { type: "bool" });
}

function optionVal(v: xdr.ScVal | null): xdr.ScVal {
  if (v === null) return xdr.ScVal.scvVoid();
  return xdr.ScVal.scvVec([xdr.ScVal.scvSymbol("Some"), v]);
}

function vecStr(env: string[]): xdr.ScVal {
  return xdr.ScVal.scvVec(env.map(str));
}

function vecAddr(addrs: string[]): xdr.ScVal {
  return xdr.ScVal.scvVec(addrs.map(addr));
}

function parseError(result: rpc.Api.SimulateTransactionResponse): string {
  if (rpc.Api.isSimulationError(result)) {
    const match = result.error.match(/Error\(Contract, #(\d+)\)/);
    if (match) {
      const code = parseInt(match[1], 10);
      return CONTRACT_ERRORS[code] ?? `ContractError(${code})`;
    }
    return result.error;
  }
  return "Unknown error";
}

// ─── Client ───────────────────────────────────────────────────────────────────

export class TrustLinkClient {
  private readonly contract: Contract;
  private readonly server: rpc.Server;
  private readonly networkPassphrase: string;
  private readonly contractId: string;
  private readonly retryOptions: RetryOptions;
  private readonly breaker: CircuitBreaker;

  constructor(opts: TrustLinkClientOptions) {
    this.contractId = opts.contractId;
    this.contract = new Contract(opts.contractId);
    this.server = new rpc.Server(opts.rpcUrl, { allowHttp: opts.rpcUrl.startsWith("http://") });
    this.networkPassphrase = opts.networkPassphrase ?? Networks.TESTNET;

    const res = opts.resilience ?? {};
    this.retryOptions = opts.retry ?? {
      maxAttempts: res.maxRetries,
      initialDelayMs: res.backoffMs,
    };
    this.breaker = new CircuitBreaker(opts.circuitBreaker ?? {
      failureThreshold: res.circuitBreakerThreshold,
    });
  }

  /** Run an RPC call with exponential backoff retry and circuit breaker protection. */
  private rpcRetry<T>(fn: () => Promise<T>): Promise<T> {
    return withRetry(fn, this.retryOptions, this.breaker);
  }

  // ─── Low-level helpers ──────────────────────────────────────────────────────

  /** Simulate a read-only call and return the decoded native value. */
  private async simulate(method: string, args: xdr.ScVal[]): Promise<unknown> {
    return this.rpcRetry(async () => {
      const op = this.contract.call(method, ...args);
      const account = new Account("GAAZI4TCR3TY5OJHCTJC2A4QSY6CJWJH5IAJTGKIN2ER7LBNVKOCCWN", "0");
      const tx = new TransactionBuilder(account, {
        fee: BASE_FEE,
        networkPassphrase: this.networkPassphrase,
      })
        .addOperation(op)
        .setTimeout(30)
        .build();

      const result = await this.server.simulateTransaction(tx);
      if (rpc.Api.isSimulationError(result)) {
        throw new Error(parseError(result));
      }
      const simSuccess = result as rpc.Api.SimulateTransactionSuccessResponse;
      if (!simSuccess.result) throw new Error("No result returned from simulation");
      return scValToNative(simSuccess.result.retval);
    });
  }

  /**
   * Build, simulate, sign, and submit a state-changing transaction.
   * Returns the transaction hash on success.
   */
  async invoke(
    method: string,
    args: xdr.ScVal[],
    signer: Keypair,
  ): Promise<string> {
    const account = await this.rpcRetry(() => this.server.getAccount(signer.publicKey()));
    const op = this.contract.call(method, ...args);
    const tx = new TransactionBuilder(account, {
      fee: BASE_FEE,
      networkPassphrase: this.networkPassphrase,
    })
      .addOperation(op)
      .setTimeout(30)
      .build();

    const simResult = await this.rpcRetry(() => this.server.simulateTransaction(tx));
    if (rpc.Api.isSimulationError(simResult)) {
      throw new Error(parseError(simResult));
    }

    const prepared = rpc.assembleTransaction(tx, simResult).build() as Transaction;
    prepared.sign(signer);

    // Retries only cover transport-level failures reaching the RPC node — an
    // "ERROR" response (an on-chain rejection) is surfaced immediately, not retried.
    const sendResult = await this.rpcRetry(() => this.server.sendTransaction(prepared));
    if (sendResult.status === "ERROR") {
      throw new Error(`Transaction failed: ${JSON.stringify(sendResult.errorResult)}`);
    }

    let getResult = await this.rpcRetry(() => this.server.getTransaction(sendResult.hash));
    for (let i = 0; i < 20 && getResult.status === "NOT_FOUND"; i++) {
      await new Promise((r) => setTimeout(r, 1500));
      getResult = await this.rpcRetry(() => this.server.getTransaction(sendResult.hash));
    }

    if (getResult.status !== "SUCCESS") {
      throw new Error(`Transaction status: ${getResult.status}`);
    }

    return sendResult.hash;
  }

  // ─── Admin ──────────────────────────────────────────────────────────────────

  /** Initialize the contract. Must be called once after deployment. */
  async initialize(signer: Keypair, ttlDays?: number): Promise<string> {
    return this.invoke("initialize", [
      addr(signer.publicKey()),
      optionVal(ttlDays !== undefined ? u32(ttlDays) : null),
    ], signer);
  }

  /** Transfer admin rights to a new address. */
  async transferAdmin(currentAdmin: Keypair, newAdmin: string): Promise<string> {
    return this.invoke("transfer_admin", [
      addr(currentAdmin.publicKey()),
      addr(newAdmin),
    ], currentAdmin);
  }

  /** Return the current admin address. */
  async getAdmin(): Promise<string> {
    return this.simulate("get_admin", []) as Promise<string>;
  }

  /** Return the contract version string. */
  async getVersion(): Promise<string> {
    return this.simulate("get_version", []) as Promise<string>;
  }

  /** Return the full contract configuration snapshot. */
  async getConfig(): Promise<ContractConfig> {
    return this.simulate("get_config", []) as Promise<ContractConfig>;
  }

  /** Return contract name, version, and description. */
  async getContractMetadata(): Promise<ContractMetadata> {
    return this.simulate("get_contract_metadata", []) as Promise<ContractMetadata>;
  }

  // ─── Pause ──────────────────────────────────────────────────────────────────

  /** Pause the contract, disabling all write operations. */
  async pause(admin: Keypair): Promise<string> {
    return this.invoke("pause", [addr(admin.publicKey())], admin);
  }

  /** Unpause the contract, re-enabling write operations. */
  async unpause(admin: Keypair): Promise<string> {
    return this.invoke("unpause", [addr(admin.publicKey())], admin);
  }

  /** Return true if the contract is currently paused. */
  async isPaused(): Promise<boolean> {
    return this.simulate("is_paused", []) as Promise<boolean>;
  }

  // ─── Fees ───────────────────────────────────────────────────────────────────

  /** Configure the attestation fee. Pass fee=0 to disable. */
  async setFee(
    admin: Keypair,
    fee: bigint,
    collector: string,
    feeToken?: string,
  ): Promise<string> {
    return this.invoke("set_fee", [
      addr(admin.publicKey()),
      nativeToScVal(fee, { type: "i128" }),
      addr(collector),
      optionVal(feeToken ? addr(feeToken) : null),
    ], admin);
  }

  /** Return the current fee configuration. */
  async getFeeConfig(): Promise<FeeConfig> {
    return this.simulate("get_fee_config", []) as Promise<FeeConfig>;
  }

  // ─── Issuers ─────────────────────────────────────────────────────────────────

  /** Register a trusted issuer. Admin only. */
  async registerIssuer(admin: Keypair, issuer: string): Promise<string> {
    return this.invoke("register_issuer", [addr(admin.publicKey()), addr(issuer)], admin);
  }

  /** Remove a registered issuer. Admin only. */
  async removeIssuer(admin: Keypair, issuer: string): Promise<string> {
    return this.invoke("remove_issuer", [addr(admin.publicKey()), addr(issuer)], admin);
  }

  /** Return true if the address is a registered issuer. */
  async isIssuer(address: string): Promise<boolean> {
    validateAddress(address);
    return this.simulate("is_issuer", [addr(address)]) as Promise<boolean>;
  }

  /** Update the trust tier of a registered issuer. Admin only. */
  async updateIssuerTier(admin: Keypair, issuer: string, tier: IssuerTier): Promise<string> {
    return this.invoke("set_issuer_tier", [
      addr(admin.publicKey()),
      addr(issuer),
      nativeToScVal(tier, { type: "u32" }),
    ], admin);
  }

  /** Return the trust tier of an issuer, or null if not set. */
  async getIssuerTier(issuer: string): Promise<IssuerTier | null> {
    validateAddress(issuer);
    return this.simulate("get_issuer_tier", [addr(issuer)]) as Promise<IssuerTier | null>;
  }

  /** Set display metadata for a registered issuer. */
  async setIssuerMetadata(issuer: Keypair, metadata: IssuerMetadata): Promise<string> {
    return this.invoke("set_issuer_metadata", [
      addr(issuer.publicKey()),
      nativeToScVal(metadata),
    ], issuer);
  }

  /** Return metadata for an issuer, or null if not set. */
  async getIssuerMetadata(issuer: string): Promise<IssuerMetadata | null> {
    validateAddress(issuer);
    return this.simulate("get_issuer_metadata", [addr(issuer)]) as Promise<IssuerMetadata | null>;
  }

  /** Return per-issuer statistics. */
  async getIssuerStats(issuer: string): Promise<IssuerStats> {
    validateAddress(issuer);
    return this.simulate("get_issuer_stats", [addr(issuer)]) as Promise<IssuerStats>;
  }

  // ─── Bridges ─────────────────────────────────────────────────────────────────

  /** Register a trusted bridge contract. Admin only. */
  async registerBridge(admin: Keypair, bridgeContract: string): Promise<string> {
    return this.invoke("register_bridge", [addr(admin.publicKey()), addr(bridgeContract)], admin);
  }

  /** Remove a registered bridge contract. Admin only. */
  async removeBridge(admin: Keypair, bridgeContract: string): Promise<string> {
    return this.invoke("remove_bridge", [addr(admin.publicKey()), addr(bridgeContract)], admin);
  }

  /** Return true if the address is a registered bridge contract. */
  async isBridge(address: string): Promise<boolean> {
    return this.simulate("is_bridge", [addr(address)]) as Promise<boolean>;
  }

  // ─── Claim types ─────────────────────────────────────────────────────────────

  /** Register a claim type with a description. Admin only. */
  async registerClaimType(admin: Keypair, claimType: string, description: string): Promise<string> {
    return this.invoke("register_claim_type", [
      addr(admin.publicKey()),
      str(claimType),
      str(description),
    ], admin);
  }

  /** Return the description for a claim type, or null if not registered. */
  async getClaimTypeDescription(claimType: string): Promise<string | null> {
    return this.simulate("get_claim_type_description", [str(claimType)]) as Promise<string | null>;
  }

  /** Return a paginated list of registered claim type identifiers. */
  async listClaimTypes(start: number, limit: number): Promise<string[]> {
    return this.simulate("list_claim_types", [u32(start), u32(limit)]) as Promise<string[]>;
  }

  /** Return a delegation record if the delegator has granted the delegate the claim type. */
  async getDelegation(delegator: string, delegate: string, claimType: string): Promise<Delegation | null> {
    validateAddress(delegator);
    validateAddress(delegate);
    validateClaimType(claimType);
    return this.simulate("get_delegation", [addr(delegator), addr(delegate), str(claimType)]) as Promise<Delegation | null>;
  }

  // ─── Attestations ────────────────────────────────────────────────────────────

  /** Create a native attestation. Returns the attestation ID. */
  async createAttestation(
    issuer: Keypair,
    subject: string,
    claimType: string,
    expiration?: bigint,
    metadata?: string,
    tags?: string[],
  ): Promise<string> {
    return this.invoke("create_attestation", [
      addr(issuer.publicKey()),
      addr(subject),
      str(claimType),
      optionVal(expiration !== undefined ? u64(expiration) : null),
      optionVal(metadata !== undefined ? str(metadata) : null),
      optionVal(tags !== undefined ? vecStr(tags) : null),
    ], issuer);
  }

  /**
   * Create a time-locked attestation that only becomes valid at `validFrom`.
   * Returns the attestation ID.
   */
  async createAttestationValidFrom(
    issuer: Keypair,
    subject: string,
    claimType: string,
    validFrom: bigint,
    expiration?: bigint,
    metadata?: string,
  ): Promise<string> {
    return this.invoke("create_attestation_valid_from", [
      addr(issuer.publicKey()),
      addr(subject),
      str(claimType),
      u64(validFrom),
      optionVal(expiration !== undefined ? u64(expiration) : null),
      optionVal(metadata !== undefined ? str(metadata) : null),
    ], issuer);
  }

  /**
   * Create a versioned attestation carrying a schema version identifier.
   * Returns the attestation ID.
   */
  async createAttestationVersioned(
    issuer: Keypair,
    subject: string,
    claimType: string,
    expiration?: bigint,
    metadata?: string,
    version?: number,
  ): Promise<string> {
    return this.invoke("create_attestation_versioned", [
      addr(issuer.publicKey()),
      addr(subject),
      str(claimType),
      optionVal(expiration !== undefined ? u64(expiration) : null),
      optionVal(metadata !== undefined ? str(metadata) : null),
      optionVal(version !== undefined ? u32(version) : null),
    ], issuer);
  }

  /**
   * Create a jurisdiction-scoped attestation. The jurisdiction must be a valid
   * ISO 3166-1 alpha-2 code and is validated client-side before submission.
   * Returns the attestation ID.
   */
  async createAttestationJurisdiction(
    issuer: Keypair,
    subject: string,
    claimType: string,
    jurisdiction: string,
    expiration?: bigint,
    metadata?: string,
  ): Promise<string> {
    validateJurisdiction(jurisdiction);
    return this.invoke("create_attestation_jurisdiction", [
      addr(issuer.publicKey()),
      addr(subject),
      str(claimType),
      str(jurisdiction),
      optionVal(expiration !== undefined ? u64(expiration) : null),
      optionVal(metadata !== undefined ? str(metadata) : null),
    ], issuer);
  }

  /** Import a historical attestation. Admin only. Returns the attestation ID. */
  async importAttestation(
    admin: Keypair,
    issuer: string,
    subject: string,
    claimType: string,
    timestamp: bigint,
    expiration?: bigint,
  ): Promise<string> {
    return this.invoke("import_attestation", [
      addr(admin.publicKey()),
      addr(issuer),
      addr(subject),
      str(claimType),
      u64(timestamp),
      optionVal(expiration !== undefined ? u64(expiration) : null),
    ], admin);
  }

  /** Bridge an attestation from another chain. Returns the attestation ID. */
  async bridgeAttestation(
    bridge: Keypair,
    subject: string,
    claimType: string,
    sourceChain: string,
    sourceTx: string,
  ): Promise<string> {
    return this.invoke("bridge_attestation", [
      addr(bridge.publicKey()),
      addr(subject),
      str(claimType),
      str(sourceChain),
      str(sourceTx),
    ], bridge);
  }

  /**
   * Create attestations for multiple subjects in one transaction.
   * Returns the list of attestation IDs in subject order.
   */
  async createAttestationsBatch(
    issuer: Keypair,
    subjects: string[],
    claimType: string,
    expiration?: bigint,
  ): Promise<string[]> {
    return this.invoke("create_attestations_batch", [
      addr(issuer.publicKey()),
      vecAddr(subjects),
      str(claimType),
      optionVal(expiration !== undefined ? u64(expiration) : null),
    ], issuer) as unknown as Promise<string[]>;
  }

  /** Revoke an attestation. Issuer only. */
  async revokeAttestation(issuer: Keypair, attestationId: string, reason?: string): Promise<string> {
    return this.invoke("revoke_attestation", [
      addr(issuer.publicKey()),
      str(attestationId),
      optionVal(reason !== undefined ? str(reason) : null),
    ], issuer);
  }

  /** Revoke multiple attestations in one transaction. Returns the count revoked. */
  async revokeAttestationsBatch(
    issuer: Keypair,
    attestationIds: string[],
    reason?: string,
  ): Promise<number> {
    return this.invoke("revoke_attestations_batch", [
      addr(issuer.publicKey()),
      vecStr(attestationIds),
      optionVal(reason !== undefined ? str(reason) : null),
    ], issuer) as unknown as Promise<number>;
  }

  // ─── Whitelist (Issuer-managed) ─────────────────────────────────────────────

  /** Add a subject to the issuer's whitelist. Issuer only. */
  async addToWhitelist(issuer: Keypair, subject: string): Promise<string> {
    validateAddress(subject);
    return this.invoke("add_to_whitelist", [
      addr(issuer.publicKey()),
      addr(subject),
    ], issuer);
  }

  /** Bulk add subjects to the issuer's whitelist. Issuer only. */
  async bulkAddToWhitelist(issuer: Keypair, subjects: string[]): Promise<string> {
    subjects.forEach(s => validateAddress(s));
    return this.invoke("bulk_add_to_whitelist", [
      addr(issuer.publicKey()),
      vecAddr(subjects),
    ], issuer);
  }

  /** Remove a subject from the issuer's whitelist. Issuer only. */
  async removeFromWhitelist(issuer: Keypair, subject: string): Promise<string> {
    validateAddress(subject);
    return this.invoke("remove_from_whitelist", [
      addr(issuer.publicKey()),
      addr(subject),
    ], issuer);
  }

  /** Return true if the subject is whitelisted with the issuer. */
  async isWhitelisted(issuer: string, subject: string): Promise<boolean> {
    validateAddress(issuer);
    validateAddress(subject);
    return this.simulate("is_whitelisted", [addr(issuer), addr(subject)]) as Promise<boolean>;
  }

  /** Return true if the issuer has whitelist mode enabled. */
  async isWhitelistEnabled(issuer: string): Promise<boolean> {
    validateAddress(issuer);
    return this.simulate("is_whitelist_enabled", [addr(issuer)]) as Promise<boolean>;
  }

  /** Enable or disable whitelist mode for an issuer. Issuer only. */
  async setWhitelistEnabled(issuer: Keypair, enabled: boolean): Promise<string> {
    return this.invoke("set_whitelist_enabled", [
      addr(issuer.publicKey()),
      bool(enabled),
    ], issuer);
  }

  /** Renew (extend or clear) the expiration of an attestation. Issuer only. */
  async renewAttestation(issuer: Keypair, attestationId: string, newExpiration?: bigint): Promise<string> {
    return this.invoke("renew_attestation", [
      addr(issuer.publicKey()),
      str(attestationId),
      optionVal(newExpiration !== undefined ? u64(newExpiration) : null),
    ], issuer);
  }

  /** Update the expiration of an attestation. Issuer only. */
  async updateExpiration(issuer: Keypair, attestationId: string, newExpiration?: bigint): Promise<string> {
    return this.invoke("update_expiration", [
      addr(issuer.publicKey()),
      str(attestationId),
      optionVal(newExpiration !== undefined ? u64(newExpiration) : null),
    ], issuer);
  }

  /** Request GDPR deletion of an attestation. Subject only. */
  async requestDeletion(subject: Keypair, attestationId: string): Promise<string> {
    return this.invoke("request_deletion", [
      addr(subject.publicKey()),
      str(attestationId),
    ], subject);
  }

  // ─── Pull-based Request Flow ───────────────────────────────────────────────

  /** Submit a pull-based attestation request to an issuer. */
  async requestAttestation(
    subject: Keypair,
    issuer: string,
    claimType: string,
    evidenceHash?: string,
  ): Promise<string> {
    validateAddress(issuer);
    validateClaimType(claimType);
    if (evidenceHash !== undefined) {
      validateEvidenceHash(evidenceHash);
    }
    return this.invoke("request_attestation", [
      addr(subject.publicKey()),
      addr(issuer),
      str(claimType),
      optionVal(evidenceHash !== undefined ? nativeToScVal(evidenceHash, { type: "bytes" }) : null),
    ], subject);
  }

  /** Fulfill a pending attestation request. Issuer only. Returns the attestation ID. */
  async fulfillRequest(
    issuer: Keypair,
    requestId: string,
    expiration?: bigint,
  ): Promise<string> {
    return this.invoke("fulfill_request", [
      addr(issuer.publicKey()),
      str(requestId),
      optionVal(expiration !== undefined ? u64(expiration) : null),
    ], issuer);
  }

  /** Reject a pending attestation request. Issuer only. */
  async rejectRequest(
    issuer: Keypair,
    requestId: string,
    reason?: string,
  ): Promise<string> {
    return this.invoke("reject_request", [
      addr(issuer.publicKey()),
      str(requestId),
      optionVal(reason !== undefined ? str(reason) : null),
    ], issuer);
  }

  /** Cancel a pending attestation request. Subject only. */
  async cancelRequest(subject: Keypair, requestId: string): Promise<string> {
    return this.invoke("cancel_request", [
      addr(subject.publicKey()),
      str(requestId),
    ], subject);
  }

  /** Clean up expired pending requests. Issuer only. */
  async cleanupExpiredRequests(issuer: Keypair): Promise<string> {
    return this.invoke("cleanup_expired_requests", [
      addr(issuer.publicKey()),
    ], issuer);
  }

  /** Return a single attestation request by ID. */
  async getAttestationRequest(requestId: string): Promise<AttestationRequest> {
    return this.simulate("get_attestation_request", [str(requestId)]) as Promise<AttestationRequest>;
  }

  /** Return pending attestation requests for an issuer (paginated). */
  async getPendingRequests(issuer: string, start: number, limit: number): Promise<AttestationRequest[]> {
    validateAddress(issuer);
    validateNonNegative(start, "start");
    validatePositive(limit, "limit");
    return this.simulate("get_pending_requests", [addr(issuer), u32(start), u32(limit)]) as Promise<AttestationRequest[]>;
  }

  /** Return attestation requests by subject (paginated, newest first). */
  async getRequestsBySubject(subject: string, start: number, limit: number): Promise<AttestationRequest[]> {
    validateAddress(subject);
    validateNonNegative(start, "start");
    validatePositive(limit, "limit");
    return this.simulate("get_requests_by_subject", [addr(subject), u32(start), u32(limit)]) as Promise<AttestationRequest[]>;
  }

  // ─── Queries ─────────────────────────────────────────────────────────────────

  /** Return a full attestation record by ID. */
  async getAttestation(attestationId: string): Promise<Attestation> {
    validateAttestationId(attestationId);
    return this.simulate("get_attestation", [str(attestationId)]) as Promise<Attestation>;
  }

  /** Return the status of an attestation (Valid, Expired, Revoked, Pending). */
  async getAttestationStatus(attestationId: string): Promise<AttestationStatus> {
    validateAttestationId(attestationId);
    return this.simulate("get_attestation_status", [str(attestationId)]) as Promise<AttestationStatus>;
  }

  /**
   * Return the most recent valid attestation for a subject + claim type.
   * Throws NotFound if none exists.
   */
  async getAttestationByType(subject: string, claimType: string): Promise<Attestation> {
    validateAddress(subject);
    validateClaimType(claimType);
    return this.simulate("get_attestation_by_type", [addr(subject), str(claimType)]) as Promise<Attestation>;
  }

  /** Return a paginated list of attestation IDs for a subject. */
  async getSubjectAttestations(subject: string, start: number, limit: number): Promise<string[]> {
    validateAddress(subject);
    validateNonNegative(start, "start");
    validatePositive(limit, "limit");
    return this.simulate("get_subject_attestations", [addr(subject), u32(start), u32(limit)]) as Promise<string[]>;
  }

  /** Return a paginated list of attestation IDs created by an issuer. */
  async getIssuerAttestations(issuer: string, start: number, limit: number): Promise<string[]> {
    validateAddress(issuer);
    validateNonNegative(start, "start");
    validatePositive(limit, "limit");
    return this.simulate("get_issuer_attestations", [addr(issuer), u32(start), u32(limit)]) as Promise<string[]>;
  }

  /** Return all attestation IDs for a subject that carry a specific tag. */
  async getAttestationsByTag(subject: string, tag: string): Promise<string[]> {
    validateAddress(subject);
    return this.simulate("get_attestations_by_tag", [addr(subject), str(tag)]) as Promise<string[]>;
  }

  /** Return the distinct claim types for which a subject holds a valid attestation. */
  async getValidClaims(subject: string): Promise<string[]> {
    validateAddress(subject);
    return this.simulate("get_valid_claims", [addr(subject)]) as Promise<string[]>;
  }

  /** Return true if the subject holds a valid attestation of the given claim type. */
  async hasValidClaim(subject: string, claimType: string): Promise<boolean> {
    validateAddress(subject);
    validateClaimType(claimType);
    return this.simulate("has_valid_claim", [addr(subject), str(claimType)]) as Promise<boolean>;
  }

  /**
   * Return one boolean per subject, indicating whether that subject holds a
   * valid attestation of the given claim type (wraps `has_valid_claim_batch`).
   *
   * The result is aligned index-for-index with `subjects`, so the n-th entry
   * always answers for the n-th subject — reordering or deduplicating the
   * input is never performed.
   *
   * @param subjects - Non-empty list of subject addresses to check.
   * @param claimType - The claim type to check.
   * @throws TrustLinkError if `subjects` is not a non-empty array.
   * @throws InvalidAddressError if any subject address is malformed.
   * @throws InvalidClaimTypeError if `claimType` is malformed.
   */
  async hasValidClaimBatch(subjects: string[], claimType: string): Promise<boolean[]> {
    if (!Array.isArray(subjects)) {
      throw new TrustLinkError("subjects must be an array of addresses");
    }
    if (subjects.length === 0) {
      throw new TrustLinkError("subjects must not be empty");
    }
    subjects.forEach((subject) => validateAddress(subject));
    validateClaimType(claimType);
    return this.simulate("has_valid_claim_batch", [
      vecAddr(subjects),
      str(claimType),
    ]) as Promise<boolean[]>;
  }

  /** Return true if the subject holds a valid attestation of the given claim type from a specific issuer. */
  async hasValidClaimFromIssuer(subject: string, claimType: string, issuer: string): Promise<boolean> {
    validateAddress(subject);
    validateClaimType(claimType);
    validateAddress(issuer);
    return this.simulate("has_valid_claim_from_issuer", [addr(subject), str(claimType), addr(issuer)]) as Promise<boolean>;
  }

  /** Return true if the subject holds a valid attestation for ANY of the given claim types (OR logic). */
  async hasAnyClaim(subject: string, claimTypes: string[]): Promise<boolean> {
    validateAddress(subject);
    claimTypes.forEach(ct => validateClaimType(ct));
    return this.simulate("has_any_claim", [addr(subject), vecStr(claimTypes)]) as Promise<boolean>;
  }

  /** Return true if the subject holds a valid attestation for ALL of the given claim types (AND logic). */
  async hasAllClaims(subject: string, claimTypes: string[]): Promise<boolean> {
    validateAddress(subject);
    claimTypes.forEach(ct => validateClaimType(ct));
    return this.simulate("has_all_claims", [addr(subject), vecStr(claimTypes)]) as Promise<boolean>;
  }

  // ─── Audit log ───────────────────────────────────────────────────────────────

  /** Return the full append-only audit log for an attestation. */
  async getAuditLog(attestationId: string): Promise<AuditEntry[]> {
    validateAttestationId(attestationId);
    return this.simulate("get_audit_log", [str(attestationId)]) as Promise<AuditEntry[]>;
  }

  // ─── Multi-sig ───────────────────────────────────────────────────────────────

  /**
   * Propose a multi-sig attestation. The proposer auto-signs.
   * Returns the proposal ID.
   */
  async proposeAttestation(
    proposer: Keypair,
    subject: string,
    claimType: string,
    requiredSigners: string[],
    threshold: number,
  ): Promise<string> {
    validateAddress(subject);
    validateClaimType(claimType);
    requiredSigners.forEach(s => validateAddress(s));
    return this.invoke("propose_attestation", [
      addr(proposer.publicKey()),
      addr(subject),
      str(claimType),
      vecAddr(requiredSigners),
      u32(threshold),
    ], proposer);
  }

  /** Co-sign an existing multi-sig proposal. Finalizes when threshold is reached. */
  async cosignAttestation(issuer: Keypair, proposalId: string): Promise<string> {
    return this.invoke("cosign_attestation", [addr(issuer.publicKey()), str(proposalId)], issuer);
  }

  /** Return a multi-sig proposal by ID. */
  async getMultisigProposal(proposalId: string): Promise<MultiSigProposal> {
    validateAttestationId(proposalId);
    return this.simulate("get_multisig_proposal", [str(proposalId)]) as Promise<MultiSigProposal>;
  }

  /** Return the configured multisig proposal TTL in days (default: 7). */
  async getMultisigTtl(): Promise<number> {
    return this.simulate("get_multisig_ttl", []) as Promise<number>;
  }

  /** Set the multisig proposal TTL in days (admin only). */
  async setMultisigTtl(admin: Keypair, days: number): Promise<string> {
    return this.invoke("set_multisig_ttl", [addr(admin.publicKey()), u32(days)], admin);
  }

  /**
   * Cancel an unfinalized multisig proposal.
   * Only the original proposer may cancel.
   */
  async cancelMultisigProposal(proposer: Keypair, proposalId: string): Promise<string> {
    return this.invoke(
      "cancel_multisig_proposal",
      [addr(proposer.publicKey()), str(proposalId)],
      proposer
    );
  }

  /**
   * List open (unfinalized, unexpired, uncancelled) proposals for a subject.
   * Returns a paginated slice.
   */
  async listOpenProposals(
    subject: string,
    start: number,
    limit: number
  ): Promise<MultiSigProposal[]> {
    return this.simulate("list_open_proposals", [
      addr(subject),
      u32(start),
      u32(limit),
    ]) as Promise<MultiSigProposal[]>;
  }

  // ─── Endorsements ────────────────────────────────────────────────────────────

  /** Endorse an existing attestation. Issuer only. */
  async endorseAttestation(endorser: Keypair, attestationId: string): Promise<string> {
    validateAttestationId(attestationId);
    return this.invoke("endorse_attestation", [addr(endorser.publicKey()), str(attestationId)], endorser);
  }

  /** Return the number of endorsements for an attestation. */
  async getEndorsementCount(attestationId: string): Promise<number> {
    validateAttestationId(attestationId);
    return this.simulate("get_endorsement_count", [str(attestationId)]) as Promise<number>;
  }


  // -----------------------------------------------------------------------
  // Attestation simulation
  // -----------------------------------------------------------------------

  /** Simulate creating an attestation without committing state. */
  async simulateCreateAttestation(
    issuer: string,
    subject: string,
    claimType: string,
    expiration?: bigint,
    metadata?: string,
    tags?: string[],
  ): Promise<{ attestationId: string; fee: bigint }> {
    const result = await this.simulate("simulate_create_attestation", [
      addr(issuer),
      addr(subject),
      str(claimType),
      optionVal(expiration !== undefined ? u64(expiration) : null),
      optionVal(metadata !== undefined ? str(metadata) : null),
      optionVal(tags !== undefined ? vecStr(tags) : null),
    ]) as [string, string];

    return {
      attestationId: result[0],
      fee: BigInt(result[1]),
    };
  }

  /** Return global contract statistics. */
  async getGlobalStats(): Promise<GlobalStats> {
    return this.simulate("get_global_stats", []) as Promise<GlobalStats>;
  }

  /** Return a lightweight health status for monitoring dashboards. */
  async healthCheck(): Promise<HealthStatus> {
    return this.simulate("health_check", []) as Promise<HealthStatus>;
  }

  // ─── Admin Dashboard Settings ───────────────────────────────────────────────

  /** Return the chunk size for batch operations (admin dashboard). */
  async getChunkSize(): Promise<number> {
    return this.simulate("get_chunk_size", []) as Promise<number>;
  }

  /** Return the maximum attestations per subject, or null if unlimited (admin dashboard). */
  async getMaxAttestationsPerSubject(): Promise<number | null> {
    return this.simulate("get_max_attestations_per_subject", []) as Promise<number | null>;
  }

  /** Return whether metadata hash only mode is enabled (admin dashboard). */
  async getMetadataHashOnly(): Promise<boolean> {
    return this.simulate("get_metadata_hash_only", []) as Promise<boolean>;
  }

  /**
   * Export a revocation list for an issuer.
   *
   * Provides a compact, standards-adjacent format for external verifiers to
   * check revocation status for many attestations at once without individually
   * querying each one.
   *
   * @param issuer - The issuer address whose revocations to export
   * @param claimType - Optional claim type filter (null = all claim types)
    * @param format - The desired output format
    * @param start - Zero-based offset into the issuer's attestation history
    * @param limit - Maximum number of history entries to inspect (1-100)
   * @returns RevocationList with revoked IDs and metadata
   */
  async exportRevocationList(
    issuer: string,
    claimType?: string,
    format: RevocationListFormat = RevocationListFormat.SimpleList,
    start = 0,
    limit = 100,
  ): Promise<RevocationList> {
    validateAddress(issuer);
    validateNonNegative(start, "start");
    validatePositive(limit, "limit");
    if (limit > 100) {
      throw new TrustLinkError("Revocation-list page limit cannot exceed 100");
    }
    return this.simulate("export_revocation_list", [
      addr(issuer),
      optionVal(claimType !== undefined ? str(claimType) : null),
      nativeToScVal(format, { type: "u32" }),
      u32(start),
      u32(limit),
    ]) as Promise<RevocationList>;
  }
}

