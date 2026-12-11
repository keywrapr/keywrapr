import { init, seal, unseal, isInitialized } from "../shield.mjs";
import assert from "node:assert/strict";

const secret = Buffer.alloc(32, 0x42);
init(secret);
assert.equal(isInitialized(), true);

const aad = "example:blank-client|field:demo";
const enc = seal("token-demo", aad);
assert.ok(enc.startsWith("pqc1."));
const out = unseal(enc, aad);
assert.equal(out.toString("utf8"), "token-demo");

console.log("shield_smoke: ok");