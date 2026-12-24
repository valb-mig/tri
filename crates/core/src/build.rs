use std::path::Path;

const FOLDERS: [&str; 16] = [
    "target",
    "node_modules",
    "vendor",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".astro",
    ".turbo",
    ".gradle",
    ".kotlin",
    ".venv",
    "venv",
    "__pycache__",
    ".pytest_cache",
];

pub fn redone(ignored: &Path) -> bool {
    ignored
        .file_name()
        .is_some_and(|name| FOLDERS.iter().any(|folder| name == *folder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_folder_can_be_redone_and_a_secret_cannot() {
        assert!(redone(Path::new("web/node_modules")));
        assert!(!redone(Path::new(".env")));
        assert!(!redone(Path::new("target/keys.json")));
    }
}
