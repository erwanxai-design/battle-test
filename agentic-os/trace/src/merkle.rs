//! # Arbre de Merkle append-only (RFC 9162 §2.1)
//!
//! Le journal `trace` est **tamper-evident ligne à ligne** : chaque enveloppe
//! porte le `prev_hash` de la précédente, donc modifier une ligne casse la
//! chaîne. Mais une chaîne de hachage seule ne répond pas à deux questions :
//!
//! 1. **« La ligne #42 est-elle bien dans le journal ? »** sans relire les
//!    10 000 autres lignes (preuve d'inclusion, O(log n)).
//! 2. **« Le journal d'aujourd'hui contient-il vraiment celui d'hier ? »**
//!    — c'est-à-dire : y a-t-il eu **réécriture de l'historique** ?
//!    (preuve de cohérence, O(log n)).
//!
//! C'est exactement ce que fait un *Merkle Tree Hash* de type Certificate
//! Transparency. Ce module implémente **RFC 9162 §2.1** sans dépendance
//! externe : `sha2` est déjà dans `trace`. Le hachage est fait sur des octets
//! binaires (`hash_of` du crate concatène des `&str`, ce qui corromprait un
//! condensat de 32 octets passé en UTF-8).
//!
//! ## Définitions (RFC 9162 §2.1.1)
//!
//! ```text
//! MTH({})       = SHA-256()                       // arbre vide
//! MTH({d[0]})   = SHA-256(0x00 || d[0])           // feuille : préfixe 0x00
//! MTH(D_n)      = SHA-256(0x01 || MTH(D[0:k]) || MTH(D[k:n]))   // nœud : 0x01
//! ```
//!
//! où `k` est **la plus grande puissance de deux strictement inférieure à n**.
//! La séparation de domaine (`0x00` / `0x01`) empêche les attaques par
//! seconde préimage : une feuille ne peut pas se faire passer pour un nœud.
//!
//! **Conséquence importante** : la forme de l'arbre n'est pas « équilibrée au
//! sens classique » — elle est uniquement déterminée par le nombre de feuilles.
//! Deux journaux de même longueur ont donc la même racine, et *seulement*
//! s'ils ont le même contenu.
//!
//! ## Ce que ce module n'est pas
//!
//! Il ne remplace **pas** la chaîne `prev_hash` : les deux sont
//! complémentaires. La chaîne répond « cette ligne n'a pas bougé » ; l'arbre
//! répond « ces N lignes sont exactement celles-ci » et « ce journal est une
//! extension du précédent ». Supprimer une ligne au **milieu** du journal est
//! détecté par les deux ; remplacer tout le journal par une version cohérente
//! de longueur différente est détecté par la preuve de cohérence.

/// Domaine d'une feuille (RFC 9162 §2.1.1) — empêche le confusion nœud/feuille.
const LEAF_PREFIX: u8 = 0x00;

/// Domaine d'un nœud interne (RFC 9162 §2.1.1).
const NODE_PREFIX: u8 = 0x01;

/// Hachage d'une feuille : `H(0x00 || data)`.
///
/// `data` peut être n'importe quel octet ; dans ce crate on y passe la **ligne
/// JSONL exacte** de l'enveloppe, donc la preuve porte sur ce qui est écrit
/// sur disque, pas sur une re-sérialisation.
pub fn leaf_hash(data: &[u8]) -> String {
    hash_prefixed(LEAF_PREFIX, data)
}

/// Hachage d'un nœud interne : `H(0x01 || left || right)`.
///
/// `left` et `right` sont des condensats **hexadécimaux** (64 caractères), mais
/// le RFC 9162 exige de hacher leurs **32 octets binaires**, pas leur écriture
/// ASCII. Les concaténer en texte produirait un arbre auto-cohérent — donc des
/// preuves qui valident entre elles — mais totalement incompatible avec toute
/// autre implémentation. C'est exactement le genre d'erreur qu'un test de
/// vecteurs de référence doit attraper ; il l'a fait.
pub fn node_hash(left: &str, right: &str) -> String {
    let mut buf = Vec::with_capacity(1 + 32 + 32);
    buf.push(NODE_PREFIX);
    buf.extend_from_slice(&hex_to_bytes(left));
    buf.extend_from_slice(&hex_to_bytes(right));
    hash_bytes(&buf)
}

