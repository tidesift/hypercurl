"""Generate offline, unsigned HyperCore exchange examples.

The request corpus comes from the tracked Postman collection, with fixed example
values instead of Postman variables and with every signature removed. SDK-schema
supplements cover branches absent from that collection. These examples describe
wire shapes; they are not authenticated requests or evidence of an execution.
Response examples are copied from the linked documentation, not live captures.
Networks identify the intended example context, not a successful execution.
The official contract index supplies documentation references, not runtime proof.
"""

import copy
import json
from pathlib import Path
import re

COLLECTION = Path(__file__).resolve().parent.parent / "postman/hypercurl.postman_collection.json"
POSTMAN_SOURCE = "postman/hypercurl.postman_collection.json"
OFFICIAL_CONTRACT = Path(__file__).resolve().parent.parent / "tests/fixtures/official_contract.json"
SDK_SOURCE = ("https://github.com/nktkas/hyperliquid/blob/"
              "db80d598f6e4672edc090fe69994ecec97ebc980/src/api/exchange/_methods/")
DOCS = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/exchange-endpoint"

# Deliberately fixed, public example values; never read a Postman environment or
# credentials. The dummy signature components are removed before files are written.
_ADDRESS = "0x" + "0" * 40
_DESTINATION = "0x" + "0" * 39 + "1"
_TOKEN = "0x" + "0" * 32
_VALUES = {
    "HcAsset": "0", "HcOid": "1", "HcTwapId": "1", "HcTokenIndex": "0",
    "HcOutcomeId": "7", "HcNonce": "0", "HcSigV": "27",
    "HcSigR": "0x" + "0" * 64, "HcSigS": "0x" + "0" * 64,
    "HcUser": _ADDRESS, "HcDestination": _DESTINATION, "HcBuilder": _ADDRESS,
    "HcVault": _ADDRESS, "HcCloid": "0x" + "0" * 32, "HcBuilderDex": "xyz",
    "HcBuilderCoin": "xyz:EXAMPLE", "HcVenue": "ab",
    "HcSpotToken": "EXAMPLE:" + _TOKEN,
}
_VARIABLE = re.compile(r"\{\{([^{}]+)\}\}")


def _substitute(raw, network):
    def replacement(match):
        name = match.group(1)
        if not name.startswith(network):
            raise ValueError(f"unexpected Postman variable {name!r}")
        suffix = name[len(network):]
        if suffix == "HcChain":
            return network.capitalize()
        if suffix == "HcSigChainId":
            return "0xa4b1" if network == "mainnet" else "0x66eee"
        if suffix not in _VALUES:
            raise ValueError(f"unmapped Postman variable {name!r}")
        return _VALUES[suffix]

    return _VARIABLE.sub(replacement, raw)


def _slug(value):
    return re.sub(r"[^a-z0-9]+", "_", value.lower()).strip("_")


def _operation(action):
    kind = action["type"]
    if kind in {"spotDeploy", "perpDeploy", "userOutcome", "CSignerAction",
                "CValidatorAction", "activateOutcomeDeployer"}:
        branch, = (key for key in action if key != "type")
        if branch == "outcome":
            return "outcome." + next(iter(action[branch]))
        if branch == "star":
            operation = action[branch]["operation"]
            branch = next(iter(operation))
            if branch == "proxy":
                return "star.proxy." + next(iter(operation[branch][1]))
            return "star." + branch
        return branch
    if kind == "outcomeDeploy":
        return next(iter(action["operation"]))
    if kind == "order":
        return next(iter(action["orders"][0]["t"]))
    if kind == "trailingStop":
        return next(iter(action["retracement"]))
    if kind == "borrowLend":
        return action["operation"]
    if kind == "finalizeEvmContract":
        value = action["input"]
        return next(iter(value)) if isinstance(value, dict) else value
    return kind


