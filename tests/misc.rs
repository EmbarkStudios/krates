use ktest::util::build;

fn metadata_with_build_directory() -> krates::cm::Metadata {
    serde_json::from_value(serde_json::json!({
        "packages": [],
        "workspace_members": [],
        "workspace_default_members": [],
        "workspace_root": "/workspace",
        "target_directory": "/workspace/target",
        "build_directory": "/cache/build",
        "metadata": null,
        "version": 1,
    }))
    .unwrap()
}

#[test]
fn deserializes_build_directory() {
    let metadata = metadata_with_build_directory();
    assert_eq!(
        metadata.build_directory,
        Some(krates::cm::PathBuf::from("/cache/build"))
    );
}

#[test]
#[cfg(feature = "serialize")]
fn serializes_build_directory() {
    let metadata = metadata_with_build_directory();
    let json = serde_json::to_value(metadata).unwrap();
    assert_eq!(json.get("build_directory").unwrap(), "/cache/build");
}

#[test]
fn iter_names() {
    let contents = std::fs::read_to_string("tests/all-features.json")
        .map_err(|e| format!("failed to load metadata file: {}", e))
        .unwrap();

    let md: krates::cm::Metadata = serde_json::from_str(&contents)
        .map_err(|e| format!("failed to deserialize metadata: {}", e))
        .unwrap();

    let krates: krates::Krates = krates::Builder::new()
        .build_with_metadata(md, |_| {})
        .unwrap();

    let mut iter = krates.krates_by_name("winapi");

    let win28 = iter.next().unwrap();
    assert_eq!(win28.krate.name, "winapi");
    assert_eq!(
        win28.krate.version,
        krates::semver::Version::parse("0.2.8").unwrap()
    );

    let win38 = iter.next().unwrap();
    assert_eq!(win38.krate.name, "winapi");
    assert_eq!(
        win38.krate.version,
        krates::semver::Version::parse("0.3.8").unwrap()
    );

    assert!(iter.next().is_none());

    let mut iter = krates.krates_by_name("a");

    let a = iter.next().unwrap();
    assert_eq!(a.krate.name, "a");
    assert_eq!(
        a.krate.version,
        krates::semver::Version::parse("0.1.0").unwrap()
    );

    assert!(iter.next().is_none());

    let mut iter = krates.krates_by_name("winapi-x86_64-pc-windows-gnu");

    let wingnu = iter.next().unwrap();
    assert_eq!(wingnu.krate.name, "winapi-x86_64-pc-windows-gnu");
    assert_eq!(
        wingnu.krate.version,
        krates::semver::Version::parse("0.4.0").unwrap()
    );

    assert!(iter.next().is_none());
}

#[test]
fn iter_matches() {
    let contents = std::fs::read_to_string("tests/all-features.json")
        .map_err(|e| format!("failed to load metadata file: {}", e))
        .unwrap();

    let md: krates::cm::Metadata = serde_json::from_str(&contents)
        .map_err(|e| format!("failed to deserialize metadata: {}", e))
        .unwrap();

    let krates: krates::Krates = krates::Builder::new()
        .build_with_metadata(md, |_| {})
        .unwrap();

    {
        let any = krates::semver::VersionReq::STAR;
        let mut iter = krates.search_matches("winapi", any);

        let win28 = iter.next().unwrap();
        assert_eq!(win28.krate.name, "winapi");
        assert_eq!(
            win28.krate.version,
            krates::semver::Version::parse("0.2.8").unwrap()
        );

        let win38 = iter.next().unwrap();
        assert_eq!(win38.krate.name, "winapi");
        assert_eq!(
            win38.krate.version,
            krates::semver::Version::parse("0.3.8").unwrap()
        );

        assert!(iter.next().is_none());
    }

    {
        let two = krates::semver::VersionReq::parse("=0.2").unwrap();
        let mut iter = krates.search_matches("winapi", two);

        let win28 = iter.next().unwrap();
        assert_eq!(win28.krate.name, "winapi");
        assert_eq!(
            win28.krate.version,
            krates::semver::Version::parse("0.2.8").unwrap()
        );

        assert!(iter.next().is_none());
    }

    {
        let grtr = krates::semver::VersionReq::parse(">0.2.8").unwrap();
        let mut iter = krates.search_matches("winapi", grtr);

        let win38 = iter.next().unwrap();
        assert_eq!(win38.krate.name, "winapi");
        assert_eq!(
            win38.krate.version,
            krates::semver::Version::parse("0.3.8").unwrap()
        );

        assert!(iter.next().is_none());
    }

    {
        let none = krates::semver::VersionReq::parse("=0.4").unwrap();
        let mut iter = krates.search_matches("winapi", none);

        assert!(iter.next().is_none());
    }
}

