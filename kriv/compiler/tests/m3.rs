//! M3 integration tests: world providers (real and fake), isolation, timeout, E401.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::thread;

fn kriv() -> &'static str {
    env!("CARGO_BIN_EXE_kriv")
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(kriv()).args(args).current_dir(cwd).output().expect("run kriv")
}

fn run_env(args: &[&str], cwd: &Path, envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(kriv());
    cmd.args(args).current_dir(cwd);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("run kriv")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn world_program_runs_with_real_providers() {
    let work = work_dir("m3-real");
    fs::create_dir_all(work.join("data")).unwrap();
    fs::write(work.join("data/existing.txt"), "kept").unwrap();
    fs::write(
        work.join("real.kriv"),
        r#"fn main() needs { console, fs, random, time } {
  console.print("hello world")
  fs.write_text("top.txt", "root")
  let top = fs.read_text("top.txt")
  if top != null {
    console.print("top=" + top)
  }
  if fs.exists("nope.txt") {
    console.print("bad")
  } else {
    console.print("missing")
  }
  if fs.exists("top.txt") {
    console.print("exists")
  }
  let now = time.now_ms()
  if now > 0 {
    console.print("clock")
  }
  let r = random.int(10)
  if r >= 0 and r < 10 {
    console.print("random")
  }
  if fs.read_text("nope.txt") == null {
    console.print("null")
  }
  time.sleep(1)
}
"#,
    )
    .unwrap();

    let chk = run(&["check", "real.kriv"], &work);
    assert!(chk.status.success(), "check failed: {}", stderr(&chk));

    let b = run(&["build", "real.kriv"], &work);
    assert!(b.status.success(), "build failed: {}", stderr(&b));
    let bin = work.join("real");
    let ran = Command::new(&bin).current_dir(&work).output().expect("run binary");
    assert!(ran.status.success(), "binary failed: {}", stderr(&ran));
    assert_eq!(
        stdout(&ran).trim().lines().collect::<Vec<_>>(),
        vec!["hello world", "top=root", "missing", "exists", "clock", "random", "null"]
    );
    assert_eq!(fs::read_to_string(work.join("top.txt")).unwrap(), "root");

    let r = run(&["run", "real.kriv"], &work);
    assert!(r.status.success(), "kriv run failed: {}", stderr(&r));
    assert!(stdout(&r).starts_with("hello world\n"));
}

