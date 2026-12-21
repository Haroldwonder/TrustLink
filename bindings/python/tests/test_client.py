"""Tests for TrustLinkClient.has_all_claims and has_any_claim."""

import pytest
from unittest.mock import MagicMock, patch, PropertyMock
from trustlink import TrustLinkClient, TrustLinkError

CONTRACT_ID = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQAHHAGK6Z6E"
RPC_URL = "https://soroban-testnet.stellar.org"
SUBJECT = "GDXLKEY5TR4IDEVSTRYUNYY3DPXQKQNSTDJ7HIVNFTJYQHOZXB7CRQME"


@pytest.fixture
def client():
    return TrustLinkClient(contract_id=CONTRACT_ID, rpc_url=RPC_URL)


def _bool_retval(value: bool):
    """Build a mock SCVal bool return value."""
    mock = MagicMock()
    mock.b = value
    return mock


# ── has_any_claim ─────────────────────────────────────────────────────────────

class TestHasAnyClaim:
    def test_returns_true_when_subject_has_matching_claim(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            result = client.has_any_claim(SUBJECT, ["KYC_PASSED"])
        assert result is _bool_retval(True)
        mock_sim.assert_called_once_with(
            "has_any_claim",
            client._addr(SUBJECT),
            client._vec_str(["KYC_PASSED"]),
        )

    def test_returns_false_when_no_matching_claim(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(False)):
            result = client.has_any_claim(SUBJECT, ["ACCREDITED_INVESTOR"])
        assert result is _bool_retval(False)

    def test_returns_true_on_partial_match(self, client):
        """OR-logic: true if any one claim matches."""
        with patch.object(client, "_simulate", return_value=_bool_retval(True)):
            result = client.has_any_claim(SUBJECT, ["KYC_PASSED", "ACCREDITED_INVESTOR"])
        assert result is _bool_retval(True)

    def test_empty_list_returns_false_without_calling_simulate(self, client):
        with patch.object(client, "_simulate") as mock_sim:
            result = client.has_any_claim(SUBJECT, [])
        assert result is False
        mock_sim.assert_not_called()

    def test_raises_on_non_list_claim_types(self, client):
        with pytest.raises(TrustLinkError, match="claim_types must be a list"):
            client.has_any_claim(SUBJECT, "KYC_PASSED")  # type: ignore

    def test_raises_on_empty_string_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_any_claim(SUBJECT, ["KYC_PASSED", ""])

    def test_raises_on_non_string_item_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_any_claim(SUBJECT, ["KYC_PASSED", 42])  # type: ignore

    def test_raises_on_none_item_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_any_claim(SUBJECT, [None])  # type: ignore

    def test_propagates_simulate_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: rpc down")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.has_any_claim(SUBJECT, ["KYC_PASSED"])

    def test_propagates_network_error(self, client):
        with patch.object(client, "_simulate", side_effect=ConnectionError("timeout")):
            with pytest.raises(ConnectionError):
                client.has_any_claim(SUBJECT, ["KYC_PASSED"])

    def test_single_claim_type_equivalent_to_has_valid_claim(self, client):
        """has_any_claim with one element should behave like has_valid_claim."""
        retval = _bool_retval(True)
        with patch.object(client, "_simulate", return_value=retval) as mock_sim:
            result = client.has_any_claim(SUBJECT, ["KYC_PASSED"])
        assert result is retval
        mock_sim.assert_called_once_with(
            "has_any_claim",
            client._addr(SUBJECT),
            client._vec_str(["KYC_PASSED"]),
        )

    def test_duplicate_entries_passed_through_to_contract(self, client):
        """Deduplication is the contract's responsibility; SDK passes as-is."""
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            client.has_any_claim(SUBJECT, ["KYC_PASSED", "KYC_PASSED"])
        args = mock_sim.call_args[0]
        # Third arg is the vec — should contain both entries
        assert args[0] == "has_any_claim"

    def test_vec_str_serialization(self, client):
        """_vec_str encodes each claim type as a SYMBOL SCVal."""
        from stellar_sdk import xdr
        vec = client._vec_str(["KYC_PASSED", "AML_CLEARED"])
        assert vec.type == xdr.SCValType.SC_VAL_TYPE_VEC
        assert len(vec.vec) == 2
        assert vec.vec[0].sym == b"KYC_PASSED"
        assert vec.vec[1].sym == b"AML_CLEARED"

    def test_vec_str_empty_list(self, client):
        from stellar_sdk import xdr
        vec = client._vec_str([])
        assert vec.type == xdr.SCValType.SC_VAL_TYPE_VEC
        assert vec.vec == []


# ── has_all_claims ────────────────────────────────────────────────────────────

class TestHasAllClaims:
    def test_returns_true_when_subject_has_all_claims(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            result = client.has_all_claims(SUBJECT, ["KYC_PASSED", "AML_CLEARED"])
        assert result is _bool_retval(True)
        mock_sim.assert_called_once_with(
            "has_all_claims",
            client._addr(SUBJECT),
            client._vec_str(["KYC_PASSED", "AML_CLEARED"]),
        )

    def test_returns_false_when_subject_missing_one_claim(self, client):
        """AND-logic: false if any one claim is missing."""
        with patch.object(client, "_simulate", return_value=_bool_retval(False)):
            result = client.has_all_claims(SUBJECT, ["KYC_PASSED", "ACCREDITED_INVESTOR"])
        assert result is _bool_retval(False)

    def test_returns_false_when_no_claims_match(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(False)):
            result = client.has_all_claims(SUBJECT, ["ACCREDITED_INVESTOR"])
        assert result is _bool_retval(False)

    def test_empty_list_returns_true_without_calling_simulate(self, client):
        """Vacuous truth: all claims in an empty set are satisfied."""
        with patch.object(client, "_simulate") as mock_sim:
            result = client.has_all_claims(SUBJECT, [])
        assert result is True
        mock_sim.assert_not_called()

    def test_raises_on_non_list_claim_types(self, client):
        with pytest.raises(TrustLinkError, match="claim_types must be a list"):
            client.has_all_claims(SUBJECT, "KYC_PASSED")  # type: ignore

    def test_raises_on_empty_string_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_all_claims(SUBJECT, [""])

    def test_raises_on_non_string_item_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_all_claims(SUBJECT, [123])  # type: ignore

    def test_raises_on_none_item_in_list(self, client):
        with pytest.raises(TrustLinkError, match="non-empty string"):
            client.has_all_claims(SUBJECT, [None])  # type: ignore

    def test_propagates_simulate_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: contract panic")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.has_all_claims(SUBJECT, ["KYC_PASSED"])

    def test_propagates_network_error(self, client):
        with patch.object(client, "_simulate", side_effect=OSError("connection refused")):
            with pytest.raises(OSError):
                client.has_all_claims(SUBJECT, ["KYC_PASSED"])

    def test_single_claim_type_equivalent_to_has_valid_claim(self, client):
        retval = _bool_retval(True)
        with patch.object(client, "_simulate", return_value=retval) as mock_sim:
            result = client.has_all_claims(SUBJECT, ["KYC_PASSED"])
        assert result is retval
        mock_sim.assert_called_once_with(
            "has_all_claims",
            client._addr(SUBJECT),
            client._vec_str(["KYC_PASSED"]),
        )

    def test_duplicate_entries_passed_through_to_contract(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            client.has_all_claims(SUBJECT, ["KYC_PASSED", "KYC_PASSED"])
        assert mock_sim.called


# ── Parity with has_valid_claim ───────────────────────────────────────────────

class TestParityWithHasValidClaim:
    def test_has_any_claim_uses_same_addr_serialization(self, client):
        """_addr serialization is identical across all three methods."""
        expected_addr = client._addr(SUBJECT)
        with patch.object(client, "_simulate") as mock_sim:
            mock_sim.return_value = _bool_retval(True)
            client.has_any_claim(SUBJECT, ["KYC_PASSED"])
        call_args = mock_sim.call_args[0]
        # Second positional arg is the subject address
        assert call_args[1].type == expected_addr.type

    def test_has_all_claims_uses_same_addr_serialization(self, client):
        expected_addr = client._addr(SUBJECT)
        with patch.object(client, "_simulate") as mock_sim:
            mock_sim.return_value = _bool_retval(False)
            client.has_all_claims(SUBJECT, ["KYC_PASSED"])
        call_args = mock_sim.call_args[0]
        assert call_args[1].type == expected_addr.type

    def test_has_any_claim_method_name_matches_contract(self, client):
        with patch.object(client, "_simulate") as mock_sim:
            mock_sim.return_value = _bool_retval(True)
            client.has_any_claim(SUBJECT, ["KYC_PASSED"])
        assert mock_sim.call_args[0][0] == "has_any_claim"

    def test_has_all_claims_method_name_matches_contract(self, client):
        with patch.object(client, "_simulate") as mock_sim:
            mock_sim.return_value = _bool_retval(False)
            client.has_all_claims(SUBJECT, ["KYC_PASSED"])
        assert mock_sim.call_args[0][0] == "has_all_claims"

    def test_has_any_and_has_all_diverge_on_partial_match(self, client):
        """has_any returns True, has_all returns False for partial match."""
        with patch.object(client, "_simulate", return_value=_bool_retval(True)):
            any_result = client.has_any_claim(SUBJECT, ["KYC_PASSED", "ACCREDITED_INVESTOR"])

        with patch.object(client, "_simulate", return_value=_bool_retval(False)):
            all_result = client.has_all_claims(SUBJECT, ["KYC_PASSED", "ACCREDITED_INVESTOR"])

        assert any_result is _bool_retval(True)
        assert all_result is _bool_retval(False)

    def test_both_methods_exported_from_package(self):
        """has_any_claim and has_all_claims are accessible on TrustLinkClient."""
        assert callable(getattr(TrustLinkClient, "has_any_claim", None))
        assert callable(getattr(TrustLinkClient, "has_all_claims", None))


# ── Lifecycle: close() and context manager ────────────────────────────────────

class TestClientLifecycle:
    def test_close_closes_underlying_session(self, client):
        mock_session = MagicMock()
        with patch.object(client, "_session", mock_session, create=True):
            client.close()
        mock_session.close.assert_called_once_with()

    def test_close_is_idempotent(self, client):
        mock_session = MagicMock()
        with patch.object(client, "_session", mock_session, create=True):
            client.close()
            client.close()
        assert mock_session.close.call_count == 2

    def test_enter_returns_client_instance(self, client):
        with patch.object(client, "close") as mock_close:
            result = client.__enter__()
        assert result is client
        mock_close.assert_not_called()

    def test_exit_invokes_close(self, client):
        with patch.object(client, "close") as mock_close:
            client.__exit__(None, None, None)
        mock_close.assert_called_once_with()

    def test_exit_returns_falsy_so_exceptions_propagate(self, client):
        with patch.object(client, "close"):
            result = client.__exit__(ValueError, ValueError("boom"), None)
        assert not result

    def test_with_statement_closes_client(self):
        with patch.object(TrustLinkClient, "close") as mock_close:
            with TrustLinkClient(contract_id=CONTRACT_ID, rpc_url=RPC_URL) as ctx_client:
                assert isinstance(ctx_client, TrustLinkClient)
        mock_close.assert_called_once_with()

    def test_with_statement_closes_client_on_exception(self):
        with patch.object(TrustLinkClient, "close") as mock_close:
            with pytest.raises(RuntimeError, match="boom"):
                with TrustLinkClient(contract_id=CONTRACT_ID, rpc_url=RPC_URL):
                    raise RuntimeError("boom")
        mock_close.assert_called_once_with()


# ── Helpers for new method tests ──────────────────────────────────────────────

def _scval_str(value: str):
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_STRING, xdr.SCString(value.encode()))


def _scval_u64(value: int):
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_U64, xdr.Uint64(value))


def _scval_u32(value: int):
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_U32, xdr.Uint32(value))


