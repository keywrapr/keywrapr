/**
 * @keywrapr/shield — API ergonomique au-dessus du binding NAPI.
 */
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const require = createRequire(import.meta.url);
const {
  keywraprInit,
  keywraprInitFromEnv,
  keywraprIsInitialized,
  keywraprSeal,
  keywraprUnseal,
  keywraprSealPqc2,
  keywraprUnsealPqc2,
  keywraprUnsealAuto,
} = require("./index.js");

export {
  keywraprInit,
  keywraprInitFromEnv,
  keywraprIsInitialized,
  keywraprSeal,
  keywraprUnseal,
  keywraprSealPqc2,
  keywraprUnsealPqc2,
  keywraprUnsealAuto,
};

/** Secret ≥ 32 octets (Buffer ou string UTF-8). */
export function init(masterSecret) {
  const buf =
    typeof masterSecret === "string"
      ? Buffer.from(masterSecret, "utf8")
      : masterSecret;
  keywraprInit(buf);
}

export function initFromEnv() {
  keywraprInitFromEnv();
}

export function isInitialized() {
  return keywraprIsInitialized();
}

export function seal(plaintext, aad) {
  const buf =
    typeof plaintext === "string"
      ? Buffer.from(plaintext, "utf8")
      : plaintext;
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:keywrapr_aad_required");
  }
  return keywraprSeal(buf, aad);
}

export function unseal(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:keywrapr_aad_required");
  }
  return keywraprUnseal(envelope, aad);
}

export function sealPqc2(plaintext, aad) {
  const buf =
    typeof plaintext === "string"
      ? Buffer.from(plaintext, "utf8")
      : plaintext;
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:keywrapr_aad_required");
  }
  return keywraprSealPqc2(buf, aad);
}

export function unsealPqc2(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:keywrapr_aad_required");
  }
  return keywraprUnsealPqc2(envelope, aad);
}

/** `pqc1.` ou `pqc2.` selon le préfixe. */
export function unsealAuto(envelope, aad) {
  if (!aad || typeof aad !== "string") {
    throw new Error("errors:keywrapr_aad_required");
  }
  return keywraprUnsealAuto(envelope, aad);
}

export function agentContract() {
  const dir = dirname(fileURLToPath(import.meta.url));
  return readFileSync(join(dir, "llms.txt"), "utf8");
}