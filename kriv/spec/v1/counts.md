# Kriv v1 counts (generated)

Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the frozen v0 [repair fixtures](../repairs/README.md) reused read-only, and the benchmark task sets by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

| Count | Value |
| --- | --- |
| Error codes | 105 |
| Compile codes | 89 (17 `fix`, 72 `no-fix` with reasons) |
| Runtime codes | 10 |
| Test codes | 6 |
| Fix share of compile codes | 17 of 89 (19.1%) |
| Repair fixtures | 19 |
| Stdlib signatures | 78 |
| Reference characters | 10,023 |
| Reference words | 1,536 |
| CI token gate | `ceil(chars / 3.4)` = 2,948 (budget 2,950) |
| Measured `cl100k_base` tokens | 2,932 |
| Measured `o200k_base` tokens | 2,942 |
| Dev tasks | 25 |
| Held-out tasks | 25 |
| Held-out v2 tasks | 12 |
