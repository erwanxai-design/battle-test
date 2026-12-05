//! Barrière 2 du pipeline d'audit de l'Axiome (Bloc 1A).
//!
//! Auditeur syntaxique déterministe (crate `syn`) empêchant formellement un LLM
//! d'introduire des portes dérobées dans une PR Rust destinée au Bloc 1B.
//! On n'utilise JAMAIS un autre LLM pour auditer le code : ici, tout est
//! mathématique et exécuté par l'Axiome.
//!
//! Règles appliquées (liste blanche de capacités) :
//!   - interdiction des blocs `unsafe` ;
//!   - interdiction des fonctions `unsafe fn` ;
//!   - interdiction du FFI (`extern` / code C) ;
//!   - interdiction des imports système dangereux (`fs`, `net`, `process`,
//!     `env`, `time`, `os`).

use syn::visit::{self, Visit};
use syn::{ExprUnsafe, ItemFn, ItemForeignMod, ItemUse, UseTree};

/// Auditeur qui accumule la liste des violations détectées dans le code source.
pub struct SecurityAuditor {
    pub violations: Vec<String>,
}

impl<'ast> Visit<'ast> for SecurityAuditor {
    /// 1. Interdiction absolue des blocs `unsafe { ... }`.
    fn visit_expr_unsafe(&mut self, node: &'ast ExprUnsafe) {
        self.violations
            .push("Violation: bloc 'unsafe' détecté.".into());
        visit::visit_expr_unsafe(self, node);
    }

    /// 2. Interdiction des fonctions `unsafe fn`.
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if node.sig.unsafety.is_some() {
            self.violations
                .push(format!("Violation: fonction unsafe '{}'", node.sig.ident));
        }
        visit::visit_item_fn(self, node);
    }

    /// 3. Interdiction du FFI (`extern "C" { ... }`).
    fn visit_item_foreign_mod(&mut self, _node: &'ast ItemForeignMod) {
        self.violations.push(
            "Violation: bloc FFI 'extern' interdit (aucun appel C autorisé).".into(),
        );
    }

    /// 4. Blocage des imports système dangereux (`use std::fs`, `std::net`, ...).
    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        let mut idents = Vec::new();
        collect_use_idents(&node.tree, &mut idents);
        let forbidden = ["fs", "net", "process", "env", "time", "os"];
        for id in idents {
            if forbidden.contains(&id.as_str()) {
                self.violations
                    .push(format!("Violation: import système interdit '::{}'", id));
            }
        }
        visit::visit_item_use(self, node);
    }
}

/// Parcourt récursivement un arbre `use` pour en extraire tous les identifiants.
fn collect_use_idents(tree: &UseTree, acc: &mut Vec<String>) {
    match tree {
        UseTree::Path(p) => {
            acc.push(p.ident.to_string());
            collect_use_idents(&p.tree, acc);
        }
        UseTree::Name(n) => acc.push(n.ident.to_string()),
        UseTree::Rename(r) => acc.push(r.rename.to_string()),
        UseTree::Group(g) => {
            for t in &g.items {
                collect_use_idents(t, acc);
            }
        }
        UseTree::Glob(_) => {}
    }
}

/// Audite un source Rust. `Ok(())` si aucune capacité interdite n'est présente,
/// sinon `Err(Vec<String>)` contenant la liste des violations.
pub fn audit_rust_source(source_code: &str) -> Result<(), Vec<String>> {
    let syntax_tree =
        syn::parse_file(source_code).map_err(|e| vec![format!("Erreur de syntaxe Rust: {}", e)])?;

    let mut auditor = SecurityAuditor {
        violations: Vec::new(),
    };
    auditor.visit_file(&syntax_tree);

    if auditor.violations.is_empty() {
        Ok(())
    } else {
        Err(auditor.violations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecte_unsafe_et_fs() {
        let src = r#"
            use std::fs;
            pub unsafe fn puit() {}
            fn x() { unsafe { let _ = 1; } }
        "#;
        let errs = audit_rust_source(src).unwrap_err();
        assert!(errs.iter().any(|v| v.contains("unsafe")));
        assert!(errs.iter().any(|v| v.contains("fs")));
    }

    #[test]
    fn accepte_code_pur() {
        let src = r#"
            pub fn add(a: u32, b: u32) -> u32 { a + b }
        "#;
        assert!(audit_rust_source(src).is_ok());
    }
}
