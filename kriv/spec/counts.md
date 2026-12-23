# Kriv v0 counts (generated)

Generated from [errors.md](errors.md), [stdlib.md](stdlib.md), [reference.md](reference.md), [reference-tokens.json](reference-tokens.json), the [repair fixtures](repairs/README.md), and the benchmark task sets by `kriv/compiler/tools/gen_tables.mjs`. Do not edit by hand.

| Count | Value |
| --- | --- |
| Error codes | 88 |
| Compile codes | 73 (17 `fix`, 56 `no-fix` with reasons) |
| Runtime codes | 9 |
| Test codes | 6 |
| Fix share of compile codes | 17 of 73 (23.3%) |
| Repair fixtures | 19 |
| Stdlib signatures | 54 |
| Reference characters | 6,668 |
| Reference words | 1,094 |
| CI token gate | `ceil(chars / 3.4)` = 1,962 ≤ 2,000 budget |
| Measured `cl100k_base` tokens | 1,882 |
| Measured `o200k_base` tokens | 1,886 |
| Dev tasks | 25 |
| Held-out tasks | 25 |
| Held-out v2 tasks | 12 |
