# Read a config with defaults

Implement these functions and types:

```ts
export interface FileSystem {
  readText(path: string): Promise<string | null>;
  writeText(path: string, text: string): Promise<void>;
}
export interface Config {
  host: string;
  port: number;
  debug: boolean;
}
export async function readConfig(fs: FileSystem, path: string): Promise<Config>;
```

Defaults: `{ host: "localhost", port: 8080, debug: false }`.

Rules:
- Call `fs.readText(path)`. If it returns `null`, return a new defaults object.
- Otherwise parse the text as JSON. The value must be a JSON object (not `null`, not an array, not a primitive). Otherwise throw `new Error("invalid config")`.
- Fields present in the object override the defaults. Absent fields keep the default. Unknown fields are ignored.
- When present: `host` must be a string, `port` must be a number that is an integer from 1 to 65535 inclusive, and `debug` must be a boolean. Any other value, including `null`, throws `new Error("invalid config")`.
- Return a new object with only `host`, `port`, and `debug`.

The file system is reached only through the `FileSystem` argument. The function is async.
