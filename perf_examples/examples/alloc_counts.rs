//! Counts heap allocations for each before/after pair with dhat,
//! the Rust cousin of `go test -benchmem` (allocs/op).
//!
//!   cargo run --release --example alloc_counts
use std::hint::black_box;

use perf_examples::*;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

/// Runs `f` once and returns (allocations, bytes allocated).
fn count<R>(f: impl FnOnce() -> R) -> (u64, u64) {
    let before = dhat::HeapStats::get();
    black_box(f());
    let after = dhat::HeapStats::get();
    (
        after.total_blocks - before.total_blocks,
        after.total_bytes - before.total_bytes,
    )
}

fn row(name: &str, before: (u64, u64), after: (u64, u64)) {
    println!(
        "| {name} | {} allocs, {} B | {} allocs, {} B |",
        before.0, before.1, after.0, after.1
    );
}

fn main() {
    // testing() mode keeps stats in memory and writes no dhat-heap.json
    let _profiler = dhat::Profiler::builder().testing().build();

    let names = data::names(1_000);
    let rows = data::rows(1_000);
    let ids = data::ids(1_000);
    let nums = data::nums(10_000);
    let text = data::text();

    println!("| Example | Before | After |");
    println!("| --- | --- | --- |");
    row(
        "1. borrow vs clone (1,000 names)",
        count(|| total_len_owned(names.clone())),
        count(|| total_len(&names)),
    );
    row(
        "2. with_capacity (10,000 pushes)",
        count(|| squares_grow(10_000)),
        count(|| squares_prealloc(10_000)),
    );
    row(
        "3. reuse buffer (1,000 lines)",
        count(|| csv_lines_new(&rows)),
        count(|| csv_lines_reuse(&rows)),
    );
    row(
        "4. Cow (already-normal email)",
        count(|| normalize_email_always("ana@example.com")),
        count(|| normalize_email("ana@example.com")),
    );
    row(
        "5. write! vs format! (1,000 ids)",
        count(|| join_ids_format(&ids)),
        count(|| join_ids_write(&ids)),
    );
    row(
        "6. SmallVec (3 tags)",
        count(|| parse_tags_vec(data::TAGS)),
        count(|| parse_tags_small(data::TAGS)),
    );
    row(
        "7. iterator chain (10,000 nums)",
        count(|| sum_even_squares_steps(&nums)),
        count(|| sum_even_squares(&nums)),
    );
    row(
        "8. serde borrow (1 event)",
        count(|| parse_owned(data::EVENT_JSON)),
        count(|| parse_borrowed(data::EVENT_JSON)),
    );
    row(
        "9. FxHashMap (12,000 words)",
        count(|| count_words_std(&text)),
        count(|| count_words_fx(&text)),
    );
}
