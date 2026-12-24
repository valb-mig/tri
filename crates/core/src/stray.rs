use std::path::{Path, PathBuf};

const CROWD: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stray {
    pub path: PathBuf,
    pub count: usize,
}

pub fn gather(paths: &[PathBuf]) -> Vec<Stray> {
    let mut list: Vec<Stray> = Vec::new();
    for path in paths {
        let folder = path.parent().unwrap_or(Path::new(""));
        let mates = paths
            .iter()
            .filter(|other| other.parent() == Some(folder))
            .count();
        let (path, count) = if mates < CROWD {
            (path.as_path(), 1)
        } else {
            (folder, mates)
        };
        if list.iter().all(|stray| stray.path != path) {
            list.push(Stray {
                path: path.to_owned(),
                count,
            });
        }
    }
    list.sort_by_key(|stray| stray.count > 1);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crowded_folder_becomes_one_line_after_the_lonely_files() {
        let mut paths: Vec<PathBuf> = (0..5).map(|n| format!("/w/cache/{n}").into()).collect();
        paths.push("/w/.env".into());
        paths.push("/w/data/base.sqlite".into());
        let said: Vec<(String, usize)> = gather(&paths)
            .into_iter()
            .map(|stray| (stray.path.display().to_string(), stray.count))
            .collect();
        assert_eq!(
            said,
            [
                ("/w/.env".into(), 1),
                ("/w/data/base.sqlite".into(), 1),
                ("/w/cache".into(), 5)
            ]
        );
    }
}
