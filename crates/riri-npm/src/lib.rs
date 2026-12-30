//! npm `package-lock.json` parser (v1, v2, v3).
//!
//! Parses the lockfile and exposes engine constraints per dependency
//! via the [`LockfileEngines`] trait.

#[cfg(feature = "graph")]
mod graph;

use riri_common::{Engines, LockfileEngines, LockfileVersions};
use serde::Deserialize;
use std::collections::HashMap;

/// Errors that can occur when parsing an npm lockfile.
#[derive(Debug, thiserror::Error)]
pub enum NpmParseError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing lockfileVersion field")]
    MissingVersion,
    #[error("unsupported npm lockfile version: {0}")]
    UnsupportedVersion(u64),
}

/// `dependencies` differs by lockfile version: v2/v3 `packages` entries map
/// name → range string; v1 entries nest child entries.
#[cfg(feature = "graph")]
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum NpmEntryDeps {
    Ranges(HashMap<String, String>),
    Nested(HashMap<String, NpmLockEntry>),
}

/// A single dependency entry in an npm lockfile.
#[derive(Debug, Clone, Deserialize)]
pub struct NpmLockEntry {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub engines: Option<Engines>,
    #[serde(default)]
    pub resolved: Option<String>,
    #[serde(default)]
    pub link: Option<bool>,
    /// `dependencies` differs by lockfile version: v2/v3 store name → range
    /// strings, v1 nests child entries.
    #[cfg(feature = "graph")]
    #[serde(default)]
    pub dependencies: Option<NpmEntryDeps>,
    #[cfg(feature = "graph")]
    #[serde(default, rename = "optionalDependencies")]
    pub optional_dependencies: Option<HashMap<String, String>>,
    #[cfg(feature = "graph")]
    #[serde(default, rename = "devDependencies")]
    pub dev_dependencies: Option<HashMap<String, String>>,
    /// v1 only: name → range of runtime deps.
    #[cfg(feature = "graph")]
    #[serde(default)]
    pub requires: Option<HashMap<String, String>>,
}

/// Parsed npm `package-lock.json` covering v1, v2, and v3 formats.
#[derive(Debug, Clone)]
pub enum NpmPackageLock {
    V1 {
        dependencies: HashMap<String, NpmLockEntry>,
    },
    V2 {
        dependencies: HashMap<String, NpmLockEntry>,
        packages: Option<HashMap<String, NpmLockEntry>>,
    },
    V3 {
        packages: HashMap<String, NpmLockEntry>,
    },
}

impl NpmPackageLock {
    /// Parse a `package-lock.json` from its JSON string content.
    ///
    /// Detects the lockfile version and dispatches to the appropriate format.
    ///
    /// # Errors
    ///
    /// Returns [`NpmParseError`] if the JSON is invalid, the `lockfileVersion`
    /// field is missing, or the version is unsupported.
    pub fn parse(content: &str) -> Result<Self, NpmParseError> {
        let raw: serde_json::Value = serde_json::from_str(content)?;

        let version = raw
            .get("lockfileVersion")
            .and_then(serde_json::Value::as_u64)
            .ok_or(NpmParseError::MissingVersion)?;

        match version {
            1 => {
                let lock: NpmLockV1Raw = serde_json::from_value(raw)?;
                Ok(Self::V1 {
                    dependencies: lock.dependencies,
                })
            }
            2 => {
                let lock: NpmLockV2Raw = serde_json::from_value(raw)?;
                Ok(Self::V2 {
                    dependencies: lock.dependencies,
                    packages: lock.packages,
                })
            }
            3 => {
                let lock: NpmLockV3Raw = serde_json::from_value(raw)?;
                Ok(Self::V3 {
                    packages: lock.packages,
                })
            }
            v => Err(NpmParseError::UnsupportedVersion(v)),
        }
    }

    /// Returns a reference to the package entries to use for engine extraction.
    ///
    /// - v1: uses `dependencies`
    /// - v2: prefers `packages` if present, falls back to `dependencies`
    /// - v3: uses `packages`
    #[must_use]
    pub fn entries(&self) -> &HashMap<String, NpmLockEntry> {
        match self {
            Self::V2 {
                packages: Some(p), ..
            } => p,
            Self::V1 { dependencies } | Self::V2 { dependencies, .. } => dependencies,
            Self::V3 { packages } => packages,
        }
    }
}

