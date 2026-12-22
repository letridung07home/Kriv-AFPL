# M3 decisions (world and fake tests)

Status: M3 complete (2026-12-22). Scope: the six world capabilities (`console`, `fs`, `http`, `net`, `random`, `time`) work in `kriv build` and `kriv run` with real providers, and in `kriv test` with fake providers. Tests run isolated, in a fixed order, with a timeout. The v0 spec ([reference](../kriv/spec/reference.md), [stdlib](../kriv/spec/stdlib.md), [errors](../kriv/spec/errors.md)) did not change.

## Two runtimes

- `kriv/compiler/build.rs` builds the runtime twice with raw `rustc`: `libkriv_runtime.a` (real providers, `world_real.rs`) and `libkriv_runtime_fake.a` (`--cfg kriv_fake`, `world_fake.rs` only). `world.rs` is the single C ABI; it selects the provider at compile time. Both libraries and the header are embedded in the `kriv` binary.
- `kriv build` and `kriv run` link the real library only. `kriv test` links the fake library only: the real transport code is not in that library, and the `kriv_fake_*` functions (`fake.clock`, `fake.seed`, `fake.file`, `fake.http`, `fake.output`, `fake.requests`, `fake.sleeps`, `fake.random`, `fake.random_calls`) exist only in the fake library.
- `net` has no fake provider. A test block whose needs include `net` fails to check with KRV-E401 `test needs net, which has no fake provider`. Test blocks have no `needs` clause; their needs come from the calls they can reach.
- `Tcp` is a new heap handle (tag `K_TCP`, with the same refcount header as the other heap types). In real mode it holds a `TcpStream` and a `BufReader`; dropping the last reference closes the socket, so a connection opened and closed in a loop does not leak file descriptors.

## Real providers (`build`, `run`)

- `console.print`: `text` and `\n` to stdout, flushed after each line.
- `fs`: paths are relative to the process working folder. The path rules match tests: relative, `/` separators, no leading `/`, no `..` segment, no empty segment; `fs.list("")` is the working folder. `fs.read_text` returns `null` when the file is missing. `fs.write_text` needs the parent folder to exist. `fs.exists` is true for files only. `fs.list` returns file names only, sorted by scalar order. Failures are KRV-R005 `io error: ...`; a missing folder in `fs.write_text` or `fs.list` is `io error: no such folder {folder}`, and `fs.read_text` or `fs.write_text` of a folder is `io error: is a folder {path}` in both modes. `fs.read_text`, `fs.write_text`, and `fs.list` fail with `io error: is a file {file}` when the path goes through an existing file (for example `a.txt/sub`), where `{file}` is the first file in the path (`a.txt`); `fs.list` of an existing file is also `is a file {path}`. The fake provider gives the same code and text for these path errors.
- `http.request`: plain HTTP/1.1 over a `TcpStream` for `http://` URLs (IPv6 hosts in brackets work). A `?query` or `#` after the host starts the request path (`http://host?q=1` sends `/?q=1`). It sends the method, path, `Host`, the caller's headers, `Content-Length` when there is a body, and `Connection: close`. It reads until close with a 60 s read timeout; the body comes from `Content-Length`, chunked transfer encoding, or end of stream. Redirects are not followed. There is no TLS in v0: an `https://` URL fails with KRV-R006 `http error: unsupported URL ...`. Any failure (bad URL, connect, I/O, malformed response) is KRV-R006 `http error: ...`. A 4xx or 5xx status is a normal `HttpResponse`.
- `net.connect` opens a `TcpStream`. A port outside 0..65535 is KRV-R004 `invalid argument to net.connect: port {p} out of range`. `Tcp.send` writes the UTF-8 bytes. `Tcp.recv_line` returns the next line without `\n`, a final line without `\n` at end of stream, or `null` at end of stream with no data. `Tcp.close` shuts the socket down; a second close is a no-op. Send or receive on a closed connection, and connect, send, or receive I/O failures, are KRV-R008 `network error: ...`.
- `time.now_ms`: UTC epoch milliseconds. `time.sleep` sleeps for `ms`; `ms < 0` is KRV-R004.
- `random.int`: SplitMix64 seeded from OS entropy once per thread; `n <= 0` is KRV-R004.

## Fake providers (`test`)

Each test starts with fresh state: clock 0, seed 0, no script, empty files, no routes, empty logs.

