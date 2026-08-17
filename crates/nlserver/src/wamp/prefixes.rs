use std::collections::HashMap;

/// The CURIE prefix table a client declares with PREFIX frames.
///
/// Per-connection, never global: `self:` expands to the page's own URL, so two
/// Onshape tabs have different tables.
#[derive(Debug, Default, Clone)]
pub struct Prefixes(HashMap<String, String>);

impl Prefixes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, prefix: &str, uri: &str) {
        self.0.insert(prefix.to_string(), uri.to_string());
    }

    pub fn get(&self, prefix: &str) -> Option<&str> {
        self.0.get(prefix).map(|s| s.as_str())
    }

    /// Expand `prefix:suffix` against the table. Unknown prefixes and absolute
    /// URIs are returned unchanged — the server works in CURIE form anyway and
    /// mangling an absolute URI would be worse than leaving it alone.
    pub fn resolve(&self, curie: &str) -> String {
        if curie.contains("://") {
            return curie.to_string();
        }
        match curie.split_once(':') {
            Some((p, rest)) => match self.0.get(p) {
                Some(base) => format!("{base}{rest}"),
                None => curie.to_string(),
            },
            None => curie.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_a_curie_against_a_registered_prefix() {
        let mut p = Prefixes::new();
        p.set("3dx_rpc", "wss://127.51.68.120/3dconnexion#");
        assert_eq!(
            p.resolve("3dx_rpc:create"),
            "wss://127.51.68.120/3dconnexion#create"
        );
    }

    #[test]
    fn expands_an_instance_scoped_topic() {
        let mut p = Prefixes::new();
        p.set("3dconnexion", "wss://127.51.68.120/3dconnexion");
        assert_eq!(
            p.resolve("3dconnexion:3dcontroller/305"),
            "wss://127.51.68.120/3dconnexion3dcontroller/305"
        );
    }

    #[test]
    fn an_unregistered_prefix_passes_through_unchanged() {
        let p = Prefixes::new();
        assert_eq!(p.resolve("self:update"), "self:update");
    }

    #[test]
    fn an_absolute_uri_is_not_mangled() {
        let mut p = Prefixes::new();
        p.set("wss", "should-never-be-used");
        assert_eq!(
            p.resolve("wss://cad.onshape.com/x"),
            "wss://cad.onshape.com/x"
        );
    }

    #[test]
    fn self_is_per_session_and_readable_back() {
        let mut p = Prefixes::new();
        p.set("self", "https://cad.onshape.com/documents/a/w/b/e/c");
        assert_eq!(p.get("self"), Some("https://cad.onshape.com/documents/a/w/b/e/c"));
        assert_eq!(p.get("nope"), None);
    }
}
