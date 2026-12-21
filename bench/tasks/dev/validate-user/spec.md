# Validate a user record

Implement `validateUser(user: UserInput): string[]` with:

```ts
export interface UserInput {
  name: unknown;
  email: unknown;
  age: unknown;
}
```

Check the three fields at runtime and collect error codes in this fixed order: name, email, age. Return `[]` when the record is valid.

Rules:
- `name`: must be a string whose trimmed length is from 1 to 50 inclusive. Otherwise add `"name:invalid"`.
- `email`: must be a string of length 3 to 254 with no whitespace, exactly one `@`, a non-empty local part, and a domain with at least one `.` where every dot-separated label is non-empty. Otherwise add `"email:invalid"`.
- `age`: must be a number that is an integer from 0 to 150 inclusive (not `NaN`, not a fraction, not a string). Otherwise add `"age:invalid"`.

Examples:
- `{ name: "Ada", email: "ada@example.com", age: 36 }` -> `[]`
- `{ name: "", email: "bad", age: -1 }` -> `["name:invalid", "email:invalid", "age:invalid"]`
- `{ name: "Ada", email: "a@b", age: 36 }` -> `["email:invalid"]`
- `{ name: "Ada", email: "a@b.co", age: 36.5 }` -> `["age:invalid"]`

The function is pure.
