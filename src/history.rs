//! In-memory calculation history management.
//!
//! # Invariants
//! - Entries are appended in chronological order (`entries()[0]` is oldest).
//! - Total entries are bounded by [`MAX_HISTORY_ENTRIES`] (`500`); oldest entries
//!   are evicted FIFO when capacity is exceeded.
//! - [`History::iter_newest_first`] yields items from newest to oldest together with
//!   their original chronological index for UI highlighting.

use serde::{Deserialize, Serialize};

/// Maximum number of calculations retained in memory and persisted to disk.
pub const MAX_HISTORY_ENTRIES: usize = 500;

/// A single evaluated calculation entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Original expression entered by the user.
    pub expression: String,
    /// Formatted evaluation result.
    pub result: String,
}

/// Ordered collection of recent calculations.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    entries: Vec<HistoryEntry>,
}

impl History {
    /// Creates an empty calculation history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a new evaluated entry, evicting the oldest entry if [`MAX_HISTORY_ENTRIES`] is reached.
    pub fn push(&mut self, expression: impl Into<String>, result: impl Into<String>) {
        if self.entries.len() >= MAX_HISTORY_ENTRIES {
            let excess = self.entries.len() - MAX_HISTORY_ENTRIES + 1;
            self.entries.drain(..excess);
        }
        self.entries.push(HistoryEntry {
            expression: expression.into(),
            result: result.into(),
        });
    }

    /// Returns all stored entries in chronological order.
    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    /// Returns `(chronological_index, &HistoryEntry)` pairs from newest to oldest.
    pub fn iter_newest_first(&self) -> impl Iterator<Item = (usize, &HistoryEntry)> {
        self.entries.iter().enumerate().rev()
    }

    /// Returns the most recent `limit` entries in reverse chronological order.
    pub fn recent(&self, limit: usize) -> impl Iterator<Item = &HistoryEntry> {
        self.entries.iter().rev().take(limit)
    }

    /// Removes all entries from history.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_iterates_recent_entries() {
        let mut history = History::new();
        history.push("1 + 1", "2");
        history.push("2 * 3", "6");

        let recent: Vec<&HistoryEntry> = history.recent(1).collect();
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].expression, "2 * 3");
        assert_eq!(recent[0].result, "6");

        history.clear();
        assert!(history.entries().is_empty());
    }

    #[test]
    fn enforces_max_history_capacity_fifo() {
        let mut history = History::new();
        for i in 0..(MAX_HISTORY_ENTRIES + 5) {
            history.push(format!("{i} + 1"), format!("{}", i + 1));
        }

        assert_eq!(history.entries().len(), MAX_HISTORY_ENTRIES);
        assert_eq!(history.entries()[0].expression, "5 + 1");
        assert_eq!(
            history.entries().last().unwrap().expression,
            format!("{} + 1", MAX_HISTORY_ENTRIES + 4)
        );
    }
}