def _postman_cases():
    collection = json.loads(COLLECTION.read_text(encoding="utf-8"))
    cases = []

    def walk(items, path):
        for item in items:
            route = path + [item["name"]]
            if "item" in item:
                walk(item["item"], route)
                continue
            if (len(route) < 4 or route[0] not in ("Mainnet", "Testnet")
                    or route[1:3] != ["HyperCore HTTP", "Exchange - signed"]):
                continue
            network = route[0].lower()
            body = json.loads(_substitute(item["request"]["body"]["raw"], network))
            # The only signature array occurs in the multisig action. Keep its
            # structural field empty to make clear that it is not signed.
            del body["signature"]
            action = body["action"]
            if action["type"] == "multiSig":
                action["signatures"] = []
            # These flags must be omitted when false according to the API docs.
            if action["type"] in {"cancel", "cancelByCloid"} and action.get("f") is False:
                del action["f"]
            if action["type"] in {"modify", "batchModify"} and action.get("a") is False:
                del action["a"]
            if action["type"] == "reserveRequestWeight" and action.get("destination") is None:
                del action["destination"]
            if (action["type"] == "spotDeploy"
                    and isinstance(action.get("genesis"), dict)
                    and action["genesis"].get("noHyperliquidity") is False):
                del action["genesis"]["noHyperliquidity"]
            case_id = "_".join([network, *(_slug(part) for part in route[3:])])
            cases.append(({
                "id": case_id, "kind": "exchange", "action": action["type"],
                "operation": _operation(action),
                "source": POSTMAN_SOURCE + "#" + "/".join(route),
                "network": network, "mode": "unsigned-offline", "evidence": "postman-derived",
                "support": "not-executed",
                "note": "Postman network group only; fixed example variables; signatures and false fast/always-place flags removed.",
            }, body))

    walk(collection["item"], [])
    return cases


