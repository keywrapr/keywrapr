import { init, seal, unseal } from "@keywrapr/shield/shield.mjs";
import assert from "node:assert/strict";

init(Buffer.alloc(32, 1));
const aad = "test:blank-client";
const enc = seal("hello", aad);
assert.ok(enc.startsWith("pqc1."));
assert.equal(unseal(enc, aad).toString("utf8"), "hello");
console.log("blank-client roundtrip ok");