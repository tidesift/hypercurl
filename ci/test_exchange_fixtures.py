"""Offline checks for the illustrative exchange request corpus."""

import ast
from collections import Counter
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest import mock

import exchange_fixtures

SNAPSHOT = Path(__file__).resolve().parent.parent / "tests/fixtures/mainnet/exchange_requests.json"


class ExchangeFixturesTest(unittest.TestCase):
    def check_no_auth(self, value):
        if isinstance(value, dict):
            for key, child in value.items():
                self.assertNotIn(key.lower(), {"signature", "privatekey", "secret", "apikey"})
                if key == "signatures":
                    self.assertEqual(child, [])
                self.check_no_auth(child)
        elif isinstance(value, list):
            for child in value:
                self.check_no_auth(child)

    def test_snapshot_and_generated_samples_are_stable_and_unsigned(self):
        with tempfile.TemporaryDirectory() as first, tempfile.TemporaryDirectory() as second:
            first, second = Path(first), Path(second)
            records = exchange_fixtures.generate(first)
            self.assertEqual(records, exchange_fixtures.generate(second))
            self.assertEqual(len(records), len({item["id"] for item in records}))
            self.assertEqual(len(records), len({item["path"] for item in records}))
            mainnet_cases, postman_sources = [], set()
            for case in records:
                with self.subTest(case=case["id"]):
                    path = Path(case["path"])
                    self.assertEqual(path.parts, ("exchange", case["id"] + ".json"))
                    raw = (first / path).read_bytes()
                    self.assertEqual(raw, (second / path).read_bytes())
                    self.assertNotRegex(raw.decode(), r"\{\{[^}]+\}\}")
                    value = json.loads(raw)
                    self.assertTrue(case["source"])
                    self.assertEqual(case["support"], "not-executed")
                    for source in case["official_sources"]:
                        self.assertTrue(source["url"].startswith("https://hyperliquid.gitbook.io/"))
                        self.assertTrue(source["section"])
                    self.assertEqual(bool(case["official_sources"]), bool(case["official_network_evidence"]))
                    if case["kind"] == "documented_response":
                        self.assertEqual(case["mode"], "documented-response")
                        self.assertEqual(case["evidence"], "documented-response")
                        self.assertEqual(case["network"], "documented")
                        self.assertIsInstance(value["response"], dict)
                        self.assertTrue(case["source"].startswith(exchange_fixtures.DOCS + "#"))
                        continue
                    self.assertEqual(case["kind"], "exchange")
                    self.assertEqual(case["mode"], "unsigned-offline")
                    self.assertIn(case["evidence"], {"postman-derived", "community-sdk-advisory", "official-documentation"})
                    if case["evidence"] == "community-sdk-advisory":
                        self.assertEqual(case["official_sources"], [])
                        self.assertEqual(case["official_network_evidence"], [])
                        self.assertTrue(case["source"].startswith(exchange_fixtures.SDK_SOURCE))
                    action = value["action"]
                    self.assertEqual(action["type"], case["action"])
                    self.assertIsInstance(value["nonce"], int)
                    if "nonce" in action:
                        self.assertEqual(action["nonce"], value["nonce"])
                    self.check_no_auth(value)
                    if action["type"] in {"cancel", "cancelByCloid"}:
                        self.assertIsNot(action.get("f"), False)
                    if action["type"] in {"modify", "batchModify"}:
                        self.assertIsNot(action.get("a"), False)
                    if case["evidence"] == "postman-derived":
                        postman_sources.add(case["source"])
                        self.assertTrue(case["source"].startswith(
                            exchange_fixtures.POSTMAN_SOURCE + "#" + case["network"].capitalize() + "/"))
                    if case["network"] == "mainnet" and case["evidence"] != "community-sdk-advisory":
                        self.assertNotIn(action["type"], {"activateOutcomeDeployer", "outcomeDeploy"})
                        self.assertFalse(action["type"] == "perpDeploy" and "star" in action)
                        self.assertFalse(action["type"] == "spotDeploy" and "outcome" in action)
                        mainnet_cases.append({"metadata": case, "request": value})
            snapshot = json.loads(SNAPSHOT.read_text(encoding="utf-8"))
            self.assertEqual(snapshot, exchange_fixtures.mainnet_snapshot())
            self.assertEqual(snapshot["cases"], mainnet_cases)
            self.assertEqual(SNAPSHOT.read_text(encoding="utf-8"), json.dumps(snapshot, indent=2, ensure_ascii=False) + "\n")
            self.assert_postman_coverage(postman_sources, mainnet_cases)
            documented = [case for case in mainnet_cases if case["metadata"]["evidence"] == "official-documentation"]
            orders = [case["request"]["action"] for case in documented if case["metadata"]["action"] == "order"]
            self.assertEqual({a["orders"][0]["t"]["limit"]["tif"] for a in orders
                              if "limit" in a["orders"][0]["t"]}, {"Gtc", "Ioc", "Alo"})
            self.assertTrue(any("trigger" in a["orders"][0]["t"] for a in orders))
            self.assertEqual({case["metadata"]["operation"] for case in documented
                              if case["metadata"]["action"] == "trailingStop"}, {"pct", "px"})
            self.assertTrue(all(case["metadata"]["official_sources"] for case in documented))
            for kind, field, expected in (
                ("userSetAbstraction", "abstraction", {"disabled", "unifiedAccount", "portfolioMargin"}),
                ("agentSetAbstraction", "abstraction", {"i", "u", "p"}),
                ("authorizeAqav2Role", "role", {"technical", "treasury"}),
                ("sendToEvmWithData", "addressEncoding", {"hex", "base58"}),
            ):
                self.assertEqual({case["request"]["action"][field] for case in documented
                                  if case["metadata"]["action"] == kind}, expected)
            self.assertEqual({a["orders"][0]["t"]["trigger"]["tpsl"] for a in orders
                              if "trigger" in a["orders"][0]["t"]}, {"tp", "sl"})
            perp = [case["request"]["action"] for case in documented if case["metadata"]["action"] == "perpDeploy"]
            self.assertEqual({a["registerAsset2"]["assetRequest"]["marginMode"] for a in perp
                              if "registerAsset2" in a}, {"strictIsolated", "noCross", "normal"})
            self.assertEqual({a["setMarginModes"][0][1] for a in perp if "setMarginModes" in a},
                             {"strictIsolated", "noCross", "normal"})
            linking = [case for case in documented if case["metadata"]["operation"] in {
                "requestEvmContract", "create", "firstStorageSlot", "customStorageSlot"}]
            self.assertEqual({(case["metadata"]["action"], case["metadata"]["operation"]) for case in linking}, {
                ("spotDeploy", "requestEvmContract"), ("finalizeEvmContract", "create"),
                ("finalizeEvmContract", "firstStorageSlot"), ("finalizeEvmContract", "customStorageSlot"),
            })
            for case in linking:
                metadata, action = case["metadata"], case["request"]["action"]
                self.assertTrue(any("awaits mainnet enablement" in item for item in metadata["official_network_evidence"]))
                self.assertEqual(metadata["support"], "not-executed")
                if metadata["operation"] == "requestEvmContract":
                    self.assertEqual(set(action["requestEvmContract"]), {"token", "address", "evmExtraWeiDecimals"})
                    self.assertIn("Address", metadata["note"])
                    self.assertIn("first-party testnet example", metadata["note"])
                    self.assertIn("hyperliquid-python-sdk", metadata["corroboration"][0]["url"])
                elif metadata["operation"] == "create":
                    self.assertEqual(action["input"], {"create": {"nonce": 0}})
                else:
                    self.assertEqual(action["input"], metadata["operation"])

    def assert_postman_coverage(self, sources, mainnet_cases):
        collection = json.loads(exchange_fixtures.COLLECTION.read_text(encoding="utf-8"))
        expected = set()
        networks = Counter()

        def walk(items, route=()):
            for item in items:
                path = route + (item["name"],)
                if "item" in item:
                    walk(item["item"], path)
                elif len(path) >= 4 and path[1:3] == ("HyperCore HTTP", "Exchange - signed"):
                    self.assertIn(path[0], {"Mainnet", "Testnet"})
                    expected.add(exchange_fixtures.POSTMAN_SOURCE + "#" + "/".join(path))
                    networks[path[0]] += 1

        walk(collection["item"])
        self.assertEqual(sources, expected)
        mainnet_sources = {case["metadata"]["source"] for case in mainnet_cases
                           if case["metadata"]["evidence"] == "postman-derived"}
        self.assertEqual(mainnet_sources, {source for source in expected if "#Mainnet/" in source})
        self.assertGreater(networks["Mainnet"], 0)
        self.assertGreater(networks["Testnet"], 0)

    def test_community_example_cannot_gain_official_evidence_by_type_alone(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "contract.json"
            path.write_text(json.dumps({"exchange": [{"type": "sample", "operation": None,
                                                       "networks": ["mainnet"], "network_evidence": "example", "sources": [{"url": "https://example.com/docs", "section": "example"}]}]}))
            body = {"action": {"type": "sample"}, "nonce": 0}
            def record(case_id, evidence):
                return ({"id": case_id, "kind": "exchange", "action": "sample", "operation": "sample",
                         "network": "mainnet", "evidence": evidence}, body)
            with mock.patch.object(exchange_fixtures, "OFFICIAL_CONTRACT", path), \
                 mock.patch.object(exchange_fixtures, "_postman_cases", return_value=[record("postman", "postman-derived")]), \
                 mock.patch.object(exchange_fixtures, "_supplements", return_value=[record("advisory", "community-sdk-advisory")]), \
                 mock.patch.object(exchange_fixtures, "_documented_responses", return_value=[]):
                result = {meta["id"]: meta for meta, _ in exchange_fixtures._cases()}
            self.assertEqual(result["postman"]["official_sources"], [{"url": "https://example.com/docs", "section": "example"}])
            self.assertEqual(result["advisory"]["official_sources"], [])

    def test_compact_json_and_unknown_variables(self):
        compact = '{"action":{"type":"noop"},"nested":{"value":1}}'
        self.assertEqual(json.loads(exchange_fixtures._substitute(compact, "mainnet"))["nested"], {"value": 1})
        with self.assertRaisesRegex(ValueError, "unmapped Postman variable"):
            exchange_fixtures._substitute('{"x":"{{mainnetUnknown}}"}', "mainnet")

    def test_generator_has_no_network_or_credential_access(self):
        tree = ast.parse(Path(exchange_fixtures.__file__).read_text())
        imports = set()
        for node in ast.walk(tree):
            if isinstance(node, ast.Import):
                imports.update(alias.name.split(".")[0] for alias in node.names)
            elif isinstance(node, ast.ImportFrom):
                imports.add(node.module.split(".")[0])
        self.assertLessEqual(imports, {"copy", "json", "pathlib", "re"})
        names = {node.id for node in ast.walk(tree) if isinstance(node, ast.Name)}
        self.assertTrue(names.isdisjoint({"eval", "exec", "compile", "__import__", "getenv"}))


if __name__ == "__main__":
    unittest.main()
