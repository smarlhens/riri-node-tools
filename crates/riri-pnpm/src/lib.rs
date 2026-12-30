//! pnpm `pnpm-lock.yaml` parser (v5, v6, v7, v8, v9, v10, v11, v12, v13).
//!
//! Parses the lockfile and exposes engine constraints per dependency
//! via the [`LockfileEngines`] trait.

#[cfg(feature = "catalog")]
pub mod catalog;
mod v13;

use riri_common::{Engines, LockfileEngines, LockfileVersions};
#[cfg(feature = "graph")]
use riri_common::{
    GraphError, LockGraph, LockGraphEdge, LockGraphNode, LockGraphRoot, LockfileGraph, PackageJson,
    RootDepKind,
};
use serde::Deserialize;
use std::collections::HashMap;

/// The resolved entries of each catalog, the default one as `default`.
type Catalogs = HashMap<String, HashMap<String, ImporterDep>>;

/// Errors that can occur when parsing a pnpm lockfile.
#[derive(Debug, thiserror::Error)]
pub enum PnpmParseError {
    #[error("invalid YAML: {0}")]
    Yaml(#[from] serde_saphyr::Error),
    #[error("missing lockfileVersion field")]
    MissingVersion,
    #[error("unsupported pnpm lockfile version: {0}")]
    UnsupportedVersion(String),
}

/// A single package entry in a pnpm lockfile. v5/v6 store deps here; v9 keeps
/// engines here but moves resolved deps to `snapshots`.
#[derive(Debug, Clone, Deserialize)]
pub struct PnpmPackageEntry {
    #[serde(default)]
    pub engines: Option<Engines>,
    #[cfg(feature = "graph")]
    #[serde(default)]
    pub dependencies: Option<HashMap<String, String>>,
    #[cfg(feature = "graph")]
    #[serde(default, rename = "optionalDependencies")]
    pub optional_dependencies: Option<HashMap<String, String>>,
}

/// A v9 `snapshots` entry — per-peer-context resolved deps.
#[cfg(feature = "graph")]
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PnpmSnapshotEntry {
    #[serde(default)]
    pub dependencies: Option<HashMap<String, String>>,
    #[serde(default, rename = "optionalDependencies")]
    pub optional_dependencies: Option<HashMap<String, String>>,
}

/// Parsed pnpm `pnpm-lock.yaml` covering all supported format versions.
#[derive(Debug, Clone)]
pub enum PnpmLockfile {
    /// v5 format (lockfileVersion 5.x — pnpm v5/v6/v7).
    /// Keys: `/name/version` or `/@scope/name/version`.
    V5 {
        packages: HashMap<String, PnpmPackageEntry>,
        importers: HashMap<String, PnpmImporter>,
    },
    /// v6 format (lockfileVersion 6.x — pnpm v8).
    /// Keys: `/name@version(peers)` or `/@scope/name@version(peers)`.
    V6 {
        packages: HashMap<String, PnpmPackageEntry>,
        importers: HashMap<String, PnpmImporter>,
    },
    /// v9 format (lockfileVersion 9.x — pnpm v9/v10/v11/v12).
    /// Engines in `packages` (keyed `name@version`, no leading `/`).
    /// `snapshots` holds per-peer-context resolved deps (the graph source).
    /// `catalogs` holds each catalog's resolutions (the default one as `default`).
    ///
    /// Also holds the v13 format (lockfileVersion 13.x — pnpm v13, or v12 with
    /// `lockfile.format: v13`), which records the same in another layout.
    V9 {
        packages: HashMap<String, PnpmPackageEntry>,
        importers: HashMap<String, PnpmImporter>,
        #[cfg(any(feature = "catalog", feature = "graph"))]
        catalogs: Catalogs,
        #[cfg(feature = "graph")]
        snapshots: HashMap<String, PnpmSnapshotEntry>,
    },
}

/// One importer (workspace member) entry — most projects only have `.`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PnpmImporter {
    #[serde(default)]
    pub dependencies: HashMap<String, ImporterDep>,
    #[serde(default, rename = "devDependencies")]
    pub dev_dependencies: HashMap<String, ImporterDep>,
    #[serde(default, rename = "optionalDependencies")]
    pub optional_dependencies: HashMap<String, ImporterDep>,
}

impl PnpmImporter {
    fn version_of(&self, name: &str) -> Option<&str> {
        self.dependencies
            .get(name)
            .or_else(|| self.dev_dependencies.get(name))
            .or_else(|| self.optional_dependencies.get(name))
            .map(ImporterDep::version)
    }
}