/// Décode un condensat hexadécimal en octets.
///
/// Un condensat invalide ne doit pas produire silencieusement un arbre
/// différent : on panique, car une preuve calculée sur des données corrompues
/// serait pire que pas de preuve du tout.
fn hex_to_bytes(hex: &str) -> Vec<u8> {
    assert!(
        hex.len() % 2 == 0 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
        "condensat hexadécimal invalide : {hex:?}"
    );
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hexadécimal validé"))
        .collect()
}

/// Hachage d'un préfixe arbitraire : `H(prefix || data)`.
fn hash_prefixed(prefix: u8, data: &[u8]) -> String {
    let mut buf = Vec::with_capacity(1 + data.len());
    buf.push(prefix);
    buf.extend_from_slice(data);
    hash_bytes(&buf)
}

/// SHA-256 hexadécimal d'octets bruts (64 caractères minuscules).
///
/// On ne passe **pas** par `hash_of` ici : `hash_of(line, salt)` concatène des
/// `&str` pour la chaîne du journal, alors que le Merkle travaille sur des
/// octets binaires (un condensat de 32 octets passé par un `String` UTF-8
/// serait corrompu).
fn hash_bytes(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

/// Racine d'un arbre vide : `SHA-256()`.
pub fn empty_root() -> String {
    hash_bytes(&[])
}

/// Plus grande puissance de deux **strictement inférieure** à `n`.
///
/// RFC 9162 §2.1.1 : c'est la coupure qui définit récursivement l'arbre.
/// `n >= 2` doit être garanti par l'appelant (pour `n <= 1` la fonction
/// dégénère, mais on ne l'appelle jamais dans ce cas).
fn split_point(n: u64) -> u64 {
    debug_assert!(n >= 2, "split_point(n) n'a de sens que pour n >= 2");
    if n <= 2 {
        1
    } else {
        // Plus haute puissance de deux < n.
        let mut k = 1u64;
        while k << 1 < n {
            k <<= 1;
        }
        k
    }
}

// ---------------------------------------------------------------------------
// Merkle Tree Hash (racine)
// ---------------------------------------------------------------------------

/// Merkle Tree Hash de `leaves` (RFC 9162 §2.1.1).
///
/// `leaves` contient les hachages **de feuilles** (déjà passés par
/// [`leaf_hash`]), pas les données.
pub fn merkle_root(leaves: &[String]) -> String {
    match leaves.len() {
        0 => empty_root(),
        1 => leaves[0].clone(),
        n => {
            let k = split_point(n as u64) as usize;
            node_hash(&merkle_root(&leaves[..k]), &merkle_root(&leaves[k..]))
        }
    }
}

// ---------------------------------------------------------------------------
// Preuve d'inclusion
// ---------------------------------------------------------------------------

/// Preuve d'inclusion d'une feuille (RFC 9162 §2.1.3), indices 0-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InclusionProof {
    /// Index de la feuille dans l'arbre.
    pub leaf_index: usize,
    /// Taille de l'arbre au moment de la preuve.
    pub tree_size: usize,
    /// Nœuds manquants, du bas vers la racine.
    pub audit_path: Vec<String>,
    /// Racine attendue (ce que le producteur de la preuve a calculé).
    pub root_hash: String,
}

/// Construit la preuve d'inclusion de la feuille `m` (RFC 9162 §2.1.3.1).
///
/// Renvoie `None` si `m >= leaves.len()` — une preuve pour une feuille absente
/// ne doit pas être fabriquée silencieusement.
pub fn inclusion_proof(leaves: &[String], m: usize) -> Option<InclusionProof> {
    if m >= leaves.len() {
        return None;
    }
    Some(InclusionProof {
        leaf_index: m,
        tree_size: leaves.len(),
        audit_path: path(m, leaves),
        root_hash: merkle_root(leaves),
    })
}

/// `PATH(m, D_n)` (RFC 9162 §2.1.3.1), feuilles déjà hachées.
fn path(m: usize, leaves: &[String]) -> Vec<String> {
    match leaves.len() {
        0 | 1 => Vec::new(),
        n => {
            let k = split_point(n as u64) as usize;
            if m < k {
                let mut p = path(m, &leaves[..k]);
                // : MTH(D[k:n])
                p.push(merkle_root(&leaves[k..]));
                p
            } else {
                let mut p = path(m - k, &leaves[k..]);
                // : MTH(D[0:k])
                p.push(merkle_root(&leaves[..k]));
                p
            }
        }
    }
}

