# Kriv v1 counts (generated)

Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the frozen v0 [repair fixtures](../repairs/README.md) reused read-only, and the benchmark task sets by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

| Count | Value |
| --- | --- |
| Error codes | 91 |
| Compile codes | 76 (17 `fix`, 59 `no-fix` with reasons) |
| Runtime codes | 9 |
| Test codes | 6 |
| Fix share of compile codes | 17 of 76 (22.4%) |
| Repair fixtures | 19 |
| Stdlib signatures | 54 |
| Reference characters | 6,790 |
| Reference words | 1,042 |
| CI token gate | `ceil(chars / 3.4)` = 1,998 (budget 2,000) |
| Measured `cl100k_base` tokens | 2,041 |
| Measured `o200k_base` tokens | 2,045 |
| Dev tasks | 25 |
| Held-out tasks | 25 |
| Held-out v2 tasks | 12 |
