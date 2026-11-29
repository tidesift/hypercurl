#!/usr/bin/env python3
"""Capture read-only info responses and generate unsigned offline exchange fixtures."""

import argparse
from datetime import datetime, timezone
import email.utils
import http.client
import json
import math
from pathlib import Path, PurePosixPath
import re
import shutil
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "tests/fixtures/manifest.json"
INFO_CATALOG = ROOT / "tests/fixtures/info_catalog.json"
INFO_UNVERIFIED = ROOT / "tests/fixtures/info_unverified.json"
ENDPOINTS = {
    "mainnet": "https://api.hyperliquid.xyz/info",
    "testnet": "https://api.hyperliquid-testnet.xyz/info",
}
TYPED_SHAPES = {"object", "array", "meta_contexts", "perp_dexs", "null"}
RAW_SHAPES = {
    "object", "array", "string", "number", "boolean", "null", "text",
    "object_or_null", "array_or_null", "string_or_null", "number_or_null", "boolean_or_null",
}
TIMESTAMPS = {"now": 0, "now_minus_1h": 60 * 60 * 1000, "now_minus_7d": 7 * 24 * 60 * 60 * 1000}
MAX_BYTES = 32 * 1024 * 1024
ATTEMPTS = 4
MIN_INTERVAL = 1.5
MAX_RETRY_AFTER = 60
MAX_CAPTURE_SECONDS = 20 * 60
MAX_CONSECUTIVE_SERVICE_ERRORS = 3


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, request, fp, code, msg, headers, newurl):
        # Never follow a response to a different route or host, especially /exchange.
        return None


class FetchError(RuntimeError):
    def __init__(self, message, status=None, raw=None, retryable=False, open_circuit=False):
        super().__init__(message)
        self.status = status
        self.raw = raw
        self.retryable = retryable
        self.open_circuit = open_circuit


class Pacer:
    def __init__(self):
        self.next_time = 0.0

    def wait(self):
        delay = self.next_time - time.monotonic()
        if delay > 0:
            time.sleep(delay)
        self.next_time = time.monotonic() + MIN_INTERVAL


def validate_node_url(url):
    if url is None:
        return None
    try:
        parsed = urllib.parse.urlsplit(url)
        host, port = parsed.hostname, parsed.port
    except ValueError as error:
        raise ValueError("invalid node URL") from error
    del port
    loopback = host in {"localhost", "127.0.0.1", "::1"}
    if (not host or parsed.username is not None or parsed.password is not None
            or parsed.path != "/info" or parsed.query or parsed.fragment
            or not (parsed.scheme == "https" or (parsed.scheme == "http" and loopback))):
        raise ValueError("node URL must be HTTPS or loopback HTTP, without credentials, query, or fragment, and end in /info")
    return url


def resolve_request(value, now_ms):
    if isinstance(value, list):
        return [resolve_request(item, now_ms) for item in value]
    if isinstance(value, dict):
        if "$timestamp_ms" in value:
            if len(value) != 1 or value["$timestamp_ms"] not in TIMESTAMPS:
                raise ValueError("invalid timestamp token")
            return now_ms - TIMESTAMPS[value["$timestamp_ms"]]
        return {key: resolve_request(item, now_ms) for key, item in value.items()}
    return value


def validate_shape(value, shape, *, typed=False):
    if typed:
        if shape == "object":
            return isinstance(value, dict) and bool(value)
        if shape == "array":
            return isinstance(value, list)
        if shape == "meta_contexts":
            return (isinstance(value, list) and len(value) == 2
                    and isinstance(value[0], dict) and bool(value[0])
                    and isinstance(value[1], list))
        if shape == "perp_dexs":
            return (isinstance(value, list) and len(value) > 1 and value[0] is None
                    and all(isinstance(item, dict) for item in value[1:]))
        return shape == "null" and value is None
    if shape.endswith("_or_null"):
        if value is None:
            return True
        shape = shape[:-len("_or_null")]
    return {
        "object": lambda: isinstance(value, dict),
        "array": lambda: isinstance(value, list),
        "string": lambda: isinstance(value, str),
        "number": lambda: isinstance(value, (int, float)) and not isinstance(value, bool)
            and (not isinstance(value, float) or math.isfinite(value)),
        "boolean": lambda: isinstance(value, bool),
        "null": lambda: value is None,
    }.get(shape, lambda: False)()


