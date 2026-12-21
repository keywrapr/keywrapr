/**
 * Démo minimale : boot → init Keywrapr → seal/unseal en mémoire (pas de Mongo).
 * Lance avec KEYWRAPR_MASTER_SECRET défini (≥ 32 caractères).
 */
import { initFromEnv, seal, unseal } from "@keywrapr/shield/shield.mjs";

initFromEnv();

const aad = "example:blank-client|field:demo";
const token = process.env.DEMO_TOKEN ?? "replace-me-in-prod";
const stored = seal(token, aad);
const recovered = unseal(stored, aad).toString("utf8");

console.log(JSON.stringify({ storedPrefix: stored.slice(0, 10), ok: recovered === token }));