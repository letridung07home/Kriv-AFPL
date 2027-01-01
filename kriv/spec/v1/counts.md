# Kriv v1 counts (generated)

Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the frozen v0 [repair fixtures](../repairs/README.md) reused read-only, and the benchmark task sets by `kriv/compiler/tools/gen_tables_v1.mjs`. Do not edit by hand.

| Count | Value |
| --- | --- |
| Error codes | 102 |
| Compile codes | 86 (17 `fix`, 69 `no-fix` with reasons) |
| Runtime codes | 10 |
| Test codes | 6 |
| Fix share of compile codes | 17 of 86 (19.8%) |
| Repair fixtures | 19 |
| Stdlib signatures | 78 |
| Reference characters | 9,682 |
| Reference words | 1,482 |
| CI token gate | `ceil(chars / 3.4)` = 2,848 (budget 2,850) |
| Measured `cl100k_base` tokens | 2,818 |
| Measured `o200k_base` tokens | 2,827 |
| Dev tasks | 25 |
| Held-out tasks | 25 |
| Held-out v2 tasks | 12 |