/// Either a v5 plain version string (`"1.2.3"`) or a v6+ object with
/// `specifier` + `version` fields. The `version` is what the lockfile
/// resolved to (used for pinning).
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ImporterDep {
    /// v5: just the resolved version string, when the specifier is missing too.
    Version(String),
    /// v6+: object form. `version` may carry peer suffix like `1.2.3(peer@18.0.0)`.
    Object {
        #[serde(default)]
        specifier: Option<String>,
        version: String,
    },
}

impl ImporterDep {
    /// Returns the resolved version, stripped of any pnpm peer-context suffix.
    #[must_use]
    pub fn version(&self) -> &str {
        strip_peer_suffix(self.raw_version())
    }

    /// Returns the raw resolved version, peer suffix included.
    #[must_use]
    pub fn raw_version(&self) -> &str {
        match self {
            Self::Version(v) | Self::Object { version: v, .. } => v.as_str(),
        }
    }

    /// Returns the `package.json` specifier (range), when present (v6+ object form).
    #[cfg(feature = "graph")]
    #[must_use]
    pub fn specifier(&self) -> Option<&str> {
        match self {
            Self::Object { specifier, .. } => specifier.as_deref(),
            Self::Version(_) => None,
        }
    }
}

impl PnpmLockfile {
    /// Parse a `pnpm-lock.yaml` from its YAML string content.
    ///
    /// Detects the lockfile version and dispatches to the appropriate format.
    ///
    /// # Errors
    ///
    /// Returns [`PnpmParseError`] if the YAML is invalid, the `lockfileVersion`
    /// field is missing, or the version is unsupported.
    pub fn parse(content: &str) -> Result<Self, PnpmParseError> {
        // pnpm v11 uses multi-document YAML (env lockfile + main lockfile).
        // The main lockfile is always the last document.
        let yaml_content = content
            .rsplit_once("\n---")
            .map_or(content, |(_, last)| last);

        // First pass: detect lockfile version.
        let detect: VersionDetect = serde_saphyr::from_str(yaml_content).map_err(|e| {
            // Distinguish genuine YAML syntax errors from a missing field:
            // re-parse into a throwaway type — if *that* also fails the YAML is broken.
            if serde_saphyr::from_str::<serde::de::IgnoredAny>(yaml_content).is_err() {
                PnpmParseError::Yaml(e)
            } else {
                PnpmParseError::MissingVersion
            }
        })?;

        let version_str = match detect.lockfile_version {
            VersionValue::Number(n) => n.to_string(),
            VersionValue::String(s) => s,
        };

        let major = parse_major_version(&version_str)
            .ok_or_else(|| PnpmParseError::UnsupportedVersion(version_str.clone()))?;

        // Second pass: deserialize the full lockfile into the correct typed struct.
        match major {
            5 => {
                let mut lock: PnpmLockPackages = serde_saphyr::from_str(yaml_content)?;
                Ok(Self::V5 {
                    importers: lock.take_importers(),
                    packages: lock.packages,
                })
            }
            6 => {
                let mut lock: PnpmLockPackages = serde_saphyr::from_str(yaml_content)?;
                Ok(Self::V6 {
                    importers: lock.take_importers(),
                    packages: lock.packages,
                })
            }
            9 => {
                let mut lock: PnpmLockPackages = serde_saphyr::from_str(yaml_content)?;
                Ok(Self::V9 {
                    importers: lock.take_importers(),
                    packages: lock.packages,
                    #[cfg(any(feature = "catalog", feature = "graph"))]
                    catalogs: lock.catalogs,
                    #[cfg(feature = "graph")]
                    snapshots: lock.snapshots,
                })
            }
            13 => Ok(serde_saphyr::from_str::<v13::Lockfile>(yaml_content)?.into()),
            _ => Err(PnpmParseError::UnsupportedVersion(version_str)),
        }
    }

    /// Returns a reference to the package entries for engine extraction.
    #[must_use]
    pub fn entries(&self) -> &HashMap<String, PnpmPackageEntry> {
        match self {
            Self::V5 { packages, .. } | Self::V6 { packages, .. } | Self::V9 { packages, .. } => {
                packages
            }
        }
    }

    /// Returns the root importer (`.`), which lists the directly-declared
    /// dependencies of `package.json` and their resolved versions.
    #[must_use]
    pub fn root_importer(&self) -> Option<&PnpmImporter> {
        self.importers().get(".")
    }

    fn is_v5(&self) -> bool {
        matches!(self, Self::V5 { .. })
    }

    /// All importers (root `.` plus workspace members).
    #[must_use]
    pub fn importers(&self) -> &HashMap<String, PnpmImporter> {
        match self {
            Self::V5 { importers, .. }
            | Self::V6 { importers, .. }
            | Self::V9 { importers, .. } => importers,
        }
    }
}