#[test]
fn real_fs_list_sorted_and_writes_into_existing_folder() {
    let work = work_dir("m3-real-fs");
    fs::create_dir_all(work.join("folder/sub")).unwrap();
    fs::write(work.join("folder/b.txt"), "b").unwrap();
    fs::write(work.join("folder/a.txt"), "a").unwrap();
    fs::write(
        work.join("app.kriv"),
        r#"fn main() needs { console, fs } {
  let names = fs.list("folder")
  console.print(names.join(","))
  if fs.exists("folder") {
    console.print("folder=true")
  } else {
    console.print("folder=false")
  }
  fs.write_text("folder/new.txt", "n")
  let text = fs.read_text("folder/new.txt")
  if text != null {
    console.print("new=" + text)
  }
  let names2 = fs.list("folder")
  console.print(names2.join(","))
  if fs.exists("folder/new.txt") {
    console.print("file=true")
  }
  let root_names = fs.list("")
  console.print(str.from_int(root_names.len))
}
"#,
    )
    .unwrap();
    let r = run(&["run", "app.kriv"], &work);
    assert!(r.status.success(), "kriv run failed: {}", stderr(&r));
    assert_eq!(
        stdout(&r).trim().lines().collect::<Vec<_>>(),
        vec!["a.txt,b.txt", "folder=false", "new=n", "a.txt,b.txt,new.txt", "file=true", "1"]
    );

    fs::write(
        work.join("read_folder.kriv"),
        r#"fn main() needs { fs } {
  let text = fs.read_text("folder")
  let _ = text
}
"#,
    )
    .unwrap();
    let r = run(&["run", "read_folder.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "reading a folder must fail run");
    assert!(stderr(&r).contains("KRV-R005"), "expected R005: {}", stderr(&r));
    assert!(
        stderr(&r).contains("io error: is a folder folder"),
        "stderr: {}",
        stderr(&r)
    );

    fs::write(
        work.join("read_through.kriv"),
        r#"fn main() needs { fs } {
  let text = fs.read_text("folder/b.txt/sub")
  let _ = text
}
"#,
    )
    .unwrap();
    let r = run(&["run", "read_through.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "reading through a file must fail run");
    assert!(stderr(&r).contains("KRV-R005"), "expected R005: {}", stderr(&r));
    assert!(
        stderr(&r).contains("io error: is a file folder/b.txt"),
        "stderr: {}",
        stderr(&r)
    );

    for (name, body, expected) in [
        (
            "list_file.kriv",
            "fn main() needs { fs } {\n  let names = fs.list(\"folder/b.txt\")\n  let _ = names\n}\n",
            "io error: is a file folder/b.txt",
        ),
        (
            "list_through.kriv",
            "fn main() needs { fs } {\n  let names = fs.list(\"folder/b.txt/sub\")\n  let _ = names\n}\n",
            "io error: is a file folder/b.txt",
        ),
        (
            "write_through.kriv",
            "fn main() needs { fs } {\n  fs.write_text(\"folder/b.txt/sub\", \"x\")\n}\n",
            "io error: is a file folder/b.txt",
        ),
        (
            "write_folder.kriv",
            "fn main() needs { fs } {\n  fs.write_text(\"folder\", \"x\")\n}\n",
            "io error: is a folder folder",
        ),
    ] {
        fs::write(work.join(name), body).unwrap();
        let r = run(&["run", name], &work);
        assert_eq!(r.status.code(), Some(1), "{} must fail run", name);
        assert!(stderr(&r).contains("KRV-R005"), "{}: expected R005: {}", name, stderr(&r));
        assert!(stderr(&r).contains(expected), "{}: stderr: {}", name, stderr(&r));
    }
    assert_eq!(fs::read_to_string(work.join("folder/b.txt")).unwrap(), "b");
}

#[test]
fn fake_world_tests_are_deterministic_isolated_and_reversed() {
    let work = work_dir("m3-fake");
    fs::write(
        work.join("app.kriv"),
        r#"fn greet(name: String) -> String needs { console, time } {
  console.print("hi " + name)
  return name + "@" + str.from_int(time.now_ms())
}

fn main() {
}

test "first uses world" {
  fake.clock(1000)
  fake.random([3])
  expect greet("bob") == "bob@1000"
  expect fake.output() == ["hi bob"]
  let none: [Int] = []
  expect fake.random_calls() == none
  fake.file("notes/a.txt", "alpha")
  let text = fs.read_text("notes/a.txt")
  expect text != null and text == "alpha"
  expect fs.read_text("notes/none.txt") == null
  expect fs.exists("notes/a.txt")
  expect fs.list("notes") == ["a.txt"]
  fs.write_text("notes/b.txt", "beta")
  expect fs.list("notes") == ["a.txt", "b.txt"]
  time.sleep(50)
  expect time.now_ms() == 1050
  expect fake.sleeps() == [50]
}

test "second starts fresh" {
  expect time.now_ms() == 0
  let no_output: [String] = []
  expect fake.output() == no_output
  let none: [Int] = []
  expect fake.sleeps() == none
  expect fs.exists("notes/a.txt") == false
  expect fs.read_text("notes/a.txt") == null
  let no_files: [String] = []
  expect fs.list("") == no_files
  expect random.int(1000) == 535
}

test "third starts fresh too" {
  expect time.now_ms() == 0
  let no_files: [String] = []
  expect fs.list("") == no_files
}
"#,
    )
    .unwrap();
    let first = run(&["test", "--json", "app.kriv"], &work);
    assert!(
        first.status.success(),
        "fake world tests failed: {}{}",
        stdout(&first),
        stderr(&first)
    );
    let text = stdout(&first);
    assert!(text.contains("\"ok\":true"), "json report not ok: {}", text);
    assert!(text.contains("\"name\":\"first uses world\""));
    assert!(text.contains("\"name\":\"second starts fresh\""));
    assert!(text.contains("\"name\":\"third starts fresh too\""));

    // Same result twice: repeated runs and the reverse pass give the same report.
    let second = run(&["test", "--json", "app.kriv"], &work);
    assert_eq!(stdout(&first), stdout(&second), "test report changed between runs");
    let plain = run(&["test", "app.kriv"], &work);
    assert!(plain.status.success(), "plain test run failed: {}{}", stdout(&plain), stderr(&plain));
    assert!(stdout(&plain).contains("3 test(s): 3 passed, 0 failed"), "{}", stdout(&plain));
    assert!(!stdout(&plain).contains("hi bob"), "fake console output leaked to stdout");
}

#[test]
fn fake_random_matches_splitmix64_and_scripts() {
    let work = work_dir("m3-random");
    fs::write(
        work.join("app.kriv"),
        r#"fn main() {
}

test "splitmix64 defaults" {
  expect random.int(1000) == 535
  expect random.int(1000) == 700
  expect random.int(2) == 1
  expect fake.random_calls() == [1000, 1000, 2]
  fake.seed(0)
  expect random.int(1) == 0
  expect random.int(1000) == 700
}

test "splitmix64 seed" {
  fake.seed(42)
  let a = random.int(100)
  let b = random.int(100)
  expect a >= 0 and a < 100
  expect b >= 0 and b < 100
  fake.seed(42)
  expect random.int(100) == a
  expect random.int(100) == b
  expect fake.random_calls() == [100, 100, 100, 100]
}

test "scripted values and errors" {
  fake.random([1, 0])
  expect random.int(4) == 1
  expect random.int(4) == 0
  expect fake.random_calls() == [4, 4]
  expect_fail random.int(4), "invalid argument to random.int: script ran out"
  expect_fail random.int(0), "invalid argument to random.int: n must be positive"
  fake.random([5])
  expect_fail random.int(3), "invalid argument to random.int: value 5 out of range for n 3"
  fake.random([0])
  expect random.int(1) == 0
  expect fake.random_calls() == [4, 4, 4, 0, 3, 1]
}
"#,
    )
    .unwrap();
    let t = run(&["test", "app.kriv"], &work);
    assert!(t.status.success(), "random tests failed: {}{}", stdout(&t), stderr(&t));
    assert!(stdout(&t).contains("3 test(s): 3 passed, 0 failed"), "{}", stdout(&t));
}

