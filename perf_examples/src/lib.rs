//! Before-and-after examples for the "High performance and low allocation"
//! chapter of TUTORIAL.md. Every pair returns the same result, so the
//! benchmarks in `benches/perf.rs` compare equal work.
//!
//! Run the benchmarks:      cargo bench
//! Count allocations:       cargo run --release --example alloc_counts

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Write as _;

use rustc_hash::FxHashMap;
use serde::Deserialize;
use smallvec::SmallVec;

// ---------------------------------------------------------------------------
// 1. Borrow instead of cloning
// ---------------------------------------------------------------------------

/// Before: takes ownership, so a caller that still needs `names` must clone.
pub fn total_len_owned(names: Vec<String>) -> usize {
    names.iter().map(|n| n.len()).sum()
}

/// After: borrows a slice. Works for `&Vec<String>`, arrays and sub-slices.
pub fn total_len(names: &[String]) -> usize {
    names.iter().map(|n| n.len()).sum()
}

// ---------------------------------------------------------------------------
// 2. Preallocate
// ---------------------------------------------------------------------------

pub fn squares_grow(n: usize) -> Vec<u64> {
    let mut v = Vec::new(); // grows 0, 4, 8, 16 ... copying each time
    for i in 0..n as u64 {
        v.push(i * i);
    }
    v
}

pub fn squares_prealloc(n: usize) -> Vec<u64> {
    let mut v = Vec::with_capacity(n); // like make([]uint64, 0, n)
    for i in 0..n as u64 {
        v.push(i * i);
    }
    v
}

// ---------------------------------------------------------------------------
// 3. Reuse buffers
// ---------------------------------------------------------------------------

pub struct Row {
    pub id: u64,
    pub name: String,
}

/// Before: a new String for every line.
pub fn csv_lines_new(rows: &[Row]) -> usize {
    let mut bytes = 0;
    for r in rows {
        let line = format!("{},{}\n", r.id, r.name);
        bytes += line.len(); // pretend we wrote it to a socket
    }
    bytes
}

/// After: one buffer, cleared and reused. `clear()` keeps the capacity.
pub fn csv_lines_reuse(rows: &[Row]) -> usize {
    let mut bytes = 0;
    let mut line = String::with_capacity(64);
    for r in rows {
        line.clear();
        writeln!(line, "{},{}", r.id, r.name).unwrap();
        bytes += line.len();
    }
    bytes
}

// ---------------------------------------------------------------------------
// 4. Cow: allocate only when you must change the input
// ---------------------------------------------------------------------------

/// Before: always allocates a new String.
pub fn normalize_email_always(email: &str) -> String {
    email.trim().to_lowercase()
}

/// After: borrows when the input is already trimmed lowercase ASCII,
/// which is the common case for emails.
pub fn normalize_email(email: &str) -> Cow<'_, str> {
    let trimmed = email.trim();
    if trimmed.bytes().any(|b| b.is_ascii_uppercase()) || !trimmed.is_ascii() {
        Cow::Owned(trimmed.to_lowercase())
    } else {
        Cow::Borrowed(trimmed)
    }
}

// ---------------------------------------------------------------------------
// 5. write! into one buffer instead of format! in a loop
// ---------------------------------------------------------------------------

/// Before: `format!` makes a new String on every iteration, then we copy it.
pub fn join_ids_format(ids: &[u64]) -> String {
    let mut out = String::new();
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out += &format!("id-{id}");
    }
    out
}

/// After: format straight into the output buffer.
pub fn join_ids_write(ids: &[u64]) -> String {
    let mut out = String::with_capacity(ids.len() * 8);
    for (i, id) in ids.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(out, "id-{id}").unwrap();
    }
    out
}

// ---------------------------------------------------------------------------
// 6. Keep small data on the stack
// ---------------------------------------------------------------------------

/// Before: a heap Vec even though a request has at most a few tags.
pub fn parse_tags_vec(header: &str) -> Vec<&str> {
    header
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .collect()
}

/// After: up to 4 tags live inline on the stack; more spill to the heap.
pub fn parse_tags_small(header: &str) -> SmallVec<[&str; 4]> {
    header
        .split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .collect()
}

// ---------------------------------------------------------------------------
// 7. Chain iterators instead of collecting in between
// ---------------------------------------------------------------------------

