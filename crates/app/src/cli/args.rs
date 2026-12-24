use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "tri",
    version,
    about = "Lista as worktrees do git nesta máquina e mostra quais dá para apagar",
    after_help = "Sem comando, abre a janela."
)]
pub struct Line {
    #[command(subcommand)]
    pub task: Option<Task>,
}

#[derive(Subcommand)]
pub enum Task {
    #[command(about = "Lista as worktrees, separando as que dá para apagar")]
    Ls(List),

    #[command(
        about = "Mostra uma worktree em detalhe: mudanças, commits, tamanho e arquivos ignorados"
    )]
    Show(Show),

    #[command(
        about = "Apaga pastas que dá para gerar de novo, como target e node_modules, e mantém o código"
    )]
    Clean(Clean),

    #[command(about = "Apaga worktrees, com confirmação")]
    Rm(Remove),
}

#[derive(Args)]
pub struct List {
    #[arg(
        value_name = "REPO",
        help = "Lista só este repo. Aceita o nome ou uma pasta"
    )]
    pub repo: Option<String>,

    #[arg(long, help = "Roda git fetch antes de comparar")]
    pub fetch: bool,

    #[arg(long, help = "Responde em JSON")]
    pub json: bool,
}

#[derive(Args)]
pub struct Show {
    #[arg(
        value_name = "WORKTREE",
        help = "Nome, repo/nome ou uma pasta da worktree"
    )]
    pub tree: String,

    #[arg(
        long,
        value_name = "ARQUIVO",
        num_args = 0..=1,
        help = "Mostra o diff, de tudo ou só de um arquivo"
    )]
    pub diff: Option<Option<PathBuf>>,

    #[arg(long, conflicts_with = "diff", help = "Responde em JSON")]
    pub json: bool,
}

#[derive(Args)]
pub struct Clean {
    #[arg(
        value_name = "WORKTREE",
        required = true,
        help = "Nome, repo/nome ou uma pasta. Aceita várias"
    )]
    pub trees: Vec<String>,

    #[arg(short, long, help = "Não pede confirmação")]
    pub yes: bool,
}

#[derive(Args)]
pub struct Remove {
    #[arg(
        value_name = "WORKTREE",
        required = true,
        help = "Nome, repo/nome ou uma pasta. Aceita várias"
    )]
    pub trees: Vec<String>,

    #[arg(
        long,
        help = "Apaga também o branch local, se não tiver commit sem push"
    )]
    pub branch: bool,

    #[arg(long, help = "Apaga mesmo com arquivos sem commit, que são perdidos")]
    pub lose: bool,

    #[arg(short, long, help = "Não pede confirmação")]
    pub yes: bool,
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory as _;

    use super::*;

    #[test]
    fn the_command_is_well_formed() {
        Line::command().debug_assert();
    }
}
