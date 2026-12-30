use crate::members::WorkspaceMember;
use globset::GlobSet;
use riri_common::PackageManager;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error("failed to read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid JSON in {path}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid YAML in {path}: {source}")]
    Yaml {
        path: PathBuf,
        #[source]
        source: serde_saphyr::Error,
    },
    #[error("invalid workspace pattern `{pattern}`: {source}")]
    Glob {
        pattern: String,
        #[source]
        source: globset::Error,
    },
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct WorkspaceProject {
    pub(crate) root: PathBuf,
    pub(crate) kind: PackageManager,
    pub(crate) included: GlobSet,
    /// What the `!` patterns name: never a member, whatever `included` says.
    pub(crate) excluded: GlobSet,
    /// pnpm has the root as a project whether or not `packages` lists it.
    pub(crate) includes_root: bool,
}

impl WorkspaceProject {
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    #[must_use]
    pub fn kind(&self) -> &PackageManager {
        &self.kind
    }

    /// Returns the list of workspace members under this project.
    ///
    /// # Errors
    ///
    /// Returns [`WorkspaceError`] if a manifest cannot be read or parsed,
    /// or if a workspace glob pattern is invalid.
    #[allow(clippy::result_large_err)]
    pub fn members(&self) -> Result<Vec<WorkspaceMember>, WorkspaceError> {
        crate::members::enumerate(self)
    }
}

/// Pattern naming the workspace root itself.
pub(crate) const ROOT_PATTERN: &str = ".";

pub(crate) const MANIFEST: &str = "package.json";

/// Detects the workspace rooted at `cwd`.
///
/// `None` when no workspace is declared, or when the root is its only package
/// (`packages: ["."]`): that is a single-package project.
#[must_use]
pub fn detect(cwd: &Path) -> Option<WorkspaceProject> {
    let lockfile = riri_common::detect_lockfile(cwd).ok()?;
    let kind = lockfile.package_manager;
    let patterns = match kind {
        PackageManager::Npm | PackageManager::Yarn => read_workspaces_field(cwd)?,
        PackageManager::Pnpm => read_pnpm_yaml(cwd)?,
    };
    let (mut included, mut excluded) = (Vec::new(), Vec::new());
    for pattern in &patterns {
        match pattern.strip_prefix('!') {
            Some(pattern) => excluded.push(normalize_pattern(pattern)),
            None => included.push(normalize_pattern(pattern)),
        }
    }
    if included.iter().all(|pattern| *pattern == ROOT_PATTERN) {
        return None;
    }
    Some(WorkspaceProject {
        root: cwd.to_path_buf(),
        includes_root: kind == PackageManager::Pnpm || included.contains(&ROOT_PATTERN),
        kind,
        included: compile_globs(&included).ok()?,
        excluded: compile_globs(&excluded).ok()?,
    })
}

/// Members are matched by their path relative to the root (`packages/a`), so
/// drop the leading `./` and trailing `/` package managers also accept.
fn normalize_pattern(pattern: &str) -> &str {
    let relative = pattern.trim_start_matches("./").trim_end_matches('/');
    if relative.is_empty() {
        ROOT_PATTERN
    } else {
        relative
    }
}

fn read_workspaces_field(cwd: &Path) -> Option<Vec<String>> {
    let path = cwd.join("package.json");
    let raw = std::fs::read_to_string(&path).ok()?;
    let pkg: riri_common::PackageJson = serde_json::from_str(&raw).ok()?;
    pkg.workspaces.map(|w| w.packages())
}

#[derive(Debug, serde::Deserialize, Default)]
struct PnpmWorkspaceYaml {
    #[serde(default)]
    packages: Vec<String>,
}

fn read_pnpm_yaml(cwd: &Path) -> Option<Vec<String>> {
    let path = cwd.join("pnpm-workspace.yaml");
    let raw = std::fs::read_to_string(&path).ok()?;
    let parsed: PnpmWorkspaceYaml = serde_saphyr::from_str(&raw).ok()?;
    Some(parsed.packages)
}

/// Globs for the manifests in the directories `patterns` name. As package
/// managers do, so that `foo/**` takes in `foo` itself and `foo/*` stops at the
/// directories right below.
#[allow(clippy::result_large_err)]
fn compile_globs(patterns: &[&str]) -> Result<GlobSet, WorkspaceError> {
    let mut builder = globset::GlobSetBuilder::new();
    for pat in patterns {
        let glob = globset::GlobBuilder::new(&format!("{pat}/{MANIFEST}"))
            .literal_separator(true)
            .build()
            .map_err(|source| WorkspaceError::Glob {
                pattern: (*pat).to_string(),
                source,
            })?;
        builder.add(glob);
    }
    builder.build().map_err(|source| WorkspaceError::Glob {
        pattern: patterns.join(", "),
        source,
    })
}
