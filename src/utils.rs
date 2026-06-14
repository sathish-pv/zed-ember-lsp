use zed_extension_api as zed;

#[derive(Debug)]
pub enum GlintProjectType {
    V1,
    V2,
}

pub fn detect_project_type(worktree: &zed::Worktree) -> Option<GlintProjectType> {
    let tsconfig = worktree.read_text_file("tsconfig.json").ok()?;

    if !tsconfig.contains("\"glint\"") {
        return None;
    }

    // Check package.json for @glint/tsserver-plugin dependency
    let pkg = worktree.read_text_file("package.json").ok()?;

    if pkg.contains("@glint/tsserver-plugin") || pkg.contains("@glint/ember-tsc") {
        Some(GlintProjectType::V2)
    } else {
        Some(GlintProjectType::V1)
    }
}

/// Find binary: check global with which and local node_modules/.bin
pub fn find_binary(worktree: &zed::Worktree, name: &str) -> Option<String> {
    worktree.which(name).or(Some(format!(
        "{}/node_modules/.bin/{name}",
        worktree.root_path()
    )))
}