/// Vérifie une preuve d'inclusion (RFC 9162 §2.1.3.2).
///
/// `leaf` est le hachage de la feuille (`leaf_hash`), `root` la racine
/// annoncée. On ne fait **jamais** confiance au `root_hash` de la preuve :
/// c'est l'appelant qui fournit la racine de référence.
pub fn verify_inclusion(proof: &InclusionProof, leaf: &str, root: &str) -> bool {
    // 1. leaf_index doit être dans l'arbre.
    if proof.leaf_index >= proof.tree_size || proof.tree_size == 0 {
        return false;
    }
    // 2. fn = leaf_index, sn = tree_size - 1.
    let mut fn_ = proof.leaf_index as u64;
    let mut sn = (proof.tree_size - 1) as u64;
    // 3. r = hash de la feuille.
    let mut r = leaf.to_string();

    // 4. pour chaque nœud p du chemin.
    for p in &proof.audit_path {
        if sn == 0 {
            return false;
        }
        // LSB(fn) posé, ou fn == sn : le nœud courant est à droite.
        if fn_ & 1 == 1 || fn_ == sn {
            r = node_hash(p, &r);
            if fn_ & 1 == 0 {
                while fn_ & 1 == 0 && fn_ != 0 {
                    fn_ >>= 1;
                    sn >>= 1;
                }
            }
        } else {
            r = node_hash(&r, p);
        }
        fn_ >>= 1;
        sn >>= 1;
    }

    // 5. sn doit être 0 et r == racine de référence.
    sn == 0 && r == root
}

// ---------------------------------------------------------------------------
// Preuve de cohérence
// ---------------------------------------------------------------------------

/// Preuve que l'arbre de taille `first` est un **préfixe** de celui de taille
/// `second` (RFC 9162 §2.1.4), indices 0-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsistencyProof {
    /// Taille de l'ancien arbre.
    pub first: usize,
    /// Taille du nouvel arbre.
    pub second: usize,
    /// Nœuds intermédiaires.
    pub proof: Vec<String>,
}

/// Construit la preuve de cohérence `PROOF(m, D_n)` (RFC 9162 §2.1.4.1).
///
/// Renvoie `None` si `0 < m > n` n'est pas respecté : `m == n` (rien à prouver)
/// et `m == 0` (l'arbre vide est trivialement préfixe) sont traités par
/// l'appelant comme des cas dégénérés.
pub fn consistency_proof(leaves: &[String], m: usize) -> Option<ConsistencyProof> {
    let n = leaves.len();
    if m == 0 || m > n {
        return None;
    }
    Some(ConsistencyProof {
        first: m,
        second: n,
        proof: subproof(m, leaves, true),
    })
}

/// `SUBPROOF(m, D_n, b)` (RFC 9162 §2.1.4.1), `leaves` = `D_n`.
fn subproof(m: usize, leaves: &[String], b: bool) -> Vec<String> {
    let n = leaves.len();
    if m == n {
        // Sous-arbre complet : si la racine est déjà connue (b = true), rien à
        // ajouter ; sinon on ajoute la racine elle-même.
        return if b { Vec::new() } else { vec![merkle_root(leaves)] };
    }
    let k = split_point(n as u64) as usize;
    if m <= k {
        // D[k:n] n'existe que dans le nouvel arbre : on prouve la cohérence de
        // D[0:k] puis on engage D[k:n].
        let mut p = subproof(m, &leaves[..k], b);
        p.push(merkle_root(&leaves[k..]));
        p
    } else {
        // D[0:k] est identique dans les deux arbres : on prouve D[k:n] puis on
        // engage D[0:k].
        let mut p = subproof(m - k, &leaves[k..], false);
        p.push(merkle_root(&leaves[..k]));
        p
    }
}