- `console.print` appends to the captured console (`fake.output()`). Nothing reaches stdout.
- `time.now_ms` is the fake clock, starting at 0. `time.sleep` adds `ms` to the clock, records it for `fake.sleeps()`, and does not wait. `ms < 0` is KRV-R004 and is not recorded. `fake.clock` sets the clock to any `Int`, including a negative value.
- `random.int` follows `kriv/spec/stdlib.md` exactly: SplitMix64 from the state set by `fake.seed`. Pinned values with seed 0: `random.int(1000)` is 535, the next `random.int(1000)` is 700, then `random.int(2)` is 1; `random.int(1)` consumes one draw. `fake.random(values)` sets a script; each call takes the next value and checks `0 <= value < n`. `n <= 0`, an out-of-range value, or a spent script is KRV-R004 (`invalid argument to random.int: ...`). `fake.seed` does not clear a script. `fake.random_calls()` records the `n` of every call, including failed calls.
- `fs` is an in-memory list of `(path, text)`. A folder exists while some file path starts with `folder/`; `fake.file` writes a file without checking folders. Path errors are KRV-R005 `io error: invalid path {p}`. `fs.write_text` into a folder with no files is KRV-R005 `io error: no such folder {folder}`; to an existing folder path it is KRV-R005 `io error: is a folder {path}`. `fs.list` of a folder with no files is KRV-R005 `io error: no such folder {folder}`; a folder that holds only nested files lists as `[]`. `fs.read_text` of a folder path is KRV-R005 `io error: is a folder {path}`; of a missing file it is `null`. `fs.read_text`, `fs.write_text`, and `fs.list` fail with KRV-R005 `io error: is a file {file}` for a path through a file (for example `plain.txt/sub`), and `fs.list` of an existing file fails with `io error: is a file {path}`. `fs.exists` is true for exact file paths only. `fs.list` returns direct file names sorted by scalar order; `fs.list("")` is the root. The files are discarded when the test ends.
- `http.request` records every call first (method, url, copy of headers, body), then looks up the route for exact `(method, url)`. `fake.http` appends to that route's queue. A call takes the front response while more than one remains; the last response repeats. A missing route is KRV-R007 `no fake route: {method} {url}`; the call still counts for `fake.requests()`. `fake.requests()` builds new `HttpRequest` values on each call (copies).

## Test runner

- On Unix, each test runs in its own child process (`fork`). The child gets a fresh address space and `kriv_test_prepare` resets the fake world. A test cannot change another test's fake world, heap values, or runtime state.
- The child sends one result record over a pipe; the parent decodes the same `TestResult` and keeps the KRV-T001..T004 reporting from M2. An uncaught runtime failure in a test (for example KRV-R007 with no fake route) is KRV-T004 `unexpected runtime failure`; `actual` and `detail` keep the original code and message. A child that exits without a result is KRV-T004 with `test process exited without a result` and line 0.
- Timeout: the parent waits with a deadline, 5000 ms by default. `KRIV_TEST_TIMEOUT_MS` overrides it; the value must parse as an unsigned integer above 0, else the default applies. On timeout the parent kills the child with `SIGKILL` and reports KRV-T005 `test timed out` with line = the `test` line and detail `limit: {N} ms`.
- Non-Unix fallback: if `fork` is not available or fails, the test runs in the same process and order, with `kriv_test_prepare` between tests, but without isolation and without a timeout.
- Order: `kriv test` runs all tests in the entry file and its imports twice: pass 0 forward, pass 1 reversed. Results must match; a mismatch is KRV-T006 `test result changed on rerun`.

## Tests, example, and checks

- `kriv/examples/world/app.kriv` is a small program with 7 tests: HTTP retry with queued `fake.http` routes, a missing route that names the method and URL, fake files with the fake clock and console capture, a seed check, a random script check, and two isolation tests. `kriv test` passes 7 tests in both passes and gives the same report on repeated runs. `kriv build` and `kriv run` use the real providers.
- `kriv/compiler/tests/m3.rs` has 13 integration tests: a real world program (build and run), real `fs.list` and file-only `fs.exists`, fake determinism, isolation and reversed pass, SplitMix64 pinned values and script errors (including `fake.random_calls()` for `n <= 0`), fake HTTP routes and request copies, an uncaught missing route with method and URL, `net` E401, timeout T005 with its limit, fake fs/time and pure runtime errors (including reading a folder), real HTTP (including a query URL) and TCP against a local server, real failure codes (R004, R005, R006, R008), a `Tcp` handle passed through a helper and closed in a loop under a low file descriptor limit, and the world example.
- `kriv/compiler/tests/m2.rs` still has 13 integration tests. The old M3-stub test is now `world_calls_check_and_build_in_m3`: world calls check, build, and print `hi`.

## Not done or limited

- Bench Kriv task files: `docs/m1-decisions.md` notes that M2/M3 add Kriv task files for the dev and held-out sets. They are not added: the bench harness is TypeScript-only. The fake API keeps the section 7 mapping (`fake.random(values)` + `fake.random_calls()`, queued `fake.http` routes + `fake.requests()` + `fake.sleeps()`).
- Real HTTP has no TLS and does not follow redirects; it is HTTP/1.1 only. Tests use a local server; the public internet was not tested.
- Test isolation and timeout use `fork()`. On a non-Unix system, tests run in-process without a timeout.
- There is no CLI flag for the timeout; use `KRIV_TEST_TIMEOUT_MS`.
