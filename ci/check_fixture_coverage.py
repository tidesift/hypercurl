#!/usr/bin/env python3
"""Check fixture request coverage against checked-in Postman and optional SDK sources."""

import argparse
import json
from pathlib import Path
import re
import sys
import tempfile

sys.dont_write_bytecode = True

import exchange_fixtures
import fetch_fixtures

ROOT = Path(__file__).resolve().parent.parent
POSTMAN = ROOT / "postman/hypercurl.postman_collection.json"
INFO_INVENTORY = ROOT / "tests/fixtures/info_ts_inventory.json"
NETWORKS = {"Mainnet": "mainnet", "Testnet": "testnet", "Local node": "local"}
INFO_TYPE = re.compile(r'"type"\s*:\s*"([^"\n]+)"')
EXCHANGE_TYPE = re.compile(r'"action"\s*:\s*\{\s*"type"\s*:\s*"([^"\n]+)"', re.S)
SDK_START = re.compile(r'export const \w+Request\b')
SDK_END = re.compile(r'export type \w+Request\b')
SDK_TYPE = re.compile(r'\btype:\s*v\.literal\("([\w]+)"\)')


def postman_types():
    data = json.loads(POSTMAN.read_text(encoding="utf-8"))
    info, exchange = set(), set()
    def visit(items, network):
        for item in items:
            if "item" in item:
                visit(item["item"], network)
                continue
            request = item.get("request")
            if not isinstance(request, dict):
                continue
            url = request.get("url", "")
            url = url.get("raw", "") if isinstance(url, dict) else url
            if not isinstance(url, str):
                continue
            path = url.split("?", 1)[0]
            if not path.endswith(("/info", "/exchange")):
                continue
            raw = request.get("body", {}).get("raw", "")
            pattern = INFO_TYPE if path.endswith("/info") else EXCHANGE_TYPE
            match = pattern.search(raw)
            if not match:
                raise ValueError(f"Postman request has no wire discriminator: {item.get('name', '<unnamed>')}")
            (info if path.endswith("/info") else exchange).add((network, match.group(1)))
    groups = {group.get("name") for group in data["item"]}
    missing_groups = set(NETWORKS) - groups
    if missing_groups:
        raise ValueError(f"Postman network groups are missing: {sorted(missing_groups)}")
    for group in data["item"]:
        if group.get("name") in NETWORKS:
            visit([group], NETWORKS[group["name"]])
    if not info or not exchange:
        raise ValueError("Postman collection has no info or exchange requests")
    return info, exchange


def sdk_types(root, area):
    methods = root / "src/api" / area / "_methods"
    paths = sorted(methods.glob("*.ts")) if methods.is_dir() else []
    if not paths:
        raise ValueError(f"SDK {area} methods are missing from {methods}")
    result = set()
    for path in paths:
        text = path.read_text(encoding="utf-8")
        start = SDK_START.search(text)
        end = SDK_END.search(text)
        if not start or not end or end.start() <= start.start():
            raise ValueError(f"SDK request declaration not found in {path}")
        found = SDK_TYPE.findall(text[start.start():end.start()])
        if not found:
            raise ValueError(f"SDK request wire type not found in {path}")
        result.update(found)
    return result


def check(sdk_dir=None):
    expected_info, expected_exchange = postman_types()
    typed = fetch_fixtures.load_cases(fetch_fixtures.MANIFEST, typed=True)
    raw = fetch_fixtures.load_cases(fetch_fixtures.INFO_CATALOG, typed=False)
    info = {(case["network"], case["request"]["type"]) for case in typed + raw}
    missing_info = expected_info - info
    inventory = json.loads(INFO_INVENTORY.read_text(encoding="utf-8"))
    if inventory.get("version") != 1 or not inventory.get("methods"):
        raise ValueError("invalid pinned info SDK inventory")
    pinned_info = {entry["wire_type"] for entry in inventory["methods"]}
    missing_pinned = pinned_info - {wire for _, wire in info}
    fetch_fixtures.load_unverified()
    with tempfile.TemporaryDirectory(prefix="fixture-coverage-") as directory:
        records = exchange_fixtures.generate(Path(directory))
    exchange = {(record["network"], record["action"]) for record in records
                if record.get("kind") == "exchange" and record.get("mode") == "unsigned-offline"}
    missing_exchange = expected_exchange - exchange
    problems = []
    for label, missing in (("Postman info network/type", missing_info),
                           ("pinned SDK info type", missing_pinned),
                           ("Postman exchange network/action", missing_exchange)):
        if missing:
            problems.append(f"{label}: {sorted(missing)}")
    if sdk_dir is not None:
        root = Path(sdk_dir)
        missing_sdk_info = sdk_types(root, "info") - {wire for _, wire in info}
        missing_sdk_exchange = sdk_types(root, "exchange") - {wire for _, wire in exchange}
        if missing_sdk_info:
            problems.append(f"SDK info type: {sorted(missing_sdk_info)}")
        if missing_sdk_exchange:
            problems.append(f"SDK exchange action: {sorted(missing_sdk_exchange)}")
    if problems:
        raise ValueError("missing fixture coverage: " + "; ".join(problems))
    print(f"Covered {len(expected_info)} Postman info network/types, {len(expected_exchange)} exchange network/actions, and {len(pinned_info)} pinned SDK info types")
    if sdk_dir is not None:
        print("Optional SDK source audit passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sdk-dir", type=Path, help="optional local SDK source checkout to audit; no code is executed")
    args = parser.parse_args()
    try:
        check(args.sdk_dir)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"fixture coverage failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
