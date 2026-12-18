import pytest
from trustlink.bundle_helpers import (
    BundleOptions, verify_attestations_in_same_bundle, verify_bundle_claim_types,
)
from trustlink.client import TrustLinkClient


def test_bundle_options_store_values_and_optional_defaults():
    options = BundleOptions("issuer", "subject", ["a", "b"])
    assert (options.issuer, options.subject, options.claim_types) == ("issuer", "subject", ["a", "b"])
    assert options.expiration is options.metadata is options.tags is None
    configured = BundleOptions("i", "s", ["a"], 123, "metadata", ["tag"])
    assert (configured.expiration, configured.metadata, configured.tags) == (123, "metadata", ["tag"])


@pytest.mark.parametrize("items, expected", [
    ([], None), ([{}], None),
    ([{}, {"bundle_id": "b"}], None),
    ([{"bundle_id": "a"}, {"bundle_id": "b"}], None),
    ([{"bundle_id": "b"}, {"bundle_id": "b"}], "b"),
])
def test_shared_bundle(items, expected):
    assert verify_attestations_in_same_bundle(items) == expected


@pytest.mark.parametrize("expected, matches", [
    (["a", "b"], True), (["b", "a"], False), (["a"], False),
    (["a", "b", "c"], False), ([], False),
])
def test_claim_types_are_order_and_length_sensitive(expected, matches):
    assert verify_bundle_claim_types({"claim_types": ["a", "b"]}, expected) is matches


class FakeBundleClient(TrustLinkClient):
    """In-memory stand-in for the bundle endpoints of TrustLinkClient."""

    def __init__(self):
        self.bundles = {}
        self.attestations = {}
        self._next_id = 0

    def create_attestation_bundle(self, options):
        self._next_id += 1
        bundle_id = f"bundle-{self._next_id}"
        bundle = {
            "bundle_id": bundle_id,
            "issuer": options.issuer,
            "subject": options.subject,
            "claim_types": list(options.claim_types),
            "expiration": options.expiration,
            "metadata": options.metadata,
            "tags": options.tags,
        }
        self.bundles[bundle_id] = bundle
        self.attestations.setdefault(bundle_id, [])
        return bundle

    def get_bundle(self, bundle_id):
        return self.bundles.get(bundle_id)

    def get_bundle_attestations(self, bundle_id):
        return list(self.attestations.get(bundle_id, []))

    def is_bundle_valid(self, bundle_id):
        bundle = self.get_bundle(bundle_id)
        if bundle is None:
            return False
        return bool(self.get_bundle_attestations(bundle_id))

    def get_issuer_bundles(self, issuer):
        return [b for b in self.bundles.values() if b["issuer"] == issuer]

    def get_subject_bundles(self, subject):
        return [b for b in self.bundles.values() if b["subject"] == subject]


def test_create_and_get_bundle_round_trip():
    client = FakeBundleClient()
    options = BundleOptions("issuer-1", "subject-1", ["a", "b"], 123, "metadata", ["tag"])

    created = client.create_attestation_bundle(options)
    assert created["bundle_id"] == "bundle-1"
    assert created["issuer"] == "issuer-1"
    assert created["subject"] == "subject-1"
    assert created["claim_types"] == ["a", "b"]
    assert created["expiration"] == 123
    assert created["metadata"] == "metadata"
    assert created["tags"] == ["tag"]

    fetched = client.get_bundle(created["bundle_id"])
    assert fetched == created
    assert client.get_bundle("missing") is None


def test_get_bundle_attestations_and_validity():
    client = FakeBundleClient()
    created = client.create_attestation_bundle(BundleOptions("issuer-1", "subject-1", ["a"]))
    bundle_id = created["bundle_id"]

    assert client.get_bundle_attestations(bundle_id) == []
    assert client.is_bundle_valid(bundle_id) is False
    assert client.is_bundle_valid("missing") is False

    client.attestations[bundle_id] = [
        {"bundle_id": bundle_id, "claim_types": ["a"]},
        {"bundle_id": bundle_id, "claim_types": ["a"]},
    ]
    attestations = client.get_bundle_attestations(bundle_id)
    assert len(attestations) == 2
    assert client.is_bundle_valid(bundle_id) is True


def test_bundle_queries_by_issuer_and_subject():
    client = FakeBundleClient()
    first = client.create_attestation_bundle(BundleOptions("issuer-1", "subject-1", ["a"]))
    second = client.create_attestation_bundle(BundleOptions("issuer-1", "subject-2", ["b"]))
    third = client.create_attestation_bundle(BundleOptions("issuer-2", "subject-1", ["c"]))

    assert [b["bundle_id"] for b in client.get_issuer_bundles("issuer-1")] == [
        first["bundle_id"], second["bundle_id"],
    ]
    assert [b["bundle_id"] for b in client.get_subject_bundles("subject-1")] == [
        first["bundle_id"], third["bundle_id"],
    ]
    assert client.get_issuer_bundles("unknown") == []
    assert client.get_subject_bundles("unknown") == []


def test_bundle_methods_work_with_verification_helpers():
    client = FakeBundleClient()
    created = client.create_attestation_bundle(BundleOptions("issuer-1", "subject-1", ["a", "b"]))
    bundle_id = created["bundle_id"]

    client.attestations[bundle_id] = [
        {"bundle_id": bundle_id, "claim_types": ["a", "b"]},
        {"bundle_id": bundle_id, "claim_types": ["a", "b"]},
    ]

    attestations = client.get_bundle_attestations(bundle_id)
    assert verify_attestations_in_same_bundle(attestations) == bundle_id
    assert verify_bundle_claim_types(created, ["a", "b"]) is True
    assert verify_bundle_claim_types(created, ["b", "a"]) is False
    assert client.is_bundle_valid(bundle_id) is True