#[test]
fn fake_http_routes_queue_requests_and_no_route() {
    let work = work_dir("m3-http");
    fs::write(
        work.join("app.kriv"),
        r#"fn get(url: String, headers: Map<String>) -> HttpResponse needs { http } {
  return http.request(HttpRequest { method: "GET", url: url, headers: headers, body: null })
}

fn main() {
}

test "route queue repeats the last response" {
  fake.http("GET", "https://api.test/u", 200, "one")
  fake.http("GET", "https://api.test/u", 503, "busy")
  let headers: Map<String> = { "accept": "text/plain" }
  let first = get("https://api.test/u", headers)
  expect first.status == 200
  expect first.body == "one"
  let accept_in = headers.get("accept")
  expect accept_in != null and accept_in == "text/plain"
  let second = get("https://api.test/u", headers)
  expect second.status == 503
  expect second.body == "busy"
  let third = get("https://api.test/u", headers)
  expect third.status == 503
  expect third.body == "busy"
  let reqs = fake.requests()
  expect reqs.len == 3
  expect reqs[0].method == "GET"
  expect reqs[0].url == "https://api.test/u"
  let accept = reqs[0].headers.get("accept")
  expect accept != null and accept == "text/plain"
  expect reqs[0].body == null
  expect fake.requests()[2].url == "https://api.test/u"
}

test "missing route fails with method and url" {
  let headers: Map<String> = {}
  expect_fail http.request(HttpRequest { method: "POST", url: "https://api.test/missing", headers: headers, body: "x" }), "no fake route: POST https://api.test/missing"
  let reqs = fake.requests()
  expect reqs.len == 1
  let body = reqs[0].body
  expect body != null and body == "x"
  expect reqs[0].headers.len == 0
}

test "method is part of the route key" {
  fake.http("POST", "https://api.test/u", 201, "made")
  let headers: Map<String> = {}
  let resp = http.request(HttpRequest { method: "POST", url: "https://api.test/u", headers: headers, body: null })
  expect resp.status == 201
  expect resp.body == "made"
  expect_fail get("https://api.test/u", headers), "no fake route: GET https://api.test/u"
}

test "recorded request copies headers" {
  fake.http("GET", "https://api.test/copy", 200, "ok")
  let headers: Map<String> = { "x-key": "before" }
  let resp = get("https://api.test/copy", headers)
  expect resp.status == 200
  headers.set("x-key", "after")
  headers.set("x-extra", "new")
  let reqs = fake.requests()
  let saved = reqs[0].headers.get("x-key")
  expect saved != null and saved == "before"
  expect reqs[0].headers.has("x-extra") == false
  let now = headers.get("x-key")
  expect now != null and now == "after"
}
"#,
    )
    .unwrap();
    let t = run(&["test", "app.kriv"], &work);
    assert!(t.status.success(), "http fake tests failed: {}{}", stdout(&t), stderr(&t));
    assert!(stdout(&t).contains("4 test(s): 4 passed, 0 failed"), "{}", stdout(&t));
}