/// Vérifie une preuve de cohérence (RFC 9162 §2.1.4.2).
///
/// `first_root` est la racine de l'ancien arbre, `second_root` celle du
/// nouvel arbre — toutes deux fournies par l'appelant, jamais par la preuve.
pub fn verify_consistency(proof: &ConsistencyProof, first_root: &str, second_root: &str) -> bool {
    let first = proof.first;
    let second = proof.second;

    // Cas dégénérés : un arbre vide est préfixe de tout ; deux tailles égales
    // ne sont cohérentes que si les racines le sont.
    if first == 0 {
        return true;
    }
    if first > second {
        return false;
    }
    if first == second {
        return first_root == second_root && proof.proof.is_empty();
    }

    // 1. un chemin vide alors que first < second est une preuve invalide.
    let mut path = proof.proof.clone();
    if path.is_empty() {
        return false;
    }
    // 2. si `first` est une puissance de deux exacte, on préfixe par first_root.
    if first.is_power_of_two() {
        path.insert(0, first_root.to_string());
    }

    // 3. fn = first - 1, sn = second - 1.
    let mut fn_ = (first - 1) as u64;
    let mut sn = (second - 1) as u64;

    // 4. tant que LSB(fn) est posé, on décale les deux ensemble.
    while fn_ & 1 == 1 {
        fn_ >>= 1;
        sn >>= 1;
    }

    // 5. fr et sr partent du premier nœud du chemin.
    let mut fr = path[0].clone();
    let mut sr = path[0].clone();

    // 6. pour chaque nœud suivant.
    for c in &path[1..] {
        if sn == 0 {
            return false;
        }
        if fn_ & 1 == 1 || fn_ == sn {
            fr = node_hash(c, &fr);
            sr = node_hash(c, &sr);
            if fn_ & 1 == 0 {
                while fn_ & 1 == 0 && fn_ != 0 {
                    fn_ >>= 1;
                    sn >>= 1;
                }
            }
        } else {
            sr = node_hash(&sr, c);
        }
        fn_ >>= 1;
        sn >>= 1;
    }

    // 7. fr == ancienne racine, sr == nouvelle racine, sn == 0.
    fr == first_root && sr == second_root && sn == 0
}

// ---------------------------------------------------------------------------
// Vue d'un journal
// ---------------------------------------------------------------------------

/// Racine Merkle d'un journal, calculée depuis les **lignes exactes**.
///
/// On hache `line` (la ligne JSONL telle qu'écrite) et non une re-sérialisation
/// de l'enveloppe : sinon une différence de formatage (espaces, ordre des clés)
/// changerait la racine sans qu'aucune ligne n'ait été altérée.
pub fn root_of_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> String {
    let leaves: Vec<String> = lines
        .into_iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| leaf_hash(l.as_bytes()))
        .collect();
    merkle_root(&leaves)
}

/// Empreinte d'intégrité d'un journal : taille + racine Merkle.
///
/// C'est ce qu'on publie/épingle. Comparer deux `TreeHead` successifs avec
/// [`verify_consistency`] prouve qu'aucune ligne n'a été réécrite entre les
/// deux.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeHead {
    /// Nombre de feuilles (lignes) de l'arbre.
    pub tree_size: usize,
    /// Racine Merkle.
    pub root_hash: String,
}

