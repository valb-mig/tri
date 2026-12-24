use std::io::{self, IsTerminal as _, Write as _};

pub fn sure(question: &str) -> Result<bool, String> {
    if !io::stdin().is_terminal() {
        return Err(
            "a confirmação precisa de um terminal. Para apagar sem perguntar, use --yes".to_owned(),
        );
    }
    print!("{question} [s/N] ");
    io::stdout().flush().map_err(|error| error.to_string())?;
    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|error| error.to_string())?;
    Ok(matches!(
        answer.trim().to_lowercase().as_str(),
        "s" | "sim" | "y" | "yes"
    ))
}
