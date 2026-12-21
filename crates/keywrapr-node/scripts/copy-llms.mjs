import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");
const src = join(root, "llms.txt");
const dest = join(dirname(fileURLToPath(import.meta.url)), "..", "llms.txt");
mkdirSync(dirname(dest), { recursive: true });
copyFileSync(src, dest);
console.log("synced llms.txt -> crates/keywrapr-node/llms.txt");