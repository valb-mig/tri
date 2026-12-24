export PATH := home_directory() / ".cargo/bin:" + env("PATH")

dev *args:
    cargo run -p tri -- {{args}}

check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

build:
    cargo build --release --locked -p tri

sweep:
    cargo sweep --time 14