/// Before: Go-style "one loop per step", with a Vec after each step.
pub fn sum_even_squares_steps(nums: &[i64]) -> i64 {
    let evens: Vec<i64> = nums.iter().copied().filter(|n| n % 2 == 0).collect();
    let squares: Vec<i64> = evens.iter().map(|n| n * n).collect();
    squares.iter().sum()
}

/// After: one lazy chain, compiled into a single loop. Zero allocations.
pub fn sum_even_squares(nums: &[i64]) -> i64 {
    nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).sum()
}

// ---------------------------------------------------------------------------
// 8. Zero-copy deserialization with serde
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct EventOwned {
    pub kind: String,
    pub user: String,
    pub path: String,
}

/// `&'a str` fields point into the input buffer. Works when the JSON
/// strings have no escapes; use `Cow<'a, str>` with `#[serde(borrow)]`
/// if they might.
#[derive(Deserialize)]
pub struct EventBorrowed<'a> {
    pub kind: &'a str,
    pub user: &'a str,
    pub path: &'a str,
}

pub fn parse_owned(json: &str) -> usize {
    let e: EventOwned = serde_json::from_str(json).unwrap();
    e.kind.len() + e.user.len() + e.path.len()
}

pub fn parse_borrowed(json: &str) -> usize {
    let e: EventBorrowed = serde_json::from_str(json).unwrap();
    e.kind.len() + e.user.len() + e.path.len()
}

// ---------------------------------------------------------------------------
// 9. A faster hasher for internal keys
// ---------------------------------------------------------------------------

/// Default hasher: SipHash, resistant to HashDoS, slower.
pub fn count_words_std(text: &str) -> usize {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_default() += 1;
    }
    counts.len()
}

/// FxHash: much faster, but only for keys an attacker cannot choose.
pub fn count_words_fx(text: &str) -> usize {
    let mut counts: FxHashMap<&str, u32> = FxHashMap::default();
    for w in text.split_whitespace() {
        *counts.entry(w).or_default() += 1;
    }
    counts.len()
}

// ---------------------------------------------------------------------------
// Shared test data
// ---------------------------------------------------------------------------

pub mod data {
    use super::Row;

    pub fn names(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("user-{i}")).collect()
    }
    pub fn rows(n: usize) -> Vec<Row> {
        (0..n as u64)
            .map(|id| Row {
                id,
                name: format!("user-{id}"),
            })
            .collect()
    }
    pub fn ids(n: usize) -> Vec<u64> {
        (0..n as u64).collect()
    }
    pub fn nums(n: usize) -> Vec<i64> {
        (0..n as i64).collect()
    }
    pub fn text() -> String {
        let words = [
            "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta",
        ];
        (0..10_000)
            .map(|i| words[i % words.len()])
            .collect::<Vec<_>>()
            .join(" ")
            + &(0..2_000).map(|i| format!(" w{i}")).collect::<String>()
    }
    pub const EVENT_JSON: &str =
        r#"{"kind":"page_view","user":"ana@example.com","path":"/products/42/reviews"}"#;
    pub const TAGS: &str = "rust, backend, perf";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_agree() {
        let names = data::names(100);
        assert_eq!(total_len_owned(names.clone()), total_len(&names));
        assert_eq!(squares_grow(100), squares_prealloc(100));
        let rows = data::rows(100);
        assert_eq!(csv_lines_new(&rows), csv_lines_reuse(&rows));
        for e in ["ana@example.com", " Ana@Example.COM ", "émile@x.fr"] {
            assert_eq!(normalize_email_always(e), normalize_email(e));
        }
        assert!(matches!(
            normalize_email("ana@example.com"),
            Cow::Borrowed(_)
        ));
        let ids = data::ids(50);
        assert_eq!(join_ids_format(&ids), join_ids_write(&ids));
        assert_eq!(
            parse_tags_vec(data::TAGS).as_slice(),
            parse_tags_small(data::TAGS).as_slice()
        );
        let nums = data::nums(1000);
        assert_eq!(sum_even_squares_steps(&nums), sum_even_squares(&nums));
        assert_eq!(
            parse_owned(data::EVENT_JSON),
            parse_borrowed(data::EVENT_JSON)
        );
        let text = data::text();
        assert_eq!(count_words_std(&text), count_words_fx(&text));
    }
}
