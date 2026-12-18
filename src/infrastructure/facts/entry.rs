use crate::domain::Claim;
use crate::errors::Result;
use crate::evidence::claim;
use crate::facts::walk;
use std::path::Path;

const EXACT: &[&str] = &[
    "src/main.rs",
    "src/lib.rs",
    "src/index.ts",
    "src/index.js",
    "index.ts",
    "index.js",
    "main.py",
    "app.py",
    "__main__.py",
    "src/main.py",
    "main.go",
];

pub fn detect(repo: &Path) -> Result<Vec<Claim>> {
    let all = walk::files(repo, 4, 40)?;
    let mut paths: Vec<String> = EXACT
        .iter()
        .filter(|path| repo.join(path).is_file())
        .map(|path| (*path).to_string())
        .collect();
    paths.extend(
        all.iter()
            .filter(|path| path.starts_with("src/bin/") && path.ends_with(".rs"))
            .cloned(),
    );
    paths.extend(
        all.iter()
            .filter(|path| path.starts_with("cmd/") && path.ends_with("/main.go"))
            .cloned(),
    );
    paths.extend(
        all.iter()
            .filter(|path| {
                (path.contains("src/main/java/") && path.ends_with("Main.java"))
                    || (path.contains("src/main/kotlin/") && path.ends_with("Main.kt"))
            })
            .cloned(),
    );
    let sorted = {
        paths.sort();
        paths.dedup();
        paths
    };
    Ok(sorted
        .into_iter()
        .take(3)
        .map(|path| claim(path.clone(), path, Some(1)))
        .collect())
}