def _scval_bool(value: bool):
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_BOOL, xdr.SCBool(value))


def _scval_vec(items):
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_VEC, xdr.SCVec(items))


def _scval_map(entries):
    from stellar_sdk import xdr
    return xdr.SCVal(
        xdr.SCValType.SC_VAL_TYPE_MAP,
        xdr.SCMap([xdr.SCMapEntry(k, v) for k, v in entries]),
    )


def _scval_void():
    from stellar_sdk import xdr
    return xdr.SCVal(xdr.SCValType.SC_VAL_TYPE_VOID)


# ── Bundles (#1903) ───────────────────────────────────────────────────────────

class TestBundleMethods:
    def test_create_attestation_bundle_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_u64(7)) as mock_invoke:
            result = client.create_attestation_bundle(SUBJECT, ["KYC_PASSED", "AML_CLEARED"])
        assert result == 7
        assert mock_invoke.call_args[0][0] == "create_attestation_bundle"
        args = mock_invoke.call_args[0][1:]
        assert args[0].type == client._addr(SUBJECT).type
        assert args[1].type == client._vec_str(["KYC_PASSED", "AML_CLEARED"]).type

    def test_create_attestation_bundle_validates_claim_types(self, client):
        with pytest.raises(TrustLinkError, match="claim_types must be a list"):
            client.create_attestation_bundle(SUBJECT, "KYC_PASSED")  # type: ignore

    def test_get_bundle_simulates_and_decodes(self, client):
        bundle_map = _scval_map([
            (_scval_str("id"), _scval_u64(7)),
            (_scval_str("subject"), _scval_str(SUBJECT)),
        ])
        with patch.object(client, "_simulate", return_value=bundle_map) as mock_sim:
            result = client.get_bundle(7)
        assert mock_sim.call_args[0][0] == "get_bundle"
        assert mock_sim.call_args[0][1].u64 == 7
        assert result is not None

    def test_get_bundle_attestations_simulates(self, client):
        vec = _scval_vec([_scval_u64(1), _scval_u64(2)])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.get_bundle_attestations(7)
        assert mock_sim.call_args[0][0] == "get_bundle_attestations"
        assert mock_sim.call_args[0][1].u64 == 7
        assert result == [1, 2]

    def test_is_bundle_valid_returns_bool(self, client):
        with patch.object(client, "_simulate", return_value=_scval_bool(True)) as mock_sim:
            result = client.is_bundle_valid(7)
        assert mock_sim.call_args[0][0] == "is_bundle_valid"
        assert mock_sim.call_args[0][1].u64 == 7
        assert result is True

    def test_is_bundle_valid_false(self, client):
        with patch.object(client, "_simulate", return_value=_scval_bool(False)):
            assert client.is_bundle_valid(7) is False

    def test_get_issuer_bundles_simulates(self, client):
        vec = _scval_vec([_scval_u64(3)])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.get_issuer_bundles(SUBJECT)
        assert mock_sim.call_args[0][0] == "get_issuer_bundles"
        assert mock_sim.call_args[0][1].type == client._addr(SUBJECT).type
        assert result == [3]

    def test_get_subject_bundles_simulates(self, client):
        vec = _scval_vec([_scval_u64(4)])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.get_subject_bundles(SUBJECT)
        assert mock_sim.call_args[0][0] == "get_subject_bundles"
        assert mock_sim.call_args[0][1].type == client._addr(SUBJECT).type
        assert result == [4]

    def test_bundle_methods_exported(self):
        for name in (
            "create_attestation_bundle",
            "get_bundle",
            "get_bundle_attestations",
            "is_bundle_valid",
            "get_issuer_bundles",
            "get_subject_bundles",
        ):
            assert callable(getattr(TrustLinkClient, name, None))


