pub struct RuleDoc {
    pub id: &'static str,
    pub severity: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub remediation: &'static str,
}

pub const RULES: &[RuleDoc] = &[
    RuleDoc {
        id: "CRYPTO-001",
        severity: "medium / high",
        title: "Hash faible (MD5/SHA-1)",
        description: "MD5 ou SHA-1 ne conviennent pas aux secrets ni à l’intégrité critique.",
        remediation: "Préférer SHA-256+ ou AEAD ; pour mots de passe : Argon2id/bcrypt.",
    },
    RuleDoc {
        id: "CRYPTO-002",
        severity: "high",
        title: "Mode chiffrement faible",
        description: "ECB, CBC legacy ou createCipher sans authentification.",
        remediation: "AES-GCM ou ChaCha20-Poly1305 via APIs modernes.",
    },
    RuleDoc {
        id: "CRYPTO-003",
        severity: "high",
        title: "RSA dans code applicatif",
        description: "RSA vieillissant pour de nouveaux designs ; risque HNDL long terme.",
        remediation: "Ed25519/X25519 ; hybride ML-KEM pour échange de clés si PQC requis.",
    },
    RuleDoc {
        id: "CRYPTO-010",
        severity: "medium",
        title: "Sel statique en KDF",
        description: "Sel littéral dans scrypt/pbkdf2 affaiblit la dérivation.",
        remediation: "Sel aléatoire par enregistrement + HKDF pour clés de chiffrement.",
    },
    RuleDoc {
        id: "RAND-001",
        severity: "medium / high",
        title: "Math.random pour aléa",
        description: "Math.random() n’est pas cryptographiquement sûr.",
        remediation: "crypto.randomBytes (Node) ou OsRng (Rust).",
    },
    RuleDoc {
        id: "TIMING-001",
        severity: "medium",
        title: "Comparaison non constant-time",
        description: "== sur jetons/MAC peut fuiter par le temps.",
        remediation: "timingSafeEqual ou subtle::ConstantTimeEq.",
    },
    RuleDoc {
        id: "SECRET-001",
        severity: "critical",
        title: "Fichier .env versionné",
        description: "Secrets potentiels dans le dépôt Git.",
        remediation: "Retirer du VCS, .gitignore, fournir .env.example.",
    },
    RuleDoc {
        id: "SCAN-001",
        severity: "info",
        title: "Fichier trop volumineux ignoré",
        description: "Le scanner ne lit pas un fichier source au-delà de 1 Mo.",
        remediation: "Découper le fichier ou l'exclure du dépôt scanné.",
    },
    RuleDoc {
        id: "ENV-001",
        severity: "low",
        title: "Secret de développement faible",
        description: "Motif dev-only ou secret trivial détecté.",
        remediation: "Bloquer en production ; secret ≥ 32 octets aléatoires.",
    },
];

pub fn explain(rule_id: &str) -> Option<&'static RuleDoc> {
    let key = rule_id.trim().to_uppercase();
    RULES.iter().find(|r| r.id.eq_ignore_ascii_case(&key))
}
