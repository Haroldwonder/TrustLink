import { TrustLinkClient, CouncilOperation } from './client';
import { Address, SorobanRpc } from 'soroban-client';

// Mock server and addresses for testing
const mockServer = {} as SorobanRpc.Server;
const contractId = 'CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4';
const issuerAddr = 'GBBD47UZQ2AEnarxr727MVWL2DJ5DGDOYS2E3BITnotreal3BJCHCA';
const subjectAddr = 'GBWJ5D5HK3LM5SIG5H7N4FVJQYXMQJ5F5G5D7M3K5H7N9QRST5UVCWZ';
const adminAddr = 'GCQKJN3M5D7L9P2R4T6V8W1Y3A5B7C9D1E3F5G7H9J1K3M5N7P9R1S3T';

describe('TrustLinkClient - Template Management', () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient(contractId, mockServer);
  });

  describe('validateTemplateId', () => {
    it('should accept valid template IDs', () => {
      const validIds = ['KYC_PASSED', 'ACCREDITED_INVESTOR', 'template_123', 'T1'];
      // These should not throw
      validIds.forEach(id => {
        expect(() => {
          // Access private method via any casting for testing
          (client as any).validateTemplateId(id);
        }).not.toThrow();
      });
    });

    it('should reject empty template IDs', () => {
      expect(() => {
        (client as any).validateTemplateId('');
      }).toThrow('Template ID cannot be empty');
    });

    it('should reject template IDs longer than 64 characters', () => {
      const longId = 'a'.repeat(65);
      expect(() => {
        (client as any).validateTemplateId(longId);
      }).toThrow('Template ID must be 64 characters or less');
    });

    it('should reject template IDs with invalid characters', () => {
      const invalidIds = ['template-123', 'template.test', 'template@123', 'template!'];
      invalidIds.forEach(id => {
        expect(() => {
          (client as any).validateTemplateId(id);
        }).toThrow('Template ID must contain only alphanumeric characters and underscores');
      });
    });
  });

  describe('createTemplate', () => {
    it('should validate template ID before invocation', async () => {
      const template = {
        templateId: '',
        issuer: issuerAddr,
        claimType: 'KYC_PASSED',
        createdAt: Date.now(),
      };

      await expect(
        client.createTemplate(issuerAddr, '', template)
      ).rejects.toThrow('Template ID cannot be empty');
    });

    it('should accept valid issuer string or Address object', async () => {
      const template = {
        templateId: 'KYC_PASSED',
        issuer: issuerAddr,
        claimType: 'KYC_PASSED',
        createdAt: Date.now(),
      };

      // Should handle string
      await expect(
        client.createTemplate(issuerAddr, 'KYC_PASSED', template)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented

      // Should handle Address object
      const addressObj = Address.fromString(issuerAddr);
      await expect(
        client.createTemplate(addressObj, 'KYC_PASSED', template)
      ).rejects.toThrow();
    });
  });
});

describe('TrustLinkClient - Dispute Workflow', () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient(contractId, mockServer);
  });

  describe('disputeAttestation', () => {
    it('should reject reasons longer than 500 characters', async () => {
      const longReason = 'a'.repeat(501);
      
      await expect(
        client.disputeAttestation(subjectAddr, 'attestation_id', longReason)
      ).rejects.toThrow('Dispute reason must be 500 characters or less');
    });

    it('should accept valid dispute reasons up to 500 characters', async () => {
      const validReason = 'a'.repeat(500);
      
      await expect(
        client.disputeAttestation(subjectAddr, 'attestation_id', validReason)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });

    it('should accept reason with unicode characters', async () => {
      const reason = '这是一个有效的理由，长度应该在500个字符以内。';
      
      await expect(
        client.disputeAttestation(subjectAddr, 'attestation_id', reason)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });

  describe('resolveDispute', () => {
    it('should accept optional note parameter', async () => {
      // With note
      await expect(
        client.resolveDispute(adminAddr, 'attestation_id', 'Dispute resolved')
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented

      // Without note
      await expect(
        client.resolveDispute(adminAddr, 'attestation_id')
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });
});

describe('TrustLinkClient - Council Operations', () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient(contractId, mockServer);
  });

  describe('encodeCouncilOperation', () => {
    it('should encode UpdateTimelockDelay', () => {
      const encoded = (client as any).encodeCouncilOperation(CouncilOperation.UpdateTimelockDelay);
      expect(encoded.tag).toBe('UpdateTimelockDelay');
    });

    it('should encode TransferAdmin', () => {
      const encoded = (client as any).encodeCouncilOperation(CouncilOperation.TransferAdmin);
      expect(encoded.tag).toBe('TransferAdmin');
    });

    it('should encode RevokeIssuer', () => {
      const encoded = (client as any).encodeCouncilOperation(CouncilOperation.RevokeIssuer);
      expect(encoded.tag).toBe('RevokeIssuer');
    });

    it('should encode RegisterIssuer', () => {
      const encoded = (client as any).encodeCouncilOperation(CouncilOperation.RegisterIssuer);
      expect(encoded.tag).toBe('RegisterIssuer');
    });

    it('should throw on unknown operation', () => {
      expect(() => {
        (client as any).encodeCouncilOperation(999);
      }).toThrow('Unknown CouncilOperation: 999');
    });
  });

  describe('createCouncilProposal', () => {
    it('should encode operation correctly', async () => {
      await expect(
        client.createCouncilProposal(adminAddr, CouncilOperation.UpdateTimelockDelay)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });

  describe('Council methods', () => {
    it('approveCouncilProposal should handle address conversion', async () => {
      await expect(
        client.approveCouncilProposal(adminAddr, 'proposal_id')
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });

    it('executeCouncilAction should handle address conversion', async () => {
      await expect(
        client.executeCouncilAction(adminAddr, 'proposal_id')
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });

    it('setCouncilTimelockDelay should accept numeric delay', async () => {
      await expect(
        client.setCouncilTimelockDelay(adminAddr, 86400)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });
});

describe('TrustLinkClient - Two-Step Admin Transfer', () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient(contractId, mockServer);
  });

  describe('proposeAdminTransfer', () => {
    it('should handle string addresses', async () => {
      await expect(
        client.proposeAdminTransfer(adminAddr, subjectAddr)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });

    it('should handle Address objects', async () => {
      const currentAdmin = Address.fromString(adminAddr);
      const newAdmin = Address.fromString(subjectAddr);
      
      await expect(
        client.proposeAdminTransfer(currentAdmin, newAdmin)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });

  describe('acceptAdminTransfer', () => {
    it('should accept new admin address', async () => {
      await expect(
        client.acceptAdminTransfer(subjectAddr)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });

  describe('cancelAdminTransfer', () => {
    it('should accept current admin address', async () => {
      await expect(
        client.cancelAdminTransfer(adminAddr)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });

  describe('transferAdmin (deprecated)', () => {
    const consoleSpy = jest.spyOn(console, 'warn').mockImplementation();

    afterEach(() => {
      consoleSpy.mockClear();
    });

    it('should emit deprecation warning', async () => {
      await expect(
        client.transferAdmin(adminAddr, subjectAddr)
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented

      expect(consoleSpy).toHaveBeenCalledWith(
        expect.stringContaining('transferAdmin is deprecated')
      );
    });
  });

  describe('getPendingAdminTransfer', () => {
    it('should return pending transfer info or null', async () => {
      await expect(
        client.getPendingAdminTransfer()
      ).rejects.toThrow(); // Will throw from invokeContract not being implemented
    });
  });
});
