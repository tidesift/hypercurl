import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock
import urllib.error

import fetch_fixtures as fixtures


class Response:
    def __init__(self, status, raw):
        self.status = status
        self.raw = raw

    def __enter__(self):
        return self

    def __exit__(self, *args):
        return False

    def read(self, limit):
        return self.raw[:limit]


class FetchFixturesTests(unittest.TestCase):
    def test_shapes_and_timestamp_tokens(self):
        self.assertTrue(fixtures.validate_shape({}, "object"))
        self.assertFalse(fixtures.validate_shape({}, "object", typed=True))
        self.assertTrue(fixtures.validate_shape([], "array"))
        self.assertTrue(fixtures.validate_shape([], "array", typed=True))
        self.assertFalse(fixtures.validate_shape({}, "array", typed=True))
        self.assertTrue(fixtures.validate_shape(None, "array_or_null"))
        self.assertFalse(fixtures.validate_shape(True, "number"))
        self.assertFalse(fixtures.validate_shape(float("inf"), "number"))
        self.assertEqual(fixtures.resolve_request({"times": [{"$timestamp_ms": "now_minus_1h"}, {"$timestamp_ms": "now"}]}, 4_000_000),
                         {"times": [400_000, 4_000_000]})
        with self.assertRaises(ValueError):
            fixtures.resolve_request({"$timestamp_ms": "unknown"}, 0)

    def test_node_url_policy_and_no_redirect(self):
        for url in ("http://localhost:3001/info", "http://127.0.0.1/info", "http://[::1]/info", "https://node.example/info"):
            self.assertEqual(fixtures.validate_node_url(url), url)
        for url in ("http://remote.example/info", "https://user:pass@node.example/info", "https://node.example/exchange",
                    "https://node.example/info?token=x", "https://node.example/info#x", "file:///info"):
            with self.subTest(url=url), self.assertRaises(ValueError):
                fixtures.validate_node_url(url)
        self.assertIsNone(fixtures.NoRedirect().redirect_request(None, None, 302, "", {}, "https://elsewhere/exchange"))

    def test_retry_after_and_expected_error(self):
        throttled = urllib.error.HTTPError("https://example/info", 429, "rate limit", {"Retry-After": "3"}, io.BytesIO(b"retry"))
        opener = mock.Mock()
        opener.open.side_effect = [throttled, Response(200, b'{}')]
        pacer = mock.Mock()
        with mock.patch.object(fixtures.time, "sleep") as sleep:
            body, status = fixtures.fetch({"shape": "object"}, {"type": "x"}, "https://example/info", pacer, opener, typed=False)
        self.assertEqual((body, status), (b'{}', 200))
        self.assertEqual(pacer.wait.call_count, 2)
        sleep.assert_called_once_with(3.0)
        rejected = urllib.error.HTTPError("https://example/info", 500, "error", {}, io.BytesIO(b"null"))
        opener.open.side_effect = [rejected]
        body, status = fixtures.fetch({"shape": "null", "status": 500}, {"type": "x"}, "https://example/info", pacer, opener, typed=True)
        self.assertEqual((body, status), (b"null", 500))
        throttled = urllib.error.HTTPError("https://example/info", 429, "rate limit", {"Retry-After": "600"}, io.BytesIO(b"retry"))
        with self.assertRaises(fixtures.FetchError):
            fixtures.retry_delay(throttled, 0)
        throttled.close()

    def test_invalid_response_and_expected_text(self):
        opener = mock.Mock()
        opener.open.return_value = Response(200, b'not json')
        with self.assertRaises(fixtures.FetchError) as caught:
            fixtures.fetch({"shape": "object"}, {"type": "x"}, "https://example/info", mock.Mock(), opener, typed=False)
        self.assertEqual(caught.exception.raw, b'not json')
        rejected = urllib.error.HTTPError("https://example/info", 400, "error", {}, io.BytesIO(b"known error"))
        opener.open.side_effect = [rejected]
        body, status = fixtures.fetch({"shape": "text", "status": 400, "expected_text": "known error"},
                                      {"type": "x"}, "https://example/info", mock.Mock(), opener, typed=False)
        self.assertEqual((body, status), (b"known error", 400))
        rejected = urllib.error.HTTPError("https://example/info", 400, "error", {}, io.BytesIO(b"other"))
        opener.open.side_effect = [rejected]
        with self.assertRaises(fixtures.FetchError):
            fixtures.fetch({"shape": "text", "status": 400, "expected_text": "known error"},
                           {"type": "x"}, "https://example/info", mock.Mock(), opener, typed=False)

    def test_alternative_success_and_exact_expected_error(self):
        case = {"name": "dual", "network": "testnet", "request": {"type": "x"},
                "shape": "boolean_or_null", "file": "testnet/raw/dual.json",
                "alternatives": [{"status": 422, "shape": "text", "expected_text": "known error",
                                  "file": "testnet/raw/dual.txt"}]}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "catalog.json"
            path.write_text(json.dumps({"version": 1, "cases": [case]}))
            self.assertEqual(fixtures.load_cases(path, typed=False), [case])
        opener = mock.Mock()
        opener.open.return_value = Response(200, b"true")
        self.assertEqual(fixtures.fetch(case, case["request"], "https://example/info", mock.Mock(), opener, typed=False), (b"true", 200))
        opener.open.side_effect = [urllib.error.HTTPError("https://example/info", 422, "error", {}, io.BytesIO(b"known error"))]
        self.assertEqual(fixtures.fetch(case, case["request"], "https://example/info", mock.Mock(), opener, typed=False), (b"known error", 422))
        opener.open.side_effect = [urllib.error.HTTPError("https://example/info", 422, "error", {}, io.BytesIO(b"different"))]
        with self.assertRaises(fixtures.FetchError):
            fixtures.fetch(case, case["request"], "https://example/info", mock.Mock(), opener, typed=False)

    def test_catalog_validation_rejects_paths_and_duplicate_cases(self):
        valid = {"name": "a", "network": "testnet", "request": {"type": "x"},
                 "shape": "array", "file": "testnet/raw/a.json"}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "manifest.json"
            for cases in ([dict(valid, file=".")], [dict(valid, file="../bad")], [valid, valid], [dict(valid, file="testnet/raw/../bad")],
                          [dict(valid, shape="text", status=500)], [dict(valid, network="local")]):
                path.write_text(json.dumps({"version": 1, "cases": cases}))
                with self.subTest(cases=cases), self.assertRaises(ValueError):
                    fixtures.load_cases(path, typed=False)

    def test_partial_output_index_and_skipped_node(self):
        typed = [{"name": "typed", "network": "testnet", "request": {"type": "x"},
                  "shape": "object", "file": "testnet/typed.json", "baseline": "full"}]
        raw = [{"name": "broken", "network": "mainnet", "request": {"type": "y"},
                "shape": "array", "file": "mainnet/raw/broken.json"},
               {"name": "local", "network": "local", "request": {"type": "liquidatable"},
                "shape": "array", "file": "local/raw/local.json", "execution": "local_node"}]
        def fake_fetch(case, request, endpoint, pacer, opener, *, typed):
            if case["name"] == "broken":
                raise fixtures.FetchError("bad response", 503, b"oops")
            return b'{}', 200
        def exchange(output):
            path = output / "exchange" / "example.json"
            path.parent.mkdir()
            path.write_text('{}')
            return [{"id": "example", "kind": "exchange", "mode": "unsigned-offline", "path": "exchange/example.json"}]
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "capture"
            with mock.patch.object(fixtures, "load_cases", side_effect=[typed, raw]), mock.patch.object(fixtures, "load_unverified", return_value=[{"id": "unknown", "kind": "info", "mode": "documentation-only", "classification": "unverified", "result": "unverified"}]), mock.patch.object(fixtures, "fetch", side_effect=fake_fetch), contextlib.redirect_stdout(io.StringIO()):
                failures = fixtures.generate(output, exchange_generator=exchange, pacer=mock.Mock(), opener=mock.Mock(), now_ms=4_000_000)
            self.assertEqual(failures, 1)
            index = json.loads((output / "index.json").read_text())
            self.assertEqual(index["failures"], 1)
            records = {entry["id"]: entry for entry in index["records"]}
            self.assertEqual(records["typed"]["result"], "ok")
            self.assertEqual(records["broken"]["status"], 503)
            self.assertEqual(records["broken"]["result"], "error")
            self.assertEqual(records["local"]["result"], "skipped")
            self.assertEqual(records["example"]["mode"], "unsigned-offline")
            self.assertEqual(records["unknown"]["classification"], "unverified")
            self.assertNotIn("request", records["unknown"])
            self.assertEqual((output / "mainnet/raw/broken.json.error").read_bytes(), b"oops")
            self.assertEqual((output / "testnet/typed.json").read_bytes(), b'{}')
            with self.assertRaises(ValueError):
                fixtures.generate(output, exchange_generator=exchange)

    def test_exchange_input_errors_preserve_acquired_info_and_index(self):
        typed = [{"name": "typed", "network": "testnet", "request": {"type": "x"},
                  "shape": "object", "file": "testnet/typed.json", "baseline": "full"}]
        for error in (KeyError("missing field"), StopIteration(), IndexError("missing case")):
            with self.subTest(error=type(error).__name__), tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / "capture"
                with mock.patch.object(fixtures, "load_cases", side_effect=[typed, []]), \
                     mock.patch.object(fixtures, "load_unverified", return_value=[]), \
                     mock.patch.object(fixtures, "fetch", return_value=(b'{}', 200)), \
                     contextlib.redirect_stdout(io.StringIO()):
                    failures = fixtures.generate(output, exchange_generator=mock.Mock(side_effect=error),
                                                 pacer=mock.Mock(), opener=mock.Mock(), now_ms=4_000_000)
                self.assertEqual(failures, 1)
                self.assertEqual((output / "testnet/typed.json").read_bytes(), b'{}')
                records = json.loads((output / "index.json").read_text())["records"]
                exchange = next(record for record in records if record["kind"] == "exchange")
                self.assertEqual(exchange["result"], "error")
                self.assertIn(type(error).__name__, exchange["error"])

    def test_long_retry_after_stops_requests_to_that_network(self):
        raw = [{"name": f"case{i}", "network": network, "request": {"type": "x"},
                "shape": "array", "file": f"{network}/raw/case{i}.json"}
               for i, network in enumerate(("mainnet", "mainnet", "testnet"))]
        throttled = urllib.error.HTTPError("https://example/info", 429, "rate limit",
                                         {"Retry-After": "600"}, io.BytesIO(b"retry"))
        opener = mock.Mock()
        opener.open.side_effect = [throttled, Response(200, b'[]')]
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "capture"
            with mock.patch.object(fixtures, "load_cases", side_effect=[[], raw]), \
                 mock.patch.object(fixtures, "load_unverified", return_value=[]), \
                 contextlib.redirect_stdout(io.StringIO()):
                failures = fixtures.generate(output, exchange_generator=lambda output: [],
                                             pacer=mock.Mock(), opener=opener, now_ms=4_000_000)
            self.assertEqual(failures, 2)
            self.assertEqual(opener.open.call_count, 2)
            records = json.loads((output / "index.json").read_text())["records"]
            self.assertEqual([record["result"] for record in records], ["error", "error", "ok"])
            self.assertIn("not attempted", records[1]["error"])

    def test_service_outage_records_remaining_cases_without_more_requests(self):
        raw = [{"name": f"case{i}", "network": "mainnet", "request": {"type": "x"},
                "shape": "array", "file": f"mainnet/raw/case{i}.json"} for i in range(5)]
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "capture"
            with mock.patch.object(fixtures, "load_cases", side_effect=[[], raw]), \
                 mock.patch.object(fixtures, "load_unverified", return_value=[]), \
                 mock.patch.object(fixtures, "fetch", side_effect=fixtures.FetchError("network unavailable", retryable=True)) as fetch, \
                 contextlib.redirect_stdout(io.StringIO()):
                failures = fixtures.generate(output, exchange_generator=lambda output: [],
                                             pacer=mock.Mock(), opener=mock.Mock(), now_ms=4_000_000)
            self.assertEqual(failures, 5)
            self.assertEqual(fetch.call_count, 3)
            records = json.loads((output / "index.json").read_text())["records"]
            self.assertEqual([entry["result"] for entry in records], ["error"] * 5)
            self.assertIn("not attempted", records[-1]["error"])

    def test_full_catalog_orchestration_without_network(self):
        bodies = {"object": b'{"ok":true}', "meta_contexts": b'[{"ok":true},[]]',
                  "perp_dexs": b'[null,{}]', "null": b'null', "array": b'[]',
                  "object_or_null": b'{}', "array_or_null": b'[]',
                  "boolean_or_null": b'false', "number_or_null": b'0',
                  "string_or_null": b'"x"', "string": b'"x"', "number": b'0', "boolean": b'false'}
        def fake_fetch(case, request, endpoint, pacer, opener, *, typed):
            self.assertIn(endpoint, fixtures.ENDPOINTS.values())
            spec = fixtures.response_specs(case)[0]
            return bodies[spec["shape"]], spec["status"]
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "capture"
            with mock.patch.object(fixtures, "fetch", side_effect=fake_fetch), contextlib.redirect_stdout(io.StringIO()):
                failures = fixtures.generate(output, pacer=mock.Mock(), opener=mock.Mock(), now_ms=4_000_000)
            self.assertEqual(failures, 0)
            records = json.loads((output / "index.json").read_text())["records"]
            self.assertEqual(sum(record.get("classification") == "unverified" for record in records), 2)
            self.assertEqual(sum(record.get("result") == "skipped" for record in records), 1)
            self.assertTrue(any(record.get("mode") == "unsigned-offline" for record in records))
            self.assertTrue(any(record.get("mode") == "documented-response" for record in records))
            self.assertTrue(all((output / record["path"]).is_file() for record in records if record.get("path")))

    def test_node_url_is_not_written_to_index(self):
        raw = [{"name": "node", "network": "local", "execution": "local_node", "request": {"type": "liquidatable"},
                "shape": "array", "file": "local/raw/node.json"}]
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "capture"
            with mock.patch.object(fixtures, "load_cases", side_effect=[[], raw]), mock.patch.object(fixtures, "load_unverified", return_value=[]), mock.patch.object(fixtures, "fetch", return_value=(b'[]', 200)) as fetch, contextlib.redirect_stdout(io.StringIO()):
                failures = fixtures.generate(output, "https://private-node.example/info", exchange_generator=lambda output: [],
                                             pacer=mock.Mock(), opener=mock.Mock(), now_ms=4_000_000)
            self.assertEqual(failures, 0)
            self.assertEqual(fetch.call_args.args[2], "https://private-node.example/info")
            self.assertNotIn("private-node.example", (output / "index.json").read_text())


if __name__ == "__main__":
    unittest.main()
