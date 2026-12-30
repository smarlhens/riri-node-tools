//! The peer contexts of v13 packages, given back their own v9 `snapshots` key.
//!
//! v13 names a dependency by version alone: which of the package's contexts is
//! meant follows from the peers the referrer has in scope. They are chosen as
//! pnpm does (`next_format/read/choose.rs` and `scope.rs`), walk order
//! included, since pnpm only writes `with` where that would pick another one.
//! A context's position stands for its peer suffix: `foo@1.0.0(1)`.

use super::{Dep, Deps, Package, Project, Snapshot};
use crate::{ImporterDep, PnpmImporter, PnpmSnapshotEntry, find_name_version_at};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

pub(super) struct Contexts<'a> {
    /// Those of a package follow each other, packages being in key order.
    all: Vec<Context<'a>>,
    packages: HashMap<&'a str, Range<usize>>,
    projects: BTreeMap<&'a str, References<'a>>,
    /// The context each dependency of a context is in, peers left out.
    children: Vec<Children<'a>>,
    project_children: BTreeMap<&'a str, Children<'a>>,
    /// What reaches each context first: the scope its peers are bound in.
    parents: Vec<Option<Referrer<'a>>>,
}

/// A package in one peer context.
#[derive(Clone)]
struct Context<'a> {
    package: &'a str,
    dependencies: References<'a>,
    optional_dependencies: References<'a>,
    /// Every peer bound, those of the packages below included.
    peers: HashMap<&'a str, Peer<'a>>,
}

#[derive(Clone, Copy)]
struct Reference<'a> {
    version: &'a str,
    with: Option<&'a Deps>,
}

#[derive(Clone, Copy)]
struct Peer<'a> {
    reference: Reference<'a>,
    below: bool,
    optional: bool,
}

#[derive(Clone, Copy)]
enum Referrer<'a> {
    Project(&'a str),
    Context(usize),
}

type References<'a> = HashMap<&'a str, Reference<'a>>;
/// In the order of [`name_order`], which the walk follows.
type Children<'a> = Vec<(&'a str, usize)>;

impl<'a> Contexts<'a> {
    pub(super) fn new(
        packages: &'a HashMap<String, Package>,
        projects: &'a HashMap<String, Project>,
        importers: &'a HashMap<String, PnpmImporter>,
    ) -> Self {
        let mut keys: Vec<&String> = packages.keys().collect();
        keys.sort_unstable();
        let mut contexts = Vec::new();
        let mut ranges = HashMap::with_capacity(keys.len());
        for key in keys {
            let start = contexts.len();
            contexts.extend(Context::all_of(key, &packages[key]));
            ranges.insert(key.as_str(), start..contexts.len());
        }
        let projects = importers
            .iter()
            .map(|(id, importer)| (id.as_str(), project_references(&projects[id], importer)))
            .collect();

        let mut graph = Self {
            all: contexts,
            packages: ranges,
            projects,
            children: Vec::new(),
            project_children: BTreeMap::new(),
            parents: Vec::new(),
        };
        graph.children = (0..graph.all.len())
            .map(|index| {
                let context = &graph.all[index];
                let references = context
                    .dependencies
                    .iter()
                    .chain(&context.optional_dependencies);
                graph.children_of(references, Referrer::Context(index))
            })
            .collect();
        graph.project_children = graph
            .projects
            .iter()
            .map(|(&id, references)| (id, graph.children_of(references, Referrer::Project(id))))
            .collect();
        graph.parents = graph.first_referrers();
        graph
    }

    /// `importer`, resolved from the project `id`, with the context of each
    /// dependency added to its version.
    pub(super) fn bind_importer(&self, id: &str, importer: &PnpmImporter) -> PnpmImporter {
        let children = &self.project_children[id];
        let bind = |deps: &HashMap<String, ImporterDep>| {
            deps.iter()
                .map(|(name, dep)| {
                    let dep = ImporterDep::Object {
                        specifier: dep.specifier().map(str::to_string),
                        version: self.suffixed(dep.raw_version(), child_named(children, name)),
                    };
                    (name.clone(), dep)
                })
                .collect()
        };
        PnpmImporter {
            dependencies: bind(&importer.dependencies),
            dev_dependencies: bind(&importer.dev_dependencies),
            optional_dependencies: bind(&importer.optional_dependencies),
        }
    }

