use std::path::Path;

use tri_core::detail::{Change, Commit, Detail, Kind, Lines};
use tri_core::entry::{Entry, Verdict};
use tri_core::stray::gather;
use tri_core::tree;
use tri_core::weight::Weight;

use super::paint::Paint;
use super::{full, inner};
use crate::words::{ago, drift, many, reason, shared, size, title};

const SHOWN: usize = 20;

pub fn show(entry: &Entry, detail: &Detail, home: &Path, paint: Paint, now: u64) -> String {
    let mut blocks = vec![head(entry, home, paint), answer(entry, paint, now)];
    if entry.verdict() != Verdict::Gone {
        if entry.standing.is_some() {
            blocks.push(changes(entry, detail, paint));
            blocks.push(commits(entry, &detail.commits, paint));
        }
        blocks.push(weight(entry, detail, paint));
        blocks.push(stray(entry, paint));
    }
    blocks.retain(|block| !block.is_empty());
    blocks.join("\n")
}

fn head(entry: &Entry, home: &Path, paint: Paint) -> String {
    let path = &entry.tree.path;
    let path = match path.strip_prefix(home) {
        Ok(inner) => format!("~/{}", inner.display()),
        Err(_) => path.display().to_string(),
    };
    let branch = entry.tree.branch.as_deref();
    format!(
        "{}\n{} {}\n{} {path}\n{} {}\n",
        paint.strong(&tree::name(&entry.tree.path)),
        paint.soft("Repo:  "),
        tree::name(&entry.repo),
        paint.soft("Pasta: "),
        paint.soft("Branch:"),
        branch.unwrap_or("nenhum (detached HEAD)"),
    )
}

fn answer(entry: &Entry, paint: Paint, now: u64) -> String {
    let verdict = entry.verdict();
    let mut text = format!(
        "{}: {}\n",
        paint.title(verdict, title(verdict)),
        reason(entry)
    );
    if verdict == Verdict::Gone {
        text.push_str(&format!("Para limpar: tri rm {}\n", full(entry)));
    }
    if let Some(standing) = &entry.standing {
        let drift = drift(standing);
        if !drift.is_empty() {
            text.push_str(&format!("{}. ", upper(&drift)));
        }
        text.push_str(&format!("Última mudança {}.\n", ago(standing.touched, now)));
    }
    text
}

fn upper(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().to_string())
        + letters.as_str()
}

fn changes(entry: &Entry, detail: &Detail, paint: Paint) -> String {
    let title = match base(entry) {
        Some(base) => paint.strong(&format!("Mudanças em relação à {base}:")),
        None => paint.strong("Mudanças sem commit:"),
    };
    if detail.changes.is_empty() {
        return format!("{title} nenhuma\n");
    }
    let rows: Vec<(String, String, &Change)> = detail
        .changes
        .iter()
        .take(SHOWN)
        .map(|change| match change.lines {
            Some(Lines { added, removed }) => (format!("+{added}"), format!("-{removed}"), change),
            None => ("binário".to_owned(), String::new(), change),
        })
        .collect();
    let more = rows.iter().map(|row| row.0.chars().count()).max();
    let less = rows.iter().map(|row| row.1.len()).max();
    let (more, less) = (more.unwrap_or(0), less.unwrap_or(0));
    let mut text = format!(
        "{title} {}, {} linhas\n",
        many(detail.changes.len(), "arquivo"),
        tally(detail.lines(), paint)
    );
    for (added, removed, change) in &rows {
        let kind = match change.kind {
            Kind::New => "  (novo)",
            Kind::Changed => "",
            Kind::Removed => "  (apagado)",
        };
        text.push_str(&format!(
            "  {} {}  {}{}\n",
            paint.added(&format!("{added:>more$}")),
            paint.removed(&format!("{removed:>less$}")),
            change.path.display(),
            paint.soft(kind),
        ));
    }
    text + &rest(detail.changes.len(), "arquivo", paint)
}

fn commits(entry: &Entry, commits: &[Commit], paint: Paint) -> String {
    let landed = entry.standing.as_ref().is_some_and(|one| one.landed);
    let title = match base(entry) {
        Some(base) if landed && !commits.is_empty() => {
            format!("Commits com conteúdo que já está na {base}:")
        }
        Some(base) => format!("Commits que não estão na {base}:"),
        None => "Commits sem push:".to_owned(),
    };
    let title = paint.strong(&title);
    if commits.is_empty() {
        return format!("{title} nenhum\n");
    }
    let mut text = format!("{title} {}\n", commits.len());
    for commit in commits.iter().take(SHOWN) {
        let place = match (landed, commit.alone) {
            (true, _) => String::new(),
            (false, true) => paint.title(Verdict::Here, "sem push  "),
            (false, false) => paint.soft("com push  "),
        };
        text.push_str(&format!(
            "  {}  {place}{}\n",
            paint.soft(&commit.hash),
            commit.subject
        ));
    }
    text + &rest(commits.len(), "commit", paint)
}