def _supplements(postman):
    """Illustrative missing SDK/documented wire branches, not network captures."""
    cases = []

    def add(case_id, action, operation, source, network=None):
        network = network or action.get("hyperliquidChain", "unspecified").lower()
        note = "Illustrative unsigned values; schema example, not a network capture."
        if case_id.startswith("spot_outcome_") or case_id.startswith("outcome_deployer_legacy_"):
            note += " Older SDK form; current HIP-4 documentation describes a different action format."
        cases.append(({
            "id": "supplement_" + case_id, "kind": "exchange",
            "action": action["type"], "operation": operation, "source": source,
            "network": network, "mode": "unsigned-offline",
            "evidence": "official-documentation" if source.startswith("https://hyperliquid.gitbook.io/") else "community-sdk-advisory",
            "support": "not-executed", "note": note,
        }, {"action": action, "nonce": 0}))

    def sdk(method):
        return SDK_SOURCE + method + ".ts"

    def base(name):
        return copy.deepcopy(next(body["action"] for meta, body in postman
                                  if meta["id"] == "mainnet_" + name))

    evm_docs = ("https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/hyperevm/"
                "hypercore-less-than-greater-than-hyperevm-transfers#linking-core-and-evm-spot-assets")
    official_example = ("https://github.com/hyperliquid-dex/hyperliquid-python-sdk/blob/"
                        "4e436273ab1bec32ca9cd78918f203daaf4fc0a5/examples/evm_erc20.py")
    add("documented_spot_request_evm_contract", {
        "type": "spotDeploy", "requestEvmContract": {
            "token": 0, "address": _DESTINATION, "evmExtraWeiDecimals": 13,
        },
    }, "requestEvmContract", evm_docs, network="mainnet")
    cases[-1][0]["note"] += (
        " The docs interface spells this field Address, but its parameter comment and the "
        "first-party testnet example use address; this illustration follows that example."
    )
    cases[-1][0]["corroboration"] = [{
        "url": official_example + "#L272-L279", "section": "First-party testnet request example",
    }]
    for operation, value in (("create", {"create": {"nonce": 0}}),
                             ("firstStorageSlot", "firstStorageSlot"),
                             ("customStorageSlot", "customStorageSlot")):
        add("documented_finalize_" + _slug(operation), {
            "type": "finalizeEvmContract", "token": 0, "input": value,
        }, operation, evm_docs, network="mainnet")
        if operation in {"create", "firstStorageSlot"}:
            cases[-1][0]["corroboration"] = [{
                "url": official_example + "#L291-L300", "section": "First-party testnet finalization examples",
            }]
    outcome = {
        "registerStandaloneOutcomeFromTemplate": {
            "id": "example", "keywordToValue": [["target", "100"]],
        },
        "registerQuestionFromTemplate": {
            "questionTemplateInstance": {"id": "question", "keywordToValue": []},
            "namedOutcomeTemplateInstances": [{"id": "choice", "keywordToValue": []}],
        },
        "settleOutcome": {
            "outcome": 7, "settleFraction": "1", "details": "",
            "nameAndDescription": ["example", "description"], "sideNames": ["Yes", "No"],
        },
        "settleQuestion2": {
            "question": 3, "outcomeSettlements": [{
                "outcome": 7, "settleFraction": "1", "details": "",
                "nameAndDescription": ["example", "description"], "sideNames": ["Yes", "No"],
            }], "nameAndDescription": ["question", "description"],
        },
    }
    for branch, value in outcome.items():
        add("spot_outcome_" + _slug(branch),
            {"type": "spotDeploy", "outcome": {branch: value}},
            "outcome." + branch, sdk("spotDeploy"))
    for branch, value in (
        ("setFeeScale", {"dex": "xyz", "scale": "1"}),
        ("setGrowthModes", [["xyz:EXAMPLE", True]]),
    ):
        add("perp_" + _slug(branch), {"type": "perpDeploy", branch: value}, branch, sdk("perpDeploy"))

    # Older SDK schema; current documentation uses activate/deactivate variants.
    for value in (False, True):
        add("outcome_deployer_legacy_" + str(value).lower(),
            {"type": "activateOutcomeDeployer", "isDeactivate": value},
            "isDeactivate." + str(value).lower(), sdk("activateOutcomeDeployer"))
    for action_type, sample in (("cancel", "orders_cancel"), ("cancelByCloid", "orders_cancelbycloid")):
        action = base(sample)
        action["f"] = True
        add(_slug(action_type) + "_fast", action, "fast", sdk(action_type))
    for method in ("modify", "batchModify"):
        action = base("orders_" + method.lower())
        if method == "modify":
            action["oid"] = "0x" + "1" * 32
        else:
            action["modifies"][0]["oid"] = "0x" + "1" * 32
        add(_slug(method) + "_cloid", action, "cloid", sdk(method))
    for value in ("withdraw", "repay", "borrow"):
        action = base("sdk_and_multisig_borrowlend")
        action["operation"] = value
        add("borrow_lend_" + value, action, value, sdk("borrowLend"))
    for kind, key, values in (
        ("account_settings_authorizeaqav2role", "role", ("treasury",)),
        ("account_settings_usersetabstraction", "abstraction", ("disabled", "portfolioMargin")),
        ("account_settings_agentsetabstraction", "abstraction", ("i", "p")),
    ):
        for value in values:
            action = base(kind)
            action[key] = value
            add(_slug(action["type"]) + "_" + _slug(value), action, value, sdk(action["type"]))
    action = base("sdk_and_multisig_converttomultisiguser")
    action["signers"] = "null"
    add("convert_to_single_sig", action, "singleSig", sdk("convertToMultiSigUser"))
    action = base("transfers_usdclasstransfer")
    action["amount"] = "1 subaccount:" + _DESTINATION
    add("usd_class_transfer_subaccount", action, "subaccount", sdk("usdClassTransfer"))
    action = base("transfers_sendtoevmwithdata")
    action["addressEncoding"] = "base58"
    action["destinationRecipient"] = "11111111111111111111111111111111"
    add("send_to_evm_base58", action, "base58", sdk("sendToEvmWithData"))
    for branch, value in (("pct", "1%"), ("px", "1")):
        action = base("orders_trailingstop")
        action["retracement"] = {branch: value}
        add("documented_trailing_stop_" + branch, action, branch,
            DOCS + "#place-a-trailing-stop-order", network="mainnet")
    for tif in ("Gtc", "Ioc", "Alo"):
        action = base("orders_order")
        action["orders"][0]["t"]["limit"]["tif"] = tif
        add("documented_order_limit_" + _slug(tif), action, "limit",
            DOCS + "#place-an-order", network="mainnet")
    for tpsl in ("sl", "tp"):
        action = base("orders_order_trigger")
        action["orders"][0]["t"]["trigger"]["tpsl"] = tpsl
        action["grouping"] = "positionTpsl" if tpsl == "sl" else "normalTpsl"
        add("documented_order_trigger_" + tpsl, action, "trigger", DOCS + "#place-an-order", network="mainnet")
    for sample, field, values, section in (
        ("account_settings_usersetabstraction", "abstraction", ("disabled", "unifiedAccount", "portfolioMargin"), "set-user-abstraction"),
        ("account_settings_agentsetabstraction", "abstraction", ("i", "u", "p"), "set-user-abstraction-agent"),
        ("account_settings_authorizeaqav2role", "role", ("technical", "treasury"), "authorize-aqav2-role"),
    ):
        for value in values:
            action = base(sample)
            action[field] = value
            add("documented_" + _slug(action["type"]) + "_" + _slug(value), action, action["type"],
                DOCS + "#" + section, network="mainnet")
    for encoding in ("hex", "base58"):
        action = base("transfers_sendtoevmwithdata")
        action["addressEncoding"] = encoding
        if encoding == "base58":
            action["destinationRecipient"] = "11111111111111111111111111111111"
        add("documented_send_to_evm_" + encoding, action, action["type"],
            DOCS + "#send-to-evm-with-data", network="mainnet")
    for branch, section in (("mergeOutcome", "merge-outcome"), ("mergeQuestion", "merge-question")):
        action = base("outcome_trading_" + branch.lower())
        action[branch]["amount"] = None
        add("documented_" + _slug(branch) + "_max", action, branch,
            DOCS + "#" + section, network="mainnet")
    hip3 = "https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/hip-3-deployer-actions-1"
    for mode in ("strictIsolated", "noCross", "normal"):
        action = base("hip_3_deployer_registerasset2")
        action["registerAsset2"]["assetRequest"]["marginMode"] = mode
        add("documented_perp_register_mode_" + _slug(mode), action, "registerAsset2", hip3, network="mainnet")
        action = base("hip_3_deployer_setmarginmodes")
        action["setMarginModes"][0][1] = mode
        add("documented_perp_set_mode_" + _slug(mode), action, "setMarginModes", hip3, network="mainnet")
    action = base("transfers_usdclasstransfer")
    action["amount"] = "1 subaccount:" + _DESTINATION
    add("documented_usd_class_subaccount", action, "usdClassTransfer",
        DOCS + "#transfer-from-spot-account-to-perp-account-and-vice-versa", network="mainnet")
    for method, section in (("modify", "modify-an-order"), ("batchModify", "modify-multiple-orders")):
        action = base("orders_" + method.lower())
        order = action["order"] if method == "modify" else action["modifies"][0]["order"]
        if method == "modify":
            action["oid"] = "0x" + "1" * 32
        else:
            action["modifies"][0]["oid"] = "0x" + "1" * 32
        order["t"] = {"trigger": {"isMarket": True, "triggerPx": "100", "tpsl": "sl"}}
        action["a"] = True
        add("documented_" + _slug(method) + "_cloid_trigger", action, method,
            DOCS + "#" + section, network="mainnet")

    # SDK-only compatibility examples are advisory, not protocol evidence.
    for tif in ("Ioc", "Alo", "FrontendMarket"):
        action = base("orders_order")
        action["orders"][0]["t"]["limit"]["tif"] = tif
        add("order_limit_" + _slug(tif), action, "limit." + tif, sdk("order"))
    action = base("orders_order_trigger")
    action["orders"][0]["t"]["trigger"]["tpsl"] = "tp"
    action["grouping"] = "normalTpsl"
    add("order_trigger_tp", action, "trigger.tp", sdk("order"))
    action = base("orders_order")
    action["orders"][0]["t"]["limit"]["tif"] = "Ioc"
    action["grouping"] = {"p": 100}
    add("order_priority_grouping", action, "grouping.priority", sdk("order"))
    for method in ("modify", "batchModify"):
        action = base("orders_" + method.lower())
        order = action["order"] if method == "modify" else action["modifies"][0]["order"]
        order["t"] = {"trigger": {"isMarket": True, "triggerPx": "100", "tpsl": "sl"}}
        action["a"] = True  # A trigger replacement requires always_place.
        add(_slug(method) + "_trigger", action, "trigger", sdk(method))
    return cases


