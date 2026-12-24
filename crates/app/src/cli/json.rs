use serde_json::{Value, json};
use tri_core::detail::{Detail, Kind};
use tri_core::entry::{Entry, Verdict};

pub fn list(entries: &[Entry]) -> String {
    let rows: Vec<Value> = entries.iter().map(row).collect();
    format!("{:#}\n", Value::from(rows))
}

pub fn show(entry: &Entry, detail: &Detail) -> String {
    let mut page = row(entry);
    page["changes"] = detail
        .changes
        .iter()
        .map(|change| {
            json!({
                "path": change.path.to_string_lossy(),
                "kind": match change.kind {
                    Kind::New => "new",
                    Kind::Changed => "changed",
                    Kind::Removed => "removed",
                },
                "added": change.lines.map(|lines| lines.added),
                "removed": change.lines.map(|lines| lines.removed),
            })
        })
        .collect();
    page["commits"] = detail
        .commits
        .iter()
        .map(|commit| json!({ "hash": commit.hash, "subject": commit.subject, "alone": commit.alone }))
        .collect();
    page["builds"] = detail
        .builds
        .iter()
        .map(|(path, bytes)| json!({ "path": path.to_string_lossy(), "weight": bytes.total }))
        .collect();
    format!("{page:#}\n")
}

fn row(entry: &Entry) -> Value {
    json!({
        "path": entry.tree.path.to_string_lossy(),
        "repo": entry.repo.to_string_lossy(),
        "branch": entry.tree.branch,
        "locked": entry.tree.locked,
        "verdict": match entry.verdict() {
            Verdict::Safe => "safe",
            Verdict::Here => "here",
            Verdict::Busy => "busy",
            Verdict::Gone => "gone",
        },
        "users": entry.users,
        "stray": entry.stray.iter().map(|path| path.to_string_lossy()).collect::<Vec<_>>(),
        "weight": { "total": entry.weight.total, "build": entry.weight.build },
        "standing": entry.standing.as_ref().map(|standing| json!({
            "base": standing.base,
            "behind": standing.behind,
            "ahead": standing.ahead,
            "alone": standing.alone,
            "loose": standing.loose,
            "landed": standing.landed,
            "touched": standing.touched,
        })),
    })
}
