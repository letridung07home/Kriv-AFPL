import { test } from "node:test";
import assert from "node:assert/strict";
import { applyUnifiedDiff } from "../src/solution.ts";

test("applies a single replacement hunk", () => {
  const original = "one\ntwo\nthree\n";
  assert.equal(
    applyUnifiedDiff(original, "@@ -2,1 +2,1 @@\n-two\n+TWO\n"),
    "one\nTWO\nthree\n",
  );
  assert.equal(applyUnifiedDiff(original, "@@ -2 +2 @@\n-two\n+TWO\n"), "one\nTWO\nthree\n");
  assert.equal(
    applyUnifiedDiff(original, "@@ -2 +2 @@ section text\n-two\n+TWO"),
    "one\nTWO\nthree\n",
  );
  const multi = "a\nb\nB\nd\n";
  assert.equal(
    applyUnifiedDiff(multi, "@@ -1,4 +1,3 @@\n a\n-b\n-B\n+c\n d\n"),
    "a\nc\nd\n",
  );
});

test("applies additions and deletions with multiple ordered hunks", () => {
  const original = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\n";
  const patch =
    "@@ -1,2 +1,3 @@\n l1\n+x\n l2\n@@ -6,3 +7,2 @@\n l6\n-l7\n l8\n";
  assert.equal(applyUnifiedDiff(original, patch), "l1\nx\nl2\nl3\nl4\nl5\nl6\nl8\n");
  assert.equal(
    applyUnifiedDiff("a\nb\n", "@@ -1 +1 @@\n-a\n+A\n@@ -2 +2 @@\n-b\n+B\n"),
    "A\nB\n",
  );
  assert.equal(applyUnifiedDiff("a\n", "@@ -0,0 +1 @@\n+first\n"), "first\na\n");
  assert.equal(applyUnifiedDiff("a\n", "@@ -1,0 +2 @@\n+last\n"), "a\nlast\n");
  assert.equal(applyUnifiedDiff("a\n", "@@ -1 +0,0 @@\n-a\n"), "");
});

test("preserves a missing trailing newline when the last line is untouched", () => {
  assert.equal(applyUnifiedDiff("a\nb", "@@ -1 +1 @@\n-a\n+A\n"), "A\nb");
  assert.equal(applyUnifiedDiff("a\nb", ""), "a\nb");
  assert.equal(applyUnifiedDiff("a\nb\n", "@@ -1 +1 @@\n-a\n+A\n"), "A\nb\n");
  assert.equal(applyUnifiedDiff("a\nb\nc", "@@ -2 +2 @@\n-b\n+B\n"), "a\nB\nc");
});

test("applies a no-newline marker on a replaced final line", () => {
  const original = "a\nb";
  assert.equal(
    applyUnifiedDiff(
      original,
      "@@ -2 +2 @@\n-b\n\\ No newline at end of file\n+B\n\\ No newline at end of file\n",
    ),
    "a\nB",
  );
  assert.equal(
    applyUnifiedDiff(original, "@@ -2 +2 @@\n-b\n\\ No newline at end of file\n+B\n"),
    "a\nB\n",
  );
  assert.equal(
    applyUnifiedDiff("a\nb\n", "@@ -2 +2 @@\n-b\n+B\n\\ No newline at end of file\n"),
    "a\nB",
  );
});

test("keeps a context no-newline marker and appends lines after the last line", () => {
  assert.equal(
    applyUnifiedDiff("a", "@@ -1 +1 @@\n a\n\\ No newline at end of file\n"),
    "a",
  );
  assert.equal(
    applyUnifiedDiff(
      "a\nb",
      "@@ -2 +2,2 @@\n-b\n\\ No newline at end of file\n+b\n+c\n",
    ),
    "a\nb\nc\n",
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb",
        "@@ -2 +2,2 @@\n-b\n\\ No newline at end of file\n+b\n\\ No newline at end of file\n+c\n",
      ),
    { message: "invalid patch" },
  );
});

test("handles empty files and pure insertions", () => {
  assert.equal(applyUnifiedDiff("", "@@ -0,0 +1,2 @@\n+x\n+y\n"), "x\ny\n");
  assert.equal(
    applyUnifiedDiff("", "@@ -0,0 +1 @@\n+x\n\\ No newline at end of file\n"),
    "x",
  );
  assert.equal(applyUnifiedDiff("", "@@ -0,0 +0,0 @@"), "");
  assert.equal(
    applyUnifiedDiff("x", "@@ -1 +0,0 @@\n-x\n\\ No newline at end of file\n"),
    "",
  );
  assert.equal(applyUnifiedDiff("", "--- a\n+++ b\n"), "");
  assert.equal(
    applyUnifiedDiff("x\n", "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-x\n+y\n"),
    "y\n",
  );
});

