"""Shared SCVal builder utilities for TrustLink Python bindings."""

from typing import Optional, List
from stellar_sdk import Keypair, scval, xdr


class TrustLinkError(Exception):
    """Base error raised by TrustLink Python bindings."""


def validate_address(address: str) -> str:
    """Validate a Stellar strkey address, raising TrustLinkError if invalid."""
    if not isinstance(address, str):
        raise TrustLinkError(f"Invalid address: {address!r}")
    try:
        Keypair.from_public_key(address)
    except Exception as exc:
        raise TrustLinkError(f"Invalid address: {address!r}") from exc
    return address


def validate_pagination(start: int, limit: int) -> None:
    """Validate pagination arguments, raising TrustLinkError if invalid."""
    if isinstance(start, bool) or not isinstance(start, int):
        raise TrustLinkError(f"start must be an int, got {start!r}")
    if isinstance(limit, bool) or not isinstance(limit, int):
        raise TrustLinkError(f"limit must be an int, got {limit!r}")
    if start < 0:
        raise TrustLinkError(f"start must be non-negative, got {start}")
    if limit <= 0:
        raise TrustLinkError(f"limit must be positive, got {limit}")
=======


def sc_str(s: str) -> xdr.SCVal:
    return scval.to_string(s)


def sc_addr(a: str) -> xdr.SCVal:
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_ADDRESS,
        address=xdr.SCAddress(
            type=xdr.SCAddressType.SC_ADDRESS_TYPE_ACCOUNT,
            account_id=xdr.AccountID(
                type=xdr.PublicKeyType.PUBLIC_KEY_TYPE_ED25519,
                ed25519=xdr.Uint256(Keypair.from_public_key(a).raw_public_key()),
            ),
        ),
    )


def sc_u32(n: int) -> xdr.SCVal:
    return xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_U32, u32=xdr.Uint32(n))


def sc_u64(n: int) -> xdr.SCVal:
    return xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_U64, u64=xdr.Uint64(n))


def sc_opt_str(s: Optional[str]) -> xdr.SCVal:
    if s is None:
        return xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_VEC, vec=[])
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_VEC,
        vec=[xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_SYMBOL, sym=s.encode())],
    )


def sc_opt_u64(n: Optional[int]) -> xdr.SCVal:
    if n is None:
        return xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_VEC, vec=[])
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_VEC,
        vec=[xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_U64, u64=xdr.Uint64(n))],
    )


def sc_vec_str(strs: List[str]) -> xdr.SCVal:
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_VEC,
        vec=[xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_SYMBOL, sym=s.encode()) for s in strs],
    )


def sc_vec_addr(addrs: List[str]) -> xdr.SCVal:
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_VEC,
        vec=[sc_addr(a) for a in addrs],
    )


def sc_null() -> xdr.SCVal:
    return xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_VEC, vec=[])


def sc_vec_bool(bools: List[bool]) -> xdr.SCVal:
    return xdr.SCVal(
        type=xdr.SCValType.SC_VAL_TYPE_VEC,
        vec=[xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_BOOL, b=bool(b)) for b in bools],
    )


def decode_bool_vec(val: xdr.SCVal) -> List[bool]:
    """Decode a SCVal vector of booleans into a Python list of bools."""
    if val.type != xdr.SCValType.SC_VAL_TYPE_VEC:
        raise TrustLinkError(f"Expected bool vector, got {val.type}")
    result: List[bool] = []
    for item in val.vec or []:
        if item.type != xdr.SCValType.SC_VAL_TYPE_BOOL:
            raise TrustLinkError(f"Expected bool element, got {item.type}")
        result.append(bool(item.b))
    return result
