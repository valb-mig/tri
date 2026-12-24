use std::path::{MAIN_SEPARATOR, Path};
use std::time::{SystemTime, UNIX_EPOCH};

use tri_core::entry::{Entry, Verdict};
use tri_core::removal::{Block, Order, Trouble};
use tri_core::standing::Standing;
use tri_core::weight::Weight;

const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
const STEP: f64 = 1024.;
const NOTABLE: u64 = 1 << 20;

pub const GITLESS: &str =
    "O Git não foi encontrado. Instale o Git (git-scm.com) e abra o tri de novo.";

pub fn title(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Safe => "Pode apagar",
        Verdict::Here => "Falta commit ou push",
        Verdict::Busy => "Em uso",
        Verdict::Gone => "Pasta não existe mais",
    }
}

pub fn meaning(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Safe => "Todo o código já está na main ou no remoto.",
        Verdict::Here => "Parte do código só existe nesta máquina.",
        Verdict::Busy => "Há programas abertos na pasta.",
        Verdict::Gone => "Só sobrou o registro no git.",
    }
}

pub fn situation(entry: &Entry) -> String {
    match (entry.verdict(), &entry.standing) {
        (Verdict::Gone, _) => entry.tree.path.display().to_string(),
        (Verdict::Busy, _) => format!("aberta em {}", entry.users.join(", ")),
        (_, Some(standing)) => code(standing),
        (_, None) => "não foi possível ler".to_owned(),
    }
}

pub fn reason(entry: &Entry) -> String {
    let code = match &entry.standing {
        _ if entry.tree.gone => return "só sobrou o registro no git.".to_owned(),
        None => "não foi possível ler o estado do código.".to_owned(),
        Some(standing) => match (standing.alone, standing.loose, &standing.base) {
            (0, 0, Some(base)) if standing.landed => {
                format!("todo o código já está na {base}.")
            }
            (0, 0, Some(base)) => {
                format!("todo o código está no remoto, mas ainda sem merge na {base}.")
            }
            (0, 0, None) => "todo o código está no remoto.".to_owned(),
            _ => format!("{}.", code(standing)),
        },
    };
    match entry.users.as_slice() {
        [] => code,
        users => format!("aberta em {}. Código: {code}", users.join(", ")),
    }
}

fn code(standing: &Standing) -> String {
    let commits = many(standing.alone, "commit");
    let files = many(standing.loose, "arquivo");
    match (standing.alone, standing.loose, &standing.base) {
        (0, 0, Some(base)) if standing.landed => format!("já está na {base}"),
        (0, 0, Some(base)) => format!("no remoto, sem merge na {base}"),
        (0, 0, None) => "no remoto".to_owned(),
        (0, _, _) => format!("{files} sem commit"),
        (_, 0, _) => format!("{commits} sem push"),
        _ => format!("{commits} sem push, {files} sem commit"),
    }
}

pub fn drift(standing: &Standing) -> String {
    match (&standing.base, standing.behind) {
        (Some(base), 0) => format!("em dia com a {base}"),
        (Some(base), 1) => format!("1 commit atrás da {base}"),
        (Some(base), behind) => format!("{behind} commits atrás da {base}"),
        (None, _) => String::new(),
    }
}

pub fn shared(weight: Weight) -> Option<String> {
    (weight.held >= NOTABLE).then(|| {
        format!(
            "{} são arquivos compartilhados com outras pastas (hard link) e continuam no disco.",
            size(weight.held)
        )
    })
}

pub fn fork(standing: &Standing) -> String {
    match (&standing.base, standing.behind) {
        (None, _) => "repo sem branch principal".to_owned(),
        (Some(base), 0) => format!("em dia com a {base}"),
        (Some(base), 1) => format!("1 commit novo na {base}"),
        (Some(base), behind) => format!("{behind} commits novos na {base}"),
    }
}

pub fn own(standing: &Standing) -> Option<String> {
    let commits = many(standing.ahead, "commit");
    match (&standing.base, standing.alone + standing.loose) {
        (_, 1..) => Some(code(standing)),
        (Some(base), _) if standing.landed && standing.ahead > 0 => {
            Some(format!("{commits}, conteúdo já está na {base}"))
        }
        _ if standing.landed => None,
        (Some(base), _) => Some(format!("{commits} no remoto, sem merge na {base}")),
        (None, _) => Some(format!("{commits} no remoto")),
    }
}

pub fn loss(entry: &Entry, order: Order) -> Vec<String> {
    let Some(standing) = &entry.standing else {
        return Vec::new();
    };
    let mut lost = Vec::new();
    if standing.loose > 0 {
        lost.push(format!("{} sem commit", many(standing.loose, "arquivo")));
    }
    if standing.alone > 0 && (order.branch || entry.tree.branch.is_none()) {
        lost.push(format!("{} sem push", many(standing.alone, "commit")));
    }
    lost
}

