#!/usr/bin/env python3
"""Check official contract coverage and the integrity of observed mainnet fixtures."""

import argparse
from datetime import date, datetime, timezone
import hashlib
import json
from pathlib import Path
import sys
import tempfile

sys.dont_write_bytecode = True

import exchange_fixtures
import fetch_fixtures
import official_contract

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests/fixtures"
MAINNET_EVIDENCE = FIXTURES / "mainnet/info_evidence.json"


def request_matches(template, observed, captured_at):
    bases = []
    def matches(expected, actual):
        if isinstance(expected, dict):
            if set(expected) == {"$timestamp_ms"}:
                token = expected["$timestamp_ms"]
                if token not in fetch_fixtures.TIMESTAMPS or type(actual) is not int or actual < 0:
                    return False
                bases.append(actual + fetch_fixtures.TIMESTAMPS[token])
                return True
            return (isinstance(actual, dict) and set(expected) == set(actual)
                    and all(matches(value, actual[key]) for key, value in expected.items()))
        if isinstance(expected, list):
            return (isinstance(actual, list) and len(expected) == len(actual)
                    and all(matches(left, right) for left, right in zip(expected, actual)))
        return type(expected) is type(actual) and expected == actual
    if not matches(template, observed):
        return False
    if not bases:
        return True
    try:
        return (len(set(bases)) == 1
                and datetime.fromtimestamp(bases[0] / 1000, timezone.utc).date() == date.fromisoformat(captured_at))
    except (OverflowError, OSError, ValueError):
        return False


def mainnet_evidence(path=MAINNET_EVIDENCE, fixtures=FIXTURES):
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("version") != 1 or not isinstance(data.get("cases"), list) or not data["cases"]:
        raise ValueError("mainnet info evidence is missing or invalid")
    result = {}
    names = set()
    root = fixtures.resolve()
    for case in data["cases"]:
        if not isinstance(case, dict):
            raise ValueError("invalid mainnet evidence entry")
        name, file, request = case["name"], case["file"], case["request"]
        path = fetch_fixtures.safe_file(file)
        identity = (name, case.get("status"))
        if (not isinstance(name, str) or not name or identity in names or file in result
                or case.get("network") != "mainnet" or path.parts[0] != "mainnet"
                or case.get("source") != fetch_fixtures.ENDPOINTS["mainnet"]
                or not isinstance(request, dict) or not isinstance(request.get("type"), str) or not request["type"]
                or case.get("baseline") not in ("full", "sampled")
                or type(case.get("status")) is not int
                or not isinstance(case.get("sha256"), str) or len(case["sha256"]) != 64):
            raise ValueError(f"invalid mainnet evidence: {name!r}")
        date.fromisoformat(case["captured_at"])
        destination = fixtures.joinpath(*path.parts).resolve()
        try:
            destination.relative_to(root / "mainnet")
        except ValueError as error:
            raise ValueError(f"mainnet evidence escapes fixture directory: {name}") from error
        raw = destination.read_bytes()
        if hashlib.sha256(raw).hexdigest() != case["sha256"]:
            raise ValueError(f"mainnet evidence digest mismatch: {name}")
        if case.get("result") == "ok" and case["status"] == 200:
            if case["shape"] == "text":
                raise ValueError(f"successful mainnet evidence is not JSON: {name}")
        elif case.get("result") == "expected_error" and 400 <= case["status"] <= 599:
            pass
        else:
            raise ValueError(f"mainnet evidence status/result mismatch: {name}")
        if case["shape"] == "text":
            if not raw.decode("utf-8").strip():
                raise ValueError(f"empty mainnet error response: {name}")
            value = None
        else:
            def reject_constant(value):
                raise ValueError(f"invalid JSON constant: {value}")
            value = json.loads(raw, parse_constant=reject_constant)
            if not fetch_fixtures.validate_shape(value, case["shape"]):
                raise ValueError(f"mainnet evidence shape mismatch: {name}")
        names.add(identity)
        result[file] = (case, raw, value)
    return result