#[test]
fn direct_dependents() {
    let mut kb = krates::Builder::new();
    kb.include_targets(std::iter::once((
        krates::cfg_expr::targets::get_builtin_target_by_triple("x86_64-unknown-linux-gnu")
            .unwrap()
            .triple
            .clone(),
        vec![],
    )));

    let grafs = build("direct.json", kb).unwrap();

    let id = grafs
        .actual
        .krates()
        .find(|k| k.0.repr.starts_with("reqwest"))
        .unwrap();

    let mut ids: Vec<_> = grafs
        .actual
        .direct_dependents(grafs.actual.nid_for_kid(&id.0).unwrap())
        .into_iter()
        .map(|jid| jid.krate.0.repr.as_str())
        .collect();

    ids.sort();
    let dd = ids.join("\n");

    ktest::assert_snapshot!(dd);
}

#[test]
fn direct_dependencies() {
    let mut kb = krates::Builder::new();
    kb.include_targets(std::iter::once((
        krates::cfg_expr::targets::get_builtin_target_by_triple("x86_64-unknown-linux-gnu")
            .unwrap()
            .triple
            .clone(),
        vec![],
    )));

    let mut cmd = krates::Cmd::new();
    cmd.manifest_path("tests/direct-deps/Cargo.toml");

    let k: krates::Krates = kb.build(cmd, krates::NoneFilter).unwrap();

    let mut s = String::new();
    s.push_str("reqwest:");
    let ddeps = k.direct_dependencies(
        k.nid_for_kid(
            k.search_matches("reqwest", "*".parse().unwrap())
                .next()
                .unwrap()
                .kid,
        )
        .unwrap(),
    );

    let write =
        |s: &mut String, mut ddeps: Vec<krates::DirectDependency<'_, krates::cm::Package>>| {
            ddeps.sort_by(|a, b| a.krate.id.cmp(&b.krate.id));

            for dd in ddeps {
                s.push('\n');

                if dd.krate.id.repr.starts_with("path+") {
                    s.push_str(&dd.krate.id.repr[dd.krate.id.repr.rfind('/').unwrap() + 1..]);
                } else {
                    s.push_str(&dd.krate.id.repr[dd.krate.id.repr.rfind('#').unwrap() + 1..]);
                }
            }
        };

    write(&mut s, ddeps);

    s.push_str("\n\na:");

    let ddeps = k.direct_dependencies(
        k.nid_for_kid(
            k.search_matches("a", "*".parse().unwrap())
                .next()
                .unwrap()
                .kid,
        )
        .unwrap(),
    );

    write(&mut s, ddeps);

    ktest::assert_snapshot!(s);
}

/// Validates that there is no difference between the OG "opaque" package id
/// format and the newly stabilized one
#[test]
fn opaque_matches_stable() {
    let opaque = build("all-features.json", krates::Builder::new()).unwrap();
    let stable = build("all-features-stable.json", krates::Builder::new()).unwrap();

    ktest::similar_asserts::assert_eq!(opaque.dotgraph(), stable.dotgraph());
}

/// Validates we can correctly find package ids for duplicated packages in both
/// the opaque and stable formats
///
/// <https://github.com/EmbarkStudios/krates/issues/68>
/// <https://github.com/EmbarkStudios/krates/issues/69>
#[test]
fn finds_duplicates() {
    let opaque = build("pid-opaque.json", krates::Builder::new()).unwrap();
    let stable = build("pid-stable.json", krates::Builder::new()).unwrap();

    let opaque = opaque.dotgraph();
    ktest::similar_asserts::assert_eq!(opaque, stable.dotgraph());

    ktest::assert_snapshot!(opaque);
}

#[test]
#[cfg(feature = "serialize")]
fn roundtrip() {
    let contents = std::fs::read_to_string("tests/windows.json").unwrap();
    let md: krates::cm::Metadata = serde_json::from_str(&contents).unwrap();
    ktest::similar_asserts::assert_eq!(serde_json::to_string_pretty(&md).unwrap(), contents);
}

