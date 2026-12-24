use tri_core::entry::Verdict;

use crate::theme::palette;

pub fn tint(verdict: Verdict) -> u32 {
    match verdict {
        Verdict::Safe => palette().safe,
        Verdict::Here => palette().here,
        Verdict::Busy => palette().pencil,
        Verdict::Gone => palette().faded,
    }
}

pub fn soft(verdict: Verdict) -> u32 {
    match verdict {
        Verdict::Safe => palette().safe_soft,
        Verdict::Here => palette().here_soft,
        Verdict::Busy | Verdict::Gone => palette().desk,
    }
}