impl LockfileEngines for PnpmLockfile {
    fn engines_iter(&self) -> Box<dyn Iterator<Item = (&str, &Engines)> + '_> {
        Box::new(self.entries().iter().filter_map(|(key, entry)| {
            entry
                .engines
                .as_ref()
                .map(|e| (pkg_key_name(key, self.is_v5()), e))
        }))
    }
}

impl LockfileVersions for PnpmLockfile {
    fn version_for(&self, name: &str) -> Option<&str> {
        self.root_importer()
            .into_iter()
            .chain(self.importers().values())
            .find_map(|importer| importer.version_of(name))
    }

    fn project_version(&self, dir: &str, name: &str, _range: &str) -> Option<&str> {
        self.importers().get(dir)?.version_of(name)
    }

    fn has_project(&self, dir: &str) -> bool {
        self.importers().is_empty() || self.importers().contains_key(dir)
    }

    /// pnpm only records the catalog entries an importer uses, so a missing one
    /// has no resolution. v5/v6 lockfiles predate catalogs.
    #[cfg(feature = "catalog")]
    fn catalog_version(&self, catalog: Option<&str>, name: &str) -> Option<&str> {
        match self {
            Self::V9 { catalogs, .. } => catalogs
                .get(catalog.unwrap_or("default"))?
                .get(name)
                .map(ImporterDep::version),
            Self::V5 { .. } | Self::V6 { .. } => self.version_for(name),
        }
    }
}

/// The catalog entry of `name` that a `catalog:` specifier refers to.
fn catalog_entry<'a>(
    catalogs: &'a Catalogs,
    specifier: &str,
    name: &str,
) -> Option<&'a ImporterDep> {
    let catalog = match specifier.strip_prefix("catalog:")? {
        "" => "default",
        catalog => catalog,
    };
    catalogs.get(catalog)?.get(name)
}

/// Split a `packages`/`snapshots` key into `(name, version-with-peer-suffix)`,
/// both slices of `key`. `None` when the key carries no version.
///
/// - v5: `/name/1.2.3`, `/@scope/name/1.2.3`, `/name/1.2.3_peer@1.0.0`
/// - v6: `/name@1.2.3(peer)`, `/@scope/name@1.2.3`
/// - v9: `name@1.2.3(peer)`, `@scope/name@1.2.3`
fn split_pkg_key(key: &str, v5: bool) -> Option<(&str, &str)> {
    let k = key.strip_prefix('/').unwrap_or(key);
    if !v5 && let Some(idx) = find_name_version_at(k) {
        return Some((&k[..idx], &k[idx + 1..]));
    }
    // v5 slash form: version is the segment after the last `/` (a v5 peer
    // suffix spells `/` as `+`).
    k.rsplit_once('/')
}

#[cfg(feature = "graph")]
fn parse_pkg_key(key: &str, v5: bool) -> Option<(String, String)> {
    split_pkg_key(key, v5).map(|(name, version)| (name.to_string(), version.to_string()))
}

/// Package name from a `packages`/`snapshots` key, as a slice of the key.
///
/// `/typescript@5.4.5` -> `typescript`, `/@scope/pkg/1.2.3` -> `@scope/pkg`,
/// `foo@1.0.0(react@18.2.0)` -> `foo`.
fn pkg_key_name(key: &str, v5: bool) -> &str {
    let k = key.strip_prefix('/').unwrap_or(key);
    split_pkg_key(key, v5).map_or(k, |(name, _)| name)
}

/// Index of the `@` separating name from version: ignores a leading scope `@`
/// and only looks before any `(` peer suffix.
fn find_name_version_at(k: &str) -> Option<usize> {
    let stop = k.find('(').unwrap_or(k.len());
    k[..stop].rfind('@').filter(|&i| i > 0)
}

/// Strip the pnpm peer-context suffix: `1.2.3(react@18.2.0)` → `1.2.3`, and the
/// v5 form `17.0.2_react@17.0.2` → `17.0.2`. A `link:` path or a URL holding a
/// `_` is kept whole.
fn strip_peer_suffix(v: &str) -> &str {
    let v = v.split_once('(').map_or(v, |(s, _)| s);
    match v.split_once('_') {
        Some((version, _))
            if version.starts_with(|c: char| c.is_ascii_digit())
                && !version.contains([':', '/']) =>
        {
            version
        }
        _ => v,
    }
}

/// A node-source entry: `(key, dependencies, optionalDependencies)`.
#[cfg(feature = "graph")]
type GraphEntry<'a> = (
    &'a String,
    &'a Option<HashMap<String, String>>,
    &'a Option<HashMap<String, String>>,
);

