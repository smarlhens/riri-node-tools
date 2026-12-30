//! The v13 layout of `pnpm-lock.yaml`, converted to the v9 one.
//!
//! pnpm publishes no specification for this format; its reader is the reference
//! (`pnpm/crates/lockfile/src/next_format` in pnpm/pnpm). Compared with v9:
//!
//! - `importers` is `projects`, and `catalogs` moved under `settings`;
//! - a version is only written when it does not follow from its specifier;
//! - a package has one `packages` entry, with no peer suffix in its key, and
//!   its resolved dependencies are in that entry instead of `snapshots`. What
//!   differs between the peer contexts it is installed in is listed under
//!   `snapshots` in the entry.

use crate::{
    Catalogs, ImporterDep, PnpmImporter, PnpmLockfile, PnpmPackageEntry, catalog_entry,
    find_name_version_at,
};
#[cfg(feature = "graph")]
use contexts::Contexts;
use riri_common::Engines;
use serde::Deserialize;
use std::collections::HashMap;

#[cfg(feature = "graph")]
mod contexts;

type Deps = HashMap<String, Dep>;

#[derive(Deserialize)]
pub(crate) struct Lockfile {
    #[serde(default)]
    settings: Settings,
    #[serde(default)]
    projects: HashMap<String, Project>,
    #[serde(default)]
    packages: HashMap<String, Package>,
}

#[derive(Default, Deserialize)]
struct Settings {
    #[serde(default)]
    catalogs: HashMap<String, Deps>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Project {
    /// The package name, when a `workspace:` dependency links to it.
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    dependencies: Deps,
    #[serde(default)]
    dev_dependencies: Deps,
    #[serde(default)]
    optional_dependencies: Deps,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Package {
    #[serde(default)]
    engines: Option<Engines>,
    #[cfg(feature = "graph")]
    #[serde(default)]
    dependencies: Deps,
    #[cfg(feature = "graph")]
    #[serde(default)]
    optional_dependencies: Deps,
    #[cfg(feature = "graph")]
    #[serde(default)]
    peer_dependencies: Deps,
    /// What each peer context adds to the three maps above, when there are several.
    #[cfg(feature = "graph")]
    #[serde(default)]
    snapshots: Vec<Snapshot>,
}

#[cfg(feature = "graph")]
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    #[serde(default)]
    dependencies: Deps,
    #[serde(default)]
    optional_dependencies: Deps,
    #[serde(default)]
    peer_dependencies: Deps,
}

/// A dependency. The string form is the specifier of a project dependency, a
/// catalog entry or a peer, and the resolved version of a package dependency.
#[derive(PartialEq, Deserialize)]
#[serde(untagged)]
enum Dep {
    Text(String),
    Map {
        #[serde(default)]
        specifier: Option<String>,
        #[serde(default)]
        version: Option<String>,
        /// The peers of the context meant, when the referrer does not tell.
        #[cfg(feature = "graph")]
        #[serde(default)]
        with: Deps,
        #[cfg(feature = "graph")]
        #[serde(default)]
        optional: bool,
        /// A peer needed by a dependency of the package, not by the package.
        #[cfg(feature = "graph")]
        #[serde(default)]
        below: bool,
    },
}

impl From<Lockfile> for PnpmLockfile {
    fn from(lock: Lockfile) -> Self {
        let catalogs: Catalogs = lock
            .settings
            .catalogs
            .iter()
            .map(|(name, entries)| {
                let entries = entries
                    .iter()
                    .map(|(alias, dep)| (alias.clone(), dep.resolve(catalog_version)))
                    .collect();
                (name.clone(), entries)
            })
            .collect();
        let implied = Implied::new(&catalogs, &lock);
        let importers: HashMap<String, PnpmImporter> = lock
            .projects
            .iter()
            .map(|(id, project)| (id.clone(), project.resolve(id, &implied)))
            .collect();
        #[cfg(feature = "graph")]
        let (importers, snapshots) = {
            let contexts = Contexts::new(&lock.packages, &lock.projects, &importers);
            let bound = importers
                .iter()
                .map(|(id, importer)| (id.clone(), contexts.bind_importer(id, importer)))
                .collect();
            (bound, contexts.snapshots())
        };

        let packages = lock
            .packages
            .into_iter()
            .map(|(key, package)| {
                let entry = PnpmPackageEntry {
                    engines: package.engines,
                    #[cfg(feature = "graph")]
                    dependencies: None,
                    #[cfg(feature = "graph")]
                    optional_dependencies: None,
                };
                (key, entry)
            })
            .collect();

        Self::V9 {
            packages,
            importers,
            #[cfg(any(feature = "catalog", feature = "graph"))]
            catalogs,
            #[cfg(feature = "graph")]
            snapshots,
        }
    }
}

impl Project {
    fn resolve(&self, id: &str, implied: &Implied) -> PnpmImporter {
        let bucket = |deps: &Deps| {
            deps.iter()
                .map(|(alias, dep)| {
                    let dep = dep.resolve(|specifier| implied.version(id, alias, specifier));
                    (alias.clone(), dep)
                })
                .collect()
        };
        PnpmImporter {
            dependencies: bucket(&self.dependencies),
            dev_dependencies: bucket(&self.dev_dependencies),
            optional_dependencies: bucket(&self.optional_dependencies),
        }
    }
}

impl Dep {
    /// This dependency with its version written out, `implied` giving the one
    /// that follows from a specifier.
    fn resolve(&self, implied: impl Fn(&str) -> String) -> ImporterDep {
        let (specifier, version) = match self {
            Self::Text(specifier) => (Some(specifier), None),
            Self::Map {
                specifier, version, ..
            } => (specifier.as_ref(), version.clone()),
        };
        ImporterDep::Object {
            specifier: specifier.cloned(),
            version: version
                .or_else(|| specifier.map(|s| implied(s)))
                .unwrap_or_default(),
        }
    }
}

/// What the version of a project dependency follows from when pnpm leaves it out.
struct Implied<'a> {
    catalogs: &'a Catalogs,
    /// The project each package name links to, by id. `None` when several do.
    linked: HashMap<&'a str, Option<&'a str>>,
    /// The path of each package installed as a copy, by name. As above.
    injected: HashMap<&'a str, Option<&'a str>>,
}

