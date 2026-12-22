# Validate a user record

Implement `fn validate_user(user: UserInput) -> [String]` with:

```kriv
type UserInput = { name: Json, email: Json, age: Json }
```

Check the three fields at runtime and collect error codes in this fixed order: name, email, age. Return `[]` when the record is valid. The function is pure.

Rules:
- `name`: must be `Json.Str` whose trimmed length is from 1 to 50 inclusive. Otherwise add `"name:invalid"`.
- `email`: must be `Json.Str` of length 3 to 254 with no whitespace, exactly one `@`, a non-empty local part, and a domain with at least one `.` where every dot-separated label is non-empty. Otherwise add `"email:invalid"`.
- `age`: must be `Json.Int` from 0 to 150 inclusive (not a `Json.Bool`, `Json.Str` or `Json.Null`). Otherwise add `"age:invalid"`.

Length is the number of Unicode scalars (`String.len`). Whitespace means the characters space, tab, carriage return and line feed.

Examples:
- `UserInput { name: Json.Str("Ada"), email: Json.Str("ada@example.com"), age: Json.Int(36) }` -> `[]`
- `UserInput { name: Json.Str(""), email: Json.Str("bad"), age: Json.Int(-1) }` -> `["name:invalid", "email:invalid", "age:invalid"]`
- `UserInput { name: Json.Str("Ada"), email: Json.Str("a@b"), age: Json.Int(36) }` -> `["email:invalid"]`
- `UserInput { name: Json.Str("Ada"), email: Json.Str("a@b.co"), age: Json.Bool(true) }` -> `["age:invalid"]`

## Kriv translation notes

- The TypeScript task takes `unknown` fields. Kriv has no `unknown`; each field is a `Json` value. "Is a string / integer / boolean" means the matching `Json` variant: `Json.Str`, `Json.Int`, `Json.Bool`; JSON null is `Json.Null`.
- Kriv v0 has no `Float`, `NaN` or `Infinity`. The TypeScript age cases `36.5`, `NaN`, `Infinity` and `undefined` cannot be written as `Json` values: `undefined` maps to `Json.Null` (the null case is already tested) and the non-integer number cases are replaced by `Json.Bool(true)`, so the wrong-type branch stays tested. "Integer" in this task is `Json.Int`, because no non-integer number exists.
- The email whitespace check covers space, tab, carriage return and line feed, because Kriv v0 has no character-class test.
