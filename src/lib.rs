//! Root of the `zero2prod` library crate.
//!
//! This project (one package, i.e. one Cargo.toml) has several crates:
//!   - src/lib.rs   -> the library (this one)
//!   - src/main.rs  -> the binary, which uses the library
//!   - tests/*.rs   -> each file is its own crate, which uses the library
//!
//! A package can have at most ONE library crate, but any number of binary and
//! test crates. For several libraries, use several packages (a "workspace").

// `mod x;`  declares a module: "x.rs (or x/mod.rs) is part of this crate".
// `pub`     lets other crates (main.rs, tests/) access the module too.
//           Without it, only code inside this library could.
//
// No `mod x;` anywhere? Then Rust ignores x.rs: it is never compiled or checked
// for errors, and `use crate::x::...` fails with "unresolved import".
//
// Declare each module only once: `mod domain;` goes here, and other files just
// `use` it. Repeating `mod domain;` in main.rs would compile domain.rs a second
// time, creating a separate `NewSubscriber` type that doesn't match this one.
//
// Declaring a module does NOT bring its items into scope in other files.
// Each file imports what it needs with `use`:
//   - inside this library:    use crate::domain::NewSubscriber;
//   - from main.rs or tests/: use zero2prod::domain::NewSubscriber;
//
// Items inside a module need their own `pub` to be used outside that module.

pub mod configuration;
pub mod domain;
pub mod email_client;
pub mod routes;
pub mod startup;
pub mod telemetry;
