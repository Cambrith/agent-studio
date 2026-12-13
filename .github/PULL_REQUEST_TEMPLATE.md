## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix (detector accuracy, rendering, or OS compatibility)
- [ ] New AI agent adapter (`crates/agent-core`)
- [ ] Pixel-art sprite or studio animation improvement (`crates/agent-studio`)
- [ ] UI / i18n / packaging improvement (`crates/agent-app`, `packaging/`)
- [ ] Documentation

## Verification Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace` passes
- [ ] Detector changes obey the zero-false-positive rule (no CPU heuristics, no leaked idle tasks)
- [ ] Visual changes verified with `--snapshot-demo` (attach screenshot/GIF below if applicable)