def _documented_responses():
    # The payloads are transcribed from the linked tabs. The default example
    # uses an equivalent JSON encoding of the documentation's Python literal.
    values = [
        ("order_resting", "order", "resting", "place-an-order",
         {"status": "ok", "response": {"type": "order", "data": {"statuses": [{"resting": {"oid": 77738308}}]}}}),
        ("order_error", "order", "error", "place-an-order",
         {"status": "ok", "response": {"type": "order", "data": {"statuses": [{"error": "Order must have minimum value of $10."}]}}}),
        ("order_filled", "order", "filled", "place-an-order",
         {"status": "ok", "response": {"type": "order", "data": {"statuses": [{"filled": {"totalSz": "0.02", "avgPx": "1891.4", "oid": 77747314}}]}}}),
        ("cancel_success", "cancel", "success", "cancel-order-s",
         {"status": "ok", "response": {"type": "cancel", "data": {"statuses": ["success"]}}}),
        ("cancel_error", "cancel", "error", "cancel-order-s",
         {"status": "ok", "response": {"type": "cancel", "data": {"statuses": [{"error": "Order was never placed, already canceled, or filled."}]}}}),
        ("twap_order_running", "twapOrder", "running", "place-a-twap-order",
         {"status": "ok", "response": {"type": "twapOrder", "data": {"status": {"running": {"twapId": 77738308}}}}}),
        ("twap_order_error", "twapOrder", "error", "place-a-twap-order",
         {"status": "ok", "response": {"type": "twapOrder", "data": {"status": {"error": "Invalid TWAP duration: 1 min(s)"}}}}),
        ("twap_cancel_success", "twapCancel", "success", "cancel-a-twap-order",
         {"status": "ok", "response": {"type": "twapCancel", "data": {"status": "success"}}}),
        ("twap_cancel_error", "twapCancel", "error", "cancel-a-twap-order",
         {"status": "ok", "response": {"type": "twapCancel", "data": {"status": {"error": "TWAP was never placed, already canceled, or filled."}}}}),
        ("trailing_stop_success", "trailingStop", "success", "place-a-trailing-stop-order",
         {"status": "ok", "response": {"type": "trailingStop", "data": {"oid": 77738308}}}),
        ("default_success", "updateLeverage", "default", "update-leverage",
         {"status": "ok", "response": {"type": "default"}}),
    ]
    cases = []
    for case_id, action, operation, section, value in values:
        meta = {"id": "documented_" + case_id, "kind": "documented_response",
                "action": action, "operation": operation, "source": DOCS + "#" + section,
                "network": "documented", "mode": "documented-response",
                "evidence": "documented-response", "support": "not-executed"}
        if case_id == "default_success":
            meta["note"] = "Documentation's single-quoted literal normalized to JSON."
        cases.append((meta, value))
    return cases


