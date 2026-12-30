#![allow(clippy::tests_outside_test_module)]
#![allow(clippy::unwrap_used)]

use riri_workspace::detect;
use std::fs;
use tempfile::TempDir;

fn setup(workspaces: &str, members: &[(&str, &str)]) -> TempDir {
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("package.json"),
        format!(r#"{{"workspaces":{workspaces}}}"#),
    )
    .unwrap();
    fs::write(tmp.path().join("package-lock.json"), "").unwrap();
    for (rel, name) in members {
        let dir = tmp.path().join(rel);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("package.json"), format!(r#"{{"name":"{name}"}}"#)).unwrap();
    }
    tmp
}

#[test]
fn enumerates_simple_glob() {
    let tmp = setup(
        r#"["packages/*"]"#,
        &[("packages/a", "@scope/a"), ("packages/b", "@scope/b")],
    );
    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec!["@scope/a", "@scope/b"]);
}

#[test]
fn skips_node_modules() {
    let tmp = setup(
        r#"["packages/*"]"#,
        &[
            ("packages/a", "a"),
            ("node_modules/x/packages/poison", "poison"),
        ],
    );
    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].name, "a");
}

#[test]
fn skips_dotdirs() {
    let tmp = setup(
        r#"["packages/*"]"#,
        &[("packages/a", "a"), (".cache/packages/poison", "poison")],
    );
    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    assert_eq!(members.len(), 1);
}

#[test]
fn falls_back_to_relative_path_when_name_missing() {
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("package.json"),
        r#"{"workspaces":["packages/*"]}"#,
    )
    .unwrap();
    fs::write(tmp.path().join("package-lock.json"), "").unwrap();
    let dir = tmp.path().join("packages/unnamed");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.json"), "{}").unwrap();

    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    assert_eq!(members[0].name, "packages/unnamed");
}

#[test]
fn dedups_overlapping_globs() {
    let tmp = setup(
        r#"["packages/*","packages/a"]"#,
        &[("packages/a", "a"), ("packages/b", "b")],
    );
    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    assert_eq!(members.len(), 2);
}

#[test]
fn empty_when_no_glob_matches() {
    let tmp = setup(r#"["packages/*"]"#, &[]);
    let project = detect(tmp.path()).unwrap();
    let members = project.members().unwrap();
    assert_eq!(members, [] as [riri_workspace::WorkspaceMember; 0]);
}

#[test]
fn lists_the_root_when_a_pattern_names_it() {
    let tmp = setup(r#"[".","packages/*"]"#, &[("packages/a", "a")]);
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec![".", "a"]);
    assert_eq!(members[0].manifest_path, tmp.path().join("package.json"));
}

#[test]
fn matches_patterns_with_dot_slash_and_trailing_slash() {
    let tmp = setup(
        r#"["./packages/*","apps/*/"]"#,
        &[("packages/a", "a"), ("apps/b", "b")],
    );
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let mut names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, vec!["a", "b"]);
}

#[test]
fn leaves_out_excluded_members() {
    let tmp = setup(
        r#"["packages/*","!packages/skip","!./packages/old-*/"]"#,
        &[
            ("packages/a", "a"),
            ("packages/skip", "skip"),
            ("packages/old-b", "old-b"),
        ],
    );
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec!["a"]);
}

#[test]
fn pnpm_always_lists_the_root() {
    let tmp = setup("[]", &[("packages/a", "a")]);
    fs::remove_file(tmp.path().join("package-lock.json")).unwrap();
    fs::write(tmp.path().join("pnpm-lock.yaml"), "").unwrap();
    fs::write(
        tmp.path().join("pnpm-workspace.yaml"),
        "packages: ['packages/*']",
    )
    .unwrap();
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec![".", "a"]);
}

#[test]
fn globstar_covers_the_directory_it_starts_from() {
    let tmp = setup(
        r#"["packages/**","!**/test/**","!packages/legacy/**"]"#,
        &[
            ("packages/a", "a"),
            ("packages/a/test", "test"),
            ("packages/a/test/deep", "deep"),
            ("packages/legacy", "legacy"),
            ("packages/group/b", "b"),
        ],
    );
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
}

#[test]
fn star_stops_at_one_directory() {
    let tmp = setup(
        r#"["packages/*"]"#,
        &[("packages/a", "a"), ("packages/a/fixtures/b", "b")],
    );
    let members = detect(tmp.path()).unwrap().members().unwrap();
    let names: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["a"]);
}
