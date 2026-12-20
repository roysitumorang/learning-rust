# Rust for Go developers: basics to advanced

_Last updated: 2026-12-20_

## How to use this tutorial

You already know how to build backends in Go, so this tutorial skips “what is a variable” and focuses on what is different in Rust. Each section shows the Go code you would write, then the Rust version, then explains the gap. Sections 1 to 5 are the basics, 6 to 9 are intermediate, 10 to 12 are advanced, section 13 puts it all together as a REST API with Axum, SQLx and Postgres, and section 14 makes code fast and low-allocation, then tunes that API.

Type every example into a project and run it. Rust is learned by fighting the compiler a little, and its error messages are written to teach you.

### The mindset shift in one table

| Topic | Go | Rust |
| --- | --- | --- |
| Memory | Garbage collector frees memory for you | Ownership rules free memory at compile time, no GC |
| Nil | Any pointer, map, slice or interface can be nil | No null. A missing value is `Option<T>` |
| Errors | `if err != nil { return err }` | `Result<T, E>` plus the `?` operator |
| Polymorphism | Interfaces, satisfied implicitly | Traits, implemented explicitly |
| Data races | Caught at runtime with `-race` (if you run it) | Rejected by the compiler |
| Concurrency | Goroutines built into the runtime | OS threads in std, async tasks via a runtime such as Tokio |
| Mutability | Everything mutable by default | Everything immutable unless marked `mut` |
| Build speed | Very fast | Slower, you pay at compile time to avoid runtime bugs |

The single most important idea is section 3, ownership. If something later feels confusing, go back to it.

## 1. Setup and tooling

