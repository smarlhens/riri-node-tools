//! Core logic for `npm-check-deprecations`.

pub mod analyze;
#[cfg(feature = "cli")]
pub mod cli;
pub mod registry;
pub mod render;

pub use analyze::Report;
pub use riri_common::{LockGraph, NpmrcRegistryConfig};

use riri_semver_range::ParsedRange;
use semver::Version;
use serde::Deserialize;
use std::collections::HashMap;

/// Deprecation [`Report`](analyze::Report) for an in-memory lockfile, against a
/// caller-supplied [`DeprecationSource`].
///
/// `lockfile_type` is `"npm"`, `"pnpm"`, or `"yarn"`.
///
/// # Errors
/// Parse failures, an unknown `lockfile_type`, or a `source` failure.
pub fn check_deprecations(
    package_json: &str,
    lockfile_content: &str,
    lockfile_type: &str,
    source: &dyn DeprecationSource,
) -> anyhow::Result<analyze::Report> {
    use anyhow::Context as _;
    use riri_common::{PackageJson, PackageManager};

    let pkg: PackageJson =
        serde_json::from_str(package_json).context("failed to parse package.json")?;

    let manager = PackageManager::from_str_lowercase(lockfile_type)
        .ok_or_else(|| anyhow::anyhow!("unknown lockfile type: {lockfile_type}"))?;
    let graph = riri_lockfile::parse_lockfile(manager, lockfile_content)
        .with_context(|| format!("failed to parse {}", manager.lockfile_name()))?
        .graph()
        .dep_graph(&pkg)
        .map_err(|e| anyhow::anyhow!("failed to build dependency graph: {e}"))?;

    let project_name = pkg.name.clone().unwrap_or_else(|| "project".to_string());
    analyze::analyze(&graph, &project_name, source).map_err(|error| anyhow::anyhow!(error))
}

/// [`check_deprecations`] against the live npm registry.
///
/// `registry` defaults to <https://registry.npmjs.org>; `.npmrc` is not
/// consulted, so private registries need it passed explicitly.
///
/// # Errors
/// Parse failures, an unknown `lockfile_type`, or registry/auth failures.
#[cfg(feature = "http")]
pub fn check_deprecations_from_content(
    package_json: &str,
    lockfile_content: &str,
    lockfile_type: &str,
    registry: Option<String>,
) -> anyhow::Result<analyze::Report> {
    let client = registry::RegistryClient::new(NpmrcRegistryConfig::default(), registry);
    check_deprecations(package_json, lockfile_content, lockfile_type, &client)
}

/// `deprecated` is a string message in the wild, but some packuments carry a
/// boolean.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum DeprecatedField {
    Message(String),
    Flag(bool),
}

/// One version entry of an abbreviated packument.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PackumentVersion {
    #[serde(default)]
    pub deprecated: Option<DeprecatedField>,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    #[serde(default, rename = "optionalDependencies")]
    pub optional_dependencies: HashMap<String, String>,
}

impl PackumentVersion {
    #[must_use]
    pub fn is_deprecated(&self) -> bool {
        match &self.deprecated {
            Some(DeprecatedField::Message(m)) => !m.is_empty(),
            Some(DeprecatedField::Flag(f)) => *f,
            None => false,
        }
    }

    /// Full deprecation message, when one exists (JSON output keeps it whole;
    /// the tree renderer shows only the first line).
    #[must_use]
    pub fn deprecation_message(&self) -> Option<&str> {
        match &self.deprecated {
            Some(DeprecatedField::Message(m)) if !m.is_empty() => Some(m),
            _ => None,
        }
    }

    /// Ranges declared for the package `name` across runtime + optional deps,
    /// `npm:` aliases of it included: those that admit `version`, since each may
    /// have installed it. When none does, the one under the package's own name
    /// goes before those of its aliases.
    #[must_use]
    pub fn declared_ranges(&self, name: &str, version: &str) -> Vec<&str> {
        let mut declared: Vec<(&str, &str)> = self
            .dependencies
            .iter()
            .chain(&self.optional_dependencies)
            .filter_map(|(key, specifier)| {
                let (target, range) = package_and_range(key, specifier);
                (target == name).then_some((key.as_str(), range))
            })
            .collect();
        declared.sort_by_key(|&(key, _)| (key != name, key));

        let version = Version::parse(version).ok();
        let mut ranges: Vec<&str> = Vec::new();
        for &(_, range) in &declared {
            let admits = version.as_ref().is_some_and(|version| {
                ParsedRange::parse(range).is_ok_and(|range| range.satisfies(version))
            });
            if admits && !ranges.contains(&range) {
                ranges.push(range);
            }
        }
        if ranges.is_empty() {
            ranges.extend(declared.first().map(|&(_, range)| range));
        }
        ranges
    }
}