#[cfg(feature = "graph")]
impl PnpmLockfile {
    /// Node-source entries: v9 → `snapshots`, v5/v6 → `packages`, each yielding
    /// `(key, dependencies, optionalDependencies)`.
    fn graph_entries(&self) -> Vec<GraphEntry<'_>> {
        match self {
            Self::V9 { snapshots, .. } => snapshots
                .iter()
                .map(|(k, e)| (k, &e.dependencies, &e.optional_dependencies))
                .collect(),
            Self::V5 { packages, .. } | Self::V6 { packages, .. } => packages
                .iter()
                .map(|(k, e)| (k, &e.dependencies, &e.optional_dependencies))
                .collect(),
        }
    }

    /// Build the lookup key for a dependency `value` in this lockfile's format.
    fn dep_key(&self, name: &str, value: &str) -> String {
        match self {
            Self::V9 { .. } => format!("{name}@{value}"),
            Self::V6 { .. } => format!("/{name}@{value}"),
            Self::V5 { .. } => format!("/{name}/{value}"),
        }
    }

    /// Resolve a dependency `(name, value)` to a node index, retrying with the
    /// peer suffix stripped on a miss. The value of an `npm:` alias is itself
    /// the key of the package it stands for.
    fn resolve_dep(
        &self,
        name: &str,
        value: &str,
        key_to_idx: &HashMap<String, usize>,
    ) -> Option<usize> {
        [value, strip_peer_suffix(value)]
            .into_iter()
            .find_map(|value| {
                key_to_idx
                    .get(&self.dep_key(name, value))
                    .or_else(|| key_to_idx.get(value))
                    .copied()
            })
    }
}

#[cfg(feature = "graph")]
impl LockfileGraph for PnpmLockfile {
    /// Which project `package_json` belongs to is unknown here: the direct
    /// dependencies are those of every importer, root and members.
    fn dep_graph(&self, _package_json: &PackageJson) -> Result<LockGraph, GraphError> {
        Ok(self.graph_of(|_| true))
    }

    fn project_graph(
        &self,
        _package_json: &PackageJson,
        dir: &str,
    ) -> Result<LockGraph, GraphError> {
        if !self.has_project(dir) {
            return Err(GraphError::Other(format!(
                "pnpm-lock.yaml does not list the project `{dir}`"
            )));
        }
        Ok(self.graph_of(|importer| importer == dir))
    }
}

#[cfg(feature = "graph")]
impl PnpmLockfile {
    /// The graph of every package, with the dependencies of the importers
    /// `selected` picks as roots.
    fn graph_of(&self, selected: impl Fn(&str) -> bool) -> LockGraph {
        let mut graph = LockGraph::default();
        let mut key_to_idx: HashMap<String, usize> = HashMap::new();

        let mut entries = self.graph_entries();
        entries.sort_by(|a, b| a.0.cmp(b.0));

        // Phase 1: one node per parseable key.
        for (key, _, _) in &entries {
            if let Some((name, raw_version)) = parse_pkg_key(key, self.is_v5()) {
                let idx = graph.nodes.len();
                graph.nodes.push(LockGraphNode {
                    name,
                    version: strip_peer_suffix(&raw_version).to_string(),
                    deps: Vec::new(),
                });
                key_to_idx.insert((*key).clone(), idx);
            }
        }

        // Phase 2: edges from `dependencies` + `optionalDependencies`.
        for (key, deps, opt) in &entries {
            let Some(&from) = key_to_idx.get(*key) else {
                continue;
            };
            let mut edges: Vec<(String, String, bool)> = Vec::new();
            if let Some(d) = deps {
                edges.extend(d.iter().map(|(n, v)| (n.clone(), v.clone(), false)));
            }
            if let Some(d) = opt {
                edges.extend(d.iter().map(|(n, v)| (n.clone(), v.clone(), true)));
            }
            edges.sort();
            for (name, value, optional) in edges {
                if value.starts_with("link:") || value.starts_with("file:") {
                    continue;
                }
                if let Some(node) = self.resolve_dep(&name, &value, &key_to_idx) {
                    graph.nodes[from]
                        .deps
                        .push(LockGraphEdge { node, optional });
                }
            }
        }

        // Roots: every bucket of the selected importers.
        let importers = self.importers();
        let mut importer_keys: Vec<&String> = importers.keys().filter(|id| selected(id)).collect();
        importer_keys.sort();
        for ik in importer_keys {
            let importer = &importers[ik];
            let buckets = [
                (RootDepKind::Dependencies, &importer.dependencies),
                (RootDepKind::DevDependencies, &importer.dev_dependencies),
                (
                    RootDepKind::OptionalDependencies,
                    &importer.optional_dependencies,
                ),
            ];
            for (kind, bucket) in buckets {
                let mut names: Vec<&String> = bucket.keys().collect();
                names.sort();
                for name in names {
                    let dep = &bucket[name];
                    let raw = dep.raw_version();
                    if raw.starts_with("link:") || raw.starts_with("file:") {
                        continue;
                    }
                    let range = self.declared_range(name, dep).to_string();
                    if let Some(node) = self.resolve_dep(name, raw, &key_to_idx) {
                        graph.roots.push(LockGraphRoot { kind, range, node });
                    }
                }
            }
        }

        graph
    }