def safe_file(value):
    if not isinstance(value, str) or not value or "\\" in value or "\x00" in value:
        raise ValueError("invalid fixture file")
    path = PurePosixPath(value)
    if not path.parts or path.is_absolute() or path.as_posix() != value or any(part in (".", "..") for part in path.parts):
        raise ValueError("invalid fixture file")
    return path


def response_specs(case):
    primary = {key: case[key] for key in ("shape", "file", "status", "expected_text") if key in case}
    primary.setdefault("status", 200)
    alternatives = case.get("alternatives", [])
    if not isinstance(alternatives, list) or any(not isinstance(item, dict) for item in alternatives):
        raise ValueError("invalid alternative responses")
    return [primary, *alternatives]


def load_cases(path=MANIFEST, *, typed=True):
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("version") != 1 or not isinstance(data.get("cases"), list) or not data["cases"]:
        raise ValueError("invalid fixture catalog")
    names, files = set(), set()
    for case in data["cases"]:
        if not isinstance(case, dict):
            raise ValueError("invalid fixture case")
        name, file, network = case["name"], case["file"], case["network"]
        request = case["request"]
        execution = case.get("execution", "public")
        if (not isinstance(name, str) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", name)
                or name in names or not isinstance(request, dict)
                or not isinstance(request.get("type"), str) or not request["type"]):
            raise ValueError(f"invalid or duplicate fixture case: {name!r}")
        if typed and "alternatives" in case:
            raise ValueError(f"typed alternatives are unsupported: {name}")
        statuses, case_files = set(), set()
        for spec in response_specs(case):
            status, shape = spec.get("status"), spec.get("shape")
            path = safe_file(spec.get("file", file))
            if type(status) is not int or not (status == 200 or 400 <= status <= 599) or status in statuses:
                raise ValueError(f"invalid or duplicate response status: {name}")
            if typed:
                if (network not in ENDPOINTS or path.parts[0] != network or execution != "public"
                        or shape not in TYPED_SHAPES or case["baseline"] not in ("full", "sampled")
                        or (status != 200 and (status != 500 or shape != "null"))):
                    raise ValueError(f"invalid typed fixture case: {name}")
            elif (network not in (*ENDPOINTS, "local") or path.parts[:2] != (network, "raw")
                  or shape not in RAW_SHAPES
                  or (shape == "text" and (status == 200 or not isinstance(spec.get("expected_text"), str)
                                           or not spec["expected_text"] or path.suffix != ".txt"))
                  or (network == "local") != (execution == "local_node")
                  or execution not in ("public", "local_node")):
                raise ValueError(f"invalid raw fixture case: {name}")
            statuses.add(status)
            case_files.add(str(path))
        if case_files & files:
            raise ValueError(f"duplicate fixture file: {name}")
        # Validate tokens before any network activity.
        resolve_request(request, 10**12)
        names.add(name)
        files.update(case_files)
    return data["cases"]


def load_unverified(path=INFO_UNVERIFIED):
    data = json.loads(path.read_text(encoding="utf-8"))
    if (not isinstance(data, dict) or data.get("version") != 1
            or not isinstance(data.get("source"), str) or not data["source"].startswith("https://")
            or not isinstance(data.get("entries"), list) or not data["entries"]):
        raise ValueError("invalid unverified info inventory")
    records, names = [], set()
    for entry in data["entries"]:
        if (not isinstance(entry, dict) or not isinstance(entry.get("name"), str)
                or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", entry["name"])
                or entry["name"] in names or not isinstance(entry.get("reason"), str) or not entry["reason"]):
            raise ValueError("invalid unverified info entry")
        names.add(entry["name"])
        records.append({"id": entry["name"], "kind": "info", "mode": "documentation-only",
                        "classification": "unverified", "result": "unverified",
                        "source": data["source"], "reason": entry["reason"]})
    return records


def retry_delay(error, attempt):
    delay = float(2 ** attempt)
    value = error.headers.get("Retry-After") if error.headers else None
    if value:
        try:
            requested = float(value)
        except ValueError:
            try:
                requested = email.utils.parsedate_to_datetime(value).timestamp() - time.time()
            except (ValueError, TypeError, OverflowError):
                requested = 0
        if not math.isfinite(requested) or requested > MAX_RETRY_AFTER:
            raise FetchError("retry-after exceeds the bounded wait", status=error.code, retryable=True, open_circuit=True)
        delay = max(delay, requested)
    return delay


