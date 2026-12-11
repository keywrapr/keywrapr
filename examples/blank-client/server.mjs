/**
 * Démo minimale : boot → init Zynx → seal/unseal en mémoire (pas de Mongo).
 * Lance avec ZYNX_MASTER_SECRET défini (≥ 32 caractères).
 */
import { initFromEnv, seal, unseal } from "@zynx/shield/shield.mjs";

initFromEnv();

const aad = "example:blank-client|field:demo";
const token = process.env.DEMO_TOKEN ?? "replace-me-in-prod";
const stored = seal(token, aad);
const recovered = unseal(stored, aad).toString("utf8");

console.log(JSON.stringify({ storedPrefix: stored.slice(0, 10), ok: recovered === token }));