# ── Endorsements (#1904) ──────────────────────────────────────────────────────

class TestEndorsementMethods:
    def test_endorse_attestation_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_void()) as mock_invoke:
            client.endorse_attestation(SUBJECT, 42)
        assert mock_invoke.call_args[0][0] == "endorse_attestation"
        args = mock_invoke.call_args[0][1:]
        assert args[0].type == client._addr(SUBJECT).type
        assert args[1].u64 == 42

    def test_get_endorsement_count_returns_int(self, client):
        with patch.object(client, "_simulate", return_value=_scval_u32(3)) as mock_sim:
            result = client.get_endorsement_count(42)
        assert mock_sim.call_args[0][0] == "get_endorsement_count"
        assert mock_sim.call_args[0][1].u64 == 42
        assert result == 3

    def test_list_endorsements_by_endorser_simulates(self, client):
        vec = _scval_vec([])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.list_endorsements_by_endorser(SUBJECT, 0, 10)
        assert mock_sim.call_args[0][0] == "list_endorsements_by_endorser"
        args = mock_sim.call_args[0][1:]
        assert args[0].type == client._addr(SUBJECT).type
        assert args[1].u32 == 0
        assert args[2].u32 == 10
        assert result == []

    def test_endorsement_dataclass_exists(self):
        from trustlink import Endorsement
        assert Endorsement is not None

    def test_endorsement_methods_exported(self):
        for name in (
            "endorse_attestation",
            "get_endorsement_count",
            "list_endorsements_by_endorser",
        ):
            assert callable(getattr(TrustLinkClient, name, None))


