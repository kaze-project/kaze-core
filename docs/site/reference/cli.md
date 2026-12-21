# Command-line reference

```text
kaze [--config <PATH>] <COMMAND>
```

`--config` selects a `kaze.toml`. Without it, Kaze walks upward from the current
directory and uses the nearest one. `kaze verify` ignores this option and never
reads `kaze.toml`; it requires an explicit manifest path.

## Commands

| Command | Purpose | GPU required |
| --- | --- | --- |
| `kaze verify <MANIFEST>` | Verify a manifest and print its serving protocol | No |
| `kaze run [TARGET]` | Greedy single-sequence generation | Yes |
| `kaze test [TARGET]` | A/B a candidate manifest against a reference | Yes |
| `kaze test e2e-logits [record]` | Record a baseline with self-noise or score a candidate via teacher-forced batch replay | Yes |
| `kaze bench [TARGET]` | Measure a sweep of call shapes and export raw samples; with `--candidate`, choose between implementations of an op | Yes |
| `kaze workload [TARGET]` | Turn [traced serving steps](/reference/traces) into a benchmark workload | No |
| `kaze kernels [TARGET...]` | Build and collect modules pinned by targets | Depends on inputs |

Use `kaze <command> --help` for all command-specific flags. That output is
generated from the same option types the command parses.

## Input precedence

For settings supported by both forms, an explicit command-line flag takes
precedence over the selected target or section in `kaze.toml`; configuration
takes precedence over the built-in default.

## Output and exit status

- Diagnostics and logs are written to stderr.
- `kaze run` writes generated text to stdout.
- `kaze test --json` writes one JSON object to stdout.
- `kaze verify` exits with `1` when verification fails.
- `kaze verify` logs `verified` at INFO level only after both manifest and serving
  protocol checks pass. Failures are logged at ERROR level; both go to stderr.
  The serving protocol summary goes to stdout on success.
- `kaze test` exits with `0` for PASS, `1` for FAIL, and `2` for INCONCLUSIVE.
- `kaze test e2e-logits` exits with `0` for PASS, `1` for FAIL, and `2` on usage, input, or device error. It does not read `kaze.toml`.

## Environment

`RUST_LOG` controls log filtering. Device selection is explicit through `--gpu`
or the `gpu` field in `kaze.toml`.