    /// The range an importer declares for `name`, read from the catalog when
    /// the specifier is `catalog:`.
    fn declared_range<'a>(&'a self, name: &str, dep: &'a ImporterDep) -> &'a str {
        let specifier = dep.specifier().unwrap_or("*");
        let Self::V9 { catalogs, .. } = self else {
            return specifier;
        };
        catalog_entry(catalogs, specifier, name)
            .and_then(ImporterDep::specifier)
            .unwrap_or(specifier)
    }
}

#[cfg(test)]
mod versions_tests {
    use super::*;

    #[test]
    fn version_strips_pnpm_peer_suffix() {
        let dep = ImporterDep::Object {
            specifier: Some("^1.0.0".into()),
            version: "1.6.0(qux@20.0.0)".into(),
        };
        assert_eq!(dep.version(), "1.6.0");
    }

    #[test]
    fn version_returns_plain_v5_string_unchanged() {
        let dep = ImporterDep::Version("4.17.21".into());
        assert_eq!(dep.version(), "4.17.21");
    }

    #[test]
    fn version_for_resolves_dev_and_optional() {
        let v9 = "
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      foo:
        specifier: ^4.0.0
        version: 4.17.21
    devDependencies:
      baz:
        specifier: ^1.0.0
        version: 1.6.0
    optionalDependencies:
      qux:
        specifier: ^2.3.0
        version: 2.3.3
packages: {}
";
        let lock = PnpmLockfile::parse(v9).expect("parse");
        assert_eq!(lock.version_for("foo"), Some("4.17.21"));
        assert_eq!(lock.version_for("baz"), Some("1.6.0"));
        assert_eq!(lock.version_for("qux"), Some("2.3.3"));
        assert_eq!(lock.version_for("missing"), None);
    }

    #[test]
    fn version_for_handles_v5_string_form() {
        let v5 = "
lockfileVersion: 5.4
importers:
  .:
    dependencies:
      foo: 4.17.21
packages: {}
";
        let lock = PnpmLockfile::parse(v5).expect("parse");
        assert_eq!(lock.version_for("foo"), Some("4.17.21"));
    }

    #[test]
    fn version_for_strips_v5_peer_suffix() {
        let v5 = "
lockfileVersion: 5.4
importers:
  .:
    dependencies:
      react-dom: 17.0.2_react@17.0.2
      styled: 5.3.0_3h3iyzpcmxfjzlxn5dwkhprxpu
packages: {}
";
        let lock = PnpmLockfile::parse(v5).expect("parse");
        assert_eq!(lock.version_for("react-dom"), Some("17.0.2"));
        assert_eq!(lock.version_for("styled"), Some("5.3.0"));
    }

    #[test]
    fn strip_peer_suffix_keeps_paths_and_urls_whole() {
        assert_eq!(strip_peer_suffix("link:../my_lib"), "link:../my_lib");
        assert_eq!(
            strip_peer_suffix("https://example.com/my_pkg-1.0.0.tgz"),
            "https://example.com/my_pkg-1.0.0.tgz"
        );
    }

    #[cfg(feature = "catalog")]
    #[test]
    fn catalog_version_reads_named_catalogs() {
        let v9 = "
lockfileVersion: '9.0'
catalogs:
  default:
    lodash:
      specifier: ^4.17.0
      version: 4.17.21
  react17:
    react:
      specifier: ^17.0.0
      version: 17.0.2
  react18:
    react:
      specifier: ^18.0.0
      version: 18.2.0
    react-dom:
      specifier: ^18.0.0
      version: 18.2.0(react@18.2.0)
importers:
  .:
    dependencies:
      lodash:
        specifier: 'catalog:'
        version: 4.17.21
      react:
        specifier: catalog:react18
        version: 18.2.0
  packages/legacy:
    dependencies:
      react:
        specifier: catalog:react17
        version: 17.0.2
packages: {}
";
        let lock = PnpmLockfile::parse(v9).expect("parse");
        assert_eq!(lock.catalog_version(None, "lodash"), Some("4.17.21"));
        assert_eq!(
            lock.catalog_version(Some("react17"), "react"),
            Some("17.0.2")
        );
        assert_eq!(
            lock.catalog_version(Some("react18"), "react"),
            Some("18.2.0")
        );
        assert_eq!(
            lock.catalog_version(Some("react18"), "react-dom"),
            Some("18.2.0")
        );
        assert_eq!(lock.catalog_version(Some("react17"), "lodash"), None);
        assert_eq!(lock.catalog_version(Some("missing"), "react"), None);
    }

