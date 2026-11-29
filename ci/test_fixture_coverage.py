import contextlib
from datetime import datetime, timezone
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import check_fixture_coverage as coverage
import official_contract


class FixtureCoverageTests(unittest.TestCase):
    def test_mainnet_evidence_requires_real_source_and_exact_file_digest(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            mainnet = root / "mainnet"
            mainnet.mkdir()
            raw = b'{"value":1}'
            (mainnet / "sample.json").write_bytes(raw)
            case = {"name": "sample", "network": "mainnet", "request": {"type": "foo"},
                    "status": 200, "shape": "object", "file": "mainnet/sample.json", "baseline": "full",
                    "source": "https://api.hyperliquid.xyz/info", "captured_at": "2026-11-29", "result": "ok",
                    "sha256": hashlib.sha256(raw).hexdigest()}
            index = mainnet / "info_evidence.json"
            index.write_text(json.dumps({"version": 1, "cases": [case]}))
            self.assertIn("mainnet/sample.json", coverage.mainnet_evidence(index, root))
            (mainnet / "sample.json").write_bytes(b'{"value":2}')
            with self.assertRaisesRegex(ValueError, "digest mismatch"):
                coverage.mainnet_evidence(index, root)
            (mainnet / "sample.json").write_bytes(raw)
            case["source"] = "https://github.com/some-sdk"
            index.write_text(json.dumps({"version": 1, "cases": [case]}))
            with self.assertRaisesRegex(ValueError, "invalid mainnet evidence"):
                coverage.mainnet_evidence(index, root)

    def test_both_success_and_error_witnesses_can_match_one_case(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            mainnet = root / "mainnet"
            mainnet.mkdir()
            good, bad = b'{"ok":true}', b"known error"
            (mainnet / "good.json").write_bytes(good)
            (mainnet / "bad.txt").write_bytes(bad)
            base = {"name": "case", "network": "mainnet", "request": {"type": "foo"},
                    "baseline": "full", "source": "https://api.hyperliquid.xyz/info", "captured_at": "2026-11-29"}
            success = dict(base, status=200, shape="object", file="mainnet/good.json", result="ok", sha256=hashlib.sha256(good).hexdigest())
            error = dict(base, status=422, shape="text", file="mainnet/bad.txt", result="expected_error", sha256=hashlib.sha256(bad).hexdigest())
            path = mainnet / "info_evidence.json"
            path.write_text(json.dumps({"version": 1, "cases": [success, error]}))
            evidence = coverage.mainnet_evidence(path, root)
            case = {"name": "case", "network": "mainnet", "request": {"type": "foo"},
                    "shape": "object", "file": "mainnet/good.json",
                    "alternatives": [{"status": 422, "shape": "text", "expected_text": "known error", "file": "mainnet/bad.txt"}]}
            self.assertTrue(coverage.evidence_for_case(case, {"mainnet/good.json": evidence["mainnet/good.json"]}, typed=False))
            self.assertTrue(coverage.evidence_for_case(case, {"mainnet/bad.txt": evidence["mainnet/bad.txt"]}, typed=False))

    def test_requests_match_values_types_and_time_windows(self):
        now = int(datetime(2026, 11, 29, 6, 0, tzinfo=timezone.utc).timestamp() * 1000)
        template = {"type": "candles", "limit": 1, "start": {"$timestamp_ms": "now_minus_1h"},
                    "end": {"$timestamp_ms": "now"}}
        observed = {"type": "candles", "limit": 1, "start": now - 3_600_000, "end": now}
        self.assertTrue(coverage.request_matches(template, observed, "2026-11-29"))
        self.assertFalse(coverage.request_matches(template, dict(observed, start=now - 7_200_000), "2026-11-29"))
        self.assertFalse(coverage.request_matches(template, dict(observed, limit=True), "2026-11-29"))
        self.assertFalse(coverage.request_matches(template, observed, "2026-11-28"))
        self.assertFalse(coverage.request_matches({"t": {"$timestamp_ms": "now"}}, {"t": 10**30}, "2026-11-29"))

    def test_mainnet_postman_claim_and_sdk_only_example_are_not_evidence(self):
        source = {"url": "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint#place-an-order",
                  "section": "Place an order"}
        contract = {"info": [{"type": "foo", "networks": ["mainnet"]}],
                    "exchange": [{"type": "order", "operation": "limit", "networks": ["mainnet"], "sources": [source]}]}
        case = {"name": "foo", "network": "mainnet", "request": {"type": "foo"},
                "shape": "object", "file": "mainnet/foo.json"}
        observed = {"name": "foo", "request": {"type": "foo"}, "captured_at": "2026-11-29", "status": 200, "result": "ok"}
        good = {"kind": "exchange", "mode": "unsigned-offline", "support": "not-executed",
                "evidence": "official-documentation", "network": "mainnet", "action": "order",
                "operation": "limit", "official_sources": [source]}
        with mock.patch.object(coverage.official_contract, "load_contract", return_value=contract), \
             mock.patch.object(coverage.fetch_fixtures, "load_cases", side_effect=[[case], []]), \
             mock.patch.object(coverage.fetch_fixtures, "load_unverified", return_value=[]), \
             mock.patch.object(coverage, "mainnet_evidence", return_value={"mainnet/foo.json": (observed, b'{"x":1}', {"x": 1})}), \
             mock.patch.object(coverage.exchange_fixtures, "generate", return_value=[good]), \
             contextlib.redirect_stdout(io.StringIO()):
            coverage.check()
        advisory = dict(good, evidence="community-sdk-advisory")
        with mock.patch.object(coverage.official_contract, "load_contract", return_value=contract), \
             mock.patch.object(coverage.fetch_fixtures, "load_cases", side_effect=[[case], []]), \
             mock.patch.object(coverage.fetch_fixtures, "load_unverified", return_value=[]), \
             mock.patch.object(coverage, "mainnet_evidence", return_value={}), \
             mock.patch.object(coverage.exchange_fixtures, "generate", return_value=[advisory]):
            with self.assertRaises(ValueError) as caught:
                coverage.check()
        self.assertIn("without matching node evidence", str(caught.exception))
        self.assertIn("official exchange illustrative cases", str(caught.exception))

    def test_orphaned_mainnet_capture_fails_even_when_other_cases_match(self):
        source = {"url": "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint#place-an-order", "section": "Place an order"}
        contract = {"info": [{"type": "foo", "networks": ["mainnet"]}],
                    "exchange": [{"type": "order", "operation": "limit", "networks": ["mainnet"], "sources": [source]}]}
        case = {"name": "foo", "network": "mainnet", "request": {"type": "foo"}, "shape": "object", "file": "mainnet/foo.json"}
        foo = {"name": "foo", "request": {"type": "foo"}, "captured_at": "2026-11-29", "status": 200, "result": "ok"}
        orphan = {"name": "orphan", "request": {"type": "other"}, "captured_at": "2026-11-29", "status": 200, "result": "ok"}
        evidence = {"mainnet/foo.json": (foo, b'{"x":1}', {"x": 1}),
                    "mainnet/orphan.json": (orphan, b'{"x":1}', {"x": 1})}
        record = {"kind": "exchange", "mode": "unsigned-offline", "support": "not-executed", "evidence": "official-documentation",
                  "network": "mainnet", "action": "order", "operation": "limit", "official_sources": [source]}
        with mock.patch.object(coverage.official_contract, "load_contract", return_value=contract), \
             mock.patch.object(coverage.fetch_fixtures, "load_cases", side_effect=[[case], []]), \
             mock.patch.object(coverage.fetch_fixtures, "load_unverified", return_value=[]), \
             mock.patch.object(coverage, "mainnet_evidence", return_value=evidence), \
             mock.patch.object(coverage.exchange_fixtures, "generate", return_value=[record]):
            with self.assertRaisesRegex(ValueError, "without a matching registered request.*orphan"):
                coverage.check()

    def test_gitbook_section_links_handle_punctuation_and_page_titles(self):
        info = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/info-endpoint"
        exchange = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint"
        hip1 = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/deploying-hip-1-and-hip-2-assets"
        hip3 = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/hip-3-deployer-actions-1"
        self.assertEqual(official_contract.section_url(info, "Query borrow/lend user state")["url"], info + "#query-borrow-lend-user-state")
        self.assertEqual(official_contract.section_url(exchange, "Cancel order(s)")["url"], exchange + "#cancel-order-s")
        self.assertEqual(official_contract.section_url(exchange, "Cancel order(s) by cloid")["url"], exchange + "#cancel-order-s-by-cloid")
        self.assertEqual(official_contract.section_url(hip1, "Deploying HIP-1 and HIP-2 assets")["url"], hip1)
        self.assertEqual(official_contract.section_url(hip3, "HIP-3 deployer actions")["url"], hip3)
        contract = official_contract.load_contract()
        contract["info"][0]["sources"][0]["url"] += "-wrong"
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "contract.json"
            path.write_text(json.dumps(contract))
            with self.assertRaisesRegex(ValueError, "invalid source section link"):
                official_contract.load_contract(path)

    def test_official_drift_reports_new_changed_and_empty_sources(self):
        info_source = {"url": "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/info-endpoint#foo", "section": "Foo"}
        exchange_source = {"url": "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint#order", "section": "Order"}
        contract = {"sources": {}, "info": [{"type": "foo", "networks": ["mainnet"], "sources": [info_source]}],
                    "exchange": [{"type": "order", "operation": None, "networks": ["mainnet"], "sources": [exchange_source]}]}
        info = {("foo", None, "mainnet"): [info_source]}
        exchange = {("order", None, "mainnet"): [exchange_source]}
        with mock.patch.object(official_contract, "parse_documents", return_value=(info, exchange)):
            self.assertEqual(official_contract.verify_drift(contract, {}), (1, 1))
        with mock.patch.object(official_contract, "parse_documents", return_value=({**info, ("newInfo", None, "mainnet"): [info_source]}, exchange)):
            with self.assertRaisesRegex(ValueError, "newly documented.*newInfo"):
                official_contract.verify_drift(contract, {})
        with mock.patch.object(official_contract, "parse_documents", return_value=({("foo", None, "mainnet"): [dict(info_source, section="Changed")]}, exchange)):
            with self.assertRaisesRegex(ValueError, "source section changed"):
                official_contract.verify_drift(contract, {})
        required = {name: "" for name in ("info", "perpetuals", "spot", "exchange", "hip1", "hip3", "hip4", "evm_link")}
        with self.assertRaisesRegex(ValueError, "empty or unparseable"):
            official_contract.parse_documents(required, {name: {} for name in required})

    def test_documented_tables_and_network_scopes(self):
        info = {}
        official_contract.info_page('## One\nPOST /info\n| type | String | "foo" or "bar" |\n',
                                    'https://hyperliquid.gitbook.io/info', info)
        self.assertEqual(set(info), {("foo", None, "mainnet"), ("bar", None, "mainnet")})
        exchange = {}
        official_contract.exchange_page('## Place an order\nPOST /exchange\n| action<mark> | Object | "type": "order", "limit": {}, "trigger": {} |\n',
                                        'https://hyperliquid.gitbook.io/exchange', exchange)
        self.assertEqual(set(exchange), {("order", "limit", "mainnet"), ("order", "trigger", "mainnet")})
        linking = '''## Linking Core and EVM Spot Assets
        type: “requestEvmContract”;
        type: “finalizeEvmContract”;
        input: {"create": {"nonce": number}} | "firstStorageSlot" | "customStorageSlot"};
        not nested in a spot deploy action
        ## Mainnet PURR
        once linking is enabled on mainnet
        '''
        exchange = {}
        official_contract.linking_doc(linking, 'https://hyperliquid.gitbook.io/evm', exchange)
        self.assertEqual(set(exchange), {("spotDeploy", "requestEvmContract", "mainnet"),
                                         ("finalizeEvmContract", "create", "mainnet"),
                                         ("finalizeEvmContract", "firstStorageSlot", "mainnet"),
                                         ("finalizeEvmContract", "customStorageSlot", "mainnet")})
        with self.assertRaisesRegex(ValueError, "availability description changed"):
            official_contract.linking_doc(linking.replace('once linking is enabled on mainnet', ''), 'https://hyperliquid.gitbook.io/evm', {})


if __name__ == "__main__":
    unittest.main()