    pub(super) fn snapshots(&self) -> HashMap<String, PnpmSnapshotEntry> {
        self.all
            .iter()
            .enumerate()
            .map(|(index, context)| {
                let children = &self.children[index];
                let bind = |references: &References, optional: bool| {
                    let peers = context
                        .peers
                        .iter()
                        .filter(|(_, peer)| !peer.below && peer.optional == optional)
                        .map(|(name, peer)| {
                            let provider = self.provider(index, name, peer.reference);
                            (*name, self.suffixed(peer.reference.version, provider))
                        });
                    references
                        .iter()
                        .map(|(name, reference)| {
                            let child = child_named(children, name);
                            (*name, self.suffixed(reference.version, child))
                        })
                        .chain(peers)
                        .map(|(name, version)| (name.to_string(), version))
                        .collect()
                };
                let entry = PnpmSnapshotEntry {
                    dependencies: Some(bind(&context.dependencies, false)),
                    optional_dependencies: Some(bind(&context.optional_dependencies, true)),
                };
                (self.suffixed(context.package, Some(index)), entry)
            })
            .collect()
    }

    /// `version`, or a package key, with the suffix of the context `index`
    /// when its package has several.
    fn suffixed(&self, version: &str, index: Option<usize>) -> String {
        index
            .map(|index| (index, &self.packages[self.all[index].package]))
            .filter(|(_, range)| range.len() > 1)
            .map_or_else(
                || version.to_string(),
                |(index, range)| format!("{version}({})", index - range.start),
            )
    }