Install Rust with rustup, the official toolchain manager. It plays the role of downloading Go from go.dev plus managing versions. At the time of writing the latest stable release is [Rust 1.100](https://phoronix.com/news/Rust-1.100-Released), and new projects use the 2024 edition.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update          # upgrade to the newest stable
rustc --version
cargo --version
```

Cargo is your `go` command: build tool, package manager and test runner in one.

| Go | Rust (Cargo) |
| --- | --- |
| `go mod init myapp` | `cargo new myapp` |
| `go run .` | `cargo run` |
| `go build` | `cargo build` (debug) or `cargo build --release` |
| `go test ./...` | `cargo test` |
| `go vet` / staticcheck | `cargo clippy` |
| `gofmt` | `cargo fmt` |
| `go get github.com/x/y` | `cargo add y` |
| `go.mod` / `go.sum` | `Cargo.toml` / `Cargo.lock` |
| pkg.go.dev | [crates.io](https://crates.io) and [docs.rs](https://docs.rs) |
| gopls | rust-analyzer |

### Your first project

```bash
cargo new hello
cd hello
cargo run
```

Cargo creates this layout:

```text
hello/
├── Cargo.toml     # like go.mod: name, edition, dependencies
└── src/
    └── main.rs    # entry point, like main.go
```

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
```

```rust
fn main() {
    println!("Hello, world!");
}
```

`println!` ends in `!` because it is a macro, not a function. Macros generate code at compile time; you will meet `vec!`, `format!` and `println!` constantly.

Tip: install the rust-analyzer extension in VS Code or use RustRover. Inline type hints help a lot while learning.

## 2. Basics: variables, types, functions, control flow

### Variables are immutable by default

In Go every variable can be reassigned. In Rust you must opt in with `mut`, which makes it obvious which values change.

```go
// Go
name := "gopher"
count := 0
count++
```

```rust
// Rust
let name = "gopher";      // immutable
let mut count = 0;        // mutable
count += 1;               // there is no ++ in Rust

const MAX_USERS: u32 = 100; // compile-time constant, type required

// Shadowing: re-declare a name with a new value (even a new type)
let port = "8080";
let port: u16 = port.parse().unwrap();
```

Shadowing is common in Rust when you convert a value, so you don’t need names like `portStr` and `portInt`.

### Primitive types

| Go | Rust | Notes |
| --- | --- | --- |
| `int8` `int16` `int32` `int64` | `i8` `i16` `i32` `i64` | Rust also has `i128` |
| `uint8` ... `uint64` | `u8` ... `u64` |  |
| `int` / `uint` | `isize` / `usize` | `usize` is used for indexes and lengths |
| `float32` / `float64` | `f32` / `f64` |  |
| `bool` | `bool` |  |
| `rune` | `char` | 4-byte Unicode scalar |
| `string` | `String` (owned) and `&str` (borrowed view) | See section 7 |
| `[3]int` | `[i32; 3]` | Fixed-size array |
| `[]int` | `Vec<i32>` (owned) and `&[i32]` (slice) |  |
| `map[string]int` | `HashMap<String, i32>` | From `std::collections` |
| no tuples | `(i32, String)` | Tuples are first-class |

Rust never converts numbers implicitly, just like Go. Use `as` for casts: `let x = 5_i32 as i64;`. For conversions that can fail, use `i32::try_from(big_number)`, which returns a `Result`.

### Functions

```go
// Go
func add(a int, b int) int {
    return a + b
}

func divmod(a, b int) (int, int) {
    return a / b, a % b
}
```

```rust
// Rust
fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon: the last expression is the return value
}

fn divmod(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b) // return a tuple instead of multiple values
}

fn main() {
    let (q, r) = divmod(17, 5);
    println!("{} {} {q} {r}", add(1, 2), q * r);
}
```

The semicolon matters. `a + b` is an expression that produces a value. `a + b;` is a statement that produces nothing, written `()`. You can still use `return` for early exits.

### Everything is an expression

`if`, `match` and blocks all return values, so Rust has no ternary operator and needs none.

```rust
let code = 200;
let status = if code == 200 { "ok" } else { "error" };

let label = {
    let base = "user";
    format!("{base}-{}", 42) // the block's value
};
```

### Loops

Go has only `for`. Rust has `loop`, `while` and `for`.

```rust
// Like Go's for { } — loop forever; break can return a value
let mut tries = 0;
let result = loop {
    tries += 1;
    if tries == 3 {
        break tries * 10;
    }
};

// Like Go's for cond { }
while tries > 0 {
    tries -= 1;
}

// Like Go's for i := 0; i < 5; i++ { }
for i in 0..5 {          // 0,1,2,3,4  (use 0..=5 to include 5)
    println!("{i}");
}

// Like Go's for i, v := range items { }
let items = vec!["a", "b", "c"];
for (i, v) in items.iter().enumerate() {
    println!("{i}: {v}");
}
```

Labels work like Go: `'outer: for ... { break 'outer; }`.

### Printing and formatting

```rust
let user = "rs";
let age = 30;
println!("{user} is {age}");          // inline names, like fmt.Printf with %v
println!("{:?}", vec![1, 2, 3]);       // debug output, like %+v
println!("{:#?}", vec![1, 2, 3]);      // pretty debug output
println!("{:>8.2}", 3.14159);          // width 8, 2 decimals
let s = format!("id-{}", 42);          // like fmt.Sprintf
eprintln!("to stderr");                // like fmt.Fprintln(os.Stderr, ...)
```

## 3. Ownership and borrowing (the big new idea)

Ownership is how Rust frees memory without a garbage collector. In Go the GC tracks who still points at a value. In Rust the compiler tracks it, using three rules:

1. Every value has exactly one owner (a variable).
2. When the owner goes out of scope, the value is dropped (freed). This is like a `defer free()` that the compiler inserts for you.
3. Ownership can be moved to another variable, or borrowed temporarily through a reference.

### Moves

```go
// Go: both variables point at the same underlying data. Fine.
a := []int{1, 2, 3}
b := a
fmt.Println(a, b)
```

```rust
// Rust: assignment MOVES ownership of heap data.
let a = vec![1, 2, 3];
let b = a;            // ownership moves from a to b
// println!("{:?}", a); // compile error: value borrowed here after move
println!("{:?}", b);

// Want two independent copies? Clone explicitly (like copying a Go slice).
let c = b.clone();
println!("{:?} {:?}", b, c);
```

Small stack-only types (`i32`, `f64`, `bool`, `char`, and tuples of them) implement `Copy`, so assignment copies them and the original stays usable. `String`, `Vec` and most structs move.

Passing a value to a function also moves it:

```rust
fn consume(v: Vec<i32>) {
    println!("{}", v.len());
} // v is dropped (freed) here

fn main() {
    let data = vec![1, 2, 3];
    consume(data);
    // consume(data); // error: data was moved into the first call
}
```

### Borrowing with references

Most of the time you don’t want to give a value away, you just want to let a function look at it. That is a borrow, written `&`.

```rust
fn total(v: &Vec<i32>) -> i32 {   // borrows, does not take ownership
    v.iter().sum()
}

fn add_item(v: &mut Vec<i32>, x: i32) { // mutable borrow
    v.push(x);
}

fn main() {
    let mut data = vec![1, 2, 3];
    add_item(&mut data, 4);
    println!("{}", total(&data)); // data is still ours: prints 10
}
```

Think of `&T` as Go’s read-only pointer and `&mut T` as Go’s `*T` that you intend to modify. The difference is the borrowing rule, which the compiler enforces:

- You can have **many shared borrows** (`&T`) at the same time, **or**
- **exactly one mutable borrow** (`&mut T`), but never both at once.
- A reference can never outlive the value it points to (no dangling pointers).

This one rule is why Rust has no data races. Two goroutines writing the same map at once is a runtime panic in Go. In Rust it does not compile.

```rust
let mut names = vec![String::from("ana")];
let first = &names[0];          // shared borrow starts
// names.push(String::from("bo")); // error: cannot borrow as mutable
                                   // push may reallocate and leave `first` dangling
println!("{first}");            // shared borrow ends after last use
names.push(String::from("bo")); // now OK
```

That commented-out line is a real bug in Go too: appending to a slice can reallocate, and an old pointer into it silently refers to stale memory. Rust catches it.

### Choosing a parameter type

| You want to... | Parameter type | Go analogy |
| --- | --- | --- |
| Only read the value | `&T` (e.g. `&str`, `&[T]`) | pass a value or pointer, don’t modify |
| Modify the caller’s value | `&mut T` | pass `*T` and modify |
| Keep or store the value | `T` (take ownership) | store it in a struct |

Rule of thumb: start with `&T`. Move to `&mut T` when you must change it, and to `T` when you must keep it. If the borrow checker fights you while learning, a `.clone()` is an acceptable escape hatch; optimise later.

### Fixing common borrow-checker errors

- **“value used after move”**: pass `&value` instead of `value`, or `.clone()` it.
- **“cannot borrow as mutable because it is also borrowed as immutable”**: finish using the shared reference before mutating, or copy out the data you need first.
- **“borrowed value does not live long enough”**: you are returning a reference to a local variable. Return the owned value instead (`String` rather than `&str`).

## 4. Structs, methods, enums and pattern matching

### Structs and methods

```go
// Go
type User struct {
    ID     int64
    Email  string
    Active bool
}

func NewUser(id int64, email string) *User {
    return &User{ID: id, Email: email, Active: true}
}

func (u *User) Deactivate() { u.Active = false }
func (u User) Domain() string { return strings.Split(u.Email, "@")[1] }
```

```rust
// Rust
#[derive(Debug, Clone, PartialEq)] // auto-generate printing, cloning, ==
pub struct User {
    pub id: i64,
    pub email: String,
    pub active: bool,
}

impl User {
    // "Constructor" by convention. No receiver = associated function (like a static method).
    pub fn new(id: i64, email: impl Into<String>) -> Self {
        Self { id, email: email.into(), active: true }
    }

    pub fn deactivate(&mut self) {   // like a pointer receiver (u *User)
        self.active = false;
    }

    pub fn domain(&self) -> &str {   // read-only receiver
        self.email.split('@').nth(1).unwrap_or("")
    }
}

fn main() {
    let mut u = User::new(1, "rs@example.com");
    u.deactivate();
    println!("{:?} domain={}", u, u.domain());

    // Struct update syntax: copy the rest of the fields from another value
    let u2 = User { id: 2, ..u.clone() };
    println!("{}", u2 == u); // false
}
```

Differences to notice:

- Visibility is `pub`, not capitalisation. Fields are private by default.
- Methods live in an `impl` block, not beside the type.
- The receiver is explicit: `&self` (read), `&mut self` (modify), `self` (consume).
- Rust has no zero values. Every field must be set, or you derive `Default` and write `User { id: 1, ..Default::default() }`.
- `#[derive(...)]` generates common trait implementations, saving code you would write by hand in Go, such as `String()` methods and equality helpers.

### Enums are much more powerful than Go’s iota

A Rust enum is a type that is exactly one of several variants, and each variant can carry its own data. Go programmers usually fake this with an interface plus a type switch.

```go
// Go: emulating a sum type
type Event interface{ isEvent() }
type Login struct{ UserID int64 }
type Logout struct{ UserID int64 }
type Purchase struct{ UserID int64; Cents int }

switch e := ev.(type) {
case Login:    ...
case Purchase: ...
// forgot Logout? the compiler won't tell you
}
```

```rust
// Rust
#[derive(Debug)]
enum Event {
    Login { user_id: i64 },
    Logout { user_id: i64 },
    Purchase { user_id: i64, cents: u64 },
    Heartbeat,                 // no data
}

fn describe(e: &Event) -> String {
    match e {
        Event::Login { user_id } => format!("user {user_id} logged in"),
        Event::Logout { user_id } => format!("user {user_id} logged out"),
        Event::Purchase { user_id, cents } if *cents > 10_000 => {
            format!("BIG purchase by {user_id}")       // match guard
        }
        Event::Purchase { cents, .. } => format!("purchase {cents}c"),
        Event::Heartbeat => "ping".to_string(),
    }
}
```

`match` must be **exhaustive**. Add a new variant to `Event` and every `match` that doesn’t handle it becomes a compile error. That is a huge win when refactoring a backend.

Simple C-style enums also work: `enum Role { Admin, Editor, Viewer }`.

### Option instead of nil

Rust has no nil. A value that may be absent has type `Option<T>`, an enum defined as `Some(T)` or `None`. You cannot use the inner value without handling `None`, so nil-pointer panics disappear.

```rust
fn find_user(id: i64) -> Option<User> {
    if id == 1 { Some(User::new(1, "a@b.com")) } else { None }
}

fn main() {
    // 1. match
    match find_user(1) {
        Some(u) => println!("found {}", u.email),
        None => println!("not found"),
    }

    // 2. if let: when you only care about one case
    if let Some(u) = find_user(2) {
        println!("{}", u.email);
    }

    // 3. let-else: early return, like Go's guard clause
    let Some(u) = find_user(1) else {
        println!("no user");
        return;
    };

    // 4. combinators
    let email = find_user(3).map(|u| u.email).unwrap_or_default();
    println!("{} {}", u.id, email);
}
```

`unwrap()` returns the value or panics on `None`. It is fine in tests and quick experiments, but avoid it in server code.

### More pattern matching

```rust
let n = 7;
let kind = match n {
    0 => "zero",
    1 | 2 | 3 => "small",
    4..=9 => "medium",
    _ => "large",           // _ is the catch-all, like default:
};

let point = (3, -2);
match point {
    (0, 0) => println!("origin"),
    (x, 0) => println!("on x axis at {x}"),
    (x, y) => println!("({x}, {y})"),
}

// Destructure a struct
let User { email, active, .. } = u;
```

## 5. Error handling: Result and the ? operator

Go returns errors as a second value and you check them with `if err != nil`. Rust returns `Result<T, E>`, an enum that is either `Ok(T)` or `Err(E)`. You can’t reach the `T` without dealing with the error, and the `?` operator does the “return early if error” step for you.

```go
// Go
func readPort(path string) (int, error) {
    data, err := os.ReadFile(path)
    if err != nil {
        return 0, fmt.Errorf("read config: %w", err)
    }
    port, err := strconv.Atoi(strings.TrimSpace(string(data)))
    if err != nil {
        return 0, fmt.Errorf("parse port: %w", err)
    }
    return port, nil
}
```

```rust
// Rust, standard library only
use std::fs;

fn read_port(path: &str) -> Result<u16, Box<dyn std::error::Error>> {
    let data = fs::read_to_string(path)?;   // ? = if err, return Err(err.into())
    let port = data.trim().parse::<u16>()?;
    Ok(port)
}

fn main() {
    match read_port("port.txt") {
        Ok(p) => println!("port {p}"),
        Err(e) => eprintln!("error: {e}"),
    }
}
```

`?` also works on `Option` inside a function that returns `Option`. `main` can return a `Result` too: `fn main() -> Result<(), Box<dyn std::error::Error>>`.

### Panics are not errors

`panic!` is Go’s `panic`: for bugs and impossible states, not for expected failures. `unwrap()` and `expect("msg")` panic on `Err` or `None`. Prefer `expect` with a message over `unwrap` when you are sure the value is there, because the message documents why.

### The two crates everyone uses: thiserror and anyhow

Real projects use two small crates that cover the common patterns:

- **[thiserror](https://docs.rs/thiserror)** for libraries and domain layers: define a typed error enum, like Go sentinel errors plus custom error types.
- **[anyhow](https://docs.rs/anyhow)** for applications: one catch-all error type with context, like `fmt.Errorf("...: %w", err)`.

```bash
cargo add thiserror anyhow
```

```rust
// Typed errors with thiserror (like var ErrNotFound = errors.New(...))
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepoError {
    #[error("user {0} not found")]
    NotFound(i64),
    #[error("email already taken: {0}")]
    Duplicate(String),
    #[error("io failure")]
    Io(#[from] std::io::Error), // #[from] lets ? convert io::Error automatically
}

fn get_user(id: i64) -> Result<String, RepoError> {
    if id != 1 {
        return Err(RepoError::NotFound(id));
    }
    Ok("ana".into())
}

// Callers match on the variant, like errors.Is / errors.As
fn handler(id: i64) {
    match get_user(id) {
        Ok(name) => println!("{name}"),
        Err(RepoError::NotFound(_)) => println!("404"),
        Err(e) => println!("500: {e}"),
    }
}
```

```rust
// Application code with anyhow: add context like %w wrapping
use anyhow::{Context, Result, bail};

fn load_config(path: &str) -> Result<u16> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("reading config {path}"))?;
    let port: u16 = raw.trim().parse().context("parsing port")?;
    if port < 1024 {
        bail!("port {port} is privileged"); // like return fmt.Errorf(...)
    }
    Ok(port)
}

fn main() -> Result<()> {
    let port = load_config("port.txt")?;
    println!("listening on {port}");
    Ok(())
}
```

If `port.txt` is missing, the error prints the chain: `reading config port.txt` then `Caused by: No such file or directory`.

| Go | Rust |
| --- | --- |
| `error` interface | `std::error::Error` trait |
| `return nil, err` | `return Err(e)` or `?` |
| `fmt.Errorf("x: %w", err)` | `.context("x")?` (anyhow) |
| `errors.New("not found")` sentinel | an enum variant (thiserror) |
| `errors.Is(err, ErrNotFound)` | `matches!(err, RepoError::NotFound(_))` |
| `errors.As(err, &target)` | `err.downcast_ref::<RepoError>()` (anyhow) |

## 6. Traits and generics

A trait is Rust’s interface. The main difference: Go interfaces are satisfied implicitly (if the methods match, it implements), while Rust traits are implemented explicitly with `impl Trait for Type`. Traits can also have default methods and can be implemented for types you don’t own, such as `i32` or `Vec<T>`.

```go
// Go
type Notifier interface {
    Notify(msg string) error
}

type Email struct{ To string }
func (e Email) Notify(msg string) error { fmt.Println("email", e.To, msg); return nil }

type Slack struct{ Channel string }
func (s Slack) Notify(msg string) error { fmt.Println("slack", s.Channel, msg); return nil }
```

```rust
// Rust
trait Notifier {
    fn notify(&self, msg: &str) -> Result<(), String>;

    // default method, implementors get it for free
    fn notify_all(&self, msgs: &[&str]) -> Result<(), String> {
        for m in msgs {
            self.notify(m)?;
        }
        Ok(())
    }
}

struct Email { to: String }
struct Slack { channel: String }

impl Notifier for Email {
    fn notify(&self, msg: &str) -> Result<(), String> {
        println!("email {} {msg}", self.to);
        Ok(())
    }
}

impl Notifier for Slack {
    fn notify(&self, msg: &str) -> Result<(), String> {
        println!("slack {} {msg}", self.channel);
        Ok(())
    }
}
```

### Two ways to use a trait: static vs dynamic dispatch

```rust
// 1. Generics (static dispatch): the compiler makes a copy per concrete type.
//    Zero runtime cost. Like Go generics with a constraint.
fn alert<N: Notifier>(n: &N, msg: &str) {
    n.notify(msg).ok();
}
// Shorthand for the same thing:
fn alert2(n: &impl Notifier, msg: &str) {
    n.notify(msg).ok();
}

// 2. Trait objects (dynamic dispatch): a vtable lookup at runtime.
//    This is what a Go interface value actually is.
fn alert_everyone(list: &[Box<dyn Notifier>], msg: &str) {
    for n in list {
        n.notify(msg).ok();
    }
}

fn main() {
    let e = Email { to: "a@b.com".into() };
    alert(&e, "hi");
    alert2(&e, "hi again");

    // A mixed list needs dyn, exactly like []Notifier in Go
    let all: Vec<Box<dyn Notifier>> = vec![
        Box::new(Email { to: "ops@x.com".into() }),
        Box::new(Slack { channel: "#alerts".into() }),
    ];
    alert_everyone(&all, "disk full");
}
```

Use generics by default. Use `dyn Trait` when you need a collection of different types, or to inject dependencies (for example a `Arc<dyn UserRepo>` in a web app, see section 13).

### Generic functions and structs

```go
// Go 1.18+
func Max[T cmp.Ordered](a, b T) T { if a > b { return a }; return b }

type Stack[T any] struct{ items []T }
```

```rust
fn max<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Self { Self { items: Vec::new() } }
    fn push(&mut self, item: T) { self.items.push(item); }
    fn pop(&mut self) -> Option<T> { self.items.pop() }
}

// Several bounds: use where for readability
fn print_all<T>(items: &[T])
where
    T: std::fmt::Display + Clone,
{
    for i in items {
        println!("{i}");
    }
}
```

### Standard traits you will meet every day

| Trait | What it gives you | Go equivalent |
| --- | --- | --- |
| `Debug` | `{:?}` printing (usually derived) | `%+v` |
| `Display` | `{}` printing, `.to_string()` | `String() string` (Stringer) |
| `Clone` / `Copy` | `.clone()` / implicit copy | copying a struct value |
| `PartialEq` / `Eq` | `==` | comparable structs |
| `PartialOrd` / `Ord` | `<`, `>`, sorting | `cmp.Ordered` |
| `Hash` | use as a `HashMap` key | comparable map keys |
| `Default` | `T::default()` | zero values |
| `From` / `Into` | type conversions | constructor functions |
| `Iterator` | `for x in ...`, `.map()`, `.filter()` | `range` over a custom type |
| `Send` / `Sync` | safe to move or share between threads | no equivalent (see section 11) |
| `serde::Serialize` / `Deserialize` | JSON and more | `json:"..."` struct tags |

Implementing `Display` by hand:

```rust
use std::fmt;

struct Money { cents: i64 }

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "${}.{:02}", self.cents / 100, self.cents % 100)
    }
}

fn main() {
    println!("{}", Money { cents: 1999 }); // $19.99
}
```

Implementing `From` lets `?` and `.into()` convert types for you:

```rust
struct UserId(i64); // a "newtype", like `type UserID int64` in Go

impl From<i64> for UserId {
    fn from(v: i64) -> Self { UserId(v) }
}

let id: UserId = 42.into();
```

## 7. Collections, strings, iterators and closures

### String vs &str

Go has one `string` type. Rust has two, and this confuses everyone at first:

- `String` is an owned, growable, heap-allocated UTF-8 buffer. Like a `[]byte` you own that is guaranteed to be UTF-8.
- `&str` is a borrowed view into some string data. String literals like `"hello"` are `&'static str`.

Take `&str` in parameters and return `String` when you create new text.

```rust
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    let owned: String = String::from("ana");
    let also_owned = "bo".to_string();
    println!("{}", greet(&owned));  // &String auto-converts to &str
    println!("{}", greet("literal"));

    let mut s = String::new();
    s.push_str("user");
    s += "-42";                     // like Go's s += "-42"
    let upper = s.to_uppercase();
    let parts: Vec<&str> = "a,b,c".split(',').collect(); // strings.Split
    let has = s.contains("42");     // strings.Contains
    let trimmed = "  hi  ".trim();  // strings.TrimSpace
    println!("{also_owned} {upper} {parts:?} {has} {trimmed}");

    // Indexing by byte position is not allowed (s[0]); iterate chars instead
    for c in "héllo".chars() {
        print!("{c} ");
    }
}
```

The same owned/borrowed split exists for other types: `Vec<T>` and `&[T]`, `PathBuf` and `&Path`.

### Vec and HashMap

```rust
use std::collections::HashMap;

fn main() {
    // Vec<T> is Go's slice
    let mut nums = vec![3, 1, 2];
    nums.push(4);                 // append
    nums.sort();
    let first = nums[0];          // panics if out of range, like Go
    let maybe = nums.get(10);     // Option<&i32>, no panic
    let sub = &nums[1..3];        // slice, like nums[1:3]
    println!("{first} {maybe:?} {sub:?} len={}", nums.len());

    // HashMap<K, V> is Go's map
    let mut stock: HashMap<String, u32> = HashMap::new();
    stock.insert("apple".into(), 3);

    // v, ok := m["apple"]
    if let Some(qty) = stock.get("apple") {
        println!("apple: {qty}");
    }

    // Word counting: the entry API replaces "if !ok { m[k] = 0 }"
    let text = "go rust go rust rust";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    println!("{counts:?}");

    stock.remove("apple");        // delete(m, "apple")
}
```

Other useful collections: `HashSet`, `BTreeMap` (sorted keys), `VecDeque` (queue).

### Closures

Closures are anonymous functions that capture variables, like Go’s `func(x int) int { ... }` literals.

```rust
let factor = 3;
let times = |x: i32| x * factor;      // captures factor by reference
println!("{}", times(5));             // 15

let mut hits = 0;
let mut record = || hits += 1;         // captures hits mutably
record();
record();
println!("{hits}");                   // 2

// move forces the closure to take ownership. Needed for threads and async tasks.
let name = String::from("worker");
let job = move || println!("{name} running");
job();
```

### Iterators: Rust’s superpower

In Go you write `for` loops for everything. In Rust you often chain iterator adapters instead. They are lazy and compile down to the same speed as a hand-written loop.

```go
// Go: sum of squares of even numbers
total := 0
for _, n := range nums {
    if n%2 == 0 {
        total += n * n
    }
}
```

```rust
let nums = vec![1, 2, 3, 4, 5, 6];
let total: i32 = nums.iter()
    .filter(|n| *n % 2 == 0)
    .map(|n| n * n)
    .sum();
println!("{total}"); // 56
```

A more backend-like example:

```rust
#[derive(Debug, Clone)]
struct Order { customer: String, cents: u64, paid: bool }

fn main() {
    let orders = vec![
        Order { customer: "ana".into(), cents: 1200, paid: true },
        Order { customer: "bo".into(), cents: 500, paid: false },
        Order { customer: "ana".into(), cents: 800, paid: true },
    ];

    // Revenue from paid orders
    let revenue: u64 = orders.iter().filter(|o| o.paid).map(|o| o.cents).sum();

    // Unique customer names, sorted
    let mut customers: Vec<&str> = orders.iter().map(|o| o.customer.as_str()).collect();
    customers.sort();
    customers.dedup();

    // Any / all / find / position
    let any_unpaid = orders.iter().any(|o| !o.paid);
    let big = orders.iter().find(|o| o.cents > 1000);

    // Group into a HashMap: customer -> total
    use std::collections::HashMap;
    let mut per_customer: HashMap<&str, u64> = HashMap::new();
    for o in &orders {
        *per_customer.entry(&o.customer).or_default() += o.cents;
    }

    println!("{revenue} {customers:?} {any_unpaid} {big:?} {per_customer:?}");
}
```

| Method | What it does |
| --- | --- |
| `.iter()` / `.iter_mut()` / `.into_iter()` | iterate by `&T` / `&mut T` / owned `T` |
| `.map(f)` / `.filter(f)` | transform / keep matching |
| `.filter_map(f)` | map and drop `None`s in one step |
| `.enumerate()` | add an index, like `for i, v := range` |
| `.zip(other)` | pair two iterators |
| `.take(n)` / `.skip(n)` | limit / offset |
| `.sum()` / `.count()` / `.min()` / `.max()` | reduce |
| `.fold(init, f)` | general reduce |
| `.collect::<Vec<_>>()` | build a collection (also `HashMap`, `String`, `Result<Vec<_>, E>`) |

A neat trick: collecting an iterator of `Result`s into `Result<Vec<T>, E>` stops at the first error. `let ids: Result<Vec<i64>, _> = strs.iter().map(|s| s.parse()).collect();`

## 8. Modules, crates, workspaces and testing

### Vocabulary

| Go | Rust |
| --- | --- |
| module (`go.mod`) | package (`Cargo.toml`) |
| package (a directory) | module (`mod`, a file or directory) |
| a dependency module | a crate |
| `internal/` | `pub(crate)` visibility |
| `cmd/server/main.go` | `src/main.rs` or `src/bin/server.rs` |
| multi-module repo / `go.work` | Cargo workspace |

A crate is the unit of compilation: either a binary (`src/main.rs`) or a library (`src/lib.rs`). A package can contain both.

### Modules map to files, but you declare them

In Go every file in a directory is automatically part of the package. In Rust you declare each module with `mod`, and the compiler finds the file.

```text
src/
├── main.rs
├── config.rs          // mod config;
└── db/
    ├── mod.rs         // mod db;  (or src/db.rs next to the db/ folder)
    └── users.rs       // declared inside db/mod.rs as: pub mod users;
```

```rust
// src/main.rs
mod config;
mod db;

use db::users::find_user;           // like an import
use std::collections::{HashMap, HashSet};

fn main() {
    let cfg = config::load();
    println!("{:?}", find_user(1));
    let _ = (cfg, HashMap::<i32, i32>::new(), HashSet::<i32>::new());
}
```

```rust
// src/config.rs
#[derive(Debug)]
pub struct Config { pub port: u16 }

pub fn load() -> Config { Config { port: 8080 } }
```

```rust
// src/db/mod.rs
pub mod users;

// src/db/users.rs
pub fn find_user(id: i64) -> Option<String> {
    (id == 1).then(|| "ana".to_string())
}
```

Paths: `crate::db::users` is absolute from the crate root, `super::` is the parent module, `self::` is the current one. Visibility levels: private (default), `pub(crate)` (visible in this crate only, like Go’s `internal`) and `pub`.

### Workspaces for bigger backends

A workspace lets several crates share one `Cargo.lock` and `target/` folder, like `go.work`.

```toml
# Cargo.toml at the repo root
[workspace]
resolver = "3"
members = ["api", "domain", "worker"]

[workspace.dependencies]
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
```

Member crates then write `tokio = { workspace = true }`. Splitting domain logic into its own crate also speeds up incremental builds.

### Testing

Unit tests live in the same file as the code, inside a `tests` module that only compiles under `cargo test`. This is like `user_test.go`, but in the same file, and it can test private functions.

```rust
pub fn slugify(s: &str) -> String {
    s.trim().to_lowercase().replace(' ', "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("  Hello World "), "hello-world");
    }

    #[test]
    fn table_driven() {
        // Go-style table test
        let cases = [
            ("Rust", "rust"),
            ("Go Lang", "go-lang"),
            ("", ""),
        ];
        for (input, want) in cases {
            assert_eq!(slugify(input), want, "input: {input:?}");
        }
    }

    #[test]
    #[should_panic(expected = "boom")]
    fn panics() {
        panic!("boom");
    }

    #[test]
    fn returns_result() -> Result<(), String> {
        let n: i32 = "5".parse().map_err(|_| "bad".to_string())?;
        assert!(n > 0);
        Ok(())
    }
}
```

- `cargo test` runs everything; `cargo test slugify` filters by name (like `go test -run`).
- Integration tests go in a top-level `tests/` folder and can only use your crate’s public API.
- Doc comments (`///`) with code blocks are compiled and run as tests too.
- For async tests use `#[tokio::test]` (section 12).
- Useful crates: `rstest` (fixtures, parametrised tests), `mockall` (mocks), `insta` (snapshots), `criterion` (benchmarks, like `go test -bench`).

## 9. Lifetimes explained simply

A lifetime is the compiler’s name for “how long this reference stays valid”. You almost never write them, because the compiler infers them. You only annotate when a function returns a reference and the compiler can’t tell which input it came from.

```rust
// Error: missing lifetime specifier. Does the result borrow from a or from b?
// fn longest(a: &str, b: &str) -> &str { ... }

// Fix: say "the result lives as long as both inputs"
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let x = String::from("gopher");
    let result;
    {
        let y = String::from("crab");
        result = longest(&x, &y);
        println!("{result}");   // OK: y still alive here
    }
    // println!("{result}");    // error: y was dropped, result might point to it
}
```

`'a` doesn’t change how long anything lives. It is a label that lets the compiler check your promise. In Go, the escape analysis quietly moves `y` to the heap and the GC keeps it alive. In Rust you get a compile error instead of a hidden allocation.

### Structs that hold references

A struct that stores a reference needs a lifetime parameter, because the struct must not outlive the data it borrows.

```rust
struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn next_word(&mut self) -> Option<&'a str> {
        let rest = &self.input[self.pos..];
        let rest = rest.trim_start();
        if rest.is_empty() { return None; }
        let start = self.input.len() - rest.len();
        let end = rest.find(' ').map(|i| start + i).unwrap_or(self.input.len());
        self.pos = end;
        Some(&self.input[start..end])
    }
}

fn main() {
    let text = String::from("GET /users HTTP/1.1");
    let mut p = Parser { input: &text, pos: 0 };
    while let Some(w) = p.next_word() {
        println!("{w}");
    }
}
```

### Practical advice for backend code

- **Prefer owned fields in structs** (`String`, `Vec<T>`) over references. Request DTOs, DB rows and config structs should own their data. You will rarely need `'a` in application code.
- `'static` means “valid for the whole program”: string literals, or owned data with no borrows inside. Thread spawns and Tokio tasks require `'static` data, which is why you `move` owned values (or `Arc`s) into them.
- If you are stuck adding lifetimes everywhere, that’s usually a sign to own the data or use `Arc`.

The elision rules the compiler uses, so you know when you can skip annotations:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one input reference, the output gets its lifetime.
3. If there is `&self` or `&mut self`, the output gets `self`’s lifetime.

## 10. Smart pointers: Box, Rc, Arc, RefCell, Mutex

Single ownership covers most code. Smart pointers handle the cases where you need heap allocation, shared ownership or mutation through a shared reference.

| Type | Use it when | Thread-safe | Go mental model |
| --- | --- | --- | --- |
| `Box<T>` | you need a value on the heap: recursive types, `dyn Trait` | yes, if `T` is | a plain `*T` |
| `Rc<T>` | several owners in one thread (graphs, trees) | no | a pointer kept alive by the GC |
| `Arc<T>` | several owners across threads or tasks | yes | a pointer shared between goroutines |
| `RefCell<T>` | mutate inside an `Rc`, borrow rules checked at runtime | no | mutation without a lock |
| `Mutex<T>` / `RwLock<T>` | mutate shared data across threads | yes | `sync.Mutex` / `sync.RWMutex` |
| `AtomicU64` etc. | lock-free counters and flags | yes | `sync/atomic` |
| `OnceLock<T>` / `LazyLock<T>` | initialise a global once | yes | `sync.Once` |

### Box: heap allocation

```rust
// A recursive type needs a known size, so the child goes behind a pointer
#[derive(Debug)]
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    // (2 + 3) * 4
    let e = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(2)), Box::new(Expr::Num(3)))),
        Box::new(Expr::Num(4)),
    );
    println!("{}", eval(&e)); // 20
}
```

### Rc and RefCell: shared, mutable, single-threaded

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let cache = Rc::new(RefCell::new(Vec::<String>::new()));

    let a = Rc::clone(&cache);          // cheap: bumps a reference count
    let b = Rc::clone(&cache);

    a.borrow_mut().push("from a".into());
    b.borrow_mut().push("from b".into());

    println!("{:?} owners={}", cache.borrow(), Rc::strong_count(&cache)); // 3 owners
}
```

`RefCell` moves the borrow check to runtime: calling `borrow_mut()` twice at the same time panics. This pair is common in UI and graph code and uncommon in backends.

### Arc and Mutex: shared, mutable, multi-threaded

This is the pattern you’ll use most in servers: shared state such as an in-memory cache or a counter.

```go
// Go
type Counter struct {
    mu sync.Mutex
    n  map[string]int
}
```

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counts = Arc::new(Mutex::new(HashMap::<String, u32>::new()));
    let mut handles = vec![];

    for i in 0..4 {
        let counts = Arc::clone(&counts);   // each thread gets its own Arc handle
        handles.push(thread::spawn(move || {
            let mut map = counts.lock().unwrap(); // lock; unlocks when `map` is dropped
            *map.entry(format!("worker-{}", i % 2)).or_insert(0) += 1;
        }));
    }
    for h in handles {
        h.join().unwrap();                   // like wg.Wait()
    }
    println!("{:?}", counts.lock().unwrap());
}
```

Two big differences from Go’s `sync.Mutex`:

1. The mutex **owns** the data. You can’t touch the map without locking, so “forgot to lock” bugs are impossible.
2. Unlocking is automatic when the guard goes out of scope (RAII). No `defer mu.Unlock()` needed. To unlock early, end the scope or call `drop(guard)`.

### Drop: Rust’s destructor

Any type can run code when it goes out of scope by implementing `Drop`. This is how files close, locks release and DB connections return to the pool, with no `defer` needed.

```rust
struct Timer(&'static str, std::time::Instant);

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{} took {:?}", self.0, self.1.elapsed());
    }
}

fn handler() {
    let _t = Timer("handler", std::time::Instant::now());
    // ... work ...
} // prints "handler took ..." here, like defer
```

## 11. Concurrency with threads and channels

The standard library gives you OS threads and channels. They are heavier than goroutines (each thread has its own stack of about 2 MB), so for thousands of concurrent connections you use async (section 12). Threads are still the right tool for CPU-bound work.

### Send and Sync: how Rust prevents data races

Two marker traits, which the compiler implements automatically:

- `Send`: a value can be **moved** to another thread. Most types are `Send`. `Rc` is not, because its counter isn’t atomic.
- `Sync`: a value can be **shared** (`&T`) between threads. `Mutex<T>` is `Sync`; `RefCell<T>` is not.

If you try to send an `Rc` to another thread, the program won’t compile. Go’s equivalent bug compiles and is found later, if ever, by `go test -race`.

### Spawning threads

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3];

    // move transfers ownership of `data` into the thread
    let handle = thread::spawn(move || {
        let sum: i32 = data.iter().sum();
        sum                              // threads can return values
    });

    let sum = handle.join().unwrap();    // wait, like <-done
    println!("sum = {sum}");

    // Scoped threads can BORROW local data, because they are guaranteed
    // to finish before the scope ends. Like a WaitGroup with no Arc needed.
    let words = vec!["go", "rust", "zig"];
    thread::scope(|s| {
        for w in &words {
            s.spawn(move || println!("{w} has {} letters", w.len()));
        }
    }); // all scoped threads joined here
}
```

### Channels

`std::sync::mpsc` is “multi-producer, single-consumer”, like a Go channel with many senders and one reader.

```go
// Go
ch := make(chan string)
for i := 0; i < 3; i++ {
    go func(id int) { ch <- fmt.Sprintf("job %d done", id) }(i)
}
for i := 0; i < 3; i++ {
    fmt.Println(<-ch)
}
```

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<String>();   // unbounded
    // mpsc::sync_channel(10) gives a bounded channel, like make(chan T, 10)

    for id in 0..3 {
        let tx = tx.clone();                    // one sender per producer
        thread::spawn(move || {
            tx.send(format!("job {id} done")).unwrap();
        });
    }
    drop(tx); // close our copy, so the loop below ends when workers finish

    for msg in rx {                             // like for msg := range ch
        println!("{msg}");
    }
}
```