    #[cfg(feature = "catalog")]
    #[test]
    fn catalog_version_without_catalogs_section() {
        let importers = "
importers:
  .:
    dependencies:
      react:
        specifier: ^18.0.0
        version: 18.2.0
packages: {}
";
        let v9 = PnpmLockfile::parse(&format!("lockfileVersion: '9.0'{importers}")).expect("parse");
        assert_eq!(v9.catalog_version(Some("react17"), "react"), None);
        let v6 = PnpmLockfile::parse(&format!("lockfileVersion: '6.0'{importers}")).expect("parse");
        assert_eq!(v6.catalog_version(None, "react"), Some("18.2.0"));
    }
}

/// Extract the integer major version from a version string like `"5.4"` or `"9.0"`.
fn parse_major_version(version: &str) -> Option<u64> {
    let clean = version.trim_matches(|c: char| !c.is_ascii_digit() && c != '.');
    clean.split('.').next()?.parse().ok()
}

// --- Internal serde types ---

/// Handles `lockfileVersion` being either a YAML number (5.4) or a quoted string ('6.0').
#[derive(Deserialize)]
#[serde(untagged)]
enum VersionValue {
    Number(f64),
    String(String),
}

/// Minimal struct for version detection (first pass).
#[derive(Deserialize)]
struct VersionDetect {
    #[serde(alias = "lockfileVersion")]
    lockfile_version: VersionValue,
}

/// Shared struct for all lockfile versions.
/// `#[serde(deny_unknown_fields)]` is NOT used so extra fields
/// (like `snapshots`, `settings`) are silently ignored.
#[derive(Deserialize)]
struct PnpmLockPackages {
    #[serde(default)]
    packages: HashMap<String, PnpmPackageEntry>,
    #[serde(default)]
    importers: HashMap<String, RawImporter>,
    // Without a workspace, v5 and v6 have the root importer's fields up here.
    #[serde(default)]
    specifiers: HashMap<String, String>,
    #[serde(default)]
    dependencies: HashMap<String, ImporterDep>,
    #[serde(default, rename = "devDependencies")]
    dev_dependencies: HashMap<String, ImporterDep>,
    #[serde(default, rename = "optionalDependencies")]
    optional_dependencies: HashMap<String, ImporterDep>,
    #[cfg(any(feature = "catalog", feature = "graph"))]
    #[serde(default)]
    catalogs: Catalogs,
    #[cfg(feature = "graph")]
    #[serde(default)]
    snapshots: HashMap<String, PnpmSnapshotEntry>,
}

/// An importer as written: v5 lists the specifiers apart from the versions.
#[derive(Deserialize)]
struct RawImporter {
    #[serde(default)]
    specifiers: HashMap<String, String>,
    #[serde(flatten)]
    importer: PnpmImporter,
}

impl PnpmLockPackages {
    fn take_importers(&mut self) -> HashMap<String, PnpmImporter> {
        if self.importers.is_empty() {
            let root = RawImporter {
                specifiers: std::mem::take(&mut self.specifiers),
                importer: PnpmImporter {
                    dependencies: std::mem::take(&mut self.dependencies),
                    dev_dependencies: std::mem::take(&mut self.dev_dependencies),
                    optional_dependencies: std::mem::take(&mut self.optional_dependencies),
                },
            };
            return HashMap::from([(".".to_string(), root.resolve())]);
        }
        self.importers
            .drain()
            .map(|(id, importer)| (id, importer.resolve()))
            .collect()
    }
}

impl RawImporter {
    /// The importer with the specifiers of v5 next to their versions, as in v6.
    fn resolve(self) -> PnpmImporter {
        let Self {
            mut specifiers,
            mut importer,
        } = self;
        for (name, dep) in importer
            .dependencies
            .iter_mut()
            .chain(&mut importer.dev_dependencies)
            .chain(&mut importer.optional_dependencies)
        {
            if let ImporterDep::Version(version) = dep
                && let Some(specifier) = specifiers.remove(name)
            {
                *dep = ImporterDep::Object {
                    specifier: Some(specifier),
                    version: std::mem::take(version),
                };
            }
        }
        importer
    }
}

#[cfg(test)]
#[cfg(feature = "graph")]
#[allow(clippy::unwrap_used)]
mod graph_tests {
    use super::*;

    /// pnpm `dep_graph` ignores `package_json` (roots come from importers).
    fn empty_pkg() -> PackageJson {
        serde_saphyr::from_str("{}").unwrap()
    }