impl<'a> Implied<'a> {
    fn new(catalogs: &'a Catalogs, lock: &'a Lockfile) -> Self {
        let linked = lock
            .projects
            .iter()
            .filter_map(|(id, project)| Some((project.name.as_deref()?, id.as_str())));
        let injected = lock.packages.keys().filter_map(|key| {
            let (name, version) = split_alias_target(key);
            Some((name, version?.strip_prefix("file:")?))
        });
        Self {
            catalogs,
            linked: unambiguous(linked),
            injected: unambiguous(injected),
        }
    }

    /// The version `specifier` implies for `alias` in the project `id`. An
    /// exact version, or a reference with a protocol, stands for itself, and an
    /// `npm:` alias for its target. One that implies none is kept as is.
    fn version(&self, id: &str, alias: &str, specifier: &str) -> String {
        if let Some(target) = specifier.strip_prefix("workspace:") {
            return self
                .workspace_version(id, alias, target)
                .unwrap_or_else(|| specifier.to_string());
        }
        let Some(ImporterDep::Object { specifier, version }) =
            catalog_entry(self.catalogs, specifier, alias)
        else {
            return specifier
                .strip_prefix("npm:")
                .unwrap_or(specifier)
                .to_string();
        };
        match specifier.as_deref().and_then(|s| s.strip_prefix("npm:")) {
            Some(target) => format!("{}@{version}", split_alias_target(target).0),
            None => version.clone(),
        }
    }

    /// `link:` and the path to the project, or `file:` and its path when a copy
    /// is installed instead.
    fn workspace_version(&self, id: &str, alias: &str, target: &str) -> Option<String> {
        let name = match split_alias_target(target) {
            (name, Some(_)) => name,
            (_, None) => alias,
        };
        let get = |paths: &HashMap<&str, Option<&'a str>>| paths.get(name).copied().flatten();
        match (get(&self.injected), get(&self.linked)) {
            (Some(path), None) if name == alias => Some(format!("file:{path}")),
            (Some(path), None) => Some(format!("{name}@file:{path}")),
            (None, Some(project)) => Some(format!("link:{}", relative_path(id, project))),
            _ => None,
        }
    }
}

