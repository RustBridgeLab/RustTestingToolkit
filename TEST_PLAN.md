# Test Plan

## 1. Objective

Verify the documented behavior of the public functions in RustTestingToolkit and ensure the project passes formatting, lint, and automated test checks.

## 2. Scope

- `validate_project_id`
- `parse_config_line`
- Public error types and their display messages
- Unit tests and integration tests
- GitHub Actions workflow

## 3. Test approach

| Test level | Purpose | Location |
|---|---|---|
| Unit | Verify individual input and boundary rules | `src/lib.rs` |
| Integration | Verify behavior through the public API | `tests/integration.rs` |
| Static checks | Detect formatting and lint issues | GitHub Actions |
| Platform CI | Confirm build/test behavior across OS runners | `.github/workflows/ci.yml` |

## 4. Key scenarios

### Project ID validation

- Accept a normal alphabetic identifier.
- Accept digits, hyphens, and underscores after the first character.
- Reject empty input.
- Reject a non-letter first character.
- Reject spaces and unsupported characters.
- Reject identifiers longer than 64 bytes.

### Configuration line parsing

- Parse a valid `key=value` line.
- Trim surrounding whitespace.
- Ignore blank lines and comment lines.
- Reject a line without `=`.
- Reject an empty key.
- Reject keys containing unsupported characters.
- Accept an empty value.

## 5. Entry and exit criteria

Entry:
- Stable Rust toolchain is installed.
- Source and test files are available.

Exit:
- `cargo fmt --all -- --check` passes.
- `cargo clippy --all-targets --all-features -- -D warnings` passes.
- `cargo test --all-targets --all-features` passes.
- CI completes successfully on the configured operating systems.

## 6. Reporting

Record the commit, toolchain version, operating system, commands executed, results, and any defects. Do not claim a test passed unless it was actually executed.