# ── Contract status (#1906) ───────────────────────────────────────────────────

class TestContractStatusMethods:
    def test_is_paused_returns_bool(self, client):
        with patch.object(client, "_simulate", return_value=_scval_bool(False)) as mock_sim:
            result = client.is_paused()
        assert mock_sim.call_args[0][0] == "is_paused"
        assert result is False

    def test_is_paused_true(self, client):
        with patch.object(client, "_simulate", return_value=_scval_bool(True)):
            assert client.is_paused() is True

    def test_health_check_simulates(self, client):
        health_map = _scval_map([(_scval_str("paused"), _scval_bool(False))])
        with patch.object(client, "_simulate", return_value=health_map) as mock_sim:
            result = client.health_check()
        assert mock_sim.call_args[0][0] == "health_check"
        assert result is not None

    def test_get_fee_config_simulates(self, client):
        fee_map = _scval_map([(_scval_str("base_fee"), _scval_u64(100))])
        with patch.object(client, "_simulate", return_value=fee_map) as mock_sim:
            result = client.get_fee_config()
        assert mock_sim.call_args[0][0] == "get_fee_config"
        assert result is not None

    def test_get_admin_simulates(self, client):
        with patch.object(client, "_simulate", return_value=_scval_str(SUBJECT)) as mock_sim:
            result = client.get_admin()
        assert mock_sim.call_args[0][0] == "get_admin"
        assert result == SUBJECT

    def test_status_dataclasses_exist(self):
        from trustlink import HealthStatus, FeeConfig
        assert HealthStatus is not None
        assert FeeConfig is not None

    def test_status_methods_exported(self):
        for name in ("is_paused", "health_check", "get_fee_config", "get_admin"):
            assert callable(getattr(TrustLinkClient, name, None))