test("reports context mismatches with the original line number", () => {
  assert.throws(
    () => applyUnifiedDiff("a\nb\nc\n", "@@ -1,2 +1,2 @@\n a\n-X\n+y\n"),
    { message: "context mismatch at line 2" },
  );
  assert.throws(
    () => applyUnifiedDiff("a\nb\nc\n", "@@ -2,2 +2,2 @@\n-X\n+b\n c\n"),
    { message: "context mismatch at line 2" },
  );
  assert.throws(
    () => applyUnifiedDiff("a\nb\nc\n", "@@ -3 +3 @@\n-d\n+D\n"),
    { message: "context mismatch at line 3" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff("a\nb\n", "@@ -2 +2 @@\n-b\n\\ No newline at end of file\n+B\n"),
    { message: "context mismatch at line 2" },
  );
  assert.throws(() => applyUnifiedDiff("a\nb", "@@ -2 +2 @@\n-b\n+B\n"), {
    message: "context mismatch at line 2",
  });
});

test("reports out-of-range and overlapping hunks", () => {
  const original = "a\nb\n";
  assert.throws(() => applyUnifiedDiff(original, "@@ -3 +3 @@\n-x\n+y\n"), {
    message: "hunk out of range",
  });
  assert.throws(() => applyUnifiedDiff(original, "@@ -0,1 +0,1 @@\n-x\n+y\n"), {
    message: "hunk out of range",
  });
  assert.throws(() => applyUnifiedDiff(original, "@@ -3,0 +3 @@\n+x\n"), {
    message: "hunk out of range",
  });
  assert.throws(
    () =>
      applyUnifiedDiff(
        original,
        "@@ -1,2 +1,2 @@\n-a\n-b\n+A\n+B\n@@ -2 +2 @@\n-b\n+B\n",
      ),
    { message: "overlapping hunks" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        original,
        "@@ -1,2 +1,2 @@\n-a\n-b\n+A\n+B\n@@ -1,0 +2 @@\n+x\n",
      ),
    { message: "overlapping hunks" },
  );
  assert.equal(
    applyUnifiedDiff("a\n", "@@ -0,0 +1 @@\n+x\n@@ -0,0 +2 @@\n+y\n"),
    "x\ny\na\n",
  );
  assert.equal(applyUnifiedDiff(original, "@@ -1,0 +2 @@\n+x\n"), "a\nx\nb\n");
});

test("rejects malformed patch formats", () => {
  const bad = [
    "not a patch\n",
    "@@ -1 +1\n-a\n+b\n",
    "@@ -x +1 @@\n-a\n+b\n",
    "@@ -01 +1 @@\n-a\n+b\n",
    "@@ -1 +01 @@\n-a\n+b\n",
    "@@ -1 +1 @@trailing\n-a\n+b\n",
    "@@ -1 +1 @@\n",
    "@@ -1,2 +1 @@\n-a\n+b\n",
    "@@ -1 +1,2 @@\n-a\n+b\n",
    "@@ -1 +1 @@\n*a\n+b\n",
    "@@ -1 +1 @@\na\n",
    "--- a\n@@ -1 +1 @@\n-a\n+b\n",
    "+++ b\n",
    "+++ b\n--- a\n",
    "@@ -1 +1 @@\n-a\n\\ Not a marker\n+b\n",
    "@@ -1 +1 @@\n-a\n\\ No newline at end of file\n\\ No newline at end of file\n+b\n",
    "@@ -1 +1 @@\n\\ No newline at end of file\n-a\n+b\n",
    "@@ -1,2 +1,2 @@\n-a\n\\ No newline at end of file\n-b\n+A\n+B\n",
  ];
  for (const patch of bad) {
    assert.throws(
      () => applyUnifiedDiff("a\n", patch),
      { message: "invalid patch" },
      JSON.stringify(patch),
    );
  }
});

test("rejects no-newline markers that cannot apply", () => {
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb",
        "@@ -2 +2,2 @@\n b\n\\ No newline at end of file\n+c\n",
      ),
    { message: "invalid patch" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb\nc\n",
        "@@ -1 +1,2 @@\n a\n+x\n\\ No newline at end of file\n",
      ),
    { message: "invalid patch" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb",
        "@@ -1 +1 @@\n-a\n\\ No newline at end of file\n+A\n",
      ),
    { message: "invalid patch" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb",
        "@@ -1 +1 @@\n-a\n\\ No newline at end of file\n\\ No newline at end of file\n+A\n",
      ),
    { message: "invalid patch" },
  );
  assert.throws(
    () =>
      applyUnifiedDiff(
        "a\nb",
        "@@ -1 +1 @@\n\\ No newline at end of file\n-a\n+A\n",
      ),
    { message: "invalid patch" },
  );
  assert.equal(applyUnifiedDiff("a\nb", "@@ -1 +1 @@\n-a\n+A\n"), "A\nb");
});