impl LockfileEngines for NpmPackageLock {
    fn engines_iter(&self) -> Box<dyn Iterator<Item = (&str, &Engines)> + '_> {
        Box::new(self.entries().iter().filter_map(|(key, entry)| {
            entry
                .engines
                .as_ref()
                .map(|e| (riri_common::bare_package_name(key), e))
        }))
    }
}

impl LockfileVersions for NpmPackageLock {
    fn version_for(&self, name: &str) -> Option<&str> {
        match self {
            // v1, or v2 falling back to `dependencies`: keys are dependency names directly.
            Self::V1 { dependencies }
            | Self::V2 {
                dependencies,
                packages: None,
            } => dependencies.get(name)?.version.as_deref(),
            // v2 with `packages`, or v3: keys are `node_modules/{name}`.
            Self::V2 {
                packages: Some(packages),
                ..
            }
            | Self::V3 { packages } => {
                top_level_entry(packages, name).and_then(|entry| entry.version.as_deref())
            }
        }
    }

    /// A version that conflicts with the hoisted one is under the project's own
    /// `node_modules`.
    fn project_version(&self, dir: &str, name: &str, _range: &str) -> Option<&str> {
        if let Self::V2 {
            packages: Some(packages),
            ..
        }
        | Self::V3 { packages } = self
            && dir != "."
            && let Some(entry) = packages.get(&format!("{dir}/node_modules/{name}"))
        {
            return entry.version.as_deref();
        }
        self.version_for(name)
    }
}

/// `packages["node_modules/{name}"]`, with the key built on the stack: npd looks
/// up every dependency, and a heap allocation per lookup shows on its benches.
pub(crate) fn top_level_entry<'a>(
    packages: &'a HashMap<String, NpmLockEntry>,
    name: &str,
) -> Option<&'a NpmLockEntry> {
    const PREFIX: &[u8] = b"node_modules/";
    // npm caps package names at 214 bytes.
    let mut buf = [0_u8; 256];
    let len = PREFIX.len() + name.len();
    if len > buf.len() {
        return packages.get(&format!("node_modules/{name}"));
    }
    buf[..PREFIX.len()].copy_from_slice(PREFIX);
    buf[PREFIX.len()..len].copy_from_slice(name.as_bytes());
    // Two `str`s joined are UTF-8, so this borrows and never replaces.
    packages.get(&*String::from_utf8_lossy(&buf[..len]))
}

// --- Internal raw serde types ---

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NpmLockV1Raw {
    #[allow(dead_code)]
    lockfile_version: u64,
    #[serde(default)]
    dependencies: HashMap<String, NpmLockEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NpmLockV2Raw {
    #[allow(dead_code)]
    lockfile_version: u64,
    #[serde(default)]
    dependencies: HashMap<String, NpmLockEntry>,
    #[serde(default)]
    packages: Option<HashMap<String, NpmLockEntry>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NpmLockV3Raw {
    #[allow(dead_code)]
    lockfile_version: u64,
    #[serde(default)]
    packages: HashMap<String, NpmLockEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_for_reads_top_level_packages_of_any_name_length() {
        let long = "x".repeat(300);
        let lock = NpmPackageLock::parse(&format!(
            r#"{{"lockfileVersion": 3, "packages": {{
                "": {{"name": "root"}},
                "node_modules/foo": {{"version": "1.2.3"}},
                "node_modules/@scope/bar": {{"version": "2.0.0"}},
                "node_modules/foo/node_modules/baz": {{"version": "3.0.0"}},
                "node_modules/{long}": {{"version": "4.0.0"}}
            }}}}"#
        ))
        .expect("parse");
        assert_eq!(lock.version_for("foo"), Some("1.2.3"));
        assert_eq!(lock.version_for("@scope/bar"), Some("2.0.0"));
        assert_eq!(lock.version_for("baz"), None);
        assert_eq!(lock.version_for(&long), Some("4.0.0"));
    }
}