#[test]
fn uncaught_network_call_reports_method_and_url() {
    let work = work_dir("m3-no-route");
    fs::write(
        work.join("app.kriv"),
        r#"fn main() {
}

test "no route" {
  let headers: Map<String> = {}
  let r = http.request(HttpRequest { method: "GET", url: "https://api.test/x", headers: headers, body: null })
  expect r.status == 200
}
"#,
    )
    .unwrap();
    let t = run(&["test", "app.kriv"], &work);
    assert_eq!(t.status.code(), Some(1), "a test with no fake route must fail");
    let out = stdout(&t);
    assert!(out.contains("KRV-T004"), "expected unexpected runtime failure: {}", out);
    assert!(out.contains("KRV-R007"), "expected R007: {}", out);
    assert!(
        out.contains("no fake route: GET https://api.test/x"),
        "expected method and URL in the failure: {}",
        out
    );
    let tj = run(&["test", "--json", "app.kriv"], &work);
    let j = stdout(&tj);
    assert!(j.contains("\"code\":\"KRV-T004\""), "json failure code: {}", j);
    assert!(j.contains("no fake route: GET https://api.test/x"), "json failure detail: {}", j);
}

#[test]
fn test_needing_net_fails_with_e401() {
    let work = work_dir("m3-e401");
    fs::write(
        work.join("app.kriv"),
        r#"fn fetch() -> String | Null needs { net } {
  let t = net.connect("127.0.0.1", 80)
  let line = t.recv_line()
  t.close()
  return line
}

fn main() {
}

test "net in test" {
  let line = fetch()
}
"#,
    )
    .unwrap();
    let chk = run(&["check", "--json", "app.kriv"], &work);
    assert_eq!(chk.status.code(), Some(1), "net in a test must fail to check");
    let txt = stdout(&chk);
    assert!(txt.contains("KRV-E401"), "missing E401: {}", txt);
    assert!(
        txt.contains("\"message\":\"test needs net, which has no fake provider\""),
        "bad E401 message: {}",
        txt
    );
    let t = run(&["test", "app.kriv"], &work);
    assert_eq!(t.status.code(), Some(1));
    assert!(stdout(&t).contains("KRV-E401") || stderr(&t).contains("KRV-E401"));
}

#[test]
fn test_timeout_reports_t005_with_limit() {
    let work = work_dir("m3-timeout");
    fs::write(
        work.join("app.kriv"),
        r#"fn main() {
}

test "fast" {
  expect 1 + 1 == 2
}

test "spins forever" {
  let x = 0
  for i in 0..9223372036854775807 {
    x = x + 1
  }
  expect x == 0
}
"#,
    )
    .unwrap();
    let t = run_env(&["test", "app.kriv"], &work, &[("KRIV_TEST_TIMEOUT_MS", "250")]);
    assert_eq!(t.status.code(), Some(1), "timeout test must fail");
    let out = stdout(&t);
    assert!(out.contains("PASS  fast"), "fast test should pass: {}", out);
    assert!(out.contains("FAIL  spins forever"), "hanging test should fail: {}", out);
    assert!(out.contains("KRV-T005"), "missing T005: {}", out);
    assert!(out.contains("test timed out"), "missing timeout message: {}", out);
    assert!(out.contains("limit: 250 ms"), "missing limit: {}", out);
    assert!(out.contains("2 test(s): 1 passed, 1 failed"), "bad summary: {}", out);

    let tj = run_env(&["test", "--json", "app.kriv"], &work, &[("KRIV_TEST_TIMEOUT_MS", "250")]);
    let j = stdout(&tj);
    assert!(j.contains("\"code\":\"KRV-T005\""), "json T005: {}", j);
    assert!(j.contains("limit: 250 ms"), "json T005 limit: {}", j);
}

