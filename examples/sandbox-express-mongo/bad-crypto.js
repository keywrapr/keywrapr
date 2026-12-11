const crypto = require("node:crypto");

// RAND-001 + contexte token
function issueSessionToken() {
  return Math.random().toString(36) + Math.random();
}

// CRYPTO-010
function deriveKey(password) {
  return crypto.scryptSync(password, "static-salt-v1", 32);
}

// CRYPTO-002
function legacyEncrypt(buf) {
  const cipher = crypto.createCipher("aes-256-cbc", "password");
  return Buffer.concat([cipher.update(buf), cipher.final()]);
}

// TIMING-001
function checkApiToken(got, expected) {
  return got === expected;
}

// ENV-001
const master = "dev-only-social-token-secret";

module.exports = { issueSessionToken, deriveKey, legacyEncrypt, checkApiToken, master };