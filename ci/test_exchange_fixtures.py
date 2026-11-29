"""Offline checks for the unsigned exchange fixture corpus."""

import ast
from collections import Counter, defaultdict
import json
from pathlib import Path
import re
import tempfile
import unittest

import exchange_fixtures


class ExchangeFixturesTest(unittest.TestCase):
    def test_complete_deterministic_and_unsigned(self):
        with tempfile.TemporaryDirectory() as first, tempfile.TemporaryDirectory() as second:
            first, second = Path(first), Path(second)
            records = exchange_fixtures.generate(first)
            self.assertEqual(records, exchange_fixtures.generate(second))
            self.assertEqual(len(records), len({item["id"] for item in records}))
            self.assertEqual(len(records), len({item["path"] for item in records}))
            requests = defaultdict(list)
            sources = set()
            for case in records:
                with self.subTest(case=case["id"]):
                    path = Path(case["path"])
                    self.assertEqual(path.parts, ("exchange", case["id"] + ".json"))
                    raw = (first / path).read_bytes()
                    self.assertEqual(raw, (second / path).read_bytes())
                    self.assertNotRegex(raw.decode(), r"\{\{[^}]+\}\}")
                    value = json.loads(raw)
                    self.assertTrue(case["source"])
                    if case["kind"] == "documented_response":
                        self.assertEqual(case["mode"], "documented-response")
                        self.assertEqual(case["network"], "documented")
                        self.assertEqual(value["status"], "ok")
                        self.assertIsInstance(value["response"], dict)
                        self.assertTrue(case["source"].startswith(exchange_fixtures.DOCS + "#"))
                        continue
                    self.assertEqual(case["kind"], "exchange")
                    self.assertEqual(case["mode"], "unsigned-offline")
                    self.assertIsInstance(value["nonce"], int)
                    self.assertGreaterEqual(value["nonce"], 0)
                    action = value["action"]
                    self.assertEqual(action["type"], case["action"])
                    if action["type"] not in {"noop", "claimRewards", "agentEnableDexAbstraction"}:
                        self.assertGreater(len(action), 1)
                    if "nonce" in action:
                        self.assertEqual(action["nonce"], value["nonce"])
                    self.check_no_auth(value)
                    if action["type"] in {"cancel", "cancelByCloid"}:
                        self.assertIsNot(action.get("f"), False)
                    if action["type"] in {"modify", "batchModify"}:
                        self.assertIsNot(action.get("a"), False)
                        order = action["order"] if action["type"] == "modify" else action["modifies"][0]["order"]
                        if "trigger" in order["t"]:
                            self.assertIs(action.get("a"), True)
                    requests[action["type"]].append((case, action))
                    sources.add(case["source"])

            # Independently enumerate the collection, including both networks and
            # every nested item, rather than only checking a hard-coded count.
            collection = json.loads(exchange_fixtures.COLLECTION.read_text())
            expected_sources, expected_types = set(), set()
            networks = Counter()

            def walk(items, route=()):
                for item in items:
                    path = route + (item["name"],)
                    if "item" in item:
                        walk(item["item"], path)
                    elif len(path) >= 4 and path[1:3] == ("HyperCore HTTP", "Exchange - signed"):
                        self.assertIn(path[0], {"Mainnet", "Testnet"})
                        expected_sources.add(exchange_fixtures.POSTMAN_SOURCE + "#" + "/".join(path))
                        found = re.search(r'"type"\s*:\s*"([^"]+)"', item["request"]["body"]["raw"])
                        self.assertIsNotNone(found, path)
                        expected_types.add(found.group(1))
                        networks[path[0]] += 1

            walk(collection["item"])
            self.assertEqual(networks, {"Mainnet": 97, "Testnet": 113})
            self.assertTrue(expected_sources <= sources)
            self.assertEqual(expected_types, requests.keys())
            self.assertEqual(len(expected_types), 63)
            self.assertEqual(len([c for c in records if c["kind"] == "documented_response"]), 11)
            self.check_nested_branches(requests)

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

    def check_nested_branches(self, requests):
        required = {
            "CSignerAction": {"jailSelf", "unjailSelf"},
            "CValidatorAction": {"register", "changeProfile", "unregister"},
            "userOutcome": {"splitOutcome", "mergeOutcome", "mergeQuestion", "negateOutcome"},
            "activateOutcomeDeployer": {"activate", "deactivate", "isDeactivate.true", "isDeactivate.false"},
            "outcomeDeploy": {"registerStandaloneOutcomeFromTemplate", "registerQuestionFromTemplate",
                              "registerAndAssociateNamedOutcomeFromTemplate", "settleOutcome",
                              "settleQuestion2", "setSubDeployers"},
            "spotDeploy": {"registerToken2", "userGenesis", "genesis", "registerSpot",
                           "registerHyperliquidity", "setDeployerTradingFeeShare", "enableQuoteToken",
                           "disableQuoteToken", "enableAlignedQuoteToken", "disableAlignedQuoteToken",
                           "setTokenAnnotation", "setDeployerLabel", "enableFreezePrivilege",
                           "revokeFreezePrivilege", "freezeUser", "requestEvmContract",
                           "outcome.registerStandaloneOutcomeFromTemplate", "outcome.registerQuestionFromTemplate",
                           "outcome.settleOutcome", "outcome.settleQuestion2"},
            "perpDeploy": {"registerAsset2", "registerAsset", "setOracle", "setFundingMultipliers",
                           "setFundingInterestRates", "setFundingClamps", "haltTrading", "insertMarginTable",
                           "setMarginTableIds", "setFeeRecipient", "setOpenInterestCaps", "setSubDeployers",
                           "setMarginModes", "setDeployerFees", "setPerpAnnotation", "disableDex", "setFeeScale",
                           "setGrowthModes", "star.proxy.modifyApproval", "star.proxy.modifyBackstopLiquidatorApproval",
                           "star.proxy.setReduceOnly", "star.proxy.cancel", "star.proxy.cancelAll",
                           "star.proxy.order", "star.proxy.sendAsset", "star.setOracle"},
            "borrowLend": {"supply", "withdraw", "repay", "borrow"},
            "finalizeEvmContract": {"create", "firstStorageSlot", "customStorageSlot"},
            "trailingStop": {"pct", "px"},
        }
        def actual_operation(action):
            kind = action["type"]
            if kind == "activateOutcomeDeployer" and "isDeactivate" in action:
                return "isDeactivate." + str(action["isDeactivate"]).lower()
            if kind in {"CSignerAction", "CValidatorAction", "userOutcome", "activateOutcomeDeployer", "spotDeploy", "perpDeploy"}:
                branch, = (key for key in action if key != "type")
                if branch == "outcome":
                    return "outcome." + next(iter(action[branch]))
                if branch == "star":
                    operation = action[branch]["operation"]
                    nested = next(iter(operation))
                    if nested == "proxy":
                        return "star.proxy." + next(iter(operation[nested][1]))
                    return "star." + nested
                return branch
            if kind == "outcomeDeploy":
                return next(iter(action["operation"]))
            if kind == "finalizeEvmContract":
                value = action["input"]
                return next(iter(value)) if isinstance(value, dict) else value
            if kind == "trailingStop":
                return next(iter(action["retracement"]))
            return action["operation"]

        for kind, expected in required.items():
            with self.subTest(action=kind):
                found = {actual_operation(action) for _, action in requests[kind]}
                self.assertTrue(expected <= found, expected - found)
                for case, action in requests[kind]:
                    self.assertEqual(case["operation"], actual_operation(action))
        orders = [a for _, a in requests["order"]]
        self.assertEqual({a["orders"][0]["t"]["limit"]["tif"] for a in orders
                          if "limit" in a["orders"][0]["t"]}, {"Gtc", "Ioc", "Alo", "FrontendMarket"})
        self.assertEqual({a["orders"][0]["t"]["trigger"]["tpsl"] for a in orders
                          if "trigger" in a["orders"][0]["t"]}, {"tp", "sl"})
        self.assertTrue(any(isinstance(a["grouping"], dict) for a in orders))
        self.assertEqual({a["grouping"] for a in orders if isinstance(a["grouping"], str)},
                         {"na", "normalTpsl", "positionTpsl"})
        for kind, field, values in (
            ("authorizeAqav2Role", "role", {"technical", "treasury"}),
            ("userSetAbstraction", "abstraction", {"disabled", "unifiedAccount", "portfolioMargin"}),
            ("agentSetAbstraction", "abstraction", {"i", "u", "p"}),
            ("sendToEvmWithData", "addressEncoding", {"hex", "base58"}),
        ):
            self.assertEqual({action[field] for _, action in requests[kind]}, values)
        self.assertIn("null", {action["signers"] for _, action in requests["convertToMultiSigUser"]})
        self.assertTrue(any("subaccount:" in action["amount"] for _, action in requests["usdClassTransfer"]))
        for kind in ("cancel", "cancelByCloid"):
            self.assertTrue(any(action.get("f") is True for _, action in requests[kind]))
        for kind in ("modify", "batchModify"):
            shapes = set()
            for _, action in requests[kind]:
                order = action["order"] if kind == "modify" else action["modifies"][0]["order"]
                shapes.update(order["t"])
            self.assertEqual(shapes, {"limit", "trigger"})
            ids = [action["oid"] if kind == "modify" else action["modifies"][0]["oid"]
                   for _, action in requests[kind]]
            self.assertTrue(any(isinstance(value, int) for value in ids))
            self.assertTrue(any(isinstance(value, str) and value.startswith("0x") for value in ids))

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