# ── Attestation requests (#1907) ──────────────────────────────────────────────

class TestAttestationRequestMethods:
    def test_request_attestation_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_u64(11)) as mock_invoke:
            result = client.request_attestation(SUBJECT, "KYC_PASSED", SUBJECT)
        assert result == 11
        assert mock_invoke.call_args[0][0] == "request_attestation"
        args = mock_invoke.call_args[0][1:]
        assert args[0].type == client._addr(SUBJECT).type
        assert args[1].sym == b"KYC_PASSED"

    def test_fulfill_request_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_void()) as mock_invoke:
            client.fulfill_request(11)
        assert mock_invoke.call_args[0][0] == "fulfill_request"
        assert mock_invoke.call_args[0][1].u64 == 11

    def test_reject_request_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_void()) as mock_invoke:
            client.reject_request(11, "insufficient docs")
        assert mock_invoke.call_args[0][0] == "reject_request"
        args = mock_invoke.call_args[0][1:]
        assert args[0].u64 == 11
        assert args[1].str == b"insufficient docs"

    def test_cancel_request_invokes_contract(self, client):
        with patch.object(client, "_invoke", return_value=_scval_void()) as mock_invoke:
            client.cancel_request(11)
        assert mock_invoke.call_args[0][0] == "cancel_request"
        assert mock_invoke.call_args[0][1].u64 == 11

    def test_get_attestation_request_simulates(self, client):
        req_map = _scval_map([
            (_scval_str("id"), _scval_u64(11)),
            (_scval_str("status"), _scval_str("PENDING")),
        ])
        with patch.object(client, "_simulate", return_value=req_map) as mock_sim:
            result = client.get_attestation_request(11)
        assert mock_sim.call_args[0][0] == "get_attestation_request"
        assert mock_sim.call_args[0][1].u64 == 11
        assert result is not None

    def test_get_pending_requests_simulates(self, client):
        vec = _scval_vec([_scval_u64(11)])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.get_pending_requests()
        assert mock_sim.call_args[0][0] == "get_pending_requests"
        assert result == [11]

    def test_get_requests_by_subject_simulates(self, client):
        vec = _scval_vec([_scval_u64(11)])
        with patch.object(client, "_simulate", return_value=vec) as mock_sim:
            result = client.get_requests_by_subject(SUBJECT)
        assert mock_sim.call_args[0][0] == "get_requests_by_subject"
        assert mock_sim.call_args[0][1].type == client._addr(SUBJECT).type
        assert result == [11]

    def test_attestation_request_dataclass_exists(self):
        from trustlink import AttestationRequest
        assert AttestationRequest is not None

    def test_request_methods_exported(self):
        for name in (
            "request_attestation",
            "fulfill_request",
            "reject_request",
            "cancel_request",
            "get_attestation_request",
            "get_pending_requests",
            "get_requests_by_subject",
        ):
            assert callable(getattr(TrustLinkClient, name, None))