    fn children_of<'r>(
        &self,
        references: impl IntoIterator<Item = (&'r &'a str, &'r Reference<'a>)>,
        referrer: Referrer,
    ) -> Children<'a>
    where
        'a: 'r,
    {
        let mut children: Children = references
            .into_iter()
            .filter_map(|(&name, reference)| {
                let candidates = self.candidates(name, *reference)?;
                let child = self
                    .context_with(&candidates, reference.with)
                    .unwrap_or_else(|| self.context_in_scope(&candidates, referrer));
                Some((name, child))
            })
            .collect();
        children.sort_unstable_by_key(|(name, _)| name_order(name));
        children
    }

    /// The context that provides the peer `name` of the context `index`: the
    /// one linked under that name closest above it.
    fn provider(&self, index: usize, name: &str, reference: Reference) -> Option<usize> {
        let candidates = self.candidates(name, reference)?;
        let provider = self
            .context_with(&candidates, reference.with)
            .or_else(|| self.linked_above(index, name, &candidates))
            .unwrap_or_else(|| self.context_in_scope(&candidates, Referrer::Context(index)));
        Some(provider)
    }

    /// The contexts of the package a reference names. `None` for a link, or a
    /// package the lockfile leaves out.
    fn candidates(&self, name: &str, reference: Reference) -> Option<Range<usize>> {
        self.packages
            .get(self.target(name, reference.version).as_str())
            .cloned()
    }

    /// The context that binds every peer in `with`, and the fewest others.
    fn context_with(&self, candidates: &Range<usize>, with: Option<&Deps>) -> Option<usize> {
        let with = with?;
        candidates
            .clone()
            .filter(|&index| {
                let peers = &self.all[index].peers;
                with.iter().all(|(name, wanted)| {
                    peers.get(name.as_str()).is_some_and(|peer| {
                        wanted.reference() == Some(peer.reference.version)
                            && wanted
                                .with()
                                .is_none_or(|with| peer.reference.with == Some(with))
                    })
                })
            })
            .min_by_key(|&index| self.all[index].peers.len())
    }

    /// The context no peer of which disagrees with the scope of `referrer`: the
    /// one agreeing on the most names, then binding the fewest the scope lacks.
    /// The first one when they all disagree.
    fn context_in_scope(&self, candidates: &Range<usize>, referrer: Referrer) -> usize {
        if candidates.len() == 1 {
            return candidates.start;
        }
        candidates
            .clone()
            .filter_map(|index| {
                let (mut agreeing, mut absent) = (0_usize, 0_usize);
                for (name, peer) in &self.all[index].peers {
                    match self.in_scope(referrer, name) {
                        Some(target) if target == self.target(name, peer.reference.version) => {
                            agreeing += 1;
                        }
                        Some(_) => return None,
                        None => absent += 1,
                    }
                }
                Some((Reverse(agreeing), absent, index))
            })
            .min()
            .map_or(candidates.start, |(_, _, index)| index)
    }

    /// The package `name` stands for where `referrer` makes its references. A
    /// package is in the scope of its own dependencies.
    fn in_scope(&self, referrer: Referrer, name: &str) -> Option<String> {
        let reference = match referrer {
            Referrer::Project(id) => self.projects[id].get(name),
            Referrer::Context(index) => {
                let context = &self.all[index];
                let reference = context
                    .dependencies
                    .get(name)
                    .or_else(|| context.optional_dependencies.get(name))
                    .or_else(|| context.peers.get(name).map(|peer| &peer.reference));
                if reference.is_none() && context.name() == name {
                    return Some(context.package.to_string());
                }
                reference
            }
        };
        reference.map(|reference| self.target(name, reference.version))
    }

    /// The one of `candidates` linked as `name` by what the context `index` was
    /// first reached from, and so on up to a project.
    fn linked_above(&self, index: usize, name: &str, candidates: &Range<usize>) -> Option<usize> {
        let mut referrer = self.parents[index];
        // A walk that starts in a cycle no project reaches has no end.
        for _ in 0..=self.all.len() {
            let (linked, above) = match referrer? {
                Referrer::Project(id) => (child_named(&self.project_children[id], name), None),
                Referrer::Context(parent) => (
                    child_named(&self.children[parent], name)
                        .or_else(|| (self.all[parent].name() == name).then_some(parent)),
                    self.parents[parent],
                ),
            };
            if let Some(found) = linked.filter(|found| candidates.contains(found)) {
                return Some(found);
            }
            referrer = above;
        }
        None
    }

    /// What reaches each context first, in a walk from the projects in order. A
    /// context no project reaches starts a walk of its own.
    fn first_referrers(&self) -> Vec<Option<Referrer<'a>>> {
        let mut parents: Vec<Option<Referrer>> = vec![None; self.all.len()];
        let mut visited = vec![false; self.all.len()];
        let mut walk = |mut queue: Vec<usize>, parents: &mut Vec<Option<Referrer<'a>>>| {
            while let Some(index) = queue.pop() {
                if std::mem::replace(&mut visited[index], true) {
                    continue;
                }
                for &(_, child) in &self.children[index] {
                    if !visited[child] {
                        parents[child].get_or_insert(Referrer::Context(index));
                        queue.push(child);
                    }
                }
            }
        };
        for (&id, children) in &self.project_children {
            for &(_, child) in children {
                parents[child].get_or_insert(Referrer::Project(id));
            }
            walk(
                children.iter().map(|&(_, child)| child).collect(),
                &mut parents,
            );
        }
        let unreached: Vec<usize> = (0..parents.len())
            .filter(|&index| parents[index].is_none())
            .collect();
        for index in unreached {
            walk(vec![index], &mut parents);
        }
        parents
    }

    /// The key of the package `name` stands for: the version of an `npm:` alias
    /// is a key itself.
    fn target(&self, name: &str, version: &str) -> String {
        if self.packages.contains_key(version) {
            version.to_string()
        } else {
            format!("{name}@{version}")
        }
    }
}

fn child_named(children: &Children, name: &str) -> Option<usize> {
    children
        .binary_search_by_key(&name_order(name), |(child, _)| name_order(child))
        .ok()
        .map(|at| children[at].1)
}

/// pnpm's order of package names: those without a scope first.
fn name_order(name: &str) -> (Option<&str>, &str) {
    match name.strip_prefix('@').and_then(|name| name.split_once('/')) {
        Some((scope, name)) => (Some(scope), name),
        None => (None, name),
    }
}

