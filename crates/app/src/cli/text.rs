use std::cmp::Reverse;

use tri_core::entry::{Entry, Verdict};
use tri_core::tree;
use tri_core::weight::Weight;

use super::paint::Paint;
use crate::words::{ago, drift, many, meaning, situation, size, title};

const COLUMNS: usize = 6;
const REPO: usize = 1;
const LAST: usize = COLUMNS - 1;
const HEADS: [&str; COLUMNS] = [
    "Worktree",
    "Repo",
    "Código",
    "Atraso",
    "Última mudança",
    "Tamanho",
];
const CLEAR: &str = "Para limpar: tri rm <worktree>";
const MARK: &str = " *";
const NOTE: &str =
    "* Tem arquivos ignorados pelo git, como .env, que são apagados junto. Veja com tri show.";

type Row = [String; COLUMNS];

struct Group {
    verdict: Verdict,
    weight: Weight,
    rows: Vec<Row>,
    marked: bool,
}

pub fn list(entries: &[Entry], paint: Paint, now: u64) -> String {
    if entries.is_empty() {
        return "Nenhuma worktree encontrada.\n".to_owned();
    }
    let groups: Vec<Group> = Verdict::ALL
        .into_iter()
        .filter_map(|verdict| group(entries, verdict, now))
        .collect();
    let heads = HEADS.map(str::to_owned);
    let full = groups.iter().filter(|group| group.verdict != Verdict::Gone);
    let mut wide = [0; COLUMNS];
    for row in full.flat_map(|group| &group.rows).chain([&heads]) {
        for (wide, cell) in wide.iter_mut().zip(row) {
            *wide = (*wide).max(cell.chars().count());
        }
    }
    let mut page = Vec::new();
    if groups.iter().any(|group| group.verdict != Verdict::Gone) {
        page.push(paint.soft(line(&heads, &wide, Paint::NONE).trim_end()) + "\n");
    }
    for group in &groups {
        page.push(block(group, &wide, paint));
    }
    page.join("\n")
}

fn block(group: &Group, wide: &[usize; COLUMNS], paint: Paint) -> String {
    let mut count = many(group.rows.len(), "worktree");
    match group.verdict {
        Verdict::Gone => {}
        Verdict::Safe => count.push_str(&format!(", libera {}", size(group.weight.freed()))),
        _ => count.push_str(&format!(", {}", size(group.weight.total))),
    }
    let mut block = format!(
        "{}: {count}\n{}\n",
        paint.title(group.verdict, title(group.verdict)),
        paint.soft(meaning(group.verdict))
    );
    if group.verdict == Verdict::Gone {
        block.push_str(&format!("{}\n", paint.soft(CLEAR)));
    }
    for row in &group.rows {
        block.push_str(&line(row, wide, paint));
    }
    if group.marked {
        block.push_str(&format!("{}\n", paint.soft(NOTE)));
    }
    block
}

fn group(entries: &[Entry], verdict: Verdict, now: u64) -> Option<Group> {
    let mut group: Vec<&Entry> = entries
        .iter()
        .filter(|entry| entry.verdict() == verdict)
        .collect();
    group.sort_by_key(|entry| Reverse(entry.weight.total));
    (!group.is_empty()).then(|| Group {
        verdict,
        weight: group.iter().map(|entry| entry.weight).sum(),
        marked: group.iter().any(|entry| marked(entry)),
        rows: group.into_iter().map(|entry| row(entry, now)).collect(),
    })
}

fn marked(entry: &Entry) -> bool {
    entry.verdict() == Verdict::Safe && !entry.stray.is_empty()
}

fn row(entry: &Entry, now: u64) -> Row {
    let standing = entry.standing.as_ref();
    let mark = if marked(entry) { MARK } else { "" };
    [
        tree::name(&entry.tree.path),
        tree::name(&entry.repo),
        situation(entry) + mark,
        standing.map_or_else(String::new, drift),
        standing.map_or_else(String::new, |standing| ago(standing.touched, now)),
        if entry.tree.gone {
            String::new()
        } else {
            size(entry.weight.total)
        },
    ]
}

fn line(row: &Row, wide: &[usize; COLUMNS], paint: Paint) -> String {
    let cells = row.iter().zip(wide).enumerate().map(|(at, (cell, wide))| {
        let cell = if at == LAST {
            format!("{cell:>wide$}")
        } else {
            format!("{cell:<wide$}")
        };
        if at == REPO { paint.soft(&cell) } else { cell }
    });
    let line = cells.collect::<Vec<_>>().join("  ");
    format!("  {}\n", line.trim_end())
}

#[cfg(test)]
mod tests {
    use tri_core::standing::Standing;
    use tri_core::tree::Tree;

    use super::*;

    fn entry(path: &str, loose: usize, megas: u64) -> Entry {
        Entry {
            repo: "/w/shop".into(),
            tree: Tree {
                path: path.into(),
                branch: None,
                main: false,
                locked: false,
                gone: false,
            },
            standing: Some(Standing {
                base: Some("main".into()),
                behind: 63,
                landed: true,
                loose,
                ..Standing::default()
            }),
            weight: Weight {
                total: megas << 20,
                ..Weight::default()
            },
            users: Vec::new(),
            stray: Vec::new(),
        }
    }

    #[test]
    fn groups_by_answer_with_the_heaviest_first() {
        let entries = [
            entry("/w/light", 0, 5),
            entry("/w/work", 2, 7),
            entry("/w/heavy", 0, 500),
        ];
        let page = list(&entries, Paint::NONE, 22 * 86400);
        let wanted = [
            "  Worktree  Repo  Código                 Atraso                    Última mudança  Tamanho",
            "",
            "Pode apagar: 2 worktrees, libera 505 MB",
            "Todo o código já está na main ou no remoto.",
            "  heavy     shop  já está na main        63 commits atrás da main  há 22 dias       500 MB",
            "  light     shop  já está na main        63 commits atrás da main  há 22 dias         5 MB",
            "",
            "Falta commit ou push: 1 worktree, 7 MB",
            "Parte do código só existe nesta máquina.",
            "  work      shop  2 arquivos sem commit  63 commits atrás da main  há 22 dias         7 MB",
            "",
        ];
        assert_eq!(page, wanted.join("\n"));
    }
}