fn weight(entry: &Entry, detail: &Detail, paint: Paint) -> String {
    let weight = entry.weight;
    let title = paint.strong("Tamanho:");
    let mut text = format!("{title} {}\n", size(weight.total));
    if detail.builds.is_empty() {
        return text;
    }
    let shown = detail.builds.iter().take(SHOWN);
    let mut rows: Vec<(String, u64, &str)> = shown
        .map(|(path, weight)| (inner(path, entry), weight.total, "  dá para gerar de novo"))
        .collect();
    rows.push((
        "código e outros arquivos".to_owned(),
        weight.total - weight.build,
        "",
    ));
    let wide = rows.iter().map(|(name, _, _)| name.chars().count()).max();
    let wide = wide.unwrap_or(0);
    for (name, bytes, note) in rows {
        text.push_str(&format!(
            "  {name:<wide$}  {:>7}{}\n",
            size(bytes),
            paint.soft(note)
        ));
    }
    let build: Weight = detail.builds.iter().map(|(_, weight)| *weight).sum();
    if let Some(shared) = shared(build) {
        text.push_str(&format!("  {shared}\n"));
    }
    text + &format!(
        "  Para liberar {} e manter o código: tri clean {}\n",
        size(build.freed()),
        full(entry)
    )
}

fn stray(entry: &Entry, paint: Paint) -> String {
    if entry.stray.is_empty() {
        return String::new();
    }
    let mut text = format!(
        "{} não têm cópia no repositório, apagar a worktree apaga junto\n",
        paint.strong("Arquivos ignorados pelo git:")
    );
    let strays = gather(&entry.stray);
    for stray in strays.iter().take(SHOWN) {
        let count = match stray.count {
            1 => String::new(),
            count => format!("  ({})", many(count, "arquivo")),
        };
        text.push_str(&format!(
            "  {}{}\n",
            inner(&stray.path, entry),
            paint.soft(&count)
        ));
    }
    text + &rest(strays.len(), "item", paint)
}

fn base(entry: &Entry) -> Option<&str> {
    entry.standing.as_ref()?.base.as_deref()
}

fn tally(lines: Lines, paint: Paint) -> String {
    format!(
        "{} {}",
        paint.added(&format!("+{}", lines.added)),
        paint.removed(&format!("-{}", lines.removed))
    )
}

fn rest(count: usize, thing: &str, paint: Paint) -> String {
    match count.saturating_sub(SHOWN) {
        0 => String::new(),
        more => format!(
            "  {}\n",
            paint.soft(&format!("e mais {}", many(more, thing)))
        ),
    }
}

#[cfg(test)]
mod tests {
    use tri_core::standing::Standing;
    use tri_core::tree::Tree;

    use super::*;

    #[test]
    fn a_tree_reads_from_the_answer_down_to_what_would_vanish() {
        let entry = Entry {
            repo: "/home/ana/shop".into(),
            tree: Tree {
                path: "/home/ana/shop-fix".into(),
                branch: Some("ana/fix".into()),
                main: false,
                locked: false,
                gone: false,
            },
            standing: Some(Standing {
                base: Some("main".into()),
                behind: 63,
                ahead: 1,
                alone: 1,
                loose: 1,
                ..Standing::default()
            }),
            weight: Weight {
                total: 90 << 20,
                build: 80 << 20,
                held: 0,
            },
            users: Vec::new(),
            stray: vec!["/home/ana/shop-fix/.env".into()],
        };
        let detail = Detail {
            changes: vec![Change {
                path: "note.txt".into(),
                kind: Kind::New,
                tracked: false,
                lines: Some(Lines {
                    added: 2,
                    removed: 0,
                }),
            }],
            commits: vec![Commit {
                hash: "abc1234".into(),
                subject: "fix: soma".into(),
                alone: true,
            }],
            builds: vec![(
                "/home/ana/shop-fix/target".into(),
                Weight {
                    total: 80 << 20,
                    ..Weight::default()
                },
            )],
        };
        let page = show(
            &entry,
            &detail,
            Path::new("/home/ana"),
            Paint::NONE,
            22 * 86400,
        );
        let wanted = [
            "shop-fix",
            "Repo:   shop",
            "Pasta:  ~/shop-fix",
            "Branch: ana/fix",
            "",
            "Falta commit ou push: 1 commit sem push, 1 arquivo sem commit.",
            "63 commits atrás da main. Última mudança há 22 dias.",
            "",
            "Mudanças em relação à main: 1 arquivo, +2 -0 linhas",
            "  +2 -0  note.txt  (novo)",
            "",
            "Commits que não estão na main: 1",
            "  abc1234  sem push  fix: soma",
            "",
            "Tamanho: 90 MB",
            "  target                      80 MB  dá para gerar de novo",
            "  código e outros arquivos    10 MB",
            "  Para liberar 80 MB e manter o código: tri clean shop/shop-fix",
            "",
            "Arquivos ignorados pelo git: não têm cópia no repositório, apagar a worktree apaga junto",
            "  .env",
            "",
        ];
        assert_eq!(page, wanted.join("\n"));
    }
}
