# Aggregate IPv4 CIDR ranges

Implement `fn aggregate_cidrs(cidrs: [String]) -> [String]`.

The function converts IPv4 CIDR blocks to address ranges, merges overlapping or adjacent ranges, and returns the minimal ordered list of aligned CIDR blocks that covers the merged ranges. The function is pure.

## Input format

Each entry must be a strict IPv4 CIDR block `a.b.c.d/p`:

- `a`, `b`, `c`, `d` are decimal integers from 0 to 255. They have no leading zeros: only `0` may start with zero (`01`, `00`, `+1`, `-1` and spaces are invalid).
- There are exactly three dots and exactly four octets.
- The prefix `/p` is required. `p` is a decimal integer from 0 to 32 with no leading zeros (only `0` may start with zero). Any other characters, whitespace, extra `/` or extra text make the entry invalid.
- Any invalid entry fails the whole call with `"invalid cidr"` (`fail "invalid cidr"`). No partial result is returned.

## Ranges

- Convert `a.b.c.d` to the unsigned integer `v = a * 16777216 + b * 65536 + c * 256 + d`.
- For prefix `p`, the block size is `s = 2^(32 - p)`. Clear the host bits: `start = (v / s) * s` (integer division), and `end = start + s - 1`. The range is inclusive on both ends.
- Examples: `10.0.0.5/24` has range `10.0.0.0` to `10.0.0.255`; `192.168.1.130/25` has range `192.168.1.128` to `192.168.1.255`; `0.0.0.0/0` covers `0.0.0.0` to `255.255.255.255`.
- Sort ranges by `start`, then merge any ranges that overlap or touch: a range merges with the current range when `next.start <= current.end + 1`. The result is a list of disjoint ranges with no adjacent pair left unmerged.
- `end + 1` and the total range may reach `2^32`; the largest address value is `4294967295`, which fits in `Int`.

## Minimal aligned output

Split each merged range `[start, end]` into the minimal ordered list of aligned CIDR blocks that covers it exactly:

- Repeatedly take the largest block size `2^(32 - p)` (smallest prefix `p` from 0 to 32) such that `start` is a multiple of the block size and `start + block size - 1 <= end`. Emit that block, advance `start` by the block size, and continue until the range is covered.
- Render a block as the dotted address of its aligned start and `/p`, with decimal octets and no leading zeros (for example `10.0.0.0/24`).
- Output the blocks in ascending range order. Do not repeat blocks.
- Empty input returns `[]`.

## Examples

- `aggregate_cidrs(["10.0.0.0/25", "10.0.0.128/25"])` -> `["10.0.0.0/24"]`
- `aggregate_cidrs(["192.168.1.0/24", "192.168.0.0/24"])` -> `["192.168.0.0/23"]`
- `aggregate_cidrs(["10.0.0.0/26", "10.0.0.64/27", "10.0.0.96/27"])` -> `["10.0.0.0/25"]`
- `aggregate_cidrs(["0.0.0.0/0", "10.0.0.1/32"])` -> `["0.0.0.0/0"]`
- `aggregate_cidrs(["10.0.0.1/32", "10.0.0.2/32"])` -> `["10.0.0.1/32", "10.0.0.2/32"]`
- `aggregate_cidrs(["10.0.0.0/25", "10.0.0.192/26"])` -> `["10.0.0.0/25", "10.0.0.192/26"]`
- `aggregate_cidrs([])` -> `[]`
- `aggregate_cidrs(["10.0.0.0/33"])` fails with `"invalid cidr"`

## Kriv translation notes

- The TypeScript version throws `Error("invalid cidr")`; the Kriv version uses `fail "invalid cidr"` with the same message.
- Kriv has no character-code conversion or regular expressions. Digits are checked with `String.index_of` on `"0123456789"`, and addresses are formatted with `str.from_int`.
- All address arithmetic uses `Int` (64-bit), so the full `0.0.0.0/0` range and `2^32` block size fit without unsigned workarounds.
- There are no closures: parsing, range sorting, merging, and block splitting are top-level helpers.
