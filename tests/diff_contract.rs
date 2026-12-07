mod support;
use lupa::git::GitProvider;
use support::{commit_all, init_git, TempRepo};

#[test]
fn diff_view_uses_stable_context_and_line_links() {
    let repo = TempRepo::new();
    init_git(&repo.path);
    repo.write("a.txt", "line1\nline2\nline3\n");
    commit_all(&repo.path, "first");
    support::git(&repo.path, &["branch", "base"]);
    repo.write("a.txt", "line1\nline2 changed\nline3\nline4\n");
    commit_all(&repo.path, "second");

    let git = GitProvider::new(&repo.path).unwrap();
    let diff = git.diff_unified("base", "HEAD").unwrap();
    assert_eq!(diff.files.len(), 1);
    assert_eq!(diff.files[0].path, "a.txt");
    let rendered = diff.render();
    assert!(rendered.contains("@@"), "missing hunk context: {rendered}");
    assert!(
        rendered.contains("a.txt:"),
        "missing file:line link: {rendered}"
    );
    assert!(
        rendered.contains("+line2 changed"),
        "missing added line: {rendered}"
    );
}
