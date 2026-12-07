//! Module **intake** — issue GitHub → **spec** (preuve : `utpalsinghdev/
//! tiny-software-factory`, « GitHub issues go in and merged sweaters come out »).
//!
//! L'intake est la porte d'entrée *humaine* du système : une issue écrite par
//! un utilisateur (ou un agent) devient une **spec structurée** que le kernel
//! peut exécuter. C'est le contraire du sweep : ici, l'intention est déjà
//! explicite, il faut la *normaliser*, pas la découvrir.
//!
//! La normalisation est volontairement stricte :
//! - la commande (`/bug`, `/feature`…) est **obligatoire** — une issue sans
//!   commande est renvoyée à l'expéditeur avec un motif (pas de devinette) ;
//! - les critères d'acceptation sont extraits des sections markdown
//!   (`## Critères`, `- [ ] …`) ;
//! - une clé `spec:<id>` est dérivée des **critères**, pas de l'horloge : deux
//!   issues identiques donnent la même spec (idempotence).

use serde::{Deserialize, Serialize};

use crate::rank::{truncate, TicketKind};

/// Une issue telle qu'elle arrive (plateforme + champs bruts).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub labels: Vec<String>,
    pub author: String,
}

impl Issue {
    pub fn new(number: u64, title: &str, body: &str) -> Self {
        Issue { number, title: title.into(), body: body.into(), labels: Vec::new(), author: "anonyme".into() }
    }
}

/// Spec normalisée, prête pour le kernel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spec {
    /// `spec:<8 hex>` — hash des critères + titre normalisé.
    pub id: String,
    pub source_issue: u64,
    pub kind: TicketKind,
    pub title: String,
    /// Enoncé nettoyé (sans la section critères).
    pub statement: String,
    /// Critères d'acceptation (au moins un — sinon `intake` refuse).
    pub criteria: Vec<String>,
    /// Périmètre explicite (« ne fait pas »), extrait si présent.
    pub out_of_scope: Vec<String>,
}

/// Refus d'intake (motivé).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntakeError {
    /// Pas de commande en tête de l'issue.
    MissingCommand { issue: u64 },
    /// Commande présente mais inconnue.
    UnknownCommand { issue: u64, command: String },
    /// Aucun critère d'acceptation trouvé.
    NoCriteria { issue: u64 },
    /// Titre vide.
    EmptyTitle { issue: u64 },
}

impl std::fmt::Display for IntakeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntakeError::MissingCommand { issue } => {
                write!(f, "issue #{issue} : commande manquante (/bug, /feature, /chore, /research)")
            }
            IntakeError::UnknownCommand { issue, command } => {
                write!(f, "issue #{issue} : commande inconnue `{command}`")
            }
            IntakeError::NoCriteria { issue } => {
                write!(f, "issue #{issue} : aucun critère d'acceptation")
            }
            IntakeError::EmptyTitle { issue } => write!(f, "issue #{issue} : titre vide"),
        }
    }
}

impl std::error::Error for IntakeError {}

/// L'intake.
#[derive(Debug, Clone, Default)]
pub struct Intake {
    /// Specs déjà produites (idempotence par id).
    pub specs: Vec<Spec>,
}

impl Intake {
    pub fn new() -> Self {
        Intake::default()
    }

    /// Convertit une issue en spec (ou refuse, avec motif).
    pub fn ingest(&mut self, issue: &Issue) -> Result<Spec, IntakeError> {
        if issue.title.trim().is_empty() {
            return Err(IntakeError::EmptyTitle { issue: issue.number });
        }

        // 1. Commande : en tête du corps, sinon en tête du titre.
        let command_text = issue
            .body
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("");
        let kind = match TicketKind::from_command(command_text) {
            Some(k) => k,
            None => match TicketKind::from_command(&issue.title) {
                Some(k) => k,
                None => {
                    let first = command_text.split_whitespace().next().unwrap_or("");
                    if first.starts_with('/') {
                        return Err(IntakeError::UnknownCommand {
                            issue: issue.number,
                            command: first.into(),
                        });
                    }
                    return Err(IntakeError::MissingCommand { issue: issue.number });
                }
            },
        };

        // 2. Critères : sections markdown + cases à cocher.
        let criteria = extract_criteria(&issue.body);
        if criteria.is_empty() {
            return Err(IntakeError::NoCriteria { issue: issue.number });
        }

        // 3. Périmètre exclu.
        let out_of_scope = extract_section(&issue.body, &["hors périmètre", "out of scope", "non objectif"]);

        // 4. Titre nettoyé : sans la commande.
        let title = strip_command(&issue.title, kind);
        let statement = strip_criteria_sections(&issue.body);

        // 5. Id déterministe sur (commande, titre, critères).
        let mut basis = format!("{}|{}", kind.as_str(), title.trim().to_ascii_lowercase());
        for c in &criteria {
            basis.push('|');
            basis.push_str(c.trim());
        }
        let id = format!("spec:{}", short_hash(&basis));

        let spec = Spec {
            id,
            source_issue: issue.number,
            kind,
            title,
            statement,
            criteria,
            out_of_scope,
        };

        // Idempotence : une spec de même id n'est ajoutée qu'une fois, mais on
        // rend toujours la spec (l'appelant peut la rejouer).
        if !self.specs.iter().any(|s| s.id == spec.id) {
            self.specs.push(spec.clone());
        }
        Ok(spec)
    }