    #[test]
    fn v9_resolves_snapshot_edges_with_peer_suffix() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      a:
        specifier: ^1.0.0
        version: 1.2.0
packages:
  a@1.2.0: {}
  b@2.0.0: {}
snapshots:
  a@1.2.0:
    dependencies:
      b: 2.0.0(c@1.0.0)
  b@2.0.0(c@1.0.0): {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        let a = &graph.nodes[graph.roots[0].node];
        assert_eq!((a.name.as_str(), a.version.as_str()), ("a", "1.2.0"));
        let b = &graph.nodes[a.deps[0].node];
        assert_eq!((b.name.as_str(), b.version.as_str()), ("b", "2.0.0"));
        assert_eq!(graph.roots[0].range, "^1.0.0");
    }

    #[test]
    fn v9_optional_dependency_flagged() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      a:
        specifier: ^1.0.0
        version: 1.2.0
packages: {}
snapshots:
  a@1.2.0:
    optionalDependencies:
      b: 2.0.0
  b@2.0.0: {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        let a = &graph.nodes[graph.roots[0].node];
        assert_eq!(a.deps.len(), 1);
        assert!(a.deps[0].optional);
        assert_eq!(graph.nodes[a.deps[0].node].name, "b");
    }

    #[test]
    fn v9_workspace_importer_roots_and_link_skipped() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      a:
        specifier: ^1.0.0
        version: 1.2.0
  packages/app:
    dependencies:
      b:
        specifier: ^2.0.0
        version: 2.0.0
      local:
        specifier: workspace:*
        version: link:../local
packages: {}
snapshots:
  a@1.2.0: {}
  b@2.0.0: {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        // a from root importer, b from workspace importer; local (link:) skipped.
        assert_eq!(graph.roots.len(), 2);
        let names: Vec<&str> = graph
            .roots
            .iter()
            .map(|r| graph.nodes[r.node].name.as_str())
            .collect();
        assert!(names.contains(&"a"));
        assert!(names.contains(&"b"));
    }

    #[rstest::rstest]
    #[case::v9("'9.0'", "bar@1.0.0")]
    #[case::v6("'6.0'", "/bar@1.0.0")]
    #[case::v5("5.4", "/bar/1.0.0")]
    fn alias_resolves_to_the_package_it_stands_for(#[case] version: &str, #[case] key: &str) {
        let section = if version == "'9.0'" {
            "snapshots"
        } else {
            "packages"
        };
        let lock = PnpmLockfile::parse(&format!(
            "
lockfileVersion: {version}
importers:
  .:
    dependencies:
      my-bar: {{specifier: 'npm:bar@^1.0.0', version: {key}}}
{section}:
  {key}:
    dependencies: {{nested-bar: {key}}}
"
        ))
        .expect("parse");
        let graph = lock.dep_graph(&empty_pkg()).expect("graph");
        assert_eq!(graph.roots.len(), 1);
        assert_eq!(graph.nodes[graph.roots[0].node].name, "bar");
        assert_eq!(graph.nodes[0].deps.len(), 1);
    }

    #[rstest::rstest]
    #[case::default("catalog:", "^1.0.0")]
    #[case::named("catalog:next", "^2.0.0-0")]
    #[case::missing("catalog:nope", "catalog:nope")]
    fn root_range_comes_from_the_catalog(#[case] specifier: &str, #[case] expected: &str) {
        let lock = PnpmLockfile::parse(&format!(
            "
lockfileVersion: '9.0'
catalogs:
  default:
    foo: {{specifier: ^1.0.0, version: 1.0.0}}
  next:
    foo: {{specifier: ^2.0.0-0, version: 1.0.0}}
importers:
  .:
    dependencies:
      foo: {{specifier: '{specifier}', version: 1.0.0}}
snapshots:
  foo@1.0.0: {{}}
"
        ))
        .expect("parse");
        let graph = lock.dep_graph(&empty_pkg()).expect("graph");
        assert_eq!(graph.roots[0].range, expected);
    }

    #[rstest::rstest]
    #[case::v5(
        "
lockfileVersion: 5.4
specifiers:
  foo: ^1.0.0
  my-bar: npm:bar@^2.0.0
dependencies:
  foo: 1.2.3
devDependencies:
  my-bar: /bar/2.1.0
packages:
  /foo/1.2.3: {}
  /bar/2.1.0: {}
"
    )]
    #[case::v5_workspace(
        "
lockfileVersion: 5.4
importers:
  .:
    specifiers:
      foo: ^1.0.0
      my-bar: npm:bar@^2.0.0
    dependencies:
      foo: 1.2.3
    devDependencies:
      my-bar: /bar/2.1.0
packages:
  /foo/1.2.3: {}
  /bar/2.1.0: {}
"
    )]
    #[case::v6(
        "
lockfileVersion: '6.0'
dependencies:
  foo:
    specifier: ^1.0.0
    version: 1.2.3
