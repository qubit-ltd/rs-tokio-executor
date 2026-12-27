// =============================================================================
//    Copyright (c) 2025 - 2026 Haixing Hu.
//
//    SPDX-License-Identifier: Apache-2.0
//
//    Licensed under the Apache License, Version 2.0.
// =============================================================================

use std::fs;
use std::path::Path;

/// Ensures the executor dependency accepts the required API version.
#[test]
fn test_executor_dependency_uses_supported_version() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let original = root.join("Cargo.toml.orig");
    let packaged = original.is_file();
    let manifest_path = if packaged { original } else { root.join("Cargo.toml") };
    let manifest: toml::Value = toml::from_str(&fs::read_to_string(manifest_path).unwrap()).unwrap();
    let dependency = &manifest["dependencies"]["qubit-executor"];
    let requirement = dependency["version"].as_str().unwrap();
    let requirement = semver::VersionReq::parse(requirement).unwrap();
    let minimum = semver::Version::new(0, 9, 1);
    assert!(requirement.matches(&minimum));

    if let Some(path) = dependency.get("path").and_then(toml::Value::as_str) {
        assert_eq!(path, "../rs-executor");
    }
    if !packaged && let Some(path) = dependency.get("path").and_then(toml::Value::as_str) {
        let sibling = fs::read_to_string(root.join(path).join("Cargo.toml")).unwrap();
        let sibling: toml::Value = toml::from_str(&sibling).unwrap();
        let sibling_package = &sibling["package"];
        assert_eq!(sibling_package["name"].as_str(), Some("qubit-executor"));
        let version = semver::Version::parse(sibling_package["version"].as_str().unwrap()).unwrap();
        assert!(version >= minimum);
        assert!(requirement.matches(&version));
    }
}