    /// Nombre de specs distinctes produites.
    pub fn len(&self) -> usize {
        self.specs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }
}

/// Extrait les critères d'acceptation d'un corps markdown.
///
/// Sources reconnues, dans l'ordre :
/// 1. cases à cocher `- [ ] …` / `- [x] …` ;
/// 2. items de liste (`- …`, `* …`, `1. …`) **sous** une section « critères /
///    acceptance / expected » ;
/// 3. à défaut, la section « critères » en texte libre (une ligne = un critère).
pub fn extract_criteria(body: &str) -> Vec<String> {
    let mut criteria = Vec::new();
    let mut in_section = false;

    for raw in body.lines() {
        let line = raw.trim();
        let lower = line.to_ascii_lowercase();

        if lower.starts_with('#') {
            in_section = lower.contains("critère")
                || lower.contains("critere")
                || lower.contains("acceptance")
                || lower.contains("expected")
                || lower.contains("attendu");
            continue;
        }

        if let Some(rest) = line.strip_prefix("- [ ]").or_else(|| line.strip_prefix("- [x]")) {
            let item = rest.trim();
            if !item.is_empty() {
                criteria.push(item.to_string());
            }
            continue;
        }

        if in_section {
            if let Some(item) = list_item(line) {
                criteria.push(item.to_string());
            }
        }
    }

    if criteria.is_empty() {
        // Repli : la section critères en prose, une phrase par ligne.
        let section = extract_section(body, &["critères", "criteres", "acceptance", "attendu"]);
        for line in section {
            if line.chars().count() >= 8 {
                criteria.push(line);
            }
        }
    }

    criteria
}

/// Contenu d'une section markdown dont le titre contient un des mots-clés.
fn extract_section(body: &str, keys: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut active = false;
    for raw in body.lines() {
        let line = raw.trim();
        let lower = line.to_ascii_lowercase();
        if lower.starts_with('#') {
            active = keys.iter().any(|k| lower.contains(k));
            continue;
        }
        if active && !line.is_empty() {
            let item = list_item(line).unwrap_or(line);
            if !item.is_empty() {
                out.push(item.to_string());
            }
        }
    }
    out
}

/// Retire une puce ou un numéro de liste.
fn list_item(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some(rest.trim());
    }
    // `1. …`, `2) …`
    let digits: usize = line.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(r) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(r.trim());
        }
    }
    None
}

/// Retire la commande en tête de titre (si présente).
fn strip_command(title: &str, kind: TicketKind) -> String {
    let t = title.trim();
    let commands = [kind.command(), "/feat".into(), "/fix".into(), "/cleanup".into(), "/spec".into()];
    for cmd in &commands {
        if let Some(rest) = t.strip_prefix(cmd.as_str()) {
            let cleaned = rest.trim_start_matches([':', ' ', '-', '—']).trim();
            if !cleaned.is_empty() {
                return cleaned.to_string();
            }
        }
    }
    t.to_string()
}

/// Enoncé sans les sections de critères (évite la duplication dans la spec).
fn strip_criteria_sections(body: &str) -> String {
    let mut out = Vec::new();
    let mut skipping = false;
    for raw in body.lines() {
        let line = raw.trim();
        let lower = line.to_ascii_lowercase();
        if lower.starts_with('#') {
            skipping = lower.contains("critère")
                || lower.contains("critere")
                || lower.contains("acceptance")
                || lower.contains("attendu");
            if skipping {
                continue;
            }
        }
        if skipping {
            continue;
        }
        out.push(line.to_string());
    }
    truncate(out.join("\n").trim(), 1200)
}