def evidence_for_case(case, evidence, *, typed):
    for spec in fetch_fixtures.response_specs(case):
        file = spec.get("file", case["file"])
        if file not in evidence:
            continue
        observed, raw, value = evidence[file]
        if (observed["name"] != case["name"] or observed["status"] != spec["status"]
                or not request_matches(case["request"], observed["request"], observed["captured_at"])):
            continue
        if spec["shape"] == "text":
            if raw.decode("utf-8") != spec.get("expected_text"):
                continue
        elif not fetch_fixtures.validate_shape(value, spec["shape"], typed=typed):
            continue
        return True
    return False


def check(docs_dir=None, docs_live=False):
    contract = official_contract.load_contract()
    typed = fetch_fixtures.load_cases(fetch_fixtures.MANIFEST, typed=True)
    raw = fetch_fixtures.load_cases(fetch_fixtures.INFO_CATALOG, typed=False)
    fetch_fixtures.load_unverified()
    info = {(case["network"], case["request"]["type"]) for case in typed + raw}
    problems = []
    missing_info = {(network, row["type"]) for row in contract["info"] for network in row["networks"]} - info
    if missing_info:
        problems.append(f"official info request cases: {sorted(missing_info)}")
    evidence = mainnet_evidence()
    for mode, cases in (("typed", typed), ("raw", raw)):
        missing = [case["name"] for case in cases if case["network"] == "mainnet"
                   and not evidence_for_case(case, evidence, typed=(mode == "typed"))]
        if missing:
            problems.append(f"mainnet {mode} cases without matching node evidence: {sorted(missing)}")
    mainnet_cases = [(case, mode == "typed") for mode, cases in (("typed", typed), ("raw", raw))
                     for case in cases if case["network"] == "mainnet"]
    orphaned = [observed[0]["name"] for file, observed in evidence.items()
                if not any(evidence_for_case(case, {file: observed}, typed=is_typed)
                           for case, is_typed in mainnet_cases)]
    if orphaned:
        problems.append(f"mainnet node evidence without a matching registered request: {sorted(orphaned)}")
    with tempfile.TemporaryDirectory(prefix="fixture-coverage-") as directory:
        generated = exchange_fixtures.generate(Path(directory))
    exchange = [record for record in generated if record.get("kind") == "exchange"
                and record.get("mode") == "unsigned-offline"
                and record.get("support") == "not-executed"
                and record.get("evidence") in ("official-documentation", "postman-derived")]
    missing_exchange = []
    for row in contract["exchange"]:
        expected_sources = {(item["url"], item["section"]) for item in row["sources"]}
        for network in row["networks"]:
            candidates = [record for record in exchange if record.get("action") == row["type"]
                          and record.get("network") == network
                          and (row["operation"] is None or record.get("operation") == row["operation"])]
            if not any(expected_sources & {(item["url"], item["section"]) for item in record.get("official_sources", [])}
                       for record in candidates):
                missing_exchange.append((network, row["type"], row["operation"]))
    if missing_exchange:
        problems.append(f"official exchange illustrative cases: {sorted(missing_exchange, key=str)}")
    if docs_dir is not None or docs_live:
        documents = official_contract.read_documents(contract["sources"], docs_dir)
        try:
            official_contract.verify_drift(contract, documents)
        except ValueError as error:
            problems.append(str(error))
    if problems:
        raise ValueError("fixture coverage failed: " + "; ".join(problems))
    observed = {case["request"]["type"] for case, _, _ in evidence.values() if case["result"] == "ok"}
    errors = [(case["name"], case["status"]) for case, _, _ in evidence.values() if case["result"] == "expected_error"]
    documented = {row["type"] for row in contract["info"]}
    print(f"Covered {len(contract['info'])} official info entries and {len(contract['exchange'])} official exchange operations")
    print(f"Mainnet node evidence: {len(evidence)} captures; {len(observed)} successful request types; expected-error cases: {sorted(errors)}")
    print(f"Observed successful mainnet types outside these official request sections: {sorted(observed - documented)}")
    if docs_dir is not None or docs_live:
        print("Official documentation drift check passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--docs-dir", type=Path, help="directory containing the reviewed official Markdown pages")
    group.add_argument("--docs-live", action="store_true", help="fetch official Markdown and check for contract drift")
    args = parser.parse_args()
    try:
        check(args.docs_dir, args.docs_live)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"fixture coverage failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
