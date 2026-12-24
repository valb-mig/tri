use std::env;

use tri_core::entry::Verdict;
use tri_infra::os;

#[derive(Clone, Copy)]
pub struct Paint(bool);

impl Paint {
    pub fn new(terminal: bool) -> Self {
        let plain = env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
        Self(terminal && !plain && os::colors())
    }

    pub const NONE: Self = Self(false);

    pub fn title(self, verdict: Verdict, text: &str) -> String {
        self.wear(
            match verdict {
                Verdict::Safe => "1;32",
                Verdict::Here => "1;33",
                Verdict::Busy => "1;34",
                Verdict::Gone => "1",
            },
            text,
        )
    }

    pub fn strong(self, text: &str) -> String {
        self.wear("1", text)
    }

    pub fn added(self, text: &str) -> String {
        self.wear("32", text)
    }

    pub fn removed(self, text: &str) -> String {
        self.wear("31", text)
    }

    pub fn patch(self, patch: &str) -> String {
        if !self.0 {
            return patch.to_owned();
        }
        let mut head = true;
        patch
            .split_inclusive('\n')
            .map(|line| {
                let (text, end) = line
                    .strip_suffix('\n')
                    .map_or((line, ""), |text| (text, "\n"));
                head = (head || text.starts_with("diff --git ")) && !text.starts_with("@@");
                let text = match text.as_bytes().first() {
                    _ if head => self.strong(text),
                    Some(b'@') => self.soft(text),
                    Some(b'+') => self.added(text),
                    Some(b'-') => self.removed(text),
                    _ => text.to_owned(),
                };
                text + end
            })
            .collect()
    }

    pub fn soft(self, text: &str) -> String {
        self.wear("2", text)
    }

    fn wear(self, code: &str, text: &str) -> String {
        if self.0 {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
}
