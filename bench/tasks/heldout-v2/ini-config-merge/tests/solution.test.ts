import { test } from "node:test";
import assert from "node:assert/strict";
import { mergeIni } from "../src/solution.ts";

test("parses sections and keys with trimming and comments", () => {
  const base = "# top\n; another\n [Server] \n Port = 8080 \n host\t=\tlocalhost\n\n[Log]\nlevel=INFO\n";
  assert.equal(
    mergeIni(base, ""),
    "[Log]\nlevel=INFO\n[Server]\nhost=localhost\nport=8080\n",
  );
  assert.equal(mergeIni("[a]\n  key = value  \n", ""), "[a]\nkey=value\n");
});

test("overlay replaces keys and adds sections", () => {
  const base = "[server]\nport = 8080\nhost = localhost\n";
  const overlay = "[server]\nport=9090\n[log]\nlevel = info\n";
  assert.equal(
    mergeIni(base, overlay),
    "[log]\nlevel=info\n[server]\nhost=localhost\nport=9090\n",
  );
  assert.equal(
    mergeIni("[b]\na=1\n", "[b]\na=2\nb=3\n[a]\nx=9\n"),
    "[a]\nx=9\n[b]\na=2\nb=3\n",
  );
});

test("quotes and escapes values in canonical output", () => {
  const text = [
    "[a]",
    "path=a;b",
    "hash=x#y",
    "sp=\"  padded  \"",
    "quote=\"say \\\"hi\\\"\"",
    "slash=\"a\\\\b\"",
    "nl=\"a\\nb\"",
    "tab=\"a\\tb\"",
    "empty=",
    "plain=hello world",
    "eq=a=b",
    "semi=\"x;y\"",
    "hash2=\"x#y\"",
    "inner=say\"hi\"",
    "",
  ].join("\n");
  assert.equal(
    mergeIni(text, ""),
    [
      "[a]",
      "empty=\"\"",
      "eq=a=b",
      "hash=\"x#y\"",
      "hash2=\"x#y\"",
      "inner=\"say\\\"hi\\\"\"",
      "nl=\"a\\nb\"",
      "path=\"a;b\"",
      "plain=hello world",
      "quote=\"say \\\"hi\\\"\"",
      "semi=\"x;y\"",
      "slash=\"a\\\\b\"",
      "sp=\"  padded  \"",
      "tab=\"a\\tb\"",
      "",
    ].join("\n"),
  );
});

test("accepts CRLF, tabs and empty files", () => {
  assert.equal(mergeIni("", ""), "");
  assert.equal(mergeIni("[a]\r\nk=v\r\n", ""), "[a]\nk=v\n");
  assert.equal(mergeIni("\t[a]\t\n\tk\t=\tv\t\n", ""), "[a]\nk=v\n");
  assert.equal(mergeIni("[a]\n", "[b]\n"), "[a]\n[b]\n");
  assert.equal(mergeIni("", "[b]\n"), "[b]\n");
});

test("reports line errors in base before overlay", () => {
  assert.throws(() => mergeIni("[a]\nnovalue\n", ""), { message: "invalid line: 2" });
  assert.throws(() => mergeIni("[a]\n=1\n", ""), { message: "invalid line: 2" });
  assert.throws(() => mergeIni("k=v\n", ""), { message: "key outside section: 1" });
  assert.throws(() => mergeIni("[bad name]\nk=v\n", ""), { message: "invalid section: 1" });
  assert.throws(() => mergeIni("[a\nk=v", ""), { message: "invalid section: 1" });
  assert.throws(() => mergeIni("[]\nk=v\n", ""), { message: "invalid section: 1" });
  assert.throws(() => mergeIni("[a]\nk=v\n", "[a]\nk=v\nbad"), { message: "invalid line: 3" });
  assert.throws(() => mergeIni("[a]\nk=v\n", "\n\nk=v\n"), { message: "key outside section: 3" });
  assert.throws(() => mergeIni("[a]\nbad key=1\n", "[a]\nx=\n"), { message: "invalid line: 2" });
});

test("rejects duplicate keys within one file", () => {
  assert.throws(() => mergeIni("[a]\nX=1\nx=2\n", ""), { message: "duplicate key: a.x" });
  assert.equal(mergeIni("[a]\nk=1\n[b]\nk=2\n", ""), "[a]\nk=1\n[b]\nk=2\n");
  assert.throws(() => mergeIni("[a]\nk=0\n", "[a]\nk=1\nK=2\n"), { message: "duplicate key: a.k" });
  assert.equal(mergeIni("[A]\nk=1\n[a]\nk=2\n", ""), "[A]\nk=1\n[a]\nk=2\n");
});

test("rejects malformed quoted values", () => {
  assert.throws(() => mergeIni("[a]\nk=\"unclosed\n", ""), { message: "unclosed quote: 2" });
  assert.throws(() => mergeIni("[a]\nk=\"bad\\q\"\n", ""), { message: "invalid escape: 2" });
  assert.throws(() => mergeIni("[a]\nk=\"ok\" trailing\n", ""), { message: "invalid line: 2" });
  assert.throws(() => mergeIni("[a]\nk=\"a\\\"\n", ""), { message: "unclosed quote: 2" });
  assert.throws(() => mergeIni("[a]\nk=\"\n", ""), { message: "unclosed quote: 2" });
  assert.equal(mergeIni("[a]\nk=\"ok\"\n", ""), "[a]\nk=ok\n");
  assert.equal(mergeIni("[a]\nk=\"line\\nbreak\"\n", ""), "[a]\nk=\"line\\nbreak\"\n");
});

test("checks duplicate keys before value parsing", () => {
  assert.throws(() => mergeIni("[a]\nk=1\nk=\"bad\n", ""), { message: "duplicate key: a.k" });
  assert.throws(() => mergeIni("[a]\nk=\"bad\\q\"\n", ""), { message: "invalid escape: 2" });
  assert.throws(() => mergeIni("[a]\n=1\n", ""), { message: "invalid line: 2" });
  assert.throws(() => mergeIni("bad key=v\n", ""), { message: "invalid line: 1" });
});

test("sorts sections and keys and preserves empty sections", () => {
  const base = "[zeta]\nb=2\na=1\n[alpha]\n[beta]\nz=26\n";
  const overlay = "[middle]\nk=v\n[alpha]\nx=\n[zeta]\na=0\n";
  assert.equal(
    mergeIni(base, overlay),
    "[alpha]\nx=\"\"\n[beta]\nz=26\n[middle]\nk=v\n[zeta]\na=0\nb=2\n",
  );
});
