# Kriv v1 counts (generated)

Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the frozen v0 [repair fixtures](../repairs/README.md) reused read-only, and the benchmark task sets by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

| Count | Value |
| --- | --- |
| Error codes | 100 |
| Compile codes | 85 (17 `fix`, 68 `no-fix` with reasons) |
| Runtime codes | 9 |
| Test codes | 6 |
| Fix share of compile codes | 17 of 85 (20.0%) |
| Repair fixtures | 19 |
| Stdlib signatures | 58 |
| Reference characters | 9,168 |
| Reference words | 1,413 |
| CI token gate | `ceil(chars / 3.4)` = 2,697 (budget 2,700) |
| Measured `cl100k_base` tokens | 2,659 |
| Measured `o200k_base` tokens | 2,666 |
| Dev tasks | 25 |
| Held-out tasks | 25 |
| Held-out v2 tasks | 12 |
