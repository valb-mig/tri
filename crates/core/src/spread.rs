use std::iter;
use std::num::NonZero;
use std::panic;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn spread<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let take = || {
        let index = next.fetch_add(1, Ordering::Relaxed);
        items.get(index).map(|item| (index, work(item)))
    };
    let hands = thread::available_parallelism()
        .map_or(4, NonZero::get)
        .min(items.len());
    let mut done: Vec<(usize, R)> = thread::scope(|scope| {
        let crew: Vec<_> = (0..hands)
            .map(|_| scope.spawn(|| iter::from_fn(take).collect::<Vec<_>>()))
            .collect();
        crew.into_iter()
            .flat_map(|hand| {
                hand.join()
                    .unwrap_or_else(|cause| panic::resume_unwind(cause))
            })
            .collect()
    });
    done.sort_unstable_by_key(|(index, _)| *index);
    done.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_order_of_what_came_in() {
        let items: Vec<u32> = (0..500).collect();
        assert_eq!(
            spread(&items, |n| n * 2),
            items.iter().map(|n| n * 2).collect::<Vec<_>>()
        );
        assert!(spread(&[] as &[u32], |n| *n).is_empty());
    }
}
