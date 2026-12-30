#![allow(clippy::tests_outside_test_module)]
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "graph", feature = "catalog"))]
//! pnpm 12.31 wrote both lockfiles for one workspace: reading either must give
//! the same answers.

use riri_common::{LockfileEngines, LockfileGraph, LockfileVersions, PackageJson};
use riri_pnpm::PnpmLockfile;
use std::collections::{BTreeMap, BTreeSet};

fn both() -> [PnpmLockfile; 2] {
    [
        include_str!("data/v13-equivalence/v9/pnpm-lock.yaml"),
        include_str!("data/v13-equivalence/v13/pnpm-lock.yaml"),
    ]
    .map(|content| PnpmLockfile::parse(content).unwrap())
}

/// The versions projects resolve to.
fn project_versions(lock: &PnpmLockfile) -> BTreeMap<(String, String), String> {
    lock.importers()
        .iter()
        .flat_map(|(project, importer)| {
            [
                &importer.dependencies,
                &importer.dev_dependencies,
                &importer.optional_dependencies,
            ]
            .into_iter()
            .flatten()
            .map(move |(name, dep)| ((project.clone(), name.clone()), dep.version().to_string()))
        })
        .collect()
}

#[test]
fn project_and_catalog_versions_match() {
    let [v9, v13] = both();
    let versions = project_versions(&v13);
    assert_eq!(versions, project_versions(&v9));
    let version =
        |project: &str, name: &str| versions[&(project.to_string(), name.to_string())].clone();
    assert_eq!(version(".", "debug"), "4.3.4");
    assert_eq!(version(".", "exact-alias"), "ms@2.1.3");
    assert_eq!(version(".", "cat-alias"), "ms@2.1.3");
    assert_eq!(version("packages/c", "react"), "17.0.2");

    for (catalog, name, expected) in [
        (None, "cat-alias", Some("2.1.3")),
        (None, "typescript", Some("5.4.5")),
        (Some("legacy"), "react", Some("17.0.2")),
        (Some("legacy"), "typescript", None),
    ] {
        assert_eq!(v13.catalog_version(catalog, name), expected);
        assert_eq!(v9.catalog_version(catalog, name), expected);
    }
}

#[test]
fn engines_match() {
    let [v9, v13] = both().map(|lock| {
        lock.engines_iter()
            .map(|(name, engines)| format!("{name} {engines:?}"))
            .collect::<BTreeSet<_>>()
    });
    assert!(!v13.is_empty());
    assert_eq!(v13, v9);
}

/// Everything each root reaches, so that a dependency taken in the wrong peer
/// context shows.
#[test]
fn graphs_match() {
    let pkg: PackageJson = serde_json::from_str("{}").unwrap();
    let [v9, v13] = both().map(|lock| {
        let graph = lock.dep_graph(&pkg).unwrap();
        let id = |i: usize| format!("{}@{}", graph.nodes[i].name, graph.nodes[i].version);
        let mut roots: Vec<_> = graph
            .roots
            .iter()
            .map(|root| {
                let mut edges = BTreeSet::new();
                let mut seen = BTreeSet::from([root.node]);
                let mut queue = vec![root.node];
                while let Some(from) = queue.pop() {
                    for edge in &graph.nodes[from].deps {
                        edges.insert((id(from), id(edge.node), edge.optional));
                        if seen.insert(edge.node) {
                            queue.push(edge.node);
                        }
                    }
                }
                (
                    id(root.node),
                    root.range.clone(),
                    format!("{:?}", root.kind),
                    edges,
                )
            })
            .collect();
        roots.sort();
        (graph.nodes.len(), roots)
    });
    assert_eq!(v13, v9);
}