#[test]
fn fake_fs_time_and_pure_runtime_errors() {
    let work = work_dir("m3-errors");
    fs::write(
        work.join("app.kriv"),
        r#"fn main() {
}

test "fs errors" {
  expect_fail fs.read_text("../x"), "io error: invalid path ../x"
  expect_fail fs.read_text("/abs"), "io error: invalid path /abs"
  expect_fail fs.write_text("../x", "a"), "io error: invalid path ../x"
  expect_fail fs.write_text("missing/x.txt", "a"), "io error: no such folder missing"
  expect_fail fs.list("missing"), "io error: no such folder missing"
  fake.file("folder/a.txt", "1")
  expect_fail fs.read_text("folder"), "io error: is a folder folder"
  expect fs.read_text("fol") == null
  expect_fail fs.read_text("folder/"), "io error: invalid path folder/"
  expect_fail fs.write_text("folder/sub/b.txt", "2"), "io error: no such folder folder/sub"
  fs.write_text("folder/b.txt", "2")
  expect fs.list("folder") == ["a.txt", "b.txt"]
  let empty: [String] = []
  expect fs.list("") == empty
  fake.file("nested/x/y.txt", "y")
  expect_fail fs.read_text("nested"), "io error: is a folder nested"
  expect_fail fs.read_text("nested/x"), "io error: is a folder nested/x"
  let deep = fs.read_text("nested/x/y.txt")
  expect deep != null and deep == "y"
  expect fs.read_text("nested/none.txt") == null
  fake.file("top.txt", "t")
  expect fs.list("") == ["top.txt"]
  fake.file("plain.txt", "p")
  expect_fail fs.read_text("plain.txt/sub"), "io error: is a file plain.txt"
  expect_fail fs.read_text("plain.txt/sub/deep.txt"), "io error: is a file plain.txt"
  expect_fail fs.read_text("nested/x/y.txt/sub"), "io error: is a file nested/x/y.txt"
  let plain = fs.read_text("plain.txt")
  expect plain != null and plain == "p"
  expect fs.read_text("plain.txt2") == null
  fs.write_text("plain.txt", "p2")
  let updated = fs.read_text("plain.txt")
  expect updated != null and updated == "p2"
  expect_fail fs.write_text("plain.txt/sub", "x"), "io error: is a file plain.txt"
  expect_fail fs.write_text("plain.txt/sub/deep.txt", "x"), "io error: is a file plain.txt"
  expect_fail fs.write_text("nested/x/y.txt/sub", "x"), "io error: is a file nested/x/y.txt"
  expect_fail fs.write_text("gone/x.txt", "x"), "io error: no such folder gone"
  expect_fail fs.list("plain.txt"), "io error: is a file plain.txt"
  expect_fail fs.list("plain.txt/sub"), "io error: is a file plain.txt"
  expect_fail fs.list("plain.txt/sub/deep"), "io error: is a file plain.txt"
  expect_fail fs.list("nested/x/y.txt/sub"), "io error: is a file nested/x/y.txt"
  expect_fail fs.list("gone"), "io error: no such folder gone"
  expect fs.list("nested") == empty
  expect_fail fs.write_text("folder", "x"), "io error: is a folder folder"
  expect_fail fs.write_text("nested", "x"), "io error: is a folder nested"
  expect_fail fs.write_text("nested/x", "x"), "io error: is a folder nested/x"
  expect fs.list("folder") == ["a.txt", "b.txt"]
  expect fs.list("nested") == empty
  fake.missing_file("ghost/only.txt")
  expect fs.list("ghost") == ["only.txt"]
  expect fs.exists("ghost/only.txt") == false
  expect fs.read_text("ghost/only.txt") == null
  expect_fail fs.read_text("ghost/only.txt/sub"), "io error: is a file ghost/only.txt"
  expect_fail fs.list("ghost/only.txt"), "io error: is a file ghost/only.txt"
  fs.write_text("ghost/only.txt", "now")
  let ghost = fs.read_text("ghost/only.txt")
  expect ghost != null and ghost == "now"
  expect fs.exists("ghost/only.txt") == true
  fake.missing_file("ghost/only.txt")
  expect fs.read_text("ghost/only.txt") == null
  expect fs.exists("ghost/only.txt") == false
  expect fs.list("ghost") == ["only.txt"]
  fake.missing_file("ghost/second.txt")
  fake.file("ghost/second.txt", "two")
  let second = fs.read_text("ghost/second.txt")
  expect second != null and second == "two"
  expect fs.list("ghost") == ["only.txt", "second.txt"]
  expect_fail fake.missing_file("../bad"), "io error: invalid path ../bad"
}

test "time errors" {
  expect_fail time.sleep(-1), "invalid argument to time.sleep: negative duration"
  fake.clock(-50)
  expect time.now_ms() == -50
  time.sleep(25)
  expect time.now_ms() == -25
  expect fake.sleeps() == [25]
  expect_fail time.sleep(-2), "invalid argument to time.sleep: negative duration"
  expect fake.sleeps() == [25]
}

test "pure runtime errors" {
  expect_fail json.stringify(Json.Null, -1), "invalid argument to json.stringify: indent < 0"
  expect_fail random.int(0), "invalid argument to random.int: n must be positive"
  expect_fail "a".split(""), "invalid argument to split: empty separator"
}
"#,
    )
    .unwrap();
    let t = run(&["test", "app.kriv"], &work);
    assert!(t.status.success(), "fake error tests failed: {}{}", stdout(&t), stderr(&t));
    assert!(stdout(&t).contains("3 test(s): 3 passed, 0 failed"), "{}", stdout(&t));
}