def _cases():
    """Classify examples with the official index without treating them as captures."""
    postman = _postman_cases()
    cases = postman + _supplements(postman) + _documented_responses()
    contract = json.loads(OFFICIAL_CONTRACT.read_text(encoding="utf-8"))
    entries = contract["exchange"]
    ids = set()
    for meta, _ in cases:
        case_id = meta["id"]
        if case_id in ids or _slug(case_id) != case_id:
            raise ValueError(f"invalid or duplicate exchange case ID: {case_id!r}")
        ids.add(case_id)
        meta["path"] = f"exchange/{case_id}.json"
        # Community SDK layouts are never official evidence, even where their
        # discriminator matches a documented action.
        meta["official_sources"] = []
        meta["official_network_evidence"] = []
        if meta["kind"] == "exchange" and meta["evidence"] != "community-sdk-advisory":
            for entry in entries:
                if (entry["type"] == meta["action"] and meta["network"] in entry["networks"]
                        and (entry["operation"] is None or entry["operation"] == meta["operation"])):
                    for source in entry["sources"]:
                        if source not in meta["official_sources"]:
                            meta["official_sources"].append(source)
                    network_evidence = entry["network_evidence"]
                    if network_evidence not in meta["official_network_evidence"]:
                        meta["official_network_evidence"].append(network_evidence)
    return sorted(cases, key=lambda pair: pair[0]["id"])


def mainnet_snapshot() -> dict:
    """Return checked-in mainnet-intended examples, excluding SDK-only layouts."""
    cases = [{"metadata": meta, "request": body} for meta, body in _cases()
             if meta["kind"] == "exchange" and meta["network"] == "mainnet"
             and meta["evidence"] != "community-sdk-advisory"]
    return {
        "version": 1,
        "description": ("Unsigned illustrative requests only. Mainnet identifies the example "
                        "context, not successful execution or acceptance. Official sources "
                        "identify documented action/branch scope, not these example values."),
        "cases": cases,
    }


def generate(output_directory: Path) -> list[dict]:
    """Write the exchange corpus below a fresh output directory, returning its index."""
    cases = _cases()
    output = Path(output_directory)
    (output / "exchange").mkdir(parents=True, exist_ok=True)
    index = []
    for meta, value in cases:
        with (output / meta["path"]).open("x", encoding="utf-8") as destination:
            json.dump(value, destination, indent=2, ensure_ascii=False)
            destination.write("\n")
        index.append(meta)
    return index


if __name__ == "__main__":
    # Recreate tests/fixtures/mainnet/exchange_requests.json from the checkout.
    print(json.dumps(mainnet_snapshot(), indent=2, ensure_ascii=False))