def fetch(case, request_body, endpoint, pacer, opener, *, typed):
    payload = json.dumps(request_body, separators=(",", ":"), allow_nan=False).encode("utf-8")
    request = urllib.request.Request(
        endpoint, data=payload,
        headers={"Content-Type": "application/json", "User-Agent": "hypercurl-fixtures/1"},
        method="POST",
    )
    specs = {spec["status"]: spec for spec in response_specs(case)}
    for attempt in range(ATTEMPTS):
        pacer.wait()
        try:
            try:
                response = opener.open(request, timeout=20)
            except urllib.error.HTTPError as error:
                if error.code in specs:
                    response = error
                elif (error.code == 429 or 500 <= error.code <= 599) and attempt + 1 < ATTEMPTS:
                    try:
                        delay = retry_delay(error, attempt)
                    finally:
                        error.close()
                    time.sleep(delay)
                    continue
                else:
                    raw = error.read(MAX_BYTES + 1)
                    error.close()
                    raise FetchError(f"unexpected HTTP {error.code}", error.code, raw if len(raw) <= MAX_BYTES else None,
                                     retryable=(error.code == 429 or error.code >= 500)) from error
            with response:
                status = response.status
                raw = response.read(MAX_BYTES + 1)
            if status not in specs:
                raise FetchError(f"expected HTTP {sorted(specs)}, got {status}", status, raw if len(raw) <= MAX_BYTES else None)
            spec = specs[status]
            if len(raw) > MAX_BYTES:
                raise FetchError(f"response exceeds {MAX_BYTES} bytes", status)
            if spec["shape"] == "text" and not typed:
                try:
                    text = raw.decode("utf-8")
                except UnicodeError as error:
                    raise FetchError("error response is not UTF-8 text", status, raw) from error
                if text != spec["expected_text"]:
                    raise FetchError("error response text differs from the expected response", status, raw)
            else:
                def reject_constant(value):
                    raise ValueError(f"invalid JSON constant: {value}")
                try:
                    value = json.loads(raw, parse_constant=reject_constant)
                except (ValueError, UnicodeError) as error:
                    raise FetchError("response is not valid JSON", status, raw) from error
                if typed and status != 200 and raw.strip() != b"null":
                    raise FetchError("expected null error response", status, raw)
                if not validate_shape(value, spec["shape"], typed=typed):
                    raise FetchError(f"unexpected response shape (expected {spec['shape']})", status, raw)
            return raw, status
        except (urllib.error.URLError, OSError, http.client.HTTPException) as error:
            if attempt + 1 == ATTEMPTS:
                # Avoid exposing a private user-supplied node URL in logs or the index.
                raise FetchError(f"network error: {type(error).__name__}", retryable=True) from error
            time.sleep(2 ** attempt)
    raise AssertionError("retry loop exhausted")


def write_bytes(root, path, raw):
    destination = root.joinpath(*safe_file(path).parts)
    destination.parent.mkdir(parents=True, exist_ok=True)
    with destination.open("xb") as target:
        target.write(raw)


