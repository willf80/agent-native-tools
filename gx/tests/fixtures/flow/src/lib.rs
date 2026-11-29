//! Flow fixture for gx tests: call chains, namesakes, small result sets.

pub mod store;

use store::{load, Backend, Store};

pub enum State {
    Idle,
    Busy,
}

impl State {
    pub fn is_busy(&self) -> bool {
        match self {
            Self::Idle => false,
            Self::Busy => true,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            State::Idle => "idle",
            _ => "other",
        }
    }
}

pub fn refresh(store: &mut Store, state: &State, force: bool) -> usize {
    if state.is_busy() {
        return 0;
    }
    if force {
        store.load_all()
    } else {
        // load is cheap when the cache is warm
        load(store, "main")
    }
}

pub fn tick(store: &mut Store, state: &State) -> usize {
    for _ in 0..2 {
        if refresh(store, state, false) > 0 {
            break;
        }
    }
    refresh(store, state, true)
}

pub fn sizes(store: &Store) -> Vec<usize> {
    store.keys.iter().map(parse).collect()
}

fn parse(key: &String) -> usize {
    key.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_loads() {
        let mut s = Store::open("x");
        assert_eq!(tick(&mut s, &State::Idle), 2);
    }
}
