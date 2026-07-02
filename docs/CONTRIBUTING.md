# Contributing to Custom Browser

## Code of Conduct

This project adheres to a standard open-source code of conduct. Be respectful and constructive.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/custom-browser.git`
3. Set up the development environment: see `scripts/setup.ps1` (Windows) or `scripts/setup.sh` (Unix)
4. Create a branch: `git checkout -b feature/your-feature-name`

## Development Workflow

### Building

```bash
# Build all Rust crates
cargo build

# Build with optimizations
cargo build --release

# Build C++ GUI (requires Qt6 + CMake)
mkdir build && cd build
cmake .. -G Ninja
cmake --build .

# Run tests
cargo test
```

### Code Style

- **Rust**: Follow `rustfmt` defaults. Run `cargo fmt` before committing.
- **C++**: Follow Qt coding conventions. 4-space indentation, camelCase methods.
- **Comments**: Document public APIs. Use `///` for Rust doc comments.

### Commit Messages

```
[component] Short description (max 72 chars)

Longer description if needed. Explain why, not just what.

Fixes: #123
```

Components: `netstack`, `html-parser`, `css-parser`, `renderer`, `js-runtime`,
`ipc`, `storage`, `browser-engine`, `gui`, `docs`, `build`

## Pull Request Process

1. Ensure all tests pass: `cargo test`
2. Update documentation if needed
3. Add yourself to CONTRIBUTORS if this is your first PR
4. Request review from a maintainer
5. PRs require at least one approval before merge

## Architecture Guidelines

### Adding a new Rust crate

1. Create the crate under `crates/<name>/`
2. Add it to the workspace `Cargo.toml`
3. Update `browser-engine/Cargo.toml` if it's a dependency
4. Add public module exports

### Adding a new Web API

1. Implement in `crates/browser-engine/src/web_apis.rs`
2. Register in `WebAPIRegistry`
3. Add FFI bindings in `crates/browser-engine/src/ffi.rs`
4. Add JS bindings in `crates/js-runtime/src/dom_bindings.rs`

### Adding a new process type

1. Create entry point in `processes/<name>_process/src/main.rs`
2. Add to `Cargo.toml` workspace members
3. Add IPC message types in `crates/ipc/src/messages.rs`
4. Add process management in `src/process_manager.cpp`

## Testing

### Unit Tests

```bash
# Run all tests
cargo test

# Run specific crate tests
cargo test -p html-parser
cargo test -p netstack
```

### Integration Tests

See `tests/` directory for HTML/CSS/rendering test suites.

### Web Platform Tests (WPT)

```
# Coming soon: WPT test runner
cargo test -p wpt-runner
```

## Reporting Bugs

### Security Vulnerabilities

**DO NOT** open a public issue for security vulnerabilities.
Email: security@custombrowser.dev (placeholder)

### General Bugs

Use the GitHub issue tracker. Include:
- Browser version (`Custom Browser > About`)
- OS and version
- Steps to reproduce
- Expected vs actual behavior
- Screenshots if applicable

## Feature Requests

1. Check existing issues to avoid duplicates
2. Use the feature request template
3. Describe the use case and expected behavior

## Documentation

- User-facing docs: `docs/user/`
- Developer docs: `docs/dev/`
- API reference: generated from Rust doc comments (`cargo doc`)

## License

By contributing, you agree that your contributions will be licensed under the MIT License.

## Questions?

Open a discussion on GitHub or contact the maintainers.
