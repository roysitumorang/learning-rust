//! cargo bench                 # all groups
//! cargo bench -- cow          # only groups whose name contains "cow"
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use perf_examples::*;

fn benches(c: &mut Criterion) {
    let names = data::names(1_000);
    let mut g = c.benchmark_group("1_borrow_vs_clone");
    g.bench_function("before_clone", |b| {
        b.iter(|| total_len_owned(black_box(&names).clone()))
    });
    g.bench_function("after_borrow", |b| b.iter(|| total_len(black_box(&names))));
    g.finish();

    let mut g = c.benchmark_group("2_preallocate");
    g.bench_function("before_vec_new", |b| {
        b.iter(|| squares_grow(black_box(10_000)))
    });
    g.bench_function("after_with_capacity", |b| {
        b.iter(|| squares_prealloc(black_box(10_000)))
    });
    g.finish();

    let rows = data::rows(1_000);
    let mut g = c.benchmark_group("3_reuse_buffer");
    g.bench_function("before_new_string", |b| {
        b.iter(|| csv_lines_new(black_box(&rows)))
    });
    g.bench_function("after_clear_reuse", |b| {
        b.iter(|| csv_lines_reuse(black_box(&rows)))
    });
    g.finish();

    let mut g = c.benchmark_group("4_cow");
    g.bench_function("before_to_lowercase", |b| {
        b.iter(|| normalize_email_always(black_box("ana@example.com")).len())
    });
    g.bench_function("after_cow", |b| {
        b.iter(|| normalize_email(black_box("ana@example.com")).len())
    });
    g.finish();

    let ids = data::ids(1_000);
    let mut g = c.benchmark_group("5_write_vs_format");
    g.bench_function("before_format", |b| {
        b.iter(|| join_ids_format(black_box(&ids)))
    });
    g.bench_function("after_write", |b| {
        b.iter(|| join_ids_write(black_box(&ids)))
    });
    g.finish();

    let mut g = c.benchmark_group("6_smallvec");
    g.bench_function("before_vec", |b| {
        b.iter(|| parse_tags_vec(black_box(data::TAGS)).len())
    });
    g.bench_function("after_smallvec", |b| {
        b.iter(|| parse_tags_small(black_box(data::TAGS)).len())
    });
    g.finish();

    let nums = data::nums(10_000);
    let mut g = c.benchmark_group("7_iterators");
    g.bench_function("before_collect_each_step", |b| {
        b.iter(|| sum_even_squares_steps(black_box(&nums)))
    });
    g.bench_function("after_one_chain", |b| {
        b.iter(|| sum_even_squares(black_box(&nums)))
    });
    g.finish();

    let mut g = c.benchmark_group("8_serde_borrow");
    g.bench_function("before_owned_strings", |b| {
        b.iter(|| parse_owned(black_box(data::EVENT_JSON)))
    });
    g.bench_function("after_borrowed_str", |b| {
        b.iter(|| parse_borrowed(black_box(data::EVENT_JSON)))
    });
    g.finish();

    let text = data::text();
    let mut g = c.benchmark_group("9_hasher");
    g.bench_function("before_siphash", |b| {
        b.iter(|| count_words_std(black_box(&text)))
    });
    g.bench_function("after_fxhash", |b| {
        b.iter(|| count_words_fx(black_box(&text)))
    });
    g.finish();
}

criterion_group!(perf, benches);
criterion_main!(perf);
