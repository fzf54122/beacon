//! Versioned official source catalog.

use crate::domain::Source;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCatalog {
    pub version: u32,
    pub sources: Vec<Source>,
}

impl Default for SourceCatalog {
    fn default() -> Self {
        Self {
            version: 1,
            sources: crate::domain::default_sources(),
        }
    }
}
impl SourceCatalog {
    pub fn get(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|source| source.id == id)
    }
    pub fn packs(&self) -> Vec<String> {
        let mut packs: Vec<String> = self
            .sources
            .iter()
            .map(|source| source.pack_id.clone())
            .collect();
        packs.sort();
        packs.dedup();
        packs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_versioned_and_groups_sources() {
        let catalog = SourceCatalog::default();
        assert_eq!(catalog.version, 1);
        assert!(catalog.get("claude-code").is_some());
        assert!(catalog.packs().contains(&"models-api".to_string()));
    }
}