impl TreeHead {
    /// Construit la tête depuis des lignes de journal.
    pub fn from_lines<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
        let leaves: Vec<String> = lines
            .into_iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| leaf_hash(l.as_bytes()))
            .collect();
        let tree_size = leaves.len();
        Self { tree_size, root_hash: merkle_root(&leaves) }
    }

    /// Construit la tête depuis des hachages de feuilles déjà calculés.
    pub fn from_leaves(leaves: &[String]) -> Self {
        Self {
            tree_size: leaves.len(),
            root_hash: merkle_root(leaves),
        }
    }

    /// Représentation JSON stable (pour publication / épinglage).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "tree_size": self.tree_size,
            "root_hash": self.root_hash,
        })
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn leaves(n: usize) -> Vec<String> {
        (0..n).map(|i| leaf_hash(format!("ligne-{i}").as_bytes())).collect()
    }

    #[test]
    fn arbre_vide_et_feuille_unique() {
        // MTH({}) = SHA-256() — 32 octets vides, pas le hash d'une chaîne vide.
        assert_eq!(empty_root().len(), 64);
        assert_eq!(merkle_root(&[]), empty_root());
        // MTH({d0}) = H(0x00 || d0) : la racine d'un arbre à 1 feuille EST la feuille.
        let l = leaves(1);
        assert_eq!(merkle_root(&l), l[0]);
        // La feuille est bien H(0x00 || data) : ce n'est PAS le hash nu des données.
        assert_ne!(l[0], hash_bytes(b"ligne-0"));
    }

    #[test]
    fn separation_de_domaine_feuille_vs_noeud() {
        // Une feuille ne peut pas se faire passer pour un nœud (seconde préimage).
        let a = leaf_hash(b"a");
        let b = leaf_hash(b"b");
        assert_ne!(node_hash(&a, &b), leaf_hash(b"ab"));
        // Et le nœud dépend de l'ordre : pas de commutativité.
        assert_ne!(node_hash(&a, &b), node_hash(&b, &a));
    }

    #[test]
    fn la_forme_de_l_arbre_est_determinee_par_le_nombre_de_feuilles() {
        // Pour n = 3, k = 2 : la racine doit être H(0x01 || MTH(d0,d1) || d2).
        let l = leaves(3);
        let attendu = node_hash(&node_hash(&l[0], &l[1]), &l[2]);
        assert_eq!(merkle_root(&l), attendu);

        // Pour n = 7, k = 4 : deux sous-arbres de 4 puis 3.
        let l7 = leaves(7);
        let gauche = node_hash(
            &node_hash(&l7[0], &l7[1]),
            &node_hash(&l7[2], &l7[3]),
        );
        let droite = node_hash(&node_hash(&l7[4], &l7[5]), &l7[6]);
        assert_eq!(merkle_root(&l7), node_hash(&gauche, &droite));
    }

    #[test]
    fn split_point_suit_la_plus_grande_puissance_de_deux_inferieure() {
        assert_eq!(split_point(2), 1);
        assert_eq!(split_point(3), 2);
        assert_eq!(split_point(4), 2);
        assert_eq!(split_point(5), 4);
        assert_eq!(split_point(8), 4);
        assert_eq!(split_point(9), 8);
        assert_eq!(split_point(1000), 512);
    }

    #[test]
    fn preuve_d_inclusion_valide_pour_toutes_les_tailles_et_positions() {
        // Balayage exhaustif : les chemin de preuve sont le code le plus
        // facile à écrire de travers, et un bug ne se voit que sur certaines
        // combinaisons (n, m) — typiquement quand m est dans le dernier
        // sous-arbre incomplet.
        for n in 1..=33 {
            let l = leaves(n);
            let root = merkle_root(&l);
            for m in 0..n {
                let proof = inclusion_proof(&l, m).expect("preuve pour une feuille existante");
                assert_eq!(proof.tree_size, n);
                assert_eq!(proof.leaf_index, m);
                assert!(
                    verify_inclusion(&proof, &l[m], &root),
                    "preuve invalide pour n={n} m={m}"
                );
                // La taille du chemin est logarithmique.
                assert!(
                    proof.audit_path.len() <= 32,
                    "chemin déraisonnable pour n={n} m={m}: {}",
                    proof.audit_path.len()
                );
            }
        }
    }

    #[test]
    fn preuve_d_inclusion_refuse_une_feuille_absente() {
        let l = leaves(5);
        assert!(inclusion_proof(&l, 5).is_none());
        assert!(inclusion_proof(&l, 99).is_none());
        assert!(inclusion_proof(&[], 0).is_none());
    }

    #[test]
    fn preuve_d_inclusion_invalide_si_la_feuille_est_alteree() {
        let l = leaves(7);
        let root = merkle_root(&l);
        let proof = inclusion_proof(&l, 3).unwrap();
        assert!(verify_inclusion(&proof, &l[3], &root));

        // Une autre feuille ne peut pas prétendre être à cette position.
        assert!(!verify_inclusion(&proof, &l[4], &root));
        // Une feuille fabriquée non plus.
        assert!(!verify_inclusion(&proof, &leaf_hash(b"falsifiee"), &root));
        // Et la preuve ne vaut pas pour une autre racine.
        assert!(!verify_inclusion(&proof, &l[3], &l[3]));
    }

    #[test]
    fn preuve_d_inclusion_invalide_si_le_chemin_est_falsifie() {
        let l = leaves(9);
        let root = merkle_root(&l);
        let mut proof = inclusion_proof(&l, 2).unwrap();
        if let Some(premier) = proof.audit_path.first_mut() {
            *premier = leaf_hash(b"remplace");
        }
        assert!(!verify_inclusion(&proof, &l[2], &root));
    }

    #[test]
    fn preuve_d_inclusion_rejette_un_index_hors_bornes() {
        let l = leaves(4);
        let root = merkle_root(&l);
        let proof = InclusionProof {
            leaf_index: 4,
            tree_size: 4,
            audit_path: Vec::new(),
            root_hash: root.clone(),
        };
        assert!(!verify_inclusion(&proof, &l[0], &root));
        // tree_size nul : jamais valide.
        let vide = InclusionProof {
            leaf_index: 0,
            tree_size: 0,
            audit_path: Vec::new(),
            root_hash: root.clone(),
        };
        assert!(!verify_inclusion(&vide, &l[0], &root));
    }

    #[test]
    fn preuve_de_coherence_valide_pour_tout_couple_de_tailles() {
        // Le test qui compte : le journal de taille m doit être un préfixe
        // exact de celui de taille n, pour TOUS les m <= n.
        for n in 1..=33 {
            let complet = leaves(n);
            let root_n = merkle_root(&complet);
            for m in 1..=n {
                let prefixe = leaves(m);
                let root_m = merkle_root(&prefixe);
                let proof = consistency_proof(&complet, m).expect("m dans 1..=n");
                assert_eq!(proof.first, m);
                assert_eq!(proof.second, n);
                assert!(
                    verify_consistency(&proof, &root_m, &root_n),
                    "cohérence invalide pour m={m} n={n}"
                );
            }
        }
    }

    #[test]
    fn preuve_de_coherence_detecte_une_reecriture() {
        let complet = leaves(12);
        let root = merkle_root(&complet);
        let proof = consistency_proof(&complet, 7).unwrap();

        // L'ancien arbre prétend avoir des lignes différentes : refusé.
        let mut autre = leaves(7);
        autre[5] = leaf_hash(b"reecrit");
        assert!(!verify_consistency(&proof, &merkle_root(&autre), &root));

        // La nouvelle racine a changé sous nos pieds : refusé aussi.
        assert!(!verify_consistency(&proof, &merkle_root(&leaves(7)), "0000"));
    }

    #[test]
    fn preuve_de_coherence_cas_degeneres() {
        let l = leaves(8);
        let root = merkle_root(&l);

        // m == 0 : l'arbre vide est préfixe de tout (pas de preuve à fournir).
        assert!(consistency_proof(&l, 0).is_none());
        // m > n : impossible.
        assert!(consistency_proof(&l, 9).is_none());
        // m == n : cohérent si et seulement si les racines coïncident.
        let p = consistency_proof(&l, 8).unwrap();
        assert!(p.proof.is_empty());
        assert!(verify_consistency(&p, &root, &root));
        assert!(!verify_consistency(&p, &root, &leaf_hash(b"autre")));

        // Un chemin vide avec first < second est une preuve invalide.
        let vide = ConsistencyProof { first: 3, second: 8, proof: Vec::new() };
        assert!(!verify_consistency(&vide, &root, &root));
    }

    #[test]
    fn tete_d_arbre_depuis_des_lignes_ignore_les_lignes_vides() {
        let lignes = ["ligne-0", "", "ligne-1", "   "];
        let tete = TreeHead::from_lines(lignes.iter().copied());
        assert_eq!(tete.tree_size, 2);
        assert_eq!(tete.root_hash, merkle_root(&leaves(2)));
        // La représentation JSON porte les deux champs.
        assert_eq!(tete.to_json()["tree_size"], 2);
        assert_eq!(tete.to_json()["root_hash"], tete.root_hash);
    }

    #[test]
    fn la_racine_depend_de_chaque_octet_de_chaque_ligne() {
        // Un seul caractère changé dans une seule ligne change la racine.
        let base = ["a", "b", "c"];
        let mut altere = base;
        altere[1] = "B";
        assert_ne!(
            TreeHead::from_lines(base.iter().copied()).root_hash,
            TreeHead::from_lines(altere.iter().copied()).root_hash
        );
        // L'ordre compte aussi (pas de commutativité au niveau racine).
        assert_ne!(
            TreeHead::from_lines(["a", "b"].iter().copied()).root_hash,
            TreeHead::from_lines(["b", "a"].iter().copied()).root_hash
        );
        // Supprimer une ligne intermédiaire change la racine ET la taille.
        let raccourci = TreeHead::from_lines(["a", "c"].iter().copied());
        assert_eq!(raccourci.tree_size, 2);
        assert_ne!(raccourci.root_hash, TreeHead::from_lines(base.iter().copied()).root_hash);
    }

    #[test]
    fn ajouter_une_ligne_ne_change_jamais_les_precedentes() {
        // Propriété append-only : la preuve de cohérence entre la tête avant et
        // après une écriture doit toujours passer. C'est ce qui rend le journal
        // vérifiable par un tiers qui n'a que l'ancienne racine.
        let mut lignes: Vec<String> = Vec::new();
        let mut tete = TreeHead::from_lines(std::iter::empty());
        for i in 0..20 {
            let ancienne = tete.clone();
            lignes.push(format!("evenement-{i}"));
            tete = TreeHead::from_lines(lignes.iter().map(|s| s.as_str()));

            let feuilles: Vec<String> =
                lignes.iter().map(|l| leaf_hash(l.as_bytes())).collect();
            if ancienne.tree_size == 0 {
                // Premier ajout : l'arbre vide est préfixe de tout, aucune
                // preuve à produire (consistency_proof refuse m = 0).
                assert_eq!(tete.tree_size, 1);
                continue;
            }
            let proof = consistency_proof(&feuilles, ancienne.tree_size)
                .expect("l'ancien arbre est un préfixe du nouveau");
            assert!(
                verify_consistency(&proof, &ancienne.root_hash, &tete.root_hash),
                "cohérence rompue après l'ajout de la ligne {i}"
            );
        }
    }

    #[test]
    fn la_preuve_ne_contient_que_les_noeuds_necessaires() {
        // Une preuve d'inclusion n'est PAS confidentielle : le frère direct
        // d'une feuille est un nœud de son chemin, donc son hachage y figure
        // forcément. C'est la mécanique même du Merkle, pas une fuite.
        //
        // La vraie propriété utile est la taille : le chemin ne contient que
        // les nœuds nécessaires (log2), pas les feuilles voisines. Sur 8
        // feuilles, un chemin fait exactement 3 nœuds.
        let lignes: Vec<String> = (0..8).map(|i| format!("secret-{i}")).collect();
        let feuilles: Vec<String> = lignes.iter().map(|l| leaf_hash(l.as_bytes())).collect();
        let tete = TreeHead::from_leaves(&feuilles);

        for m in 0..8 {
            let proof = inclusion_proof(&feuilles, m).unwrap();
            assert_eq!(
                proof.audit_path.len(),
                3,
                "sur 8 feuilles, la preuve de {m} doit faire 3 nœuds (log2 8)"
            );
            // Et elle ne divulgue aucune feuille qui ne soit pas déjà son frère
            // direct : au plus une voisine apparaît.
            let divulguees = feuilles
                .iter()
                .enumerate()
                .filter(|(i, f)| *i != m && proof.audit_path.contains(f))
                .count();
            assert!(
                divulguees <= 1,
                "la preuve de {m} divulgue {divulguees} feuilles voisines en clair"
            );
            assert!(verify_inclusion(&proof, &feuilles[m], &tete.root_hash));
        }
    }

    #[test]
    fn un_noeud_hache_des_octets_binaires_pas_du_hexadecimal_ascii() {
        // Régression : `node_hash` concaténait les condensats sous leur forme
        // hexadécimale (64 octets ASCII chacun) au lieu de leurs 32 octets
        // binaires. L'arbre restait auto-cohérent — les preuves validaient
        // entre elles — ce qui rend le bug invisible sans référence externe.
        let a = leaf_hash(b"a");
        let b = leaf_hash(b"b");

        let mut attendu = vec![NODE_PREFIX];
        attendu.extend_from_slice(&hex_to_bytes(&a));
        attendu.extend_from_slice(&hex_to_bytes(&b));
        assert_eq!(node_hash(&a, &b), hash_bytes(&attendu));
        assert_eq!(node_hash(&a, &b), "b137985ff484fb600db93107c77b0365c80d78f5b429ded0fd97361d077999eb");

        // Et ce n'est PAS la version ASCII (le bug d'origine).
        let mut ascii = vec![NODE_PREFIX];
        ascii.extend_from_slice(a.as_bytes());
        ascii.extend_from_slice(b.as_bytes());
        assert_ne!(node_hash(&a, &b), hash_bytes(&ascii));
        assert_ne!(
            node_hash(&a, &b),
            "4c64254e6636add7f281ff49278beceb26378bd0021d1809974994e6e233ec35",
            "la concaténation ASCII est l'ancien bug, elle ne doit jamais revenir"
        );
    }

    #[test]
    fn vecteurs_de_reference_rfc_9162() {
        // Valeurs recalculées par une implémentation indépendante (Python,
        // hashlib) de RFC 9162 §2.1.1 / §2.1.3 / §2.1.4, puis figées ici.
        //
        // Ce test est le garde-fou contre une régression silencieuse : une
        // preuve qui « valide » contre elle-même peut être fausse des deux
        // côtés (producteur et vérificateur partagent le même bug). Comparer à
        // des constantes calculées ailleurs casse cette symétrie.
        assert_eq!(empty_root(), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");

        let donnees = ["a", "b", "c", "d", "e"];
        // Fonction explicite plutôt qu'une closure : on veut voir les types.
        fn mth_de(donnees: &[&str], n: usize) -> String {
            let l: Vec<String> = donnees[..n].iter().map(|d| leaf_hash(d.as_bytes())).collect();
            merkle_root(&l)
        }
        let mth = |n: usize| mth_de(&donnees, n);
        assert_eq!(mth(1), "022a6979e6dab7aa5ae4c3e5e45f7e977112a7e63593820dbec1ec738a24f93c");
        assert_eq!(mth(2), "b137985ff484fb600db93107c77b0365c80d78f5b429ded0fd97361d077999eb");
        assert_eq!(mth(3), "36642e73c2540ab121e3a6bf9545b0a24982cd830eb13d3cd19de3ce6c021ec1");
        assert_eq!(mth(4), "33376a3bd63e9993708a84ddfe6c28ae58b83505dd1fed711bd924ec5a6239f0");
        assert_eq!(mth(5), "fe14a5426fbd70c0fa73f52342afed0da0bd23c4838662ccf6b88a3070ead97b");

        // Preuve d'inclusion : la feuille 2 de [a,b,c] a pour seul frère ab.
        let l3: Vec<String> = donnees[..3].iter().map(|d| leaf_hash(d.as_bytes())).collect();
        let p2 = inclusion_proof(&l3, 2).unwrap();
        assert_eq!(
            p2.audit_path,
            vec!["b137985ff484fb600db93107c77b0365c80d78f5b429ded0fd97361d077999eb".to_string()],
            "PATH(2,[a,b,c])"
        );
        // Et la feuille 0 a deux frères, dans cet ordre (bas → racine).
        let p0 = inclusion_proof(&l3, 0).unwrap();
        assert_eq!(
            p0.audit_path,
            vec![
                "57eb35615d47f34ec714cacdf5fd74608a5e8e102724e80b24b287c0c27b6a31".to_string(),
                "597fcb31282d34654c200d3418fca5705c648ebf326ec73d8ddef11841f876d8".to_string(),
            ],
            "PATH(0,[a,b,c])"
        );

        // Preuve de cohérence : PROOF(2, [a,b,c]) vaut exactement la feuille c.
        // (k = 2, m <= k, donc SUBPROOF(2, D[0:2], true) = {} puis : MTH([c]) = c.)
        let c = consistency_proof(&l3, 2).unwrap();
        assert_eq!(
            c.proof,
            vec!["597fcb31282d34654c200d3418fca5705c648ebf326ec73d8ddef11841f876d8".to_string()],
            "PROOF(2,[a,b,c])"
        );
        assert!(verify_consistency(&c, &mth(2), &mth(3)));

        // Arbre de 7 feuilles : la racine doit valoir la composition explicite
        // de la figure du RFC 9162 §2.1.5.
        let l7: Vec<String> = (0..7).map(|i| leaf_hash(format!("d{i}").as_bytes())).collect();
        let g = node_hash(&node_hash(&l7[0], &l7[1]), &node_hash(&l7[2], &l7[3]));
        let d = node_hash(&node_hash(&l7[4], &l7[5]), &l7[6]);
        assert_eq!(merkle_root(&l7), node_hash(&g, &d));
    }

}