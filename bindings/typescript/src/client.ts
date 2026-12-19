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
