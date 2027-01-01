pub struct RuleDoc {
    pub id: &'static str,
    pub severity: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub remediation: &'static str,
    pub deadline: Option<&'static str>,
    pub references: Option<&'static [&'static str]>,
    pub migration: Option<&'static str>,
}

const REF_NIST_2027: &[&str] = &[
    "NSA/NIST/CISA joint advisory, 30 déc. 2026",
    "ANSSI — recommandations migration crypto 2027",
];

pub const RULES: &[RuleDoc] = &[
    RuleDoc {
        id: "CRYPTO-001",
        severity: "medium / high",
        title: "Hash faible (MD5/SHA-1)",
        description: "MD5 ou SHA-1 ne conviennent pas aux secrets ni à l’intégrité critique.",
        remediation: "Préférer SHA-256+ ou AEAD ; pour mots de passe : Argon2id/bcrypt.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "CRYPTO-002",
        severity: "high",
        title: "Mode chiffrement faible",
        description: "ECB, CBC legacy ou createCipher sans authentification.",
        remediation: "AES-GCM ou ChaCha20-Poly1305 via APIs modernes.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "CRYPTO-003",
        severity: "high",
        title: "RSA dans code applicatif",
        description: "RSA vieillissant pour de nouveaux designs ; risque HNDL long terme.",
        remediation: "Préférer ECDH P-384 ou échange hybride ML-KEM (X25519MLKEM768) ; pour signatures, viser ML-DSA ou P-384 — ne pas planifier Ed25519/X25519 seuls comme cible finale post-2027.",
        deadline: None,
        references: None,
        migration: Some(
            "Chiffrement applicatif : migrer vers keywrapr-core / @keywrapr/shield (enveloppe pqc2.).",
        ),
    },
    RuleDoc {
        id: "CRYPTO-010",
        severity: "medium",
        title: "Sel statique en KDF",
        description: "Sel littéral dans scrypt/pbkdf2 affaiblit la dérivation.",
        remediation: "Sel aléatoire par enregistrement + HKDF pour clés de chiffrement.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "RAND-001",
        severity: "medium / high",
        title: "Math.random pour aléa",
        description: "Math.random() n’est pas cryptographiquement sûr.",
        remediation: "crypto.randomBytes (Node) ou OsRng (Rust).",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "TIMING-001",
        severity: "medium",
        title: "Comparaison non constant-time",
        description: "== sur jetons/MAC peut fuiter par le temps.",
        remediation: "timingSafeEqual ou subtle::ConstantTimeEq.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "SECRET-001",
        severity: "critical",
        title: "Fichier .env versionné",
        description: "Secrets potentiels dans le dépôt Git.",
        remediation: "Retirer du VCS, .gitignore, fournir .env.example.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "SCAN-001",
        severity: "info",
        title: "Fichier trop volumineux ignoré",
        description: "Le scanner ne lit pas un fichier source au-delà de 1 Mo.",
        remediation: "Découper le fichier ou l'exclure du dépôt scanné.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "ENV-001",
        severity: "low",
        title: "Secret de développement faible",
        description: "Motif dev-only ou secret trivial détecté.",
        remediation: "Bloquer en production ; secret ≥ 32 octets aléatoires.",
        deadline: None,
        references: None,
        migration: None,
    },
    RuleDoc {
        id: "KW-2027-001",
        severity: "critical",
        title: "DSA (signature)",
        description: "Usage de DSA / ssh-dss. Règle active avec --profile nist-2027 ou cnsa2.",
        remediation: "Retirer DSA ; migrer vers P-384, ML-DSA ou schéma hybride approuvé.",
        deadline: Some("Immédiat — interdit pour nouveaux déploiements"),
        references: Some(REF_NIST_2027),
        migration: None,
    },
    RuleDoc {
        id: "KW-2027-002",
        severity: "critical",
        title: "Groupes IKE 22/23/24",
        description: "Groupes DH modp faibles (IKE 22/23/24) dans config VPN/IPsec.",
        remediation: "Remplacer par ecp384 (groupe 20) ou politiques IKE conformes.",
        deadline: Some("Immédiat"),
        references: Some(REF_NIST_2027),
        migration: None,
    },
    RuleDoc {
        id: "KW-2027-003",
        severity: "critical",
        title: "Crypto à couplages",
        description: "Courbes pairing (bn254, BLS12-381, etc.). Ignorer une ligne avec keywrapr:ignore.",
        remediation: "Éliminer ou encapsuler avec revue crypto spécialisée.",
        deadline: Some("Immédiat"),
        references: Some(REF_NIST_2027),
        migration: None,
    },
    RuleDoc {
        id: "KW-2027-004",
        severity: "high",
        title: "P-256 / prime256v1",
        description: "Courbe NIST P-256 / ES256 / secp256r1.",
        remediation: "Migrer vers P-384 ou KEX hybride PQ avant les échéances CA/NIST.",
        deadline: Some("15 mars 2027 (CA Chrome) / 31 déc. 2027 (NIST)"),
        references: Some(REF_NIST_2027),
        migration: Some(
            "Applicatif : préférer pqc2. via keywrapr-core / @keywrapr/shield pour données sensibles.",
        ),
    },
    RuleDoc {
        id: "KW-2027-005",
        severity: "high",
        title: "Ed25519",
        description: "Clés ou signatures Ed25519 (SSH, Rust, etc.).",
        remediation: "Planifier P-384 / ML-DSA ou hybride PQ d’ici fin 2027.",
        deadline: Some("31 déc. 2027 (NIST)"),
        references: Some(REF_NIST_2027),
        migration: None,
    },
    RuleDoc {
        id: "KW-2027-006",
        severity: "medium",
        title: "X25519 seul",
        description: "X25519 sans ML-KEM hybride dans le fichier (sauf si X25519MLKEM768 ou pqc2. ailleurs dans le fichier).",
        remediation: "Activer X25519MLKEM768 en TLS ou chiffrement applicatif pqc2.",
        deadline: Some("31 déc. 2027 (NIST)"),
        references: Some(REF_NIST_2027),
        migration: Some("Node/Rust : sealPqc2 / unsealAuto (@keywrapr/shield, keywrapr-core)."),
    },
    RuleDoc {
        id: "KW-2027-007",
        severity: "high / info",
        title: "RSA — taille et transition",
        description: "RSA < 3072 (high) ; RSA-3072 / P-384 (info, jalon 2028).",
        remediation: "Augmenter taille de clé ou migrer vers hybride PQ / ML-DSA.",
        deadline: Some("Dépréciation RSA/P-384 : fin 2028"),
        references: Some(REF_NIST_2027),
        migration: None,
    },
];

