//! Versioned official source catalog.

use crate::domain::Source;

/// The input representation Beacon knows how to collect from a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceFormat {
    RssAtom,
    Html,
}

/// Collection support for a catalog source. HTML entries remain candidates until a
/// supported parser is added.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceSupport {
    Supported,
    Candidate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceAuthority {
    Official,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SourceMetadata {
    pub format: SourceFormat,
    pub support: SourceSupport,
    pub authority: SourceAuthority,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSource {
    pub source: Source,
    pub metadata: SourceMetadata,
}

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

    /// Returns adapter-owned metadata without adding fields to the domain `Source`.
    pub fn metadata(&self, id: &str) -> Option<SourceMetadata> {
        self.get(id).map(source_metadata)
    }

    /// Returns each source paired with its derived adapter metadata.
    pub fn entries(&self) -> impl Iterator<Item = CatalogSource> + '_ {
        self.sources.iter().cloned().map(|source| CatalogSource {
            metadata: source_metadata(&source),
            source,
        })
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

fn source_metadata(source: &Source) -> SourceMetadata {
    let format = if source.url.ends_with(".atom") || source.url.ends_with(".rss") {
        SourceFormat::RssAtom
    } else {
        SourceFormat::Html
    };
    let support = match format {
        SourceFormat::RssAtom => SourceSupport::Supported,
        SourceFormat::Html => SourceSupport::Candidate,
    };
    SourceMetadata {
        format,
        support,
        authority: SourceAuthority::Official,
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
        let releases = catalog.metadata("claude-code").unwrap();
        assert_eq!(releases.format, SourceFormat::RssAtom);
        assert_eq!(releases.support, SourceSupport::Supported);
        assert_eq!(
            catalog.metadata("cursor").unwrap().format,
            SourceFormat::Html
        );
        assert_eq!(catalog.entries().count(), catalog.sources.len());
    }
}