/// `pairs` as a map, a name given twice standing for nothing.
fn unambiguous<'a>(
    pairs: impl Iterator<Item = (&'a str, &'a str)>,
) -> HashMap<&'a str, Option<&'a str>> {
    let mut map = HashMap::new();
    for (name, path) in pairs {
        map.entry(name)
            .and_modify(|path| *path = None)
            .or_insert(Some(path));
    }
    map
}

/// The path from the project `from` to the project `to`, `.` being the root.
fn relative_path(from: &str, to: &str) -> String {
    let segments = |id: &'_ str| -> Vec<String> {
        id.split('/')
            .filter(|segment| !matches!(*segment, "" | "."))
            .map(str::to_string)
            .collect()
    };
    let (from, to) = (segments(from), segments(to));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let path: Vec<&str> = std::iter::repeat_n("..", from.len() - common)
        .chain(to[common..].iter().map(String::as_str))
        .collect();
    if path.is_empty() {
        ".".to_string()
    } else {
        path.join("/")
    }
}

/// The version a catalog entry's specifier implies: unlike a project's, it
/// leaves out the package an `npm:` alias stands for.
fn catalog_version(specifier: &str) -> String {
    specifier
        .strip_prefix("npm:")
        .and_then(|target| split_alias_target(target).1)
        .unwrap_or(specifier)
        .to_string()
}

/// `name@range` as `(name, range)`.
fn split_alias_target(target: &str) -> (&str, Option<&str>) {
    match find_name_version_at(target) {
        Some(at) => (&target[..at], Some(&target[at + 1..])),
        None => (target, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogs() -> Catalogs {
        let entry = |specifier: &str, version: &str| ImporterDep::Object {
            specifier: Some(specifier.to_string()),
            version: version.to_string(),
        };
        let default = HashMap::from([
            ("foo".to_string(), entry("^1.0.0", "1.2.3")),
            (
                "my-bar".to_string(),
                entry("npm:@scope/bar@^2.0.0", "2.1.0"),
            ),
        ]);
        HashMap::from([("default".to_string(), default)])
    }

    #[rstest::rstest]
    #[case::exact("foo", "1.2.3", "1.2.3")]
    #[case::alias("foo", "npm:@scope/bar@1.2.3", "@scope/bar@1.2.3")]
    #[case::catalog("foo", "catalog:", "1.2.3")]
    #[case::named_default_catalog("foo", "catalog:default", "1.2.3")]
    #[case::catalog_alias("my-bar", "catalog:", "@scope/bar@2.1.0")]
    #[case::missing_catalog("foo", "catalog:nope", "catalog:nope")]
    #[case::tool("node", "tool:24.6.0", "tool:24.6.0")]
    #[case::link("foo", "link:../foo", "link:../foo")]
    #[case::workspace("lib", "workspace:*", "link:../lib")]
    #[case::workspace_alias("foo", "workspace:lib@*", "link:../lib")]
    #[case::ambiguous_workspace("twice", "workspace:*", "workspace:*")]
    #[case::injected("copy", "workspace:^", "file:packages/copy")]
    #[case::injected_alias("foo", "workspace:copy@^", "copy@file:packages/copy")]
    fn project_version_follows_from_the_specifier(
        #[case] alias: &str,
        #[case] specifier: &str,
        #[case] expected: &str,
    ) {
        let catalogs = catalogs();
        let implied = Implied {
            catalogs: &catalogs,
            linked: HashMap::from([("lib", Some("packages/lib")), ("twice", None)]),
            injected: HashMap::from([("copy", Some("packages/copy"))]),
        };
        assert_eq!(implied.version("packages/app", alias, specifier), expected);
    }

    #[rstest::rstest]
    #[case(".", "packages/a", "packages/a")]
    #[case("packages/a", ".", "../..")]
    #[case("packages/a", "packages/b", "../b")]
    #[case("a", "a", ".")]
    fn relative_path_goes_through_the_common_parent(
        #[case] from: &str,
        #[case] to: &str,
        #[case] expected: &str,
    ) {
        assert_eq!(relative_path(from, to), expected);
    }

    #[rstest::rstest]
    #[case("1.2.3", "1.2.3")]
    #[case("npm:@scope/bar@1.2.3", "1.2.3")]
    fn catalog_version_drops_the_alias_target(#[case] specifier: &str, #[case] expected: &str) {
        assert_eq!(catalog_version(specifier), expected);
    }
}
