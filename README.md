# shadowdiff

Shadow-diff harness for migrations, in Rust. Run your legacy and new implementations
side by side on the same input, compare the normalized outputs, and get every
divergence reported with a **fingerprint** that groups the same bug across thousands
of records.

The legacy implementation always produces the answer that is returned. The new one
runs in shadow.

Inspired by the technique Anthropic used to migrate its Messages API from Python to
Rust in production (shadowing real traffic, fingerprinting diffs, and dispatching
agents to fix them) — packaged as a standalone tool any developer can adopt.

## Quick start

```rust
use shadowdiff::{shadow, SideEffects};

let report = shadow(input, legacy_fn, new_fn)
    .side_effects(SideEffects::DryRun)
    .run();

// report.output() is ALWAYS the legacy result
if report.has_mismatches() {
    for fp in report.fingerprints() {
        println!("{fp}"); // e.g. "path: .age | kind: changed | legacy: 2B | new: 2B"
    }
}
```

Try the built-in demo (a slugify port with an optional planted bug):

```sh
cargo run --bin shadowdiff -- demo                 # all inputs in parity
SHADOWDIFF_DEMO_BUG=1 cargo run --bin shadowdiff -- demo   # 1 mismatch detected, exit 1
```

## How it works

1. Both functions receive a clone of the same input.
2. Outputs are serialized to JSON and compared as canonical values
   (object keys sorted, so key order never causes a false mismatch).
3. Every difference is recorded as a `Mismatch` with a JSON path
   (`​.items[2].price`), a kind (`changed` / `added` / `removed`), and the two values.
4. `Report::fingerprints()` dedups mismatches into one `Fingerprint` per distinct
   bug — the same shape Anthropic used to route fixes to agents.

## Status

v0.1 — core comparison, canonical normalization, fingerprints, CLI demo.
Planned next: real side-effect interception for `DryRun`, tolerances for
non-deterministic fields, and a built-in MCP server so a coding agent can
investigate mismatches (`run_parity`, `list_mismatches`, `get_fingerprint`).

See [DESIGN.md](DESIGN.md) for the full design and roadmap.

## License

MIT