def generate(output, local_node_url=None, *, exchange_generator=None, pacer=None, opener=None, now_ms=None):
    output = Path(output).absolute()
    local_node_url = validate_node_url(local_node_url)
    if output.exists() or output.is_symlink():
        raise ValueError(f"output already exists: {output}")
    if not output.parent.is_dir():
        raise ValueError(f"output parent is not a directory: {output.parent}")
    now_ms = int(time.time() * 1000) if now_ms is None else now_ms
    pacer = Pacer() if pacer is None else pacer
    opener = urllib.request.build_opener(NoRedirect()) if opener is None else opener
    temporary = Path(tempfile.mkdtemp(prefix=f".{output.name}.", dir=output.parent))
    records = []
    failures = 0
    used_names, used_files = set(), set()
    consecutive_errors = {network: 0 for network in (*ENDPOINTS, "local")}
    deadline = time.monotonic() + MAX_CAPTURE_SECONDS
    try:
        for mode, catalog, typed in (("typed", MANIFEST, True), ("raw", INFO_CATALOG, False)):
            try:
                cases = load_cases(catalog, typed=typed)
                for case in cases:
                    case_files = {spec.get("file", case["file"]) for spec in response_specs(case)}
                    if case["name"] in used_names or case_files & used_files:
                        raise ValueError(f"duplicate across catalogs: {case['name']}")
                used_names.update(case["name"] for case in cases)
                used_files.update(spec.get("file", case["file"]) for case in cases for spec in response_specs(case))
            except (OSError, ValueError, KeyError, TypeError) as error:
                records.append({"kind": "catalog", "mode": mode, "result": "error", "error": str(error)})
                failures += 1
                continue
            for case in cases:
                request_body = resolve_request(case["request"], now_ms)
                record = {"id": case["name"], "kind": "info", "mode": mode,
                          "network": case["network"], "request": request_body,
                          "expected_statuses": [spec["status"] for spec in response_specs(case)], "status": None,
                          "path": None, "result": None, "error": None}
                endpoint = local_node_url if case["network"] == "local" else ENDPOINTS[case["network"]]
                if endpoint is None:
                    record["result"] = "skipped"
                    record["error"] = "local node URL not supplied"
                    records.append(record)
                    continue
                if time.monotonic() >= deadline:
                    record.update(result="error", error="capture time limit reached; request not attempted")
                    records.append(record)
                    failures += 1
                    continue
                if consecutive_errors[case["network"]] >= MAX_CONSECUTIVE_SERVICE_ERRORS:
                    record.update(result="error", error="request not attempted after repeated failures or a long retry-after")
                    records.append(record)
                    failures += 1
                    continue
                print(f"Fetching {case['name']} ({case['network']}, {mode})", flush=True)
                try:
                    raw, status = fetch(case, request_body, endpoint, pacer, opener, typed=typed)
                    spec = next(spec for spec in response_specs(case) if spec["status"] == status)
                    path = spec.get("file", case["file"])
                    write_bytes(temporary, path, raw)
                    record.update(status=status, path=path, result="ok" if status == 200 else "expected_error")
                    consecutive_errors[case["network"]] = 0
                except FetchError as error:
                    record.update(status=error.status, result="error", error=str(error))
                    if error.open_circuit:
                        consecutive_errors[case["network"]] = MAX_CONSECUTIVE_SERVICE_ERRORS
                    else:
                        consecutive_errors[case["network"]] = (consecutive_errors[case["network"]] + 1 if error.retryable else 0)
                    if error.raw is not None:
                        diagnostic = case["file"] + ".error"
                        try:
                            write_bytes(temporary, diagnostic, error.raw)
                            record["path"] = diagnostic
                        except (OSError, ValueError) as diagnostic_error:
                            record["error"] += f"; could not save diagnostic: {type(diagnostic_error).__name__}"
                    failures += 1
                except (OSError, ValueError, TypeError) as error:
                    record.update(result="error", error=f"{type(error).__name__}: {error}")
                    failures += 1
                records.append(record)
        try:
            records.extend(load_unverified())
        except (OSError, ValueError, KeyError, TypeError) as error:
            records.append({"kind": "catalog", "mode": "documentation-only", "result": "error", "error": str(error)})
            failures += 1
        try:
            if exchange_generator is None:
                from exchange_fixtures import generate as exchange_generator
            generated = exchange_generator(temporary)
            if not isinstance(generated, list) or not all(isinstance(item, dict) for item in generated):
                raise ValueError("exchange generator returned invalid records")
            json.dumps(generated, allow_nan=False)
            records.extend(generated)
        except (ImportError, OSError, ValueError, TypeError, KeyError, StopIteration, IndexError) as error:
            records.append({"kind": "exchange", "mode": "unsigned-offline", "result": "error", "error": f"{type(error).__name__}: {error}"})
            failures += 1
        index = {"version": 1, "generated_at": datetime.fromtimestamp(now_ms / 1000, timezone.utc).isoformat(),
                 "failures": failures, "records": records}
        write_bytes(temporary, "index.json", (json.dumps(index, indent=2, allow_nan=False) + "\n").encode("utf-8"))
        if output.exists() or output.is_symlink():
            raise ValueError(f"output appeared during fetch: {output}")
        temporary.rename(output)
    finally:
        if temporary.exists():
            shutil.rmtree(temporary)
    print(f"Saved {len(records)} index records to {output}; failures: {failures}")
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path, help="new directory for responses, offline templates, and index")
    parser.add_argument("--local-node-url", help="optional trusted node's HTTPS /info URL (HTTP only on loopback)")
    args = parser.parse_args()
    return 1 if generate(args.output, args.local_node_url) else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"fixture capture failed: {error}", file=sys.stderr)
        sys.exit(1)
