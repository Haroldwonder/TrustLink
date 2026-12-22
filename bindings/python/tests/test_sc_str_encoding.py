import pytest
from stellar_sdk import scval, xdr
from trustlink._base import sc_str


@pytest.mark.parametrize("value", [
    "short", "a" * 40, "b" * 64, "550e8400-e29b-41d4-a716-446655440000",
    "metadata" * 100, "spaces / punctuation !@#$", "", "é漢字🚀",
])
def test_sc_str_uses_string_and_round_trips(value):
    encoded = sc_str(value)
    assert encoded.type == xdr.SCValType.SCV_STRING
    assert scval.from_string(encoded) == value
