mod cli;
mod desk;
mod machine;
mod theme;
mod ui;
mod words;

use std::env;
use std::io::{self, IsTerminal as _};
use std::process::ExitCode;

use gpui_kit::component::set_locale;
use tri_infra::launch;

use cli::Next;

fn main() -> ExitCode {
    if let Next::Exit(code) = cli::run() {
        return code;
    }
    if io::stdin().is_terminal() && env::var_os(launch::APART).is_none() {
        return match launch::apart() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("tri: não foi possível abrir a janela: {error}");
                ExitCode::FAILURE
            }
        };
    }
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            set_locale("pt-BR");
            theme::install(cx);
            desk::bind(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            desk::open(cx);
        });
    ExitCode::SUCCESS
}