/// The dependencies of a project, the first bucket that has a name winning.
fn project_references<'a>(project: &'a Project, importer: &'a PnpmImporter) -> References<'a> {
    [
        (
            &project.optional_dependencies,
            &importer.optional_dependencies,
        ),
        (&project.dev_dependencies, &importer.dev_dependencies),
        (&project.dependencies, &importer.dependencies),
    ]
    .into_iter()
    .flat_map(|(declared, resolved)| {
        resolved.iter().map(|(name, dep)| {
            let version = dep.raw_version();
            let with = declared.get(name).and_then(Dep::with);
            (name.as_str(), Reference { version, with })
        })
    })
    .collect()
}

impl<'a> Context<'a> {
    fn all_of(key: &'a str, package: &'a Package) -> Vec<Self> {
        let mut shared = Self {
            package: key,
            dependencies: HashMap::new(),
            optional_dependencies: HashMap::new(),
            peers: HashMap::new(),
        };
        shared.add(
            [
                &package.dependencies,
                &package.optional_dependencies,
                &package.peer_dependencies,
            ],
            &package.peer_dependencies,
        );
        if package.snapshots.is_empty() {
            return vec![shared];
        }
        package
            .snapshots
            .iter()
            .map(|snapshot: &Snapshot| {
                let mut context = shared.clone();
                context.add(
                    [
                        &snapshot.dependencies,
                        &snapshot.optional_dependencies,
                        &snapshot.peer_dependencies,
                    ],
                    &package.peer_dependencies,
                );
                context
            })
            .collect()
    }

    fn add(&mut self, [prod, optional, peers]: [&'a Deps; 3], declared_peers: &Deps) {
        self.dependencies.extend(references(prod));
        self.optional_dependencies.extend(references(optional));
        for (name, peer) in peers {
            let Dep::Map {
                version: Some(version),
                below,
                ..
            } = peer
            else {
                continue;
            };
            let peer = Peer {
                reference: Reference {
                    version,
                    with: peer.with(),
                },
                below: *below,
                optional: matches!(
                    declared_peers.get(name),
                    Some(Dep::Map { optional: true, .. })
                ),
            };
            self.peers.insert(name, peer);
        }
    }

    fn name(&self) -> &'a str {
        find_name_version_at(self.package).map_or(self.package, |at| &self.package[..at])
    }
}

/// The dependencies of a package that resolve to a version. A `file:` package
/// also lists declared dependencies it does not link: those have none.
fn references(deps: &Deps) -> impl Iterator<Item = (&str, Reference<'_>)> {
    deps.iter().filter_map(|(name, dep)| {
        let version = dep.reference()?;
        let with = dep.with();
        Some((name.as_str(), Reference { version, with }))
    })
}

impl Dep {
    /// The version, where the string form is one.
    fn reference(&self) -> Option<&str> {
        match self {
            Self::Text(version) => Some(version),
            Self::Map { version, .. } => version.as_deref(),
        }
    }

