use tri_core::entry::Entry;
use tri_core::removal::{Block, Order};
use tri_core::stray::gather;
use tri_core::tree;

use super::args::Remove;
use super::{Bench, ask, find, full, head, inner};
use crate::words::{self, barrier, loss, reason, shared, size, title};

const SHOWN: usize = 8;

pub fn run(remove: &Remove, bench: &Bench) -> Result<(), String> {
    let survey = bench.machine.survey();
    let order = Order {
        lose: remove.lose,
        branch: remove.branch,
    };
    let spots = find::trees(&remove.trees, &bench.machine.home, &survey)?;
    let entries = survey.entries(&spots);
    let blocked: Vec<String> = entries
        .iter()
        .filter_map(|entry| Some(refusal(entry, &order.block(entry)?)))
        .collect();
    if !blocked.is_empty() {
        return Err(format!("nada foi apagado.\n{}", blocked.join("\n")));
    }
    for entry in &entries {
        print!("{}", page(entry, order, bench));
    }
    let freed = entries.iter().map(|entry| entry.weight.freed()).sum();
    if !remove.yes && !ask::sure(&question(entries.len(), freed))? {
        return Err("cancelado, nada foi apagado".to_owned());
    }
    let mut failed = Vec::new();
    for entry in &entries {
        let name = tree::name(&entry.tree.path);
        match survey.remove(entry, order) {
            Ok(()) => println!("{name}: worktree apagada.{}", fate(entry, order)),
            Err(trouble) => failed.push(format!("{name} {}", words::trouble(&trouble))),
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

fn page(entry: &Entry, order: Order, bench: &Bench) -> String {
    let paint = bench.paint;
    let verdict = entry.verdict();
    let mut text = format!(
        "{}  {}: {}\n",
        head(entry, paint),
        paint.title(verdict, title(verdict)),
        reason(entry)
    );
    for lost in loss(entry, order) {
        let lost = format!("Você vai perder {lost}.");
        text.push_str(&format!("  {}\n", paint.removed(&lost)));
    }
    let alone = entry.standing.as_ref().map_or(0, |one| one.alone);
    if let Some(branch) = entry
        .tree
        .branch
        .as_ref()
        .filter(|_| alone > 0 && !order.branch)
    {
        text.push_str(&format!("  Os commits continuam no branch {branch}.\n"));
    }
    if let Some(shared) = shared(entry.weight) {
        text.push_str(&format!("  {shared}\n"));
    }
    let strays = gather(&entry.stray);
    if !strays.is_empty() {
        text.push_str(
            "  Arquivos ignorados pelo git, sem cópia no repositório, que vão ser apagados:\n",
        );
    }
    for stray in strays.iter().take(SHOWN) {
        text.push_str(&format!("    {}\n", inner(&stray.path, entry)));
    }
    if strays.len() > SHOWN {
        text.push_str(&format!(
            "    e mais {}. Veja com: tri show {}\n",
            strays.len() - SHOWN,
            full(entry)
        ));
    }
    text + "\n"
}

fn question(count: usize, freed: u64) -> String {
    let what = match count {
        1 => "Apagar a worktree".to_owned(),
        count => format!("Apagar {count} worktrees"),
    };
    match freed {
        0 => format!("{what}?"),
        freed => format!("{what} e liberar {}?", size(freed)),
    }
}

fn fate(entry: &Entry, order: Order) -> String {
    match &entry.tree.branch {
        Some(branch) if order.branch => format!(" Branch {branch} apagado."),
        Some(branch) => format!(" Branch {branch} mantido."),
        None => String::new(),
    }
}

fn refusal(entry: &Entry, block: &Block) -> String {
    let name = full(entry);
    let folder = entry.tree.path.display();
    let mut hints = Vec::new();
    match block {
        Block::Locked => hints.push(format!("Para destravar: git worktree unlock {folder}")),
        Block::Busy(_) => {}
        Block::Base(_) | Block::Branch(_) => {
            hints.push("Para manter o branch, rode sem --branch.".to_owned());
        }
        Block::Unread => hints.push(format!("Para apagar mesmo assim: tri rm {name} --lose")),
        Block::Loose(_) => {
            hints.push(format!(
                "Para apagar e perder esse trabalho: tri rm {name} --lose"
            ));
            if entry.weight.build > entry.weight.held {
                hints.push(format!(
                    "Para liberar {} e manter o código: tri clean {name}",
                    size(entry.weight.build - entry.weight.held)
                ));
            }
        }
        Block::Adrift(_) => hints.push(format!("Para guardar: git -C {folder} switch -c <branch>")),
    }
    let mut text = format!("{name} {}", barrier(block));
    for hint in hints {
        text.push_str(&format!("\n  {hint}"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_folder_frees_nothing_to_boast_about() {
        assert_eq!(question(1, 0), "Apagar a worktree?");
        assert_eq!(question(1, 1 << 30), "Apagar a worktree e liberar 1 GB?");
        assert_eq!(question(3, 5 << 20), "Apagar 3 worktrees e liberar 5 MB?");
    }
}