#[test]
fn real_http_and_net_providers_work_against_a_local_server() {
    let work = work_dir("m3-net");
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen_srv = Arc::clone(&seen);
    thread::spawn(move || {
        for stream in listener.incoming().take(3) {
            let Ok(mut sock) = stream else { continue };
            let seen = Arc::clone(&seen_srv);
            thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let mut acc = String::new();
                let mut pending = String::new();
                let mut echo_in = String::new();
                let mut echoed_lines = 0usize;
                loop {
                    let n = match sock.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => n,
                    };
                    let chunk = String::from_utf8_lossy(&buf[..n]).into_owned();
                    if acc.is_empty() && chunk.starts_with("GET ") {
                        acc.push_str(&chunk);
                        if acc.contains("\r\n\r\n") {
                            seen.lock().unwrap().push(acc.clone());
                            let body = "world";
                            let resp = format!(
                                "HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                body.len(),
                                body
                            );
                            let _ = sock.write_all(resp.as_bytes());
                            let _ = sock.flush();
                            break;
                        }
                    } else {
                        echo_in.push_str(&chunk);
                        pending.push_str(&chunk);
                        let mut done = false;
                        while let Some(pos) = pending.find('\n') {
                            let line: String = pending.drain(..pos + 1).collect();
                            let trimmed = line.trim_end_matches('\n');
                            if !trimmed.is_empty() {
                                let _ = sock.write_all(format!("echo:{}\n", trimmed).as_bytes());
                                echoed_lines += 1;
                            }
                            if echoed_lines >= 2 {
                                done = true;
                            }
                        }
                        let _ = sock.flush();
                        if done {
                            break;
                        }
                    }
                }
                if !echo_in.is_empty() {
                    seen.lock().unwrap().push(echo_in);
                }
            });
        }
    });
    fs::write(
        work.join("app.kriv"),
        format!(
            r#"fn main() needs {{ console, http, net }} {{
  let headers: Map<String> = {{ "accept": "text/plain" }}
  let r = http.request(HttpRequest {{ method: "GET", url: "http://127.0.0.1:{port}/hello", headers: headers, body: null }})
  console.print("status=" + str.from_int(r.status))
  console.print("body=" + r.body)
  let r2 = http.request(HttpRequest {{ method: "GET", url: "http://127.0.0.1:{port}?q=1", headers: headers, body: null }})
  console.print("status2=" + str.from_int(r2.status))
  let t = net.connect("127.0.0.1", {port})
  t.send("ping\npong\n")
  let line = t.recv_line()
  if line != null {{
    console.print("line1=" + line)
  }}
  let line2 = t.recv_line()
  if line2 != null {{
    console.print("line2=" + line2)
  }}
  let line3 = t.recv_line()
  if line3 == null {{
    console.print("eof")
  }}
  t.close()
}}
"#
        ),
    )
    .unwrap();
    let r = run(&["run", "app.kriv"], &work);
    assert!(r.status.success(), "real http/net program failed: {}", stderr(&r));
    assert_eq!(
        stdout(&r).trim().lines().collect::<Vec<_>>(),
        vec!["status=201", "body=world", "status2=201", "line1=echo:ping", "line2=echo:pong", "eof"]
    );
    let requests = seen.lock().unwrap().clone();
    assert_eq!(requests.len(), 3, "server saw {} connections", requests.len());
    assert!(requests[0].starts_with("GET /hello HTTP/1.1"), "bad HTTP request: {}", requests[0]);
    assert!(requests[0].contains("accept: text/plain"), "request headers missing: {}", requests[0]);
    assert!(requests[1].starts_with("GET /?q=1 HTTP/1.1"), "query URL request: {}", requests[1]);
    assert!(
        requests[1].contains(&format!("Host: 127.0.0.1:{port}")),
        "query URL Host header: {}",
        requests[1]
    );
    assert!(requests[2].contains("ping\npong\n"), "tcp send body missing: {}", requests[2]);
}

