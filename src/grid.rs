use crate::model::{GridSnapshot, PageId, sha256_hex};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransitionGrid {
    counts: BTreeMap<(PageId, PageId), u64>,
    row_supports: BTreeMap<PageId, u64>,
}

impl TransitionGrid {
    pub fn observe(&mut self, from: PageId, to: PageId) {
        *self.counts.entry((from, to)).or_default() += 1;
        *self.row_supports.entry(from).or_default() += 1;
    }

    pub fn count(&self, from: PageId, to: PageId) -> u64 {
        self.counts.get(&(from, to)).copied().unwrap_or(0)
    }

    pub fn row_support(&self, from: PageId) -> u64 {
        self.row_supports.get(&from).copied().unwrap_or(0)
    }

    pub fn snapshot(&self) -> GridSnapshot {
        let counts = self
            .counts
            .iter()
            .map(|((from, to), count)| (format!("{from}->{to}"), *count))
            .collect();
        GridSnapshot {
            counts,
            row_supports: self.row_supports.clone(),
        }
    }

    pub fn content_sha256(&self) -> String {
        let bytes = serde_json::to_vec(&self.snapshot())
            .expect("GridSnapshot serialization is infallible for integer maps");
        sha256_hex(&bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_sparse_cell_is_zero() {
        let mut grid = TransitionGrid::default();
        grid.observe(1, 2);
        assert_eq!(grid.count(1, 3), 0);
        assert_eq!(grid.row_support(1), 1);
        assert_eq!(grid.row_support(9), 0);
    }
}