/// Tests that manifest deserialization ignores unknown fields from eg. unstable features
#[test]
fn ignores_unknown_fields() {
    use serde_json::json;

    let json = json!({
        "packages": [
            json!({
                "name": "fake",
                "version": "1.0.9",
                "authors": ["boop"],
                "id": "registry+https://github.com/rust-lang/crates.io-index#fake@1.0.9",
                "source": "registry+https://github.com/rust-lang/crates.io-index",
                "description": "fake",
                "__extra__": null,
                "dependencies": [
                    json!({
                        "name": "dep",
                        "source": "registry+https://github.com/rust-lang/crates.io-index",
                        "req": "^1.0",
                        "kind": null,
                        "rename": null,
                        "optional": true,
                        "uses_default_features": true,
                        "features": ["feature"],
                        "target": null,
                        "__extra__": json!({"a":"b"}),
                        "registry": null,
                    })
                ],
                "license": "MIT OR Apache-2.0",
                "license_file": null,
                "targets": [
                    json!({
                        "kind": ["lib"],
                        "crate_types": ["lib"],
                        "name": "fake",
                        "src_path": "/home/jake/.cargo/registry/src/index.crates.io-6f17d22bba15001f/fake-1.0.9/src/lib.rs",
                        "edition": "2024",
                        "__extra__": ["a", "b"],
                        "doc": true,
                        "doctest": true,
                        "test": true
                    })
                ],
                "features": json!({
                    "a": ["b"],
                    "b": []
                }),
                "manifest_path": "path",
                "categories": ["one", "two"],
                "keywords": ["key1", "key2"],
                "readme": "README.md",
                "repository": "https://github.com/fake/fake",
                "homepage": "https://github.com/fake/fake",
                "documentation": "https://docs.rs/fake",
                "edition": "2024",
                "metadata": json!({
                    "docs": json!({
                        "rs": json!({
                            "features": ["b"]
                        })
                    })
                }),
                "links": null,
                "publish": null,
                "default_run": null,
                "rust_version": "1.85.0"
            }),
        ],
        "__extra__": "",
        "workspace_members": ["path+file:///home/jake/code/fake/fake#1.0.9"],
        "workspace_default_members": ["path+file:///home/jake/code/fake/fake#1.0.9"],
        "resolve": json!({
            "__extra__": -99999999999999999i64,
            "nodes": [
                json!({
                    "id": "registry+https://github.com/rust-lang/crates.io-index#bitflags@2.4.2",
                    "dependencies": ["git+https://github.com/madsmtm/objc2?rev=65de002#objc-sys@0.2.0-beta.2"],
                    "__extra__": true,
                    "deps": [
                        json!({
                            "name": "objc_sys",
                            "pkg": "git+https://github.com/madsmtm/objc2?rev=65de002#objc-sys@0.2.0-beta.2",
                            "dep_kinds": [
                                json!({
                                    "kind": null,
                                    "target":null,
                                    "__extra__": 1,
                                })
                            ]
                        })
                    ],
                    "features": ["alloc","apple","std"]
                })
            ],
            "root": "path+file:///home/jake/code/krates/tests/pid#0.1.0"
        }),
        "target_directory": "/home/jake/code/krates/tests/pid/target",
        "version": 1,
        "workspace_root": "/home/jake/code/krates/tests/pid",
        "metadata": null
    });

    let _cm = serde_json::from_str::<krates::cm::Metadata>(&json.to_string()).unwrap();
}

/// Just validates we handle windows paths somewhat
#[test]
fn windows_paths() {
    ktest::assert_dotgraph!(default "windows.json");
}

/// Just confirms we can run and deserialize with `--no-deps` even if that's not the intended usage of this crate overall
#[test]
fn no_deps() {
    let mut cmd = krates::cm::MetadataCommand::new();
    cmd.no_deps();
    cmd.manifest_path("tests/package-rename/Cargo.toml");
    cmd.exec().unwrap();
}

/// cargo metadata reports a renamed dependency of a package on itself under the
/// package's own name, not the rename
#[test]
fn renamed_self_dependency() {
    let mut cmd = krates::Cmd::new();
    cmd.manifest_path("tests/self-rename/Cargo.toml");

    let graph = krates::Builder::new()
        .build::<ktest::JustId, krates::Edge, _>(cmd, |_f: krates::cm::Package| {})
        .expect("failed to build graph");

    assert_eq!(graph.len(), 1);
}