#[test]
fn real_provider_failures_use_runtime_codes() {
    let work = work_dir("m3-net-errors");
    fs::write(
        work.join("http_fail.kriv"),
        r#"fn main() needs { http } {
  let headers: Map<String> = {}
  let r = http.request(HttpRequest { method: "GET", url: "http://127.0.0.1:1/x", headers: headers, body: null })
  let _ = r.status
}
"#,
    )
    .unwrap();
    let r = run(&["run", "http_fail.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "refused HTTP request must fail");
    assert!(stderr(&r).contains("KRV-R006"), "expected R006: {}", stderr(&r));
    assert!(stderr(&r).contains("http error:"), "expected http error text: {}", stderr(&r));

    fs::write(
        work.join("port.kriv"),
        r#"fn main() needs { net } {
  let t = net.connect("127.0.0.1", 70000)
  t.close()
}
"#,
    )
    .unwrap();
    let r = run(&["run", "port.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "bad port must fail");
    assert!(
        stderr(&r).contains("invalid argument to net.connect: port 70000 out of range"),
        "expected R004 text: {}",
        stderr(&r)
    );
    assert!(stderr(&r).contains("KRV-R004"), "expected R004: {}", stderr(&r));

    fs::write(
        work.join("refused.kriv"),
        r#"fn main() needs { net } {
  let t = net.connect("127.0.0.1", 1)
  t.close()
}
"#,
    )
    .unwrap();
    let r = run(&["run", "refused.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "refused net connect must fail");
    assert!(stderr(&r).contains("KRV-R008"), "expected R008: {}", stderr(&r));
    assert!(stderr(&r).contains("network error:"), "expected network error text: {}", stderr(&r));

    fs::write(
        work.join("fsrun.kriv"),
        r#"fn main() needs { fs } {
  let x = fs.read_text("../bad")
  let _ = x
}
"#,
    )
    .unwrap();
    let r = run(&["run", "fsrun.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "invalid fs path must fail run");
    assert!(stderr(&r).contains("KRV-R005"), "expected R005: {}", stderr(&r));
    assert!(stderr(&r).contains("io error: invalid path ../bad"), "stderr: {}", stderr(&r));

    fs::write(
        work.join("fslist.kriv"),
        r#"fn main() needs { fs } {
  let names = fs.list("missing")
  let _ = names
}
"#,
    )
    .unwrap();
    let r = run(&["run", "fslist.kriv"], &work);
    assert_eq!(r.status.code(), Some(1), "missing folder list must fail run");
    assert!(stderr(&r).contains("KRV-R005"), "expected R005: {}", stderr(&r));
    assert!(
        stderr(&r).contains("io error: no such folder missing"),
        "stderr: {}",
        stderr(&r)
    );
}

#[test]
fn world_example_is_formatted_and_passes_twice() {
    let root = root();
    let example = root.join("examples/world/app.kriv");
    let s = example.to_str().unwrap();
    let fmt = run(&["fmt", "--check", s], &root);
    assert!(fmt.status.success(), "world example is not formatted: {}{}", stdout(&fmt), stderr(&fmt));
    let chk = run(&["check", s], &root);
    assert!(chk.status.success(), "world example check failed: {}", stderr(&chk));

    let t1 = run(&["test", "--json", s], &root);
    assert!(t1.status.success(), "world example tests failed: {}{}", stdout(&t1), stderr(&t1));
    let out1 = stdout(&t1);
    assert!(out1.contains("\"ok\":true"), "world example json not ok: {}", out1);
    let t2 = run(&["test", "--json", s], &root);
    assert_eq!(out1, stdout(&t2), "world example test report changed between runs");
    let plain = run(&["test", s], &root);
    assert!(plain.status.success(), "world example plain tests failed: {}{}", stdout(&plain), stderr(&plain));
    assert!(stdout(&plain).contains("7 test(s): 7 passed, 0 failed"), "{}", stdout(&plain));
    assert!(!stdout(&plain).contains("loaded@500"), "fake console output leaked to stdout");

    let work = work_dir("m3-example-run");
    fs::copy(&example, work.join("app.kriv")).unwrap();
    let r = run(&["run", "app.kriv"], &work);
    assert!(r.status.success(), "world example run failed: {}", stderr(&r));
    let lines: Vec<String> = stdout(&r).lines().map(|l| l.to_string()).collect();
    assert_eq!(lines.len(), 3, "unexpected run output: {:?}", lines);
    assert!(lines[0].starts_with("start@"), "bad first line: {}", lines[0]);
    assert!(
        ["roll 2", "roll 4", "roll 6", "roll 8"].contains(&lines[1].as_str()),
        "bad roll line: {}",
        lines[1]
    );
    assert_eq!(lines[2], "{}");
}

#[test]
fn real_tcp_handle_survives_helper_and_releases_socket() {
    let work = work_dir("m3-tcp-handle");
    let echo = TcpListener::bind("127.0.0.1:0").unwrap();
    let echo_port = echo.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut sock, _)) = echo.accept() {
            let mut buf = [0u8; 64];
            let n = sock.read(&mut buf).unwrap_or(0);
            let text = String::from_utf8_lossy(&buf[..n]).trim_end().to_string();
            let _ = sock.write_all(format!("echo:{}\n", text).as_bytes());
            let _ = sock.flush();
        }
    });
    fs::write(
        work.join("handle.kriv"),
        format!(
            r#"fn ident(t: Tcp) -> Tcp {{
  return t
}}