/// The package and range a dependency stands for: those of its target for an
/// `npm:` alias (`npm:foo@^1.0.0`), its own name and range otherwise.
pub(crate) fn package_and_range<'a>(name: &'a str, specifier: &'a str) -> (&'a str, &'a str) {
    let Some(target) = specifier.strip_prefix("npm:") else {
        return (name, specifier);
    };
    match target.rfind('@') {
        Some(at) if at > 0 => (&target[..at], &target[at + 1..]),
        // Yarn also takes a bare range after the protocol.
        _ if ParsedRange::parse(target).is_ok() => (name, target),
        _ => (target, "*"),
    }
}

/// Abbreviated packument (`application/vnd.npm.install-v1+json`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Packument {
    #[serde(default, rename = "dist-tags")]
    pub dist_tags: HashMap<String, String>,
    #[serde(default)]
    pub versions: HashMap<String, PackumentVersion>,
}

impl Packument {
    #[must_use]
    pub fn latest(&self) -> Option<&str> {
        self.dist_tags.get("latest").map(String::as_str)
    }

    /// Newest non-deprecated, non-prerelease version.
    #[must_use]
    pub fn newest_non_deprecated(&self) -> Option<Version> {
        self.versions
            .iter()
            .filter(|(_, v)| !v.is_deprecated())
            .filter_map(|(k, _)| Version::parse(k).ok())
            .filter(|v| v.pre.is_empty())
            .max()
    }
}

/// Errors from a [`DeprecationSource`].
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("registry request for {name} failed: {detail}")]
    Request { name: String, detail: String },
}

/// Supplies packuments; the registry client implements this, tests stub it.
pub trait DeprecationSource: Sync {
    /// `Ok(None)` = package unknown to the registry (treated not deprecated).
    ///
    /// # Errors
    /// [`SourceError`] on network/auth failure.
    fn packument(&self, name: &str) -> Result<Option<Packument>, SourceError>;
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_abbreviated_packument() {
        let p: Packument = serde_json::from_str(
            r#"{
            "dist-tags": {"latest": "2.1.0"},
            "versions": {
                "1.0.0": {"deprecated": "use @foo/core instead", "dependencies": {"x": "^1.0.0"}},
                "2.1.0": {}
            }
        }"#,
        )
        .unwrap();
        assert!(p.versions["1.0.0"].is_deprecated());
        assert_eq!(
            p.versions["1.0.0"].deprecation_message(),
            Some("use @foo/core instead")
        );
        assert!(!p.versions["2.1.0"].is_deprecated());
        assert_eq!(p.latest(), Some("2.1.0"));
    }

    #[test]
    fn boolean_deprecated_field_handled() {
        let p: Packument = serde_json::from_str(
            r#"{"versions": {"1.0.0": {"deprecated": true}, "1.1.0": {"deprecated": false}, "1.2.0": {"deprecated": ""}}}"#,
        )
        .unwrap();
        assert!(p.versions["1.0.0"].is_deprecated());
        assert!(!p.versions["1.1.0"].is_deprecated());
        assert!(!p.versions["1.2.0"].is_deprecated()); // empty string = un-deprecated
    }

    #[test]
    fn newest_non_deprecated_skips_deprecated_and_prerelease() {
        let p: Packument = serde_json::from_str(
            r#"{"versions": {
            "1.0.0": {}, "2.0.0": {"deprecated": "bad"}, "1.5.0": {}, "3.0.0-beta.1": {}
        }}"#,
        )
        .unwrap();
        assert_eq!(p.newest_non_deprecated().unwrap().to_string(), "1.5.0");
    }
}
