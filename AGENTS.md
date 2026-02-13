# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

LanceDB is a database designed for retrieval, including vector, full-text, and hybrid search.
It is a wrapper around Lance. There are two backends: local (in-process like SQLite) and
remote (against LanceDB Cloud).

The core of LanceDB is written in Rust. There are bindings in Python, Typescript, and Java.

## Project Layout

* `rust/lancedb`: The LanceDB core Rust implementation.
* `python`: The Python bindings, using PyO3.
* `nodejs`: The Typescript bindings, using napi-rs
* `java`: The Java bindings

## Architecture Overview

### Core Components (Rust)

The Rust core is organized into several key modules:

- `connection.rs` / `database.rs`: Database connection and management
- `table.rs`: Table operations with two implementations:
  - `NativeTable`: Local (in-process) tables
  - `RemoteTable` (in `remote/table.rs`): Remote tables via HTTP API (requires `remote` feature flag)
- `query.rs`: Query builder and execution
- `index.rs`: Vector index management
- `embeddings.rs`: Embedding model integrations (OpenAI, Bedrock, Sentence Transformers)
- `rerankers.rs`: Reranking functionality
- `dataloader.rs`: Data loading utilities
- `io/`: Object store integrations (S3, GCS, Azure)

### Python Bindings

- `python/src/`: PyO3 bindings (Rust to Python bridge)
- `python/python/lancedb/`: Python wrapper code
  - Provides both sync and async APIs
  - Sync methods use `LOOP.run()` to call async methods
- `python/python/lancedb/_lancedb.pyi`: Type stubs for Rust-exposed types

### TypeScript Bindings

- `nodejs/src/`: napi-rs bindings (Rust to Node.js bridge)
- `nodejs/lancedb/`: TypeScript wrapper code
- Despite the name, `LocalTable` class is used for both local and remote tables

### Java Bindings

- `java/lancedb-core/`: Java SDK for LanceDB Cloud and Enterprise

## Common Commands

### Rust Core

* Check for compiler errors: `cargo check --quiet --features remote --tests --examples`
* Run tests: `cargo test --quiet --features remote --tests`
* Run specific test: `cargo test --quiet --features remote -p <package_name> --test <test_name>`
* Lint: `cargo clippy --quiet --features remote --tests --examples`
* Format: `cargo fmt --all`

Before committing changes, run formatting.

### Python

All commands should be run from the `python/` directory.

* Build: `make develop`
* Format: `make format`
* Lint: `make check`
* Fix lints: `make fix`
* Type checking: `make typecheck`
* Run tests: `make test`
* Run doctests: `make doctest`
* Run single test: `pytest -vv python/tests/test_table.py::test_basic`

When you change Rust code, recompile bindings with `make develop`.
When exporting new types from Rust to Python, manually update `python/lancedb/_lancedb.pyi`.

### TypeScript

All commands should be run from the `nodejs/` directory.

* Install dependencies: `npm install`
* Build: `npm run build`
* Lint: `npm run lint`
* Fix lints: `npm run lint-fix`
* Run tests: `npm test`
* Run single test file: `npm test -- __test__/table.test.ts`
* Run single test: `npm test -- table.test.ts --testNamePattern=merge\ insert`
* Generate docs: `npm run docs`

When you change Rust code, recompile bindings with `npm run build`.

### Java

All commands should be run from the `java/` directory.

* Build: `./mvnw install -pl lancedb-core -am`
* Run tests: `./mvnw test -pl lancedb-core`
* Format: `./mvnw spotless:apply -pl lancedb-core -am`

## Coding Tips

### Rust Doctests

When writing Rust doctests for things that require a connection or table reference,
write them as a function instead of a fully executable test. This allows type checking
to run but avoids needing a full test environment. For example:

```rust
/// ```
/// use lance_index::scalar::FullTextSearchQuery;
/// use lancedb::query::{QueryBase, ExecutableQuery};
///
/// # use lancedb::Table;
/// # async fn query(table: &Table) -> Result<(), Box<dyn std::error::Error>> {
/// let results = table.query()
///     .full_text_search(FullTextSearchQuery::new("hello world".into()))
///     .execute()
///     .await?;
/// # Ok(())
/// # }
/// ```
```

### Rust API Design

* Design public APIs so they can be evolved easily in the future without breaking
  changes. Often this means using builder patterns or options structs instead of
  long argument lists.
* For public APIs, prefer inputs that use `Into<T>` or `AsRef<T>` traits to allow
  more flexible inputs. For example, use `name: Into<String>` instead of `name: String`,
  so we don't have to write `func("my_string".to_string())`.

## Example Plan: Adding a New Method on Table

Adding a new method involves first adding it to the Rust core, then exposing it
in the Python and TypeScript bindings. There are both local and remote tables.
Remote tables are implemented via a HTTP API and require the `remote` cargo
feature flag to be enabled. Python has both sync and async methods.

### Rust Core Changes

1. Add method on `Table` struct in `rust/lancedb/src/table.rs` (calls `BaseTable` trait).
2. Add method to `BaseTable` trait in `rust/lancedb/src/table.rs`.
3. Implement new trait method on `NativeTable` in `rust/lancedb/src/table.rs`.
    * Test with unit test in `rust/lancedb/src/table.rs`.
4. Implement new trait method on `RemoteTable` in `rust/lancedb/src/remote/table.rs`.
    * Test with unit test in `rust/lancedb/src/remote/table.rs` against mocked endpoint.

### Python Bindings Changes

1. Add PyO3 method binding in `python/src/table.rs`. Run `make develop` to compile bindings.
2. Add types for PyO3 method in `python/python/lancedb/_lancedb.pyi`.
3. Add method to `AsyncTable` class in `python/python/lancedb/table.py`.
4. Add abstract method to `Table` abstract base class in `python/python/lancedb/table.py`.
5. Add concrete sync method to `LanceTable` class in `python/python/lancedb/table.py`.
    * Should use `LOOP.run()` to call the corresponding `AsyncTable` method.
6. Add concrete sync method to `RemoteTable` class in `python/python/lancedb/remote/table.py`.
7. Add unit test in `python/tests/test_table.py`.

### TypeScript Bindings Changes

1. Add napi-rs method binding on `Table` in `nodejs/src/table.rs`.
2. Run `npm run build` to generate TypeScript definitions.
3. Add typescript method on abstract class `Table` in `nodejs/src/table.ts`.
4. Add concrete method on `LocalTable` class in `nodejs/src/native_table.ts`.
    * Note: despite the name, this class is also used for remote tables.
5. Add test in `nodejs/__test__/table.test.ts`.
6. Run `npm run docs` to generate TypeScript documentation.

## Review Guidelines

### Rust API Design

* Design public APIs so they can be evolved easily in the future without breaking
  changes. Often this means using builder patterns or options structs instead of
  long argument lists.
* For public APIs, prefer inputs that use `Into<T>` or `AsRef<T>` traits to allow
  more flexible inputs. For example, use `name: Into<String>` instead of `name: String`,
  so we don't have to write `func("my_string".to_string())`.

### Testing

* Ensure all new public APIs have documentation and examples.
* Ensure that all bugfixes and features have corresponding tests. **We do not merge
  code without tests.**
* When writing tests, test the error cases. Make sure they have understandable
  error messages.

### Documentation

* New features must include updates to the rust documentation comments. Link to
  relevant structs and methods to increase the value of documentation.
* If you change the public API, update the documentation in the `docs` directory.

## Features and Cloud Storage

The Rust core supports optional features defined in `rust/lancedb/Cargo.toml`:

- `aws`, `gcs`, `azure`, `oss`: Cloud storage providers
- `dynamodb`: DynamoDB commit store (requires `aws`)
- `remote`: Remote client for LanceDB Cloud
- `openai`, `bedrock`, `sentence-transformers`: Embedding model integrations
- `polars`: Polars integration
- `fp16kernels`: FP16 SIMD kernels for vector operations

When running tests or checks, include `--features remote` to test remote table functionality.
