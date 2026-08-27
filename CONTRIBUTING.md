# Contributing Guidelines

Welcome to the project! We are building a production-grade programmable music environment. 
Please adhere strictly to the engineering principles outlined here.

## 1. Architecture Decision Records (ADR)
Do not rewrite architecture casually. When a structural change is necessary, record it as an ADR in `docs/adr/`.
An ADR must include:
- **Title:** What is being decided?
- **Context:** Why is this decision needed?
- **Options Considered:** What were the alternatives?
- **Decision:** What did we choose and why?
- **Consequences:** How does this impact the codebase?

## 2. Coding Standards (Rust)
- **Zero Panics:** Libraries (`crates/`) must never panic on bad input. Always return `Result<T, Error>`.
- **Typing:** Use the strongest types possible. Do not use `f64` for pitches or time unless strictly calculating audio DSP.
- **Immutability:** Prefer immutable data structures. Mutations should happen via the Transaction engine.
- **Linting:** Code must pass `cargo fmt` and `cargo clippy -- -D warnings`.

## 3. Testing Requirements
- **Unit Tests:** Every module must have inline unit tests.
- **Property-based Testing:** Use `proptest` for parsing, serialization, and time-math. (e.g., `Tick -> Seconds -> Tick` must be perfectly reversible).
- **Fuzzing:** The DSL parser and MIDI parser must be fuzz-tested using `cargo-fuzz`.

## 4. PR Process
1. Ensure your change aligns with `ARCHITECTURE.md`.
2. Write tests before or alongside code.
3. No fake implementations or "mocking" core domain logic just to pass compilation.
4. Keep PRs small and focused on a single vertical slice or feature.
