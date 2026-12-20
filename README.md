# Learning Rust (for Go developers)

A Rust tutorial written for Go programmers who want to use Rust for backend work.
Every concept is compared to the Go code you already know.

- **[TUTORIAL.md](TUTORIAL.md)**: the full tutorial, from setup and ownership to async Tokio and a production-style web API.
- **[users_api/](users_api/)**: the capstone project from section 13, a CRUD REST API built with Axum, SQLx and Postgres, including the performance tuning from section 14.
- **[perf_examples/](perf_examples/)**: before-and-after examples from section 14, with criterion benchmarks (`cargo bench`) and dhat allocation counts (`cargo run --release --example alloc_counts`).

## Contents

0. How to use this tutorial
1. Setup and tooling
2. Basics: variables, types, functions, control flow
3. Ownership and borrowing
4. Structs, methods, enums and pattern matching
5. Error handling: `Result` and the `?` operator
6. Traits and generics
7. Collections, strings, iterators and closures
8. Modules, crates, workspaces and testing
9. Lifetimes explained simply
10. Smart pointers: `Box`, `Rc`, `Arc`, `RefCell`, `Mutex`
11. Concurrency with threads and channels
12. Async Rust with Tokio
13. Capstone: a REST API with Axum, SQLx and Postgres
14. High performance and low allocation
15. Go to Rust cheat sheet and next steps

## Run the capstone API

```bash
docker run -d --name pg -e POSTGRES_PASSWORD=pass -e POSTGRES_DB=users_api -p 5432:5432 postgres:16
cd users_api
DATABASE_URL=postgres://postgres:pass@localhost:5432/users_api cargo run
curl localhost:3000/health
```

Tested with Rust 1.97, Axum 0.8.9, Tokio 1.54 and SQLx 0.9.1.
