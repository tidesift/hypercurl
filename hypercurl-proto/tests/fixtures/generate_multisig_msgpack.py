#!/usr/bin/env python3
"""Generate reference MessagePack and signing vectors for Hyperliquid `multiSig` actions
using the official `hyperliquid-python-sdk`.

Run with `uv`:

    uv run --with hyperliquid-python-sdk python3 \
        hypercurl-proto/tests/fixtures/generate_multisig_msgpack.py
"""

from __future__ import annotations

import json
from pathlib import Path

from eth_account import Account
from eth_utils import to_hex
import msgpack
from hyperliquid.utils.signing import (
    action_hash,
    sign_multi_sig_action,
    sign_multi_sig_l1_action_payload,
)

# Well-known Hardhat/Foundry test account #0 private key (public test vector only).
TEST_PRIVATE_KEY = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"
MULTI_SIG_USER = "0x0000000000000000000000000000000000000001"
SIGNATURE_CHAIN_ID = "0x66eee"
BASE_NONCE = 1_700_000_000_000


def scalar_sig_from_padded(r_padded: str, s_padded: str, v: int) -> dict[str, object]:
    """Format `(r, s, v)` the exact way `hyperliquid.utils.signing.sign_inner` does."""
    return {
        "r": to_hex(int(r_padded, 16)),
        "s": to_hex(int(s_padded, 16)),
        "v": v,
    }


def build_case(
    name: str,
    outer_signer: str,
    nonce: int,
    is_mainnet: bool,
    vault_address: str | None,
    expires_after: int | None,
    signatures_padded: list[dict[str, object]],
    signatures_wire: list[dict[str, object]],
    wallet: Account | None = None,
) -> dict[str, object]:
    inner_action = {"type": "noop"}
    multi_sig_action = {
        "type": "multiSig",
        "signatureChainId": SIGNATURE_CHAIN_ID,
        "signatures": signatures_wire,
        "payload": {
            "multiSigUser": MULTI_SIG_USER,
            "outerSigner": outer_signer.lower(),
            "action": inner_action,
        },
    }
    action_without_tag = multi_sig_action.copy()
    del action_without_tag["type"]

    packed = msgpack.packb(action_without_tag)
    ms_hash = action_hash(action_without_tag, vault_address, nonce, expires_after)

    out: dict[str, object] = {
        "name": name,
        "is_mainnet": is_mainnet,
        "signature_chain_id": SIGNATURE_CHAIN_ID,
        "multi_sig_user": MULTI_SIG_USER,
        "outer_signer": outer_signer.lower(),
        "nonce": nonce,
        "vault_address": vault_address,
        "expires_after": expires_after,
        "signatures_padded": signatures_padded,
        "signatures_wire": signatures_wire,
        "msgpack_hex": packed.hex(),
        "multi_sig_action_hash": "0x" + ms_hash.hex(),
    }
    if wallet is not None:
        out["outer_signature"] = sign_multi_sig_action(
            wallet,
            multi_sig_action,
            is_mainnet,
            vault_address,
            nonce,
            expires_after,
        )
    return out


def find_sdk_inner_sig(wallet: Account, want_leading_zero_r: bool) -> tuple[int, dict[str, object]]:
    """Search consecutive nonces until `sign_multi_sig_l1_action_payload` yields an inner
    signature whose `r` either starts with a zero hex digit (`len < 66`) or does not (`len == 66`).
    """
    inner_action = {"type": "noop"}
    for offset in range(1024):
        nonce = BASE_NONCE + offset
        sig = sign_multi_sig_l1_action_payload(
            wallet,
            inner_action,
            is_mainnet=False,
            vault_address=None,
            timestamp=nonce,
            expires_after=None,
            payload_multi_sig_user=MULTI_SIG_USER,
            outer_signer=wallet.address.lower(),
        )
        r_has_leading_zero = len(sig["r"]) < 66
        s_has_leading_zero = len(sig["s"]) < 66
        if want_leading_zero_r and r_has_leading_zero:
            return nonce, sig
        if (not want_leading_zero_r) and (not r_has_leading_zero) and (not s_has_leading_zero):
            return nonce, sig
    raise RuntimeError("failed to locate matching nonce within 1024 attempts")


def pad_b256(hex_quantity: str) -> str:
    return f"0x{int(hex_quantity, 16):064x}"


def main() -> None:
    wallet = Account.from_key(TEST_PRIVATE_KEY)
    outer_signer = wallet.address.lower()

    synthetic_padded = [
        # One leading zero hex digit in `r`, whole leading zero byte in `s`.
        {
            "r": "0x0a11111111111111111111111111111111111111111111111111111111111111",
            "s": "0x00bc222222222222222222222222222222222222222222222222222222222222",
            "v": 27,
        },
        # No leading zero digits in `r`, one leading zero hex digit in `s`.
        {
            "r": "0xab33333333333333333333333333333333333333333333333333333333333333",
            "s": "0x0cde444444444444444444444444444444444444444444444444444444444444",
            "v": 28,
        },
        # Zero `r` (`"0x0"`), single-digit `s` (`"0x1"`).
        {
            "r": "0x0000000000000000000000000000000000000000000000000000000000000000",
            "s": "0x0000000000000000000000000000000000000000000000000000000000000001",
            "v": 27,
        },
    ]
    synthetic_wire = [
        scalar_sig_from_padded(str(sig["r"]), str(sig["s"]), int(sig["v"]))
        for sig in synthetic_padded
    ]

    nonce_lz, sig_lz = find_sdk_inner_sig(wallet, want_leading_zero_r=True)
    nonce_nz, sig_nz = find_sdk_inner_sig(wallet, want_leading_zero_r=False)

    fixture = {
        "generator": "hypercurl-proto/tests/fixtures/generate_multisig_msgpack.py",
        "cases": [
            build_case(
                name="synthetic_leading_zeros_and_full_width",
                outer_signer=outer_signer,
                nonce=BASE_NONCE,
                is_mainnet=False,
                vault_address=None,
                expires_after=None,
                signatures_padded=synthetic_padded,
                signatures_wire=synthetic_wire,
                wallet=wallet,
            ),
            build_case(
                name="sdk_signed_inner_r_with_leading_zero_digit",
                outer_signer=outer_signer,
                nonce=nonce_lz,
                is_mainnet=False,
                vault_address=None,
                expires_after=None,
                signatures_padded=[
                    {
                        "r": pad_b256(str(sig_lz["r"])),
                        "s": pad_b256(str(sig_lz["s"])),
                        "v": int(sig_lz["v"]),
                    }
                ],
                signatures_wire=[sig_lz],
                wallet=wallet,
            ),
            build_case(
                name="sdk_signed_inner_r_and_s_without_leading_zero",
                outer_signer=outer_signer,
                nonce=nonce_nz,
                is_mainnet=False,
                vault_address=None,
                expires_after=None,
                signatures_padded=[
                    {
                        "r": pad_b256(str(sig_nz["r"])),
                        "s": pad_b256(str(sig_nz["s"])),
                        "v": int(sig_nz["v"]),
                    }
                ],
                signatures_wire=[sig_nz],
                wallet=wallet,
            ),
        ],
    }

    out_path = Path(__file__).resolve().parent / "multisig_msgpack.json"
    out_path.write_text(json.dumps(fixture, indent=2) + "\n", encoding="utf-8")
    print(f"wrote {out_path} ({len(fixture['cases'])} cases)")


if __name__ == "__main__":
    main()