fn talk(port: Int) -> String | Null needs {{ net }} {{
  let t = ident(net.connect("127.0.0.1", port))
  t.send("ping\n")
  let line = t.recv_line()
  t.close()
  return line
}}

fn main() needs {{ console, net }} {{
  let line = talk({echo_port})
  if line != null {{
    console.print("got=" + line)
  }}
}}
"#
        ),
    )
    .unwrap();
    let r = run(&["run", "handle.kriv"], &work);
    assert!(r.status.success(), "tcp handle program failed: {}", stderr(&r));
    assert_eq!(stdout(&r).trim(), "got=echo:ping");

    // Closing the handle in a helper releases the socket: 300 opens pass a low fd limit.
    let many = TcpListener::bind("127.0.0.1:0").unwrap();
    let many_port = many.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in many.incoming().take(300) {
            drop(stream);
        }
    });
    fs::write(
        work.join("loop.kriv"),
        format!(
            r#"fn probe(port: Int) needs {{ net }} {{
  let t = net.connect("127.0.0.1", port)
  t.close()
}}

fn main() needs {{ net }} {{
  for _ in 0..300 {{
    probe({many_port})
  }}
}}
"#
        ),
    )
    .unwrap();
    let b = run(&["build", "loop.kriv"], &work);
    assert!(b.status.success(), "build loop failed: {}", stderr(&b));
    let bin = work.join("loop").canonicalize().unwrap();
    let bin_s = bin.to_str().unwrap();
    let limited = Command::new("sh")
        .arg("-c")
        .arg("ulimit -n 96; exec \"$1\"")
        .arg("sh")
        .arg(bin_s)
        .output()
        .expect("run with ulimit");
    assert!(
        limited.status.success(),
        "tcp handles leaked file descriptors: {}{}",
        stdout(&limited),
        stderr(&limited)
    );
}
