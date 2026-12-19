import pytest
from trustlink.bundle_helpers import (
    BundleOptions, verify_attestations_in_same_bundle, verify_bundle_claim_types,
)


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