/// 8 premiers hex du SHA-256.
pub fn short_hash(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    let digest = h.finalize();
    digest.iter().take(4).map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "/bug l'export CSV est vide\n\
\n\
Quand on exporte plus de 10 lignes, le fichier fait 0 octet.\n\
\n\
## Critères d'acceptation\n\
- [ ] l'export de 100 lignes produit 100 lignes\n\
- [ ] un export vide affiche une erreur claire\n\
\n\
## Hors périmètre\n\
- le format XLSX\n";

    #[test]
    fn issue_bug_devient_spec_structurée() {
        let mut intake = Intake::new();
        let issue = Issue::new(42, "Export CSV cassé", BODY);
        let spec = intake.ingest(&issue).unwrap();
        assert_eq!(spec.kind, TicketKind::Bug);
        assert_eq!(spec.source_issue, 42);
        assert_eq!(spec.criteria.len(), 2);
        assert!(spec.criteria[0].contains("100 lignes"));
        assert_eq!(spec.out_of_scope, vec!["le format XLSX".to_string()]);
        assert!(spec.id.starts_with("spec:"));
        assert_eq!(spec.id.len(), 13);
        // L'énoncé ne contient plus les critères.
        assert!(spec.statement.contains("0 octet"));
        assert!(!spec.statement.contains("100 lignes"));
        assert_eq!(intake.len(), 1);
    }

    #[test]
    fn commande_obligatoire() {
        let mut intake = Intake::new();
        let issue = Issue::new(1, "un truc", "pas de commande ici\n\n- [ ] un critère");
        assert_eq!(intake.ingest(&issue), Err(IntakeError::MissingCommand { issue: 1 }));
    }

    #[test]
    fn commande_inconnue_signalee() {
        let mut intake = Intake::new();
        let issue = Issue::new(2, "titre", "/deploy en prod\n- [ ] ok");
        assert_eq!(
            intake.ingest(&issue),
            Err(IntakeError::UnknownCommand { issue: 2, command: "/deploy".into() })
        );
    }

    #[test]
    fn sans_critere_renvoye_a_l_expediteur() {
        let mut intake = Intake::new();
        let issue = Issue::new(3, "titre", "/feature ajouter un mode nuit\n\njuste une idée");
        assert_eq!(intake.ingest(&issue), Err(IntakeError::NoCriteria { issue: 3 }));
    }

    #[test]
    fn titre_vide_refuse() {
        let mut intake = Intake::new();
        let mut issue = Issue::new(4, "  ", "/bug x\n- [ ] y");
        issue.body = "/bug x\n- [ ] y".into();
        assert_eq!(intake.ingest(&issue), Err(IntakeError::EmptyTitle { issue: 4 }));
    }

    #[test]
    fn commande_dans_le_titre_acceptee() {
        let mut intake = Intake::new();
        let issue = Issue::new(5, "/chore bump serde", "mise à jour des dépendances\n\n- [ ] cargo test passe");
        let spec = intake.ingest(&issue).unwrap();
        assert_eq!(spec.kind, TicketKind::Chore);
        assert_eq!(spec.title, "bump serde");
    }

    #[test]
    fn criteres_en_section_de_prose_sans_cases() {
        let body = "/feature mode nuit\n\n## Acceptance\n* l'écran passe en sombre après 20 h\n* le réglage est persistant\n";
        let mut intake = Intake::new();
        let spec = intake.ingest(&Issue::new(6, "mode nuit", body)).unwrap();
        assert_eq!(spec.criteria.len(), 2);
        assert!(spec.criteria[0].contains("sombre"));
    }

    #[test]
    fn idempotence_deux_issues_identiques_meme_spec() {
        let mut intake = Intake::new();
        let a = Issue::new(10, "Export CSV cassé", BODY);
        let mut b = Issue::new(11, "Export CSV cassé", BODY);
        b.author = "autre".into();
        let sa = intake.ingest(&a).unwrap();
        let sb = intake.ingest(&b).unwrap();
        assert_eq!(sa.id, sb.id);
        assert_eq!(intake.len(), 1, "deux issues identiques ne font qu'une spec");
    }

    #[test]
    fn criteres_differents_specs_differentes() {
        let mut intake = Intake::new();
        let a = Issue::new(1, "t", "/bug x\n- [ ] critère A");
        let b = Issue::new(2, "t", "/bug x\n- [ ] critère B");
        let sa = intake.ingest(&a).unwrap();
        let sb = intake.ingest(&b).unwrap();
        assert_ne!(sa.id, sb.id);
        assert_eq!(intake.len(), 2);
    }

    #[test]
    fn motif_d_erreur_lisible() {
        let e = IntakeError::MissingCommand { issue: 7 };
        assert!(e.to_string().contains("#7"));
        assert!(e.to_string().contains("/bug"));
    }

    #[test]
    fn cases_cochees_et_listes_numerotees() {
        let body = "/feature x\n\n## Expected behaviour\n1. première chose attendue\n2. seconde chose attendue\n- [x] déjà fait\n";
        let crit = extract_criteria(body);
        assert_eq!(crit.len(), 3);
        assert_eq!(crit[0], "première chose attendue");
    }
}