pub fn barrier(block: &Block) -> String {
    match block {
        Block::Locked => "está travada com git worktree lock.".to_owned(),
        Block::Busy(users) => format!(
            "está aberta em {}. Feche antes de apagar.",
            users.join(", ")
        ),
        Block::Base(base) => {
            format!("usa {base}, o branch principal do repo, que não pode ser apagado.")
        }
        Block::Unread => {
            "não pôde ser lida, então não dá para saber o que seria perdido.".to_owned()
        }
        Block::Loose(files) => format!(
            "tem {} sem commit, que seriam perdidos.",
            many(*files, "arquivo")
        ),
        Block::Adrift(commits) => format!(
            "tem {} fora de qualquer branch, que seriam perdidos.",
            many(*commits, "commit")
        ),
        Block::Branch(commits) => format!(
            "tem {} sem push, que seriam perdidos com o branch.",
            many(*commits, "commit")
        ),
    }
}

pub fn trouble(trouble: &Trouble) -> String {
    match trouble {
        Trouble::Changed => {
            "não foi apagada, porque mudou depois da pergunta. Confira o estado atual e tente de novo."
                .to_owned()
        }
        Trouble::Blocked(block) => format!("não foi apagada: {}", barrier(block)),
        Trouble::Tree(error) => format!("não foi apagada. O git respondeu: {error}"),
        Trouble::Branch(error) => {
            format!("foi apagada, mas o branch ficou. O git respondeu: {error}")
        }
    }
}

pub fn upper(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().to_string())
        + letters.as_str()
}

pub fn short(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(inner) => format!("~{MAIN_SEPARATOR}{}", inner.display()),
        Err(_) => path.display().to_string(),
    }
}

pub fn many(count: usize, thing: &str) -> String {
    match count {
        1 => format!("1 {thing}"),
        count if thing.ends_with('m') => format!("{count} {}ns", thing.trim_end_matches('m')),
        count => format!("{count} {thing}s"),
    }
}

pub fn size(bytes: u64) -> String {
    let mut value = bytes as f64 / STEP;
    let mut unit = 0;
    while value >= 999.5 && unit + 1 < UNITS.len() {
        value /= STEP;
        unit += 1;
    }
    let digits = usize::from(unit >= 2 && value < 9.95);
    let number = format!("{value:.digits$}").replace('.', ",");
    format!("{} {}", number.trim_end_matches(",0"), UNITS[unit])
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

pub fn ago(at: u64, now: u64) -> String {
    match since(at, now) {
        text if text == "agora" => text,
        text => format!("há {text}"),
    }
}

pub fn since(at: u64, now: u64) -> String {
    match now.saturating_sub(at) / 60 {
        0 => "agora".to_owned(),
        minutes @ 1..60 => format!("{minutes} min"),
        minutes @ 60..1440 => format!("{} h", minutes / 60),
        minutes => many(minutes as usize / 1440, "dia"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_like_a_person_would_say() {
        assert_eq!(size(0), "0 KB");
        assert_eq!(size(348 << 20), "348 MB");
        assert_eq!(size(1_181_116_006), "1,1 GB");
        assert_eq!(size(14 << 30), "14 GB");
        assert_eq!(size(1 << 30), "1 GB");
        assert_eq!(size(1023 << 20), "1 GB");
    }

    #[test]
    fn time_goes_from_minutes_to_days() {
        assert_eq!(since(100, 130), "agora");
        assert_eq!(since(0, 13 * 60), "13 min");
        assert_eq!(since(0, 5 * 3600), "5 h");
        assert_eq!(since(0, 22 * 86400), "22 dias");
        assert_eq!(since(0, 86400), "1 dia");
        assert_eq!(since(500, 100), "agora");
    }

    #[test]
    fn says_what_is_missing_in_git_words() {
        let standing = |alone, loose, landed| Standing {
            alone,
            loose,
            landed,
            base: Some("master".into()),
            ..Standing::default()
        };
        assert_eq!(code(&standing(0, 0, true)), "já está na master");
        assert_eq!(
            code(&standing(0, 0, false)),
            "no remoto, sem merge na master"
        );
        assert_eq!(code(&standing(0, 42, true)), "42 arquivos sem commit");
        assert_eq!(code(&standing(5, 0, false)), "5 commits sem push");
        assert_eq!(
            code(&standing(1, 2, false)),
            "1 commit sem push, 2 arquivos sem commit"
        );
    }
}
