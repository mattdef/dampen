# Performance (measured)

Numbers below were measured on 2026-12-17 on the development
machine (AMD Ryzen 7 3800X, 32 GB RAM, Windows), release profile,
Criterion with 10 samples (`--sample-size 10 --warm-up-time 1
--measurement-time 2`). They are indicative, not guarantees:
re-run the benches on your hardware before quoting them.

Reproduce:

```bash
cargo bench -p dampen-benchmarks --bench parser_bench -- --sample-size 10
cargo bench -p dampen-benchmarks --bench hot_reload_bench -- --sample-size 10
```

## Results

| Operation | Median | Range (low–high) |
|---|---|---|
| Parse small document (3 widgets) | 9.7 µs | 9.6–9.9 µs |
| Parse 1 000-widget document | 86.7 ms | 85.8–87.9 ms |
| Hot reload, 10 widgets | 39.7 µs | 39.6–40.0 µs |
| Hot reload, 100 widgets (cache miss) | 1.01 ms | 1.00–1.01 ms |
| Hot reload, 100 widgets (cache hit) | 33.7 µs | 33.5–33.9 µs |
| Hot reload, 1 000 widgets | 80.5 ms | 80.1–80.9 ms |

Notes:

- "Hot reload" here is the `attempt_hot_reload` path (parse +
  document swap), not end-to-end file-watcher-to-paint latency.
- Parse time scales roughly linearly (~87 µs per widget at 1 000
  widgets on this machine).
- Startup time (interpreted vs codegen), memory footprint, and
  binary size are **not yet measured**; no claims are made about
  them. The aspirational targets in ROADMAP's Quality Goals table
  should be read as goals, not results.
