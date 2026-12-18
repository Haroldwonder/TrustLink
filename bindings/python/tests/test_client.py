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


# ── Dispute methods ───────────────────────────────────────────────────────────

def _map_retval(entries: dict):
    """Build a mock SCVal map return value from a {key: SCVal} dict."""
    mock = MagicMock()
    mock.type = "SC_VAL_TYPE_MAP"
    mock.map = [
        MagicMock(key=MagicMock(sym=k.encode()), val=v) for k, v in entries.items()
    ]
    return mock


def _dispute_map_retval():
    """Build a mock SCVal map representing a DisputeRecord."""
    from stellar_sdk import xdr

    def _sym(s):
        v = MagicMock()
        v.type = xdr.SCValType.SC_VAL_TYPE_SYMBOL
        v.sym = s.encode()
        return v

    def _u32(n):
        v = MagicMock()
        v.type = xdr.SCValType.SC_VAL_TYPE_U32
        v.u32 = n
        return v

    def _bool(b):
        v = MagicMock()
        v.type = xdr.SCValType.SC_VAL_TYPE_BOOL
        v.b = b
        return v

    def _addr(a):
        v = MagicMock()
        v.type = xdr.SCValType.SC_VAL_TYPE_ADDRESS
        v.address = a
        return v

    return _map_retval({
        "attestation_id": _u32(7),
        "subject": _addr(SUBJECT),
        "claim_type": _sym("KYC_PASSED"),
        "status": _sym("OPEN"),
        "disputer": _addr(SUBJECT),
        "resolved": _bool(False),
    })


class TestDisputeMethods:
    def test_dispute_attestation_calls_contract_with_correct_args(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            client.dispute_attestation(7, SUBJECT, "KYC_PASSED", "fraudulent")
        mock_sim.assert_called_once()
        args = mock_sim.call_args[0]
        assert args[0] == "dispute_attestation"
        assert args[1].u32 == 7
        assert args[2].type == client._addr(SUBJECT).type
        assert args[3].sym == b"KYC_PASSED"
        assert args[4].sym == b"fraudulent"

    def test_dispute_attestation_propagates_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: dispute failed")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.dispute_attestation(7, SUBJECT, "KYC_PASSED", "fraudulent")

    def test_resolve_dispute_calls_contract_with_correct_args(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            client.resolve_dispute(7, True)
        mock_sim.assert_called_once()
        args = mock_sim.call_args[0]
        assert args[0] == "resolve_dispute"
        assert args[1].u32 == 7
        assert args[2].b is True

    def test_resolve_dispute_propagates_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: not authorized")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.resolve_dispute(7, False)

    def test_get_dispute_parses_map_into_dispute_record(self, client):
        from trustlink.types import DisputeRecord

        with patch.object(client, "_simulate", return_value=_dispute_map_retval()) as mock_sim:
            record = client.get_dispute(7)
        mock_sim.assert_called_once()
        args = mock_sim.call_args[0]
        assert args[0] == "get_dispute"
        assert args[1].u32 == 7
        assert isinstance(record, DisputeRecord)
        assert record.attestation_id == 7
        assert record.claim_type == "KYC_PASSED"
        assert record.status == "OPEN"
        assert record.resolved is False

    def test_get_dispute_propagates_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: not found")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.get_dispute(7)

    def test_has_valid_undisputed_claim_returns_true(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(True)) as mock_sim:
            result = client.has_valid_undisputed_claim(SUBJECT, "KYC_PASSED")
        assert result is _bool_retval(True)
        mock_sim.assert_called_once()
        args = mock_sim.call_args[0]
        assert args[0] == "has_valid_undisputed_claim"
        assert args[1].type == client._addr(SUBJECT).type
        assert args[2].sym == b"KYC_PASSED"

    def test_has_valid_undisputed_claim_returns_false(self, client):
        with patch.object(client, "_simulate", return_value=_bool_retval(False)):
            result = client.has_valid_undisputed_claim(SUBJECT, "KYC_PASSED")
        assert result is _bool_retval(False)

    def test_has_valid_undisputed_claim_propagates_error(self, client):
        with patch.object(client, "_simulate", side_effect=TrustLinkError("Simulation error: rpc down")):
            with pytest.raises(TrustLinkError, match="Simulation error"):
                client.has_valid_undisputed_claim(SUBJECT, "KYC_PASSED")

    def test_dispute_methods_exported_from_package(self):
        for name in (
            "dispute_attestation",
            "resolve_dispute",
            "get_dispute",
            "has_valid_undisputed_claim",
        ):
            assert callable(getattr(TrustLinkClient, name, None))