    fn with(&self) -> Option<&Deps> {
        match self {
            Self::Map { with, .. } if !with.is_empty() => Some(with),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::PnpmLockfile;
    use riri_common::LockfileGraph;

    fn reached(projects: &str) -> Vec<String> {
        reached_in(
            projects,
            r#"{
                "host@1.0.0": {},
                "host@2.0.0": {},
                "wrap@1.0.0": {
                    "dependencies": {"plugin": "1.0.0"},
                    "peerDependencies": {"host": {"version": "2.0.0", "below": true}},
                },
                "plugin@1.0.0": {
                    "peerDependencies": {"host": "*", "extra": {"specifier": "*", "optional": true}},
                    "dependencies": {"unlinked": {"specifier": "^1.0.0"}},
                    "snapshots": [
                        {"peerDependencies": {"host": {"version": "1.0.0"}}},
                        {"peerDependencies": {"host": {"version": "2.0.0"}}},
                    ],
                },
            }"#,
        )
    }

    /// The packages each root reaches, as `root > package`.
    fn reached_in(projects: &str, packages: &str) -> Vec<String> {
        let lock = PnpmLockfile::parse(&format!(
            r#"{{"lockfileVersion": "13.0", "projects": {projects}, "packages": {packages}}}"#
        ))
        .expect("parse");
        let package = serde_json::from_str("{}").expect("package.json");
        let graph = lock.dep_graph(&package).expect("graph");
        let id = |i: usize| format!("{}@{}", graph.nodes[i].name, graph.nodes[i].version);
        let mut out = Vec::new();
        for root in &graph.roots {
            let mut queue = vec![root.node];
            while let Some(i) = queue.pop() {
                for edge in &graph.nodes[i].deps {
                    out.push(format!("{} > {}", id(root.node), id(edge.node)));
                    queue.push(edge.node);
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn context_follows_from_the_project_scope() {
        for host in ["1.0.0", "2.0.0"] {
            let projects =
                format!(r#"{{".": {{"dependencies": {{"plugin": "1.0.0", "host": "{host}"}}}}}}"#);
            assert_eq!(reached(&projects), [format!("plugin@1.0.0 > host@{host}")]);
        }
    }

    #[test]
    fn context_follows_from_a_peer_bound_below() {
        assert_eq!(
            reached(r#"{".": {"dependencies": {"wrap": "1.0.0"}}}"#),
            ["wrap@1.0.0 > host@2.0.0", "wrap@1.0.0 > plugin@1.0.0"]
        );
    }

    /// `linked` and `chained` reach a `host@2.0.0` that has a context for each
    /// `react`, `chained` only through the peer of a plugin.
    fn reached_react(projects: &str) -> Vec<String> {
        let mut reached = reached_in(
            projects,
            r#"{
                "react@17.0.0": {},
                "react@18.0.0": {},
                "host@2.0.0": {
                    "peerDependencies": {"react": "*"},
                    "snapshots": [
                        {"peerDependencies": {"react": {"version": "17.0.0"}}},
                        {"peerDependencies": {"react": {"version": "18.0.0"}}},
                    ],
                },
                "chained@1.0.0": {
                    "peerDependencies": {"host": {"specifier": "*", "version": "2.0.0"}},
                },
                "plugin@1.0.0": {
                    "peerDependencies": {"host": "*"},
                    "snapshots": [
                        {"peerDependencies": {"host": {"version": "2.0.0", "with": {"react": "17.0.0"}}}},
                        {"peerDependencies": {"host": {"version": "2.0.0", "with": {"react": "18.0.0"}}}},
                    ],
                },
            }"#,
        );
        reached.retain(|edge| edge.contains("> react"));
        reached
    }

    #[test]
    fn peer_is_provided_by_the_closest_one_linked_above() {
        let projects = r#"{"y": {"dependencies": {
            "react": "18.0.0", "host": "2.0.0", "chained": "1.0.0",
        }}}"#;
        assert_eq!(
            reached_react(projects),
            ["chained@1.0.0 > react@18.0.0", "host@2.0.0 > react@18.0.0"]
        );
    }

    #[test]
    fn context_named_by_nested_with() {
        let projects = r#"{"y": {"dependencies": {"plugin": {
            "specifier": "1.0.0",
            "with": {"host": {"version": "2.0.0", "with": {"react": "18.0.0"}}},
        }}}}"#;
        assert_eq!(reached_react(projects), ["plugin@1.0.0 > react@18.0.0"]);
    }

    #[test]
    fn workspace_package_provides_a_peer() {
        let projects = r#"{
            ".": {"dependencies": {"host": "workspace:*", "plugin": "1.0.0"}},
            "packages/host": {"name": "host"},
        }"#;
        let packages = r#"{
            "host@1.0.0": {},
            "plugin@1.0.0": {
                "peerDependencies": {"host": "*"},
                "snapshots": [
                    {"peerDependencies": {"host": {"version": "1.0.0"}}},
                    {"peerDependencies": {"host": {"version": "link:packages/host"}}},
                ],
            },
        }"#;
        assert_eq!(reached_in(projects, packages), Vec::<String>::new());
    }

    #[test]
    fn context_named_by_with_wins_over_the_scope() {
        let projects = r#"{".": {"dependencies": {
            "host": "1.0.0",
            "plugin": {"specifier": "1.0.0", "with": {"host": "2.0.0"}},
        }}}"#;
        assert_eq!(reached(projects), ["plugin@1.0.0 > host@2.0.0"]);
    }
}
