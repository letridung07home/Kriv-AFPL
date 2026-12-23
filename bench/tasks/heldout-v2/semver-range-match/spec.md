# Match semantic version ranges

Implement `satisfiesRange(version: string, range: string): boolean`.

The function reports whether a Semantic Versioning 2.0.0 version satisfies a range expression. Throw `new Error("invalid version")` for a malformed version and `new Error("invalid range")` for a malformed range. Validate the version first, so a bad version with a bad range reports `"invalid version"`.

## Versions

A valid version has this form:

`<major>.<minor>.<patch>[-<prerelease>][+<build>]`

- `<major>`, `<minor>` and `<patch>` are non-negative decimal integers with no leading zeros (only `0` may start with zero; `01` is invalid). Each part is required.
- `<prerelease>` is one or more dot-separated non-empty identifiers of ASCII letters, digits and hyphens (`[0-9A-Za-z-]`). An identifier made only of digits must have no leading zeros (only `0` is valid; `01` is invalid).
- `<build>` is one or more dot-separated non-empty identifiers of ASCII letters, digits and hyphens. Leading zeros are allowed in build identifiers.
- Build metadata is ignored for precedence and matching.
- Precedence compares major, minor and patch numerically. A version without a prerelease tag has higher precedence than one with a prerelease tag on the same core. Prerelease identifiers compare left to right: numeric identifiers compare numerically; numeric identifiers are lower than alphanumeric identifiers; alphanumeric identifiers compare by ASCII code; if all compared identifiers are equal, the longer list is higher.

## Ranges

A range is one or more comparator sets separated by `||`. A version satisfies the range when it satisfies any comparator set. Leading and trailing spaces and repeated spaces are allowed; tabs and other characters are not.

A comparator set is:

- a hyphen range `<low> - <high>` (spaces around `-` are required), and it must be the only comparator in its set; or
- one or more comparators separated by spaces, all of which must match (logical AND).

Range tokens do not take build metadata: a `+` anywhere in a range is invalid.

A version pattern has one to three dot-separated parts. Each part is either a non-negative decimal integer with no leading zeros, or a wildcard (`*`, `x` or `X`). A wildcard may not be followed by a numeric part (`1.x.3` and `x.1` are invalid; `1.x.x` is valid). A prerelease tag is allowed only on a full three-part numeric version. Partial versions and wildcards do not allow a prerelease tag.

Comparator meanings:

- `*`, `x`, `X`, `x.x`, `x.x.x` (also with `=`, `>=`, `<=`, `^` or `~` in front) match every non-prerelease version. `>*` and `<*` are invalid.
- Bare version or `=`:
  - full `M.m.p[-pre]` matches exactly that version;
  - `M.m` (or `M.m.x`) means `>=M.m.0 <M.(m+1).0`;
  - `M` (or `M.x`, `M.x.x`) means `>=M.0.0 <(M+1).0.0`.
- `>=`: full `>=M.m.p[-pre]`; `M.m` means `>=M.m.0`; `M` means `>=M.0.0`.
- `>`: full `>M.m.p[-pre]`; `M.m` (or `M.m.x`) means `>=(M).(m+1).0`; `M` (or `M.x`) means `>=(M+1).0.0`.
- `<`: full `<M.m.p[-pre]`; `M.m` (or `M.m.x`) means `<M.m.0`; `M` (or `M.x`) means `<M.0.0`.
- `<=`: full `<=M.m.p[-pre]`; `M.m` (or `M.m.x`) means `<M.(m+1).0`; `M` (or `M.x`) means `<(M+1).0.0`.
- `^`:
  - `^M.m.p[-pre]` means `>=M.m.p[-pre]` and `<` the next boundary: if `M > 0`, `<(M+1).0.0`; else if `m > 0`, `<0.(m+1).0`; else `<0.0.(p+1)`.
  - `^M.m` (or `^M.m.x`) means `>=M.m.0` and, if `M > 0`, `<(M+1).0.0`, else `<0.(m+1).0`.
  - `^M` (or `^M.x`) means `>=M.0.0 <(M+1).0.0`.
- `~`:
  - `~M.m.p[-pre]` means `>=M.m.p[-pre] <M.(m+1).0`;
  - `~M.m` (or `~M.m.x`) means `>=M.m.0 <M.(m+1).0`;
  - `~M` (or `~M.x`) means `>=M.0.0 <(M+1).0.0`.
- Hyphen range `<low> - <high>`:
  - endpoints are numeric one- to three-part versions, optionally with a prerelease tag on a full version; wildcards are invalid;
  - the lower bound is `>=` the low endpoint with missing minor and patch parts taken as `0`;
  - the upper bound is `<=` the high endpoint when it has all three parts; `<M.(m+1).0` when it has major and minor; `<(M+1).0.0` when it has only major.

### Prerelease rule

A version with a prerelease tag satisfies a comparator set only when at least one comparator in that set (including bounds produced by `^`, `~` and hyphen ranges) has a prerelease tag with the same major, minor and patch numbers as the version. This applies to `*` and to every operator.

Examples:

- `satisfiesRange("1.2.3", "1.2.3")` -> `true`
- `satisfiesRange("1.2.4", "^1.2.3")` -> `true`
- `satisfiesRange("2.0.0", "^1.2.3")` -> `false`
- `satisfiesRange("0.2.9", "^0.2.3")` -> `true`
- `satisfiesRange("0.3.0", "^0.2.3")` -> `false`
- `satisfiesRange("1.2.9", "~1.2.3")` -> `true`
- `satisfiesRange("1.3.0", "~1.2.3")` -> `false`
- `satisfiesRange("2.3.9", "1.2 - 2.3")` -> `true`
- `satisfiesRange("1.2.4-beta.1", ">=1.2.3")` -> `false`
- `satisfiesRange("1.2.3-beta.2", ">=1.2.3-beta.1 <2.0.0")` -> `true`
- `satisfiesRange("1.2.4-beta.1", ">=1.2.3-beta.1 <2.0.0")` -> `false`
- `satisfiesRange("1.2.3+build.7", "=1.2.3")` -> `true`

The function is pure.
