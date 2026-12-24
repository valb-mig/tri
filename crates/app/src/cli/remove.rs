use tri_core::entry::Entry;
use tri_core::removal::{Block, Order, Trouble};
use tri_core::stray::gather;
use tri_core::tree;

use super::args::Remove;
use super::{Desk, ask, find, full, head, inner};
use crate::words::{many, reason, shared, size, title};

const SHOWN: usize = 8;

pub fn run(remove: &Remove, desk: &Desk) -> Result<(), String> {
    let survey = desk.survey();
    let order = Order {
        lose: remove.lose,
        branch: remove.branch,
    };
    let spots = find::trees(&remove.trees, &desk.home, &survey)?;
    let entries = survey.entries(&spots);
    let blocked: Vec<String> = entries
        .iter()
        .filter_map(|entry| Some(refusal(entry, &order.block(entry)?)))
        .collect();
    if !blocked.is_empty() {
        return Err(format!("nada foi apagado.\n{}", blocked.join("\n")));
    }
    for entry in &entries {
        print!("{}", page(entry, order, desk));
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
            Err(trouble) => failed.push(format!("{name}: {}", said(&trouble, entry))),
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(failed.join("\n"))
    }
}

fn page(entry: &Entry, order: Order, desk: &Desk) -> String {
    let paint = desk.paint;
    let verdict = entry.verdict();
    let mut text = format!(
        "{}  {}: {}\n",
        head(entry, paint),
        paint.title(verdict, title(verdict)),
        reason(entry)
    );
    let mut lost = |what: String| {
        let what = format!("Você vai perder {what}.");
        text.push_str(&format!("  {}\n", paint.removed(&what)));
    };
    if let Some(standing) = &entry.standing {
        if standing.loose > 0 {
            lost(format!("{} sem commit", many(standing.loose, "arquivo")));
        }
        match (&entry.tree.branch, standing.alone) {
            (_, 0) => {}
            (Some(branch), _) if !order.branch => {
                text.push_str(&format!("  Os commits continuam no branch {branch}.\n"));
            }
            (_, commits) => lost(format!("{} sem push", many(commits, "commit"))),
        }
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
    match block {
        Block::Locked => format!(
            "{name} está travada com git worktree lock.\n  \
             Para destravar: git worktree unlock {folder}"
        ),
        Block::Busy(users) => format!(
            "{name} está aberta em {}. Feche antes de apagar.",
            users.join(", ")
        ),
        Block::Base(base) => {
            format!("{base} é o branch principal de {name}. Rode sem --branch.")
        }
        Block::Unread => format!(
            "Não foi possível ler o estado de {name}.\n  \
             Para apagar mesmo assim: tri rm {name} --lose"
        ),
        Block::Loose(files) => {
            let mut text = format!(
                "{name} tem {} sem commit.\n  \
                 Para apagar e perder esse trabalho: tri rm {name} --lose",
                many(*files, "arquivo")
            );
            if entry.weight.build > entry.weight.held {
                text.push_str(&format!(
                    "\n  Para liberar {} e manter o código: tri clean {name}",
                    size(entry.weight.build.saturating_sub(entry.weight.held))
                ));
            }
            text
        }
        Block::Adrift(commits) => format!(
            "{name} tem {} fora de qualquer branch.\n  \
             Para guardar: git -C {folder} switch -c <branch>",
            many(*commits, "commit")
        ),
        Block::Branch(commits) => format!(
            "O branch de {name} tem {} sem push. Rode sem --branch para manter o branch.",
            many(*commits, "commit")
        ),
    }
}

fn said(trouble: &Trouble, entry: &Entry) -> String {
    match trouble {
        Trouble::Changed => {
            "não foi apagada, porque mudou depois da pergunta. Rode de novo para ver o estado atual"
                .to_owned()
        }
        Trouble::Blocked(block) => format!("não foi apagada.\n{}", refusal(entry, block)),
        Trouble::Tree(error) => format!("o git não conseguiu apagar: {error}"),
        Trouble::Branch(error) => {
            format!("worktree apagada, mas o git não conseguiu apagar o branch: {error}")
        }
    }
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