pub fn explain(rule_id: &str) -> Option<&'static RuleDoc> {
    let key = rule_id.trim().to_uppercase();
    RULES.iter().find(|r| r.id.eq_ignore_ascii_case(&key))
}

pub fn rule_to_json(doc: &RuleDoc) -> serde_json::Value {
    serde_json::json!({
        "id": doc.id,
        "title": doc.title,
        "severity": doc.severity,
        "description": doc.description,
        "remediation": doc.remediation,
        "deadline": doc.deadline,
        "references": doc.references,
        "migration": doc.migration,
    })
}

pub fn format_explain(doc: &RuleDoc) -> String {
    let mut out = format!(
        "# {} — {}\nSeverity: {}\n\n{}\n",
        doc.id, doc.title, doc.severity, doc.description
    );
    if let Some(deadline) = doc.deadline {
        out.push_str(&format!("\nDeadline: {deadline}\n"));
    }
    if let Some(refs) = doc.references {
        out.push_str("\nReferences:\n");
        for r in refs {
            out.push_str(&format!("- {r}\n"));
        }
    }
    if doc.id.starts_with("KW-2027") {
        out.push_str(
            "\nProfiles: actif avec `keywrapr audit --profile nist-2027` ou `--profile cnsa2`.\n",
        );
        out.push_str(
            "Profil `cnsa2` = audit de conformité CNSA 2.0 (distinct de la suite d'enveloppe Enterprise `cnsa2`, non implémentée en OSS).\n",
        );
    }
    out.push_str(&format!("\nRemediation: {}\n", doc.remediation));
    if let Some(migration) = doc.migration {
        out.push_str(&format!("\nMigration: {migration}\n"));
    }
    out
}