devDependencies:
  my-bar:
    specifier: npm:bar@^2.0.0
    version: /bar@2.1.0
packages:
  /foo@1.2.3: {}
  /bar@2.1.0: {}
"
    )]
    fn root_dependencies_of_older_formats(#[case] content: &str) {
        let lock = PnpmLockfile::parse(content).unwrap();
        assert_eq!(lock.project_version(".", "foo", "^1.0.0"), Some("1.2.3"));
        assert!(!lock.has_project("packages/a"));
        let graph = lock.project_graph(&empty_pkg(), ".").unwrap();
        let roots: Vec<_> = graph
            .roots
            .iter()
            .map(|root| (graph.nodes[root.node].name.as_str(), root.range.as_str()))
            .collect();
        assert_eq!(roots, [("foo", "^1.0.0"), ("bar", "npm:bar@^2.0.0")]);
    }

    #[test]
    fn v6_slash_at_keys_with_package_deps() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: '6.0'
importers:
  .:
    dependencies:
      a:
        specifier: ^1.0.0
        version: 1.2.0
packages:
  /a@1.2.0:
    dependencies:
      b: 2.0.0
  /b@2.0.0: {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        let a = &graph.nodes[graph.roots[0].node];
        assert_eq!((a.name.as_str(), a.version.as_str()), ("a", "1.2.0"));
        let b = &graph.nodes[a.deps[0].node];
        assert_eq!((b.name.as_str(), b.version.as_str()), ("b", "2.0.0"));
    }

    #[test]
    fn v5_slash_keys_and_wildcard_range() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: 5.4
importers:
  .:
    dependencies:
      a: 1.2.0
packages:
  /a/1.2.0:
    dependencies:
      b: 2.0.0
  /b/2.0.0: {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        let a = &graph.nodes[graph.roots[0].node];
        assert_eq!((a.name.as_str(), a.version.as_str()), ("a", "1.2.0"));
        // v5 importer Version form carries no specifier → wildcard range.
        assert_eq!(graph.roots[0].range, "*");
        let b = &graph.nodes[a.deps[0].node];
        assert_eq!((b.name.as_str(), b.version.as_str()), ("b", "2.0.0"));
    }

    #[test]
    fn v5_peer_suffixed_keys_and_values() {
        let lock = PnpmLockfile::parse(
            "
lockfileVersion: 5.4
importers:
  .:
    dependencies:
      react-dom: 17.0.2_react@17.0.2
packages:
  /react-dom/17.0.2_react@17.0.2:
    dependencies:
      react: 17.0.2
  /react/17.0.2: {}
",
        )
        .unwrap();
        let graph = lock.dep_graph(&empty_pkg()).unwrap();
        let root = &graph.nodes[graph.roots[0].node];
        assert_eq!(
            (root.name.as_str(), root.version.as_str()),
            ("react-dom", "17.0.2")
        );
        let react = &graph.nodes[root.deps[0].node];
        assert_eq!(
            (react.name.as_str(), react.version.as_str()),
            ("react", "17.0.2")
        );
    }

    #[test]
    fn parse_pkg_key_handles_all_forms() {
        assert_eq!(
            parse_pkg_key("/a/1.2.0", true),
            Some(("a".into(), "1.2.0".into()))
        );
        assert_eq!(
            parse_pkg_key("/@scope/name/1.2.0_@babel+core@7.0.0", true),
            Some(("@scope/name".into(), "1.2.0_@babel+core@7.0.0".into()))
        );
        assert_eq!(
            parse_pkg_key("/a@1.2.0(peer@1.0.0)", false),
            Some(("a".into(), "1.2.0(peer@1.0.0)".into()))
        );
        assert_eq!(
            parse_pkg_key("@scope/name@1.2.0", false),
            Some(("@scope/name".into(), "1.2.0".into()))
        );
    }
}

#[cfg(test)]
mod key_tests {
    use super::pkg_key_name;

    #[test]
    fn pkg_key_name_handles_all_forms() {
        assert_eq!(pkg_key_name("/a/1.2.0", true), "a");
        assert_eq!(pkg_key_name("/@scope/name/1.2.0", true), "@scope/name");
        assert_eq!(
            pkg_key_name("/react-dom/17.0.2_react@17.0.2", true),
            "react-dom"
        );
        assert_eq!(pkg_key_name("/a@1.2.0", false), "a");
        assert_eq!(pkg_key_name("/a@1.2.0(peer@1.0.0)", false), "a");
        assert_eq!(pkg_key_name("a@1.2.0(peer@1.0.0)", false), "a");
        assert_eq!(pkg_key_name("@scope/name@1.2.0", false), "@scope/name");
        assert_eq!(pkg_key_name("a", false), "a");
    }
}
