import {
  init,
  seal,
  unseal,
  sealPqc2,
  unsealPqc2,
  unsealAuto,
  isInitialized,
} from "../shield.mjs";
import assert from "node:assert/strict";

const secret = Buffer.alloc(32, 0x42);
init(secret);
assert.equal(isInitialized(), true);

const aad = "example:blank-client|field:demo";
const enc = seal("token-demo", aad);
assert.ok(enc.startsWith("pqc1."));
const out = unseal(enc, aad);
assert.equal(out.toString("utf8"), "token-demo");

const enc2 = sealPqc2("pq-token", aad);
assert.ok(enc2.startsWith("pqc2."));
assert.equal(unsealPqc2(enc2, aad).toString("utf8"), "pq-token");
assert.equal(unsealAuto(enc2, aad).toString("utf8"), "pq-token");

console.log("shield_smoke: ok");