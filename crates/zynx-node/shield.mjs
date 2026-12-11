/**
 * @zynx/shield — API ergonomique au-dessus du binding NAPI.
 */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const require = createRequire(import.meta.url);
const {
  zynxInit,
  zynxInitFromEnv,
  zynxIsInitialized,
  zynxSeal,
  zynxUnseal,
  zynxSealPqc2,
  zynxUnsealPqc2,
  zynxUnsealAuto,
} = require("./index.js");

export {
  zynxInit,
  zynxInitFromEnv,
  zynxIsInitialized,
  zynxSeal,
  zynxUnseal,
  zynxSealPqc2,
  zynxUnsealPqc2,
  zynxUnsealAuto,
};

/** Secret ≥ 32 octets (Buffer ou string UTF-8). */
export function init(masterSecret) {
  const buf =
    typeof masterSecret === "string"
      ? Buffer.from(masterSecret, "utf8")
      : masterSecret;
  zynxInit(buf);
}

export function initFromEnv() {
  zynxInitFromEnv();
}

export function isInitialized() {
  return zynxIsInitialized();
}

export function seal(plaintext, aad) {
  const buf =
    typeof plaintext === "string"
      ? Buffer.from(plaintext, "utf8")
      : plaintext;
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:zynx_aad_required");
  }
  return zynxSeal(buf, aad);
}

export function unseal(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:zynx_aad_required");
  }
  return zynxUnseal(envelope, aad);
}

export function sealPqc2(plaintext, aad) {
  const buf =
    typeof plaintext === "string"
      ? Buffer.from(plaintext, "utf8")
      : plaintext;
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:zynx_aad_required");
  }
  return zynxSealPqc2(buf, aad);
}

export function unsealPqc2(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:zynx_aad_required");
  }
  return zynxUnsealPqc2(envelope, aad);
}

/** `pqc1.` ou `pqc2.` selon le préfixe. */
export function unsealAuto(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:zynx_aad_required");
  }
  return zynxUnsealAuto(envelope, aad);
}

export function agentContract() {
  const dir = dirname(fileURLToPath(import.meta.url));
  return readFileSync(join(dir, "llms.txt"), "utf8");
}