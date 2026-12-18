use crate::domain::Claim;
use crate::errors::Result;
use crate::evidence::claim;
use crate::facts::walk;
use std::path::Path;

fn is_test_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.ends_with("_test.rs")
        || name.starts_with("test_") && name.ends_with(".py")
        || name.ends_with(".test.ts")
        || name.ends_with(".spec.ts")
        || name == "pytest.ini"
        || name.starts_with("jest.config.")
        || name.starts_with("vitest.config.")
}

fn is_ci_file(path: &str) -> bool {
    path.starts_with(".github/workflows/") && (path.ends_with(".yml") || path.ends_with(".yaml"))
        || path == ".gitlab-ci.yml"
        || path == "azure-pipelines.yml"
        || path == "Jenkinsfile"
        || path == ".circleci/config.yml"
}

pub fn detect(repo: &Path) -> Result<(Vec<Claim>, Vec<Claim>)> {
    let files = walk::files(repo, 4, 40)?;
    let mut tests = Vec::new();
    if repo.join("tests").is_dir() {
        tests.push(claim("tests", "tests", None));
    }
    tests.extend(
        files
            .iter()
            .filter(|path| is_test_file(path))
            .map(|path| claim(path.clone(), path.clone(), Some(1))),
    );
    let ci = files
        .iter()
        .filter(|path| is_ci_file(path))
        .map(|path| claim(path.clone(), path.clone(), Some(1)))
        .collect();
    Ok((tests, ci))
}
