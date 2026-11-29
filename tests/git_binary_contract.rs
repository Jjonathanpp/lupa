#![allow(dead_code)]

mod support;

use lupa::errors::LupaError;
use std::path::PathBuf;

use support::{env_lock, TempRepo};

#[test]
fn git_binary_is_resolved_to_absolute_path() {
    let _lock = env_lock();
    let binary = lupa::git::resolve_binary().expect("debe resolver el binario");
    let path = PathBuf::from(&binary);
    assert!(path.is_absolute(), "binario no absoluto: {binary}");
    assert!(!path.to_string_lossy().contains(".."));
}

#[test]
fn git_binary_does_not_follow_git_shim_from_workdir() {
    let _lock = env_lock();
    let repo = TempRepo::new();
    support::init_git(&repo.path);
    repo.write("README.md", "demo\n");
    support::commit_all(&repo.path, "init");
    repo.write("git.cmd", "@echo SHIM\r\n");
    repo.write("git.exe", "SHIM\r\n");

    let provider = lupa::git::GitProvider::new(&repo.path).expect("debe usar el git real");
    let facts = provider.facts().expect("debe leer hechos con el git real");
    assert!(!facts.head_full.is_empty());
}

#[test]
fn empty_git_binary_config_is_rejected() {
    let _lock = env_lock();
    std::env::set_var("LUPA_GIT_BIN", "");
    let result = lupa::git::resolve_binary();
    std::env::remove_var("LUPA_GIT_BIN");
    assert!(matches!(result, Err(LupaError::InvalidConfig(_))));
}


#[test]
fn git_binary_is_resolved_from_com_extension_in_path() {
    let _lock = env_lock();
    let dir = TempRepo::new();
    let com = dir.path.join("git.com");
    std::fs::write(&com, b"").unwrap();

    let previous_path = std::env::var_os("PATH");
    std::env::set_var("PATH", &dir.path);
    std::env::set_var("LUPA_GIT_BIN", "git");
    let result = lupa::git::resolve_binary();
    std::env::remove_var("LUPA_GIT_BIN");
    match previous_path {
        Some(value) => std::env::set_var("PATH", value),
        None => std::env::remove_var("PATH"),
    }

    let resolved = result.expect("debe encontrar git.com en PATH");
    assert_eq!(
        PathBuf::from(&resolved).canonicalize().unwrap(),
        com.canonicalize().unwrap()
    );
}
