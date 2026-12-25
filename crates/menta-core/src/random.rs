//! Azar para barajar música: no hace falta que sea impredecible de verdad.
use std::{
    collections::hash_map::RandomState,
    hash::{BuildHasher, Hasher},
};

/// Un número entre 0 y `end - 1`. `RandomState` trae una semilla nueva cada vez.
pub fn below(end: usize) -> usize {
    RandomState::new().build_hasher().finish() as usize % end.max(1)
}

pub fn shuffled<T>(mut items: Vec<T>) -> Vec<T> {
    for i in (1..items.len()).rev() {
        items.swap(i, below(i + 1));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffles_everything_and_not_always_alike() {
        let sorted: Vec<usize> = (0..50).collect();
        let (a, b) = (shuffled(sorted.clone()), shuffled(sorted.clone()));
        assert_ne!(a, b);
        let mut back = a;
        back.sort();
        assert_eq!(back, sorted);
    }
}
