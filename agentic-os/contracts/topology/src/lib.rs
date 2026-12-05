//! Small declarative execution contract. No code, paths, shell or tool names.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_BYTES: usize = 16_384;
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topology {
    pub schema: String, pub id: String, pub entry: String,
    pub max_steps: u32, pub max_calls: u32,
    #[serde(deserialize_with = "unique_nodes")]
    pub nodes: BTreeMap<String, Node>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Node {
    LlmCall { next: String },
    AssertEqual { left: String, right: String, next: String },
    Emit { source: String },
}
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Bounds { pub steps: u32, pub calls: u32 }
fn unique_nodes<'de, D: serde::Deserializer<'de>>(de: D) -> Result<BTreeMap<String, Node>, D::Error> {
    struct V;
    impl<'de> serde::de::Visitor<'de> for V {
        type Value = BTreeMap<String, Node>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("unique node IDs") }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut out = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, Node>()? {
                if out.insert(key, value).is_some() { return Err(serde::de::Error::custom("DUPLICATE_NODE")); }
            }
            Ok(out)
        }
    }
    de.deserialize_map(V)
}
fn identifier(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
pub fn parse(bytes: &[u8]) -> Result<Topology, String> {
    if bytes.len() > MAX_BYTES { return Err("TOPOLOGY_TOO_LARGE".into()); }
    let topology: Topology = serde_json::from_slice(bytes).map_err(|e| format!("INVALID_TOPOLOGY_JSON: {e}"))?;
    topology.validate()?;
    Ok(topology)
}
impl Topology {
    pub fn validate(&self) -> Result<Bounds, String> {
        if self.schema != "agentic.topology.v1" || !identifier(&self.id) || !identifier(&self.entry)
            || self.nodes.is_empty() || self.nodes.len() > 32 || self.nodes.keys().any(|s| !identifier(s))
            || !(1..=32).contains(&self.max_steps) || !(1..=8).contains(&self.max_calls) {
            return Err("INVALID_TOPOLOGY_LIMITS_OR_ID".into());
        }
        let mut seen = BTreeSet::new();
        let mut calls = BTreeSet::new();
        let mut current = &self.entry;
        loop {
            if !seen.insert(current.clone()) { return Err("TOPOLOGY_CYCLE".into()); }
            if seen.len() > self.max_steps as usize { return Err("TOPOLOGY_STEP_LIMIT".into()); }
            match self.nodes.get(current).ok_or("TOPOLOGY_MISSING_EDGE")? {
                Node::LlmCall { next } => {
                    calls.insert(current.clone());
                    if calls.len() > self.max_calls as usize { return Err("TOPOLOGY_CALL_LIMIT".into()); }
                    current = next;
                }
                Node::AssertEqual { left, right, next } => {
                    if !calls.contains(left) || !calls.contains(right) { return Err("TOPOLOGY_UNBOUND_REFERENCE".into()); }
                    current = next;
                }
                Node::Emit { source } => {
                    if !calls.contains(source) { return Err("TOPOLOGY_UNBOUND_REFERENCE".into()); }
                    if seen.len() != self.nodes.len() { return Err("TOPOLOGY_UNREACHABLE_NODE".into()); }
                    return Ok(Bounds { steps: seen.len() as u32, calls: calls.len() as u32 });
                }
            }
        }
    }
    /// Exactly one allowlisted rewrite, applicable only to the canonical mother.
    /// Removal of duplicate verification is valid for our mock demo, not general LLMs.
    pub fn remove_duplicate_verification(&self) -> Result<Self, String> {
        self.validate()?;
        let expected = mother();
        if self.entry != expected.entry || self.nodes.len() != expected.nodes.len()
            || serde_json::to_value(&self.nodes).unwrap() != serde_json::to_value(&expected.nodes).unwrap() {
            return Err("MUTATION_NOT_APPLICABLE".into());
        }
        let child = Topology { schema: self.schema.clone(), id: "child_fast_path".into(), entry: "answer".into(),
            max_steps: 2, max_calls: 1,
            nodes: BTreeMap::from([
                ("answer".into(), Node::LlmCall { next: "emit".into() }),
                ("emit".into(), Node::Emit { source: "answer".into() }),
            ]) };
        child.validate()?;
        Ok(child)
    }
}
pub fn mother() -> Topology {
    Topology { schema: "agentic.topology.v1".into(), id: "mother_verify".into(), entry: "answer".into(),
        max_steps: 4, max_calls: 2, nodes: BTreeMap::from([
            ("answer".into(), Node::LlmCall { next: "second".into() }),
            ("second".into(), Node::LlmCall { next: "check".into() }),
            ("check".into(), Node::AssertEqual { left: "answer".into(), right: "second".into(), next: "emit".into() }),
            ("emit".into(), Node::Emit { source: "answer".into() }),
        ]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_mother_and_mutant() {
        let m = mother(); assert_eq!(m.validate().unwrap().calls, 2);
        let c = m.remove_duplicate_verification().unwrap();
        assert_eq!(c.validate().unwrap().calls, 1);
        assert!(c.remove_duplicate_verification().is_err());
    }
    #[test] fn cycle_rejected() {
        let mut m = mother(); m.nodes.insert("check".into(), Node::LlmCall { next: "answer".into() });
        m.max_calls = 8; assert_eq!(m.validate().unwrap_err(), "TOPOLOGY_CYCLE");
    }
    #[test] fn dangling_edge_rejected() {
        let mut m = mother(); m.entry = "absent".into();
        assert_eq!(m.validate().unwrap_err(), "TOPOLOGY_MISSING_EDGE");
    }
    #[test] fn forward_reference_rejected() {
        let mut m = mother(); m.entry = "check".into();
        assert_eq!(m.validate().unwrap_err(), "TOPOLOGY_UNBOUND_REFERENCE");
    }
    #[test] fn unreachable_nodes_rejected() {
        let mut m = mother(); m.nodes.insert("unused".into(), Node::Emit { source: "answer".into() });
        assert_eq!(m.validate().unwrap_err(), "TOPOLOGY_UNREACHABLE_NODE");
    }
    #[test] fn budgets_rejected() {
        let mut m = mother(); m.max_steps = 3; assert!(m.validate().is_err());
        m.max_steps = 4; m.max_calls = 1; assert!(m.validate().is_err());
        m.max_calls = 9; assert!(m.validate().is_err());
    }
    #[test] fn arbitrary_code_and_unknown_fields_rejected() {
        let mut v = serde_json::to_value(mother()).unwrap();
        v["nodes"]["answer"]["type"] = serde_json::json!("shell");
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
        let mut v = serde_json::to_value(mother()).unwrap();
        v["nodes"]["answer"]["command"] = serde_json::json!("anything");
        assert!(parse(&serde_json::to_vec(&v).unwrap()).is_err());
    }
    #[test] fn duplicate_node_and_size_rejected() {
        let raw = br#"{"schema":"agentic.topology.v1","id":"x","entry":"a","max_steps":2,"max_calls":1,"nodes":{"a":{"type":"llm_call","next":"e"},"a":{"type":"emit","source":"a"}}}"#;
        assert!(parse(raw).unwrap_err().contains("DUPLICATE_NODE"));
        assert!(parse(&vec![b' '; MAX_BYTES+1]).is_err());
    }
}