The channel closes automatically when every `Sender` is dropped, so there is no `close(ch)` and no “send on closed channel” panic.

### Worker pool for CPU-heavy work

For data parallelism, the [rayon](https://docs.rs/rayon) crate turns `.iter()` into `.par_iter()` and spreads work across all cores:

```rust
use rayon::prelude::*;

fn main() {
    let hashes: Vec<u64> = (0..1_000_000u64)
        .into_par_iter()
        .map(|n| n.wrapping_mul(2654435761) % 1000)
        .collect();
    println!("{}", hashes.len());
}
```

| Go | Rust (std) |
| --- | --- |
| `go f()` | `thread::spawn(move \|\| f())` |
| `sync.WaitGroup` | `handle.join()` or `thread::scope` |
| `make(chan T)` | `mpsc::channel()` |
| `make(chan T, n)` | `mpsc::sync_channel(n)` |
| `close(ch)` | drop every `Sender` |
| `sync.Mutex` | `Mutex<T>` |
| `sync/atomic` | `std::sync::atomic` |
| `select` | not in std; use `crossbeam-channel` or `tokio::select!` |

## 12. Async Rust with Tokio (Rust’s goroutines)

Go hides concurrency inside the runtime: every function can block, and the scheduler parks the goroutine. Rust makes it explicit. A function marked `async` returns a `Future`, which does nothing until it is `.await`ed, and a runtime library drives those futures. [Tokio](https://tokio.rs) is the standard runtime for backends; Axum, SQLx, reqwest and tonic all build on it.

| Go | Tokio |
| --- | --- |
| goroutine `go f()` | `tokio::spawn(async move { f().await })` |
| Go runtime scheduler | `#[tokio::main]` multi-threaded runtime |
| blocking call inside goroutine | `.await` on an async call |
| `chan T` (buffered) | `tokio::sync::mpsc::channel(n)` |
| one-shot result channel | `tokio::sync::oneshot` |
| broadcast / fan-out | `tokio::sync::broadcast` |
| `select { }` | `tokio::select! { }` |
| `time.Sleep` | `tokio::time::sleep(...).await` |
| `context.WithTimeout` | `tokio::time::timeout(dur, fut).await` |
| `ctx.Done()` cancellation | drop the future, or `CancellationToken` from `tokio-util` |
| `errgroup.Group` | `tokio::task::JoinSet` |
| `sync.Mutex` in async code | `tokio::sync::Mutex` (only if held across `.await`) |

```bash
cargo add tokio --features full
```

### Your first async program

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn fetch_user(id: u64) -> String {
    sleep(Duration::from_millis(100)).await; // pretend I/O
    format!("user-{id}")
}

#[tokio::main]
async fn main() {
    // Sequential: ~300 ms
    for id in 1..=3 {
        println!("{}", fetch_user(id).await);
    }

    // Concurrent: ~100 ms, like launching 3 goroutines
    let (a, b, c) = tokio::join!(fetch_user(1), fetch_user(2), fetch_user(3));
    println!("{a} {b} {c}");

    // Spawn background tasks, like go func() { ... }()
    let mut handles = Vec::new();
    for id in 10..13 {
        handles.push(tokio::spawn(async move { fetch_user(id).await }));
    }
    for h in handles {
        println!("{}", h.await.unwrap()); // JoinHandle returns Result
    }
}
```

The key mental shift: **calling an async fn does not start it**. `let f = fetch_user(1);` creates a paused future; `f.await` runs it. `tokio::spawn` is what actually puts it on the scheduler like `go`.

### Channels and a worker pool

```rust
use tokio::sync::mpsc;

#[derive(Debug)]
struct Job { id: u32 }

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<Job>(100); // buffered, like make(chan Job, 100)

    // Consumer task
    let worker = tokio::spawn(async move {
        while let Some(job) = rx.recv().await {   // like for job := range ch
            println!("processing {:?}", job);
        }
        println!("channel closed, worker exiting");
    });

    for id in 0..5 {
        tx.send(Job { id }).await.unwrap();       // waits if the buffer is full
    }
    drop(tx);                                     // close the channel
    worker.await.unwrap();
}
```

### select!, timeouts and graceful shutdown

```rust
use std::time::Duration;
use tokio::time::{interval, sleep, timeout};

async fn slow_query() -> u32 {
    sleep(Duration::from_secs(5)).await;
    42
}

#[tokio::main]
async fn main() {
    // Like ctx, cancel := context.WithTimeout(ctx, time.Second)
    match timeout(Duration::from_secs(1), slow_query()).await {
        Ok(v) => println!("got {v}"),
        Err(_) => println!("query timed out"),  // slow_query is cancelled (dropped)
    }

    // Like select { case <-ticker.C: ... case <-sigint: ... }
    let mut tick = interval(Duration::from_millis(500));
    loop {
        tokio::select! {
            _ = tick.tick() => println!("tick"),
            _ = tokio::signal::ctrl_c() => {
                println!("shutting down");
                break;
            }
        }
    }
}
```

### JoinSet: run N tasks, collect results (like errgroup)

```rust
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();
    for url in ["a.com", "b.com", "c.com"] {
        set.spawn(async move {
            // reqwest::get(url).await ... in real code
            format!("fetched {url}")
        });
    }
    while let Some(res) = set.join_next().await {
        println!("{}", res.unwrap());
    }
}
```

### Async rules that bite Go developers

1. **Never block the runtime.** `std::thread::sleep`, heavy CPU loops or blocking file/DB drivers freeze a worker thread and every task on it. Use async versions, or wrap blocking code in `tokio::task::spawn_blocking(|| ...)`. Go’s scheduler handles this for you; Tokio does not.
2. **Spawned tasks need `'static + Send` data.** Move owned values or `Arc` clones into `async move` blocks, just like threads.
3. **Don’t hold a `std::sync::MutexGuard` across `.await`.** Lock, copy what you need, drop the guard, then await. If you truly must hold a lock across an await, use `tokio::sync::Mutex`.
4. **Cancellation is drop.** When a future is dropped (timeout, `select!` picked another branch, client disconnected), it stops at its current `.await` point. Design handlers so that stopping halfway is safe, using DB transactions for example.
5. **Async functions in traits** work natively since Rust 1.75 (`async fn` in a trait). For `dyn Trait` with async methods, the `async-trait` crate is still common.

