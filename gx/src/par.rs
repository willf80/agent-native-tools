//! Work on several files at once (spec 0007, section B).
//!
//! Every command hands its per-file work to [`map`] (or [`any`]): the items
//! are shared out among threads, and the results come back in the order of
//! the items, so that what is printed does not depend on the number of
//! threads (spec 0007, section A).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// At most this many threads.
const MAX_THREADS: usize = 16;

/// The number of threads given by `GX_THREADS`, if it is a whole number
/// above 0 (written with digits only), at most [`MAX_THREADS`].
fn from_env(v: Option<&str>) -> Option<usize> {
    let v = v?;
    if v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // A number too large for a `usize` is still above 16.
    let n = v.parse::<usize>().unwrap_or(usize::MAX);
    (n > 0).then(|| n.min(MAX_THREADS))
}

/// The number of threads work is shared among: `GX_THREADS` when it is
/// valid, else the number the system reports as available; at most 16.
pub fn threads() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        let env = std::env::var("GX_THREADS").ok();
        from_env(env.as_deref()).unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1)
                .min(MAX_THREADS)
        })
    })
}

/// `f` applied to every item, the results in the order of `items`. With
/// one thread, or at most one item, no thread is started.
pub fn map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = threads().min(items.len());
    if n <= 1 {
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done: Vec<(usize, R)> = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(i) else {
                return done;
            };
            done.push((i, f(item)));
        }
    };
    let parts: Vec<Vec<(usize, R)>> = std::thread::scope(|s| {
        let others: Vec<_> = (1..n).map(|_| s.spawn(work)).collect();
        let mut parts = vec![work()];
        for h in others {
            match h.join() {
                Ok(p) => parts.push(p),
                Err(e) => std::panic::resume_unwind(e),
            }
        }
        parts
    });
    let mut slots: Vec<Option<R>> = (0..items.len()).map(|_| None).collect();
    for (i, r) in parts.into_iter().flatten() {
        slots[i] = Some(r);
    }
    slots
        .into_iter()
        .map(|r| r.expect("every item is done once"))
        .collect()
}

/// Whether `f` holds for at least one item. Items after one for which it
/// holds may be left untried.
pub fn any<T: Sync>(items: &[T], f: impl Fn(&T) -> bool + Sync) -> bool {
    if threads().min(items.len()) <= 1 {
        return items.iter().any(f);
    }
    let found = AtomicBool::new(false);
    map(items, |item| {
        if !found.load(Ordering::Relaxed) && f(item) {
            found.store(true, Ordering::Relaxed);
        }
    });
    found.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_values() {
        assert_eq!(from_env(None), None);
        assert_eq!(from_env(Some("")), None);
        assert_eq!(from_env(Some("0")), None);
        assert_eq!(from_env(Some("000")), None);
        assert_eq!(from_env(Some("abc")), None);
        assert_eq!(from_env(Some("-2")), None);
        assert_eq!(from_env(Some("+2")), None);
        assert_eq!(from_env(Some(" 2")), None);
        assert_eq!(from_env(Some("2.0")), None);
        assert_eq!(from_env(Some("1")), Some(1));
        assert_eq!(from_env(Some("07")), Some(7));
        assert_eq!(from_env(Some("16")), Some(16));
        assert_eq!(from_env(Some("17")), Some(16));
        assert_eq!(from_env(Some("99999999999999999999999")), Some(16));
    }

    #[test]
    fn map_keeps_order() {
        let v: Vec<usize> = (0..1000).collect();
        let r = map(&v, |&x| x * 2);
        assert_eq!(r, (0..1000).map(|x| x * 2).collect::<Vec<_>>());
        assert!(map(&[] as &[usize], |&x| x).is_empty());
    }

    #[test]
    fn any_finds() {
        let v: Vec<usize> = (0..1000).collect();
        assert!(any(&v, |&x| x == 999));
        assert!(!any(&v, |&x| x == 1000));
    }
}