### Async tests

```rust
#[tokio::test]
async fn fetch_returns_name() {
    assert_eq!(fetch_user(7).await, "user-7");
}
```

## 13. Capstone: a REST API with Axum, SQLx and Postgres

This section builds a complete users CRUD API: routing, JSON, validation, typed errors mapped to HTTP status codes, a Postgres pool, migrations, structured logging and graceful shutdown. I compiled it with Axum 0.8.9, Tokio 1.54, SQLx 0.9.1 and Rust 1.97, then ran every endpoint against Postgres 16.

| Go stack | Rust stack |
| --- | --- |
| `net/http` + chi / gin / echo | [Axum](https://docs.rs/axum) (on Tokio + hyper) |
| `database/sql` + pgx / sqlx | [SQLx](https://docs.rs/sqlx) |
| `encoding/json` + struct tags | [serde](https://serde.rs) + `serde_json` |
| golang-migrate | `sqlx::migrate!` / `sqlx-cli` |
| slog / zap | `tracing` + `tracing-subscriber` |
| custom error types | `thiserror` (domain) + `anyhow` (main) |

### Project setup

```bash
cargo new users_api && cd users_api
cargo add axum
cargo add tokio --features full
cargo add serde --features derive
cargo add serde_json thiserror anyhow tracing
cargo add tracing-subscriber --features env-filter
cargo add sqlx --features runtime-tokio,postgres,tls-rustls,chrono,migrate
cargo add chrono --features serde

# Postgres for local development
docker run -d --name pg -e POSTGRES_PASSWORD=pass -e POSTGRES_DB=users_api -p 5432:5432 postgres:16
export DATABASE_URL=postgres://postgres:pass@localhost:5432/users_api
```

```text
users_api/
├── Cargo.toml
├── migrations/
│   └── 20261220000000_create_users.sql
└── src/
    ├── main.rs     # startup: config, pool, router, server
    ├── error.rs    # AppError -> HTTP response
    └── users.rs    # models + handlers
```

### migrations/20261220000000\_create\_users.sql

```sql
CREATE TABLE users (
    id         BIGSERIAL PRIMARY KEY,
    name       TEXT        NOT NULL,
    email      TEXT        NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### src/main.rs

`AppState` is the equivalent of the struct you'd hang your handlers on in Go (`type Server struct { db *sql.DB }`). Axum clones it into each request, which is cheap because `PgPool` is an `Arc` inside.

```rust
mod error;
mod users;

use std::time::Duration;

use axum::{Router, routing::get};
use sqlx::postgres::PgPoolOptions;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

// Shared state handed to every handler. Clone is cheap: PgPool is an Arc inside.
#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Structured logging, like slog / zap. Control with RUST_LOG=debug
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL")?;
    let db = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&database_url)
        .await?;

    // Run SQL files from ./migrations at startup (embedded at compile time)
    sqlx::migrate!().run(&db).await?;

    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(users::router())
        .with_state(state);

    let listener = TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

// Finish in-flight requests on Ctrl+C, like http.Server.Shutdown in Go
async fn shutdown_signal() {
    tokio::signal::ctrl_c().await.expect("install Ctrl+C handler");
    tracing::info!("shutting down");
}
```

### src/error.rs

In Go you would write `http.Error(w, msg, 404)` in each handler. In Axum, handlers return `Result<T, AppError>`, and implementing `IntoResponse` for `AppError` maps every error to a status code in one place. Thanks to `#[from] sqlx::Error`, the `?` operator works on every query.

```rust
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

// One error type for the whole API, like a custom error struct in Go
// that your middleware turns into an HTTP status.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("email already exists")]
    Conflict,
    #[error(transparent)]
    Database(#[from] sqlx::Error), // lets `?` convert sqlx errors
}

// Axum calls this to turn our error into an HTTP response.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::NotFound => StatusCode::NOT_FOUND,
            AppError::BadRequest(_) => StatusCode::BAD_REQUEST,
            AppError::Conflict => StatusCode::CONFLICT,
            AppError::Database(e) => {
                tracing::error!(error = %e, "database error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        let message = match &self {
            AppError::Database(_) => "internal error".to_string(), // don't leak details
            other => other.to_string(),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
```

### src/users.rs

Handlers are plain async functions. Their parameters are **extractors**: `State`, `Path`, `Query` and `Json` pull data out of the request, and if extraction fails (bad JSON, missing field) Axum returns a 4xx before your code runs. The return type can be anything that implements `IntoResponse`, including tuples like `(StatusCode, Json<User>)`.

```rust
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::AppState;
use crate::error::{AppError, AppResult};

// DB row + JSON response. FromRow maps columns to fields (like sqlx/scany in Go).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}

// Request bodies. Deserialize replaces `json:"name"` struct tags.
#[derive(Debug, Deserialize)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUser {
    pub name: Option<String>, // missing JSON field -> None
    pub email: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(list_users).post(create_user))
        .route(
            "/users/{id}",
            get(get_user).patch(update_user).delete(delete_user),
        )
}

// GET /users?limit=10&offset=0
async fn list_users(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Json<Vec<User>>> {
    let limit = params.limit.clamp(1, 100);
    let users = sqlx::query_as::<_, User>(
        "SELECT id, name, email, created_at FROM users ORDER BY id LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(params.offset.max(0))
    .fetch_all(&state.db)
    .await?;
    Ok(Json(users))
}

// GET /users/42
async fn get_user(State(state): State<AppState>, Path(id): Path<i64>) -> AppResult<Json<User>> {
    let user = find_user(&state.db, id).await?.ok_or(AppError::NotFound)?;
    Ok(Json(user))
}

// POST /users  {"name": "...", "email": "..."}
async fn create_user(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> AppResult<(StatusCode, Json<User>)> {
    validate(&input.name, &input.email)?;

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email) VALUES ($1, $2)
         RETURNING id, name, email, created_at",
    )
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .fetch_one(&state.db)
    .await
    .map_err(map_unique_violation)?;

    Ok((StatusCode::CREATED, Json(user)))
}

// PATCH /users/42  {"name": "new name"}
async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateUser>,
) -> AppResult<Json<User>> {
    let current = find_user(&state.db, id).await?.ok_or(AppError::NotFound)?;
    let name = input.name.unwrap_or(current.name);
    let email = input.email.unwrap_or(current.email);
    validate(&name, &email)?;

    let user = sqlx::query_as::<_, User>(
        "UPDATE users SET name = $1, email = $2 WHERE id = $3
         RETURNING id, name, email, created_at",
    )
    .bind(name)
    .bind(email)
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(map_unique_violation)?;

    Ok(Json(user))
}

// DELETE /users/42
async fn delete_user(State(state): State<AppState>, Path(id): Path<i64>) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn find_user(db: &PgPool, id: i64) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>("SELECT id, name, email, created_at FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(db) // Option<User> instead of sql.ErrNoRows
        .await
}

fn validate(name: &str, email: &str) -> AppResult<()> {
    if name.trim().is_empty() {
        return Err(AppError::BadRequest("name is required".into()));
    }
    if !email.contains('@') {
        return Err(AppError::BadRequest("email is invalid".into()));
    }
    Ok(())
}

// Postgres error 23505 = unique_violation
fn map_unique_violation(e: sqlx::Error) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => AppError::Conflict,
        _ => AppError::Database(e),
    }
}
```

### Try it

```bash
cargo run

curl -X POST localhost:3000/users -H 'content-type: application/json' \
  -d '{"name":"Ana","email":"Ana@Example.com"}'
# 201 {"id":1,"name":"Ana","email":"ana@example.com","created_at":"2026-12-20T09:00:05.605434Z"}

curl -X POST localhost:3000/users -H 'content-type: application/json' \
  -d '{"name":"Ana2","email":"ana@example.com"}'
# 409 {"error":"email already exists"}

curl localhost:3000/users/1                       # 200
curl -X PATCH localhost:3000/users/1 -H 'content-type: application/json' -d '{"name":"Ana Maria"}'  # 200
curl 'localhost:3000/users?limit=5'               # 200, a JSON array
curl -X DELETE localhost:3000/users/1             # 204
curl localhost:3000/users/1                       # 404 {"error":"not found"}
```

### Where to take it next

- **Compile-time checked SQL.** Replace `sqlx::query_as::<_, User>("...")` with the `sqlx::query_as!(User, "...", id)` macro. It connects to `DATABASE_URL` while compiling and fails the build if a column name or type is wrong. Run `cargo sqlx prepare` so CI can build offline.
- **Middleware.** Add [tower-http](https://docs.rs/tower-http) for `TraceLayer` (request logs), `CorsLayer`, `TimeoutLayer` and `CompressionLayer`, applied with `.layer(...)` like Go middleware chains.
- **Testability.** Put DB access behind a trait (`trait UserRepo`), store `Arc<dyn UserRepo>` in `AppState`, and use an in-memory fake in tests. Or use `#[sqlx::test]`, which creates a fresh test database per test.
- **Config.** Load settings with `dotenvy` plus `envy`, or the `config` crate, into a typed struct.
- **Auth.** `jsonwebtoken` for JWTs, `argon2` for password hashing, and a custom extractor (`impl FromRequestParts`) that turns a bearer token into a `CurrentUser` argument.
- **Performance.** Section 14 profiles this API and tunes it to about 65% more throughput on the list and update endpoints. The [`users_api/`](users_api/) folder in the repo contains that tuned version, so it differs slightly from the listings above.
- **Release build.** `cargo build --release` produces a single binary, like `go build`. A multi-stage Dockerfile that builds with `rust:1-slim` and runs on `debian:bookworm-slim` or distroless keeps images small.

## 14. High performance and low allocation

Rust is fast by default, but “fast by default” still allows slow code. In Go the garbage collector hides the cost of allocating until your p99 shows GC pauses. Rust has no GC, so an allocation costs exactly one call to the allocator plus one free, no more. That is cheap, but in a hot loop or a busy handler it adds up, and it is usually the first thing to fix.

This chapter shows twelve habits. Each one has a before and after version, a [criterion](https://docs.rs/criterion) benchmark, and an allocation count from [dhat](https://docs.rs/dhat). All of the code is in [`perf_examples/`](perf_examples/). At the end we apply the same ideas to the section 13 API and measure the result.

```bash
cd perf_examples
cargo bench                                   # criterion, like `go test -bench .`
cargo run --release --example alloc_counts    # dhat, like `go test -benchmem`
```

### The results first

Measured on a 4-core cloud VM with Rust 1.97. Your numbers will differ; the ratios are what matter.

| Habit | Before | After | Allocations before → after |
| --- | --- | --- | --- |
| 1. Borrow instead of clone (1,000 names) | 20.5 µs | 0.25 µs | 1,001 → 0 |
| 2. `Vec::with_capacity` (10,000 pushes) | 6.2 µs | 5.8 µs | 13 → 1 |
| 3. Reuse a buffer (1,000 lines) | 41.2 µs | 18.3 µs | 2,000 → 1 |
| 4. `Cow` (email already normalized) | 17.9 ns | 10.9 ns | 1 → 0 |
| 5. `write!` instead of `format!` (1,000 ids) | 25.4 µs | 11.4 µs | 1,011 → 1 |
| 6. `SmallVec` (3 tags) | 43.0 ns | 36.3 ns | 1 → 0 |
| 7. One iterator chain (10,000 numbers) | 5.5 µs | 4.0 µs | 13 → 0 |
| 8. `serde` borrowing (1 event) | 89.0 ns | 54.9 ns | 3 → 0 |
| 9. `FxHashMap` (12,000 words) | 221.6 µs | 136.8 µs | 11 → 11 |

Two lessons hide in this table. First, removing allocations from a loop (1, 3, 5) gives the biggest wins. Second, some fixes are small (2, 6, 7). Do them in hot paths, not everywhere.

### 1. Borrow instead of cloning

This is section 3 again, now with a price tag. A function that takes `Vec<String>` forces every caller who still needs the data to `.clone()` it, and cloning a `Vec<String>` allocates once for the Vec plus once per string.

```rust
// Before: the caller must give up `names` or clone all of it
pub fn total_len_owned(names: Vec<String>) -> usize {
    names.iter().map(|n| n.len()).sum()
}
let n = total_len_owned(names.clone()); // 1,001 allocations for 1,000 names

// After: borrow a slice
pub fn total_len(names: &[String]) -> usize {
    names.iter().map(|n| n.len()).sum()
}
let n = total_len(&names); // 0 allocations, 80x faster
```

Rule of thumb: take `&str`, `&[T]` and `&T` in arguments. Take `String` or `Vec<T>` only when the function stores the value, for example in a struct. In Go a slice header is always passed by value and shares its backing array, so this cost never shows up. In Rust `.clone()` really copies, so search your hot paths for it.

### 2. Preallocate

`Vec::new()` starts empty and doubles its capacity as you push, copying everything each time. If you know the size, say so.

| Go | Rust |
| --- | --- |
| `make([]T, 0, n)` | `Vec::with_capacity(n)` |
| `strings.Builder` + `Grow(n)` | `String::with_capacity(n)` |
| `make(map[K]V, n)` | `HashMap::with_capacity(n)` |

```rust
let mut v = Vec::with_capacity(n); // 1 allocation instead of 13 for n = 10,000
for i in 0..n as u64 {
    v.push(i * i);
}
```

`collect()` already preallocates when the iterator knows its length, such as `(0..n).map(f).collect()`, so you only need this for push loops.

### 3. Reuse buffers

Creating a new `String` or `Vec` for each item of a loop is the most common hidden cost. Create one outside the loop and `clear()` it. `clear()` sets the length to zero but keeps the capacity, so later iterations allocate nothing.

```rust
// Before: format! builds a new String every time (2,000 allocations)
for r in rows {
    let line = format!("{},{}\n", r.id, r.name);
    send(&line);
}

// After: 1 allocation for the whole loop, 2.3x faster
let mut line = String::with_capacity(64);
for r in rows {
    line.clear();
    writeln!(line, "{},{}", r.id, r.name).unwrap(); // use std::fmt::Write
    send(&line);
}
```

This replaces what `sync.Pool` does in Go for per-request scratch buffers. Across tasks you can also keep a buffer in a struct field, or in a `thread_local!`.

### 4. `Cow`: allocate only when you change something

`Cow<'a, str>` (“clone on write”) is either a borrowed `&'a str` or an owned `String`. Use it for functions that usually return their input unchanged.

```rust
use std::borrow::Cow;

// Before: always allocates, even for "ana@example.com"
fn normalize_email_always(email: &str) -> String {
    email.trim().to_lowercase()
}

// After: borrows in the common case
fn normalize_email(email: &str) -> Cow<'_, str> {
    let email = email.trim();
    if email.bytes().any(|b| b.is_ascii_uppercase()) || !email.is_ascii() {
        Cow::Owned(email.to_lowercase())
    } else {
        Cow::Borrowed(email)
    }
}
```

A `Cow<str>` derefs to `&str`, so callers use it like any string. Go has no equivalent because Go strings are immutable and shared. The closest habit is returning the input string when nothing changed.

### 5. Write into a buffer instead of `format!`

`format!` always returns a new `String`. In a loop that means one allocation per iteration, plus a copy when you append it to the output. `write!` formats directly into a buffer you already have.

```rust
use std::fmt::Write as _; // brings write! for String into scope

// Before: 1,011 allocations for 1,000 ids
out += &format!("id-{id}");

// After: 1 allocation (the with_capacity), 2.2x faster
write!(out, "id-{id}").unwrap();
```

For byte buffers and sockets the same idea works with `std::io::Write`: `write!(&mut vec_u8, ...)` or `serde_json::to_writer(&mut buf, &value)`. It is the Rust version of `fmt.Fprintf(&buf, ...)` instead of `buf.WriteString(fmt.Sprintf(...))`.

### 6. Keep small data on the stack

A `Vec` always puts its items on the heap, even one item. When a collection is almost always small, `SmallVec<[T; N]>` keeps up to N items inline and only moves to the heap if it grows larger.

```rust
use smallvec::SmallVec; // cargo add smallvec

// A request rarely has more than 4 tags
fn parse_tags(header: &str) -> SmallVec<[&str; 4]> {
    header.split(',').map(str::trim).filter(|t| !t.is_empty()).collect()
}
```

Related tools: [`arrayvec`](https://docs.rs/arrayvec) has a fixed maximum and never allocates, plain arrays `[T; N]` work when the size is known, and returning `impl Iterator<Item = T>` lets the caller decide whether to collect at all. Go’s escape analysis does a weaker version of this automatically. In Rust you choose.

### 7. Chain iterators

Go code often does one loop per step and builds a slice after each step. In Rust, iterator adapters are lazy, and the compiler fuses the whole chain into one loop with no intermediate collections.

```rust
// Before: two temporary Vecs
let evens: Vec<i64> = nums.iter().copied().filter(|n| n % 2 == 0).collect();
let squares: Vec<i64> = evens.iter().map(|n| n * n).collect();
let total: i64 = squares.iter().sum();

// After: one pass, zero allocations
let total: i64 = nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).sum();
```

Only call `collect()` when you really need a collection, for example to return it or to iterate twice.

### 8. Share cheaply and deserialize without copying

When many tasks need the same data, don’t clone it per task.

- `Arc<str>` or `Arc<[T]>`: an immutable string or slice shared by reference count. Cloning the `Arc` copies a pointer, not the data. Good for config values and cache entries.
- [`bytes::Bytes`](https://docs.rs/bytes): a reference-counted byte buffer that can be sliced without copying. Axum and hyper already use it for request and response bodies.

serde can also borrow strings straight out of the input instead of allocating a `String` per field:

```rust
#[derive(Deserialize)]
struct EventOwned { kind: String, user: String, path: String } // 3 allocations

#[derive(Deserialize)]
struct EventBorrowed<'a> { kind: &'a str, user: &'a str, path: &'a str } // 0

let e: EventBorrowed = serde_json::from_str(&body)?; // e cannot outlive body
```

`&'a str` fails if a JSON string contains an escape such as `\n`, because the decoded text no longer exists in the input. Use `#[serde(borrow)] field: Cow<'a, str>` when that can happen: it borrows when it can and allocates when it must. This is something Go’s `encoding/json` cannot do at all; it always copies.

### 9. Pick a faster allocator and hasher

**Allocator.** The system allocator (glibc malloc on Linux) is fine for a CLI but contends under many threads. A busy Tokio server allocates from many threads at once, and [mimalloc](https://docs.rs/mimalloc) or [tikv-jemallocator](https://docs.rs/tikv-jemallocator) usually help. Switching is two lines:

```rust
// cargo add mimalloc
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
```

**Hasher.** `HashMap` uses SipHash by default, which protects against attackers who craft keys that all collide (HashDoS). For keys you control, such as internal ids or enum values, `rustc_hash::FxHashMap` or `ahash` is much faster. Keep the default for maps whose keys come from requests, such as headers or query parameters.

```rust
use rustc_hash::FxHashMap; // cargo add rustc-hash
let mut counts: FxHashMap<&str, u32> = FxHashMap::default(); // 1.6x faster here
```

### 10. Build release binaries properly

`cargo build` is a debug build and can be 10 to 50 times slower than release. Always benchmark and deploy with `--release`. These settings make the release build faster still, at the cost of compile time:

```toml
[profile.release]
lto = "fat"          # optimize across crates, like one big compilation unit
codegen-units = 1    # slower compile, better code
# panic = "abort"    # smaller binary, no unwinding
```

Think before you add `panic = "abort"` to a server. With the default (unwind), a panic in one handler only ends that request’s task. With abort, it kills the process and every in-flight request. It suits CLIs and workers that a supervisor restarts.

### 11. Measure before you optimize

| Job | Go | Rust |
| --- | --- | --- |
| Micro benchmarks | `go test -bench` | [criterion](https://docs.rs/criterion) (or the newer [divan](https://docs.rs/divan)) |
| Allocations per op | `-benchmem` | [dhat](https://docs.rs/dhat) |
| CPU profile | `pprof` | [`cargo flamegraph`](https://github.com/flamegraph-rs/flamegraph), `perf`, [samply](https://github.com/mstange/samply) |
| Heap profile | `pprof -alloc_space` | dhat viewer, heaptrack |
| Load test | hey, vegeta | [oha](https://github.com/hatoo/oha), wrk |

A criterion benchmark lives in `benches/` and looks like this:

```rust
use std::hint::black_box;
use criterion::{Criterion, criterion_group, criterion_main};

fn benches(c: &mut Criterion) {
    let mut g = c.benchmark_group("4_cow");
    g.bench_function("before", |b| b.iter(|| normalize_email_always(black_box("ana@example.com"))));
    g.bench_function("after", |b| b.iter(|| normalize_email(black_box("ana@example.com"))));
    g.finish();
}
criterion_group!(perf, benches);
criterion_main!(perf);
```

`black_box` stops the optimizer from deleting work whose result is unused. Add `harness = false` for the bench in Cargo.toml. To count allocations, install dhat as the global allocator in a test binary and read `dhat::HeapStats::get()` before and after the code, as [`examples/alloc_counts.rs`](perf_examples/examples/alloc_counts.rs) does.

### 12. Async: don’t block the runtime

Tokio runs many tasks on a few threads. A task that blocks a thread stalls every other task scheduled on it, which shows up as latency spikes that have nothing to do with allocation.

- Move CPU-heavy or blocking work (password hashing, image resizing, `std::fs`, a sync database driver) to `tokio::task::spawn_blocking`. Go’s scheduler handles this for you; Tokio does not.
- Don’t hold a `std::sync::Mutex` guard across `.await`. Lock, copy what you need, drop the guard, then await. Use `tokio::sync::Mutex` only when you truly must hold a lock across an await.
- Release pooled resources, such as a database connection, before slow work like serializing a big response.

### Tuning the capstone API

Now the same habits applied to `users_api` from section 13. The code in the repo’s [`users_api/`](users_api/) already includes these changes. I load tested it with oha (64 connections, 10 seconds) against a local Postgres 16 holding 1,000 users, and counted allocations per request with dhat. Server, Postgres and oha shared the same 4 cores, so treat differences under 10% as noise.

**Step 1: profile allocations.** The API got a `dhat-heap` feature, the Rust version of importing `net/http/pprof`:

```rust
#[cfg(not(feature = "dhat-heap"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

// first line of main()
#[cfg(feature = "dhat-heap")]
let _profiler = dhat::Profiler::new_heap(); // writes dhat-heap.json on exit
```

Run `cargo run --release --features dhat-heap`, send traffic, press Ctrl+C, and open `dhat-heap.json` in the [dhat viewer](https://nnethercote.github.io/dh_view/dh_view.html). It showed `GET /users?limit=100` making 358 allocations per request, about two for every row.

**Step 2: borrow row data for the list endpoint.** `User` owns two `String`s, so every row allocated twice. A borrowed view reads `&str` straight out of each row’s buffer:

```rust
#[derive(Serialize, sqlx::FromRow)]
struct UserRef<'r> {
    id: i64,
    name: &'r str,  // points into the PgRow, no allocation
    email: &'r str,
    created_at: DateTime<Utc>,
}

let mut rows = Vec::with_capacity(limit as usize); // we know the max
let mut stream = sqlx::query("SELECT id, name, email, created_at FROM users ...")
    .bind(limit)
    .bind(params.offset.max(0))
    .fetch(&state.db);
while let Some(row) = stream.try_next().await? {
    rows.push(row);
}
drop(stream); // give the connection back before serializing
let users = rows.iter().map(UserRef::from_row).collect::<Result<Vec<_>, _>>()?;
Ok(json_list(&users))
```

**Step 3: preallocate the JSON output.** Axum’s `Json` starts with a 128 byte buffer and doubles it, about ten grow-and-copy steps for a 10 KB page. `json_list` sizes the buffer first and uses `serde_json::to_writer`.

**Step 4: one query instead of two for PATCH.** The original `update_user` did a `SELECT`, merged fields in Rust, then ran an `UPDATE`. Postgres can merge for us with `COALESCE`, which halves the round trips:

```sql
UPDATE users SET name = COALESCE($1, name), email = COALESCE($2, email)
WHERE id = $3
RETURNING id, name, email, created_at
```

A `None` binds as SQL `NULL`, so `COALESCE` keeps the current value. As a bonus this fixed a bug: PATCH now lowercases emails the same way POST does, using the `normalize_email` `Cow` function from habit 4.

**Step 5: no allocation for fixed error messages.** `AppError::BadRequest` now holds `&'static str` instead of `String`, and the error response builds its message as `Cow<'static, str>`.

**Step 6: mimalloc and the release profile** from habits 9 and 10.

The results:

| Endpoint | Before | After |
| --- | --- | --- |
| `GET /users?limit=100` throughput | 12,400 req/s | 20,600 req/s (**+66%**) |
| `GET /users?limit=100` p50 / p99 | 5.0 / 7.9 ms | 3.0 / 5.8 ms |
| `GET /users?limit=100` allocations | 358 per request, 116 KB | 154 per request, 104 KB |
| `PATCH /users/{random id}` throughput | 9,300 req/s | 15,800 req/s (**+70%**) |
| `PATCH /users/{random id}` p50 / p99 | 6.8 / 10.3 ms | 3.9 / 6.4 ms |
| `PATCH` allocations | 66 per request, 57 KB | 47 per request, 34 KB |
| `GET /users/42` throughput | 37,000 req/s | 39,900 req/s (within noise) |

Where did the list speedup come from? With only the code changes and the system allocator, the list endpoint reached about 15,800 req/s. mimalloc took it the rest of the way to 20,600. Fewer allocations and a faster allocator work together.

Three things this taught me that apply to any backend, in Go too:

- **The database round trip dominates.** Removing one query from PATCH beat every allocation trick. Check your query count before you tune Rust code.
- **Benchmark the real access pattern.** PATCH against a single row (`/users/42`) showed no improvement at all, because 64 clients were queueing on one row lock in Postgres. Only random ids revealed the win.
- **Simple endpoints are already fast.** `GET /users/42` barely changed. It makes about 39 allocations per request, almost all inside hyper and SQLx, and it is bound by Postgres. Leave code like this alone.

Reproduce the measurements:

```bash
cargo install oha
cd users_api && cargo run --release        # in one terminal
oha -z 10s -c 64 'http://localhost:3000/users?limit=100'
oha -z 10s -c 64 --rand-regex-url -m PATCH -H 'content-type: application/json' \
  -d '{"name":"Ana"}' 'http://localhost:3000/users/[1-9][0-9]{0,2}'
```

## 15. Go to Rust cheat sheet and next steps

### Syntax at a glance

| Go | Rust |
| --- | --- |
| `x := 5` | `let x = 5;` (add `mut` to reassign) |
| `var p *User = nil` | `let p: Option<User> = None;` |
| `func f(a int) (int, error)` | `fn f(a: i32) -> Result<i32, E>` |
| `if err != nil { return err }` | `?` |
| `defer f.Close()` | automatic `Drop` at end of scope |
| `type T struct{}` + methods | `struct T {}` + `impl T {}` |
| `type I interface{ M() }` | `trait I { fn m(&self); }` |
| `func F[T any](x T)` | `fn f<T>(x: T)` |
| `switch v := x.(type)` | `match x { ... }` on an enum |
| `for i, v := range s` | `for (i, v) in s.iter().enumerate()` |
| `s = append(s, x)` | `v.push(x)` |
| `m[k] = v` / `v, ok := m[k]` | `m.insert(k, v)` / `m.get(&k)` |
| `len(s)` | `s.len()` |
| `go f()` | `tokio::spawn(f())` or `thread::spawn` |
| `ch <- v` / `<-ch` | `tx.send(v).await` / `rx.recv().await` |
| `select {}` | `tokio::select! {}` |
| `ctx context.Context` timeout | `tokio::time::timeout` |
| `panic("x")` / `recover()` | `panic!("x")` / `std::panic::catch_unwind` (rarely used) |
| exported `Name` | `pub name` |
| `//go:generate` | `#[derive(...)]` and macros |

### Crate equivalents for backend work

| Need | Go | Rust |
| --- | --- | --- |
| HTTP server | net/http, gin, chi, echo | axum, actix-web |
| HTTP client | net/http | reqwest |
| Middleware | chi middleware | tower, tower-http |
| JSON | encoding/json | serde, serde\_json |
| Postgres / MySQL / SQLite | pgx, database/sql | sqlx, tokio-postgres |
| ORM | gorm, ent | SeaORM, Diesel |
| Migrations | golang-migrate, goose | sqlx-cli, refinery |
| Redis | go-redis | redis (with tokio feature), fred |
| gRPC | grpc-go | tonic + prost |
| Logging / tracing | slog, zap, OpenTelemetry | tracing, tracing-opentelemetry |
| Config | viper, envconfig | config, figment, envy |
| CLI | cobra | clap |
| Validation | go-playground/validator | validator, garde |
| Time | time | chrono, jiff |
| UUID | google/uuid | uuid |
| Testing helpers | testify | built-in asserts, rstest, mockall |
| Kafka / NATS | sarama, nats.go | rdkafka, async-nats |

### A learning path

1. Work through sections 1 to 5 in a scratch project until ownership and `Result` feel natural. Expect a week of friction; it passes.
2. Do [Rustlings](https://github.com/rust-lang/rustlings), small exercises that compile-fail until you fix them.
3. Rebuild a small Go tool you already wrote, such as a CLI, in Rust. Familiar problems make the language differences obvious.
4. Build the capstone in section 13, then add auth, tower-http middleware and `#[sqlx::test]` tests.
5. Read [The Rust Book](https://doc.rust-lang.org/book/) chapters 15 to 17 and 19 for depth, and the [Tokio tutorial](https://tokio.rs/tokio/tutorial) for async.
6. Later: [Zero To Production In Rust](https://www.zero2prod.com) (a full backend book), and [Rust for Rustaceans](https://rust-for-rustaceans.com) once you are comfortable.

Run `cargo clippy` on everything you write. Its suggestions teach idiomatic Rust faster than any book.

### Sources

- [Rust 1.100 release coverage](https://phoronix.com/news/Rust-1.100-Released) and [Rust blog releases](https://blog.rust-lang.org/releases)
- Crate versions from crates.io on 2026-12-20: axum 0.8.9, tokio 1.54.2, sqlx 0.9.1, serde 1.0.230, thiserror 2.0.21, anyhow 1.0.105, criterion 0.8.2, dhat 0.3.3, mimalloc 0.1.52, rustc-hash 2.1.5, smallvec 1.16.7
- [Axum docs](https://docs.rs/axum), [SQLx docs](https://docs.rs/sqlx), [Tokio tutorial](https://tokio.rs/tokio/tutorial), [The Rust Book](https://doc.rust-lang.org/book/)
