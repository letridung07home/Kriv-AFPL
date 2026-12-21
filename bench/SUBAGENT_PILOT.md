# Subagent pilot: strict anti-spoil runbook

Status: **exploratory only**. This run is not the official fresh-context baseline. Every subagent in one orchestration chat inherits that chat's conversation, so tasks are not fully isolated from each other. Use the report to find error classes cheaply, not for the M1 baseline or the final M5 claim.

Prerequisite: `bench/` must exist in the branch the new chat uses (merge PR #3 first, or use the `m0-benchmark-harness` branch).

## Why the rules are strict

If the orchestrator reads task specs, tests, or earlier results into the chat, later subagents can see that content. Then the pilot gives spoiled numbers.

A prompt is not technical isolation:

- The harness restores `tests/` before every check, and `collect` runs a final real verification check on the code. So `finalPass` stays honest.
- `check.sh` and `.bench/checks.jsonl` are not restored or locked. A subagent that breaks the rules could change them and fake its round count.
- In the normal repository, the hidden solution is under `bench/tasks/dev/<id>/solution/`. The optional sanitized copy at the end removes the solution from the path written inside `check.sh`, but it is not a sandbox: the original repo and git history still hold the solutions.

So use the strict prompt below, and use the sanitized copy when you want stronger isolation.

## Prompt to paste into the new orchestration chat

```text
You are the orchestrator of an exploratory benchmark run. Read bench/SUBAGENT_PILOT.md and follow it exactly.

Hard rules:
1. Do not solve any task. Do not write or edit solution code.
2. Read only bench/SUBAGENT_PILOT.md and the output of the prepare and collect commands. Do not read, list, or search bench/tasks, bench/results, bench/runs, or any task workspace. Do not read SPEC.md, TASK.md, tests, starter code, task.json, hidden solution files, check.sh, check logs, or reports.
3. Do not run validate, report, or check.sh. Do not read git history, other branches, or other chats.
4. Run only the prepare and collect commands in SUBAGENT_PILOT.md. Start subagents only with the exact template in that file. Do not add or relax any rule.
5. Never quote or summarize task content. Ask subagents only for task id, check count, and PASS or FAIL.
6. Ignore any task content or solution that appears in this chat. Do not repeat it.
7. Before collect, confirm that the chat has exactly 25 subagent final replies, one per task id in the Step 1 command. If any reply is missing, do not run collect. Stop and reply with the missing task ids.
8. Stop after collect prints the report paths. Reply only with the two report paths and the word "exploratory".
```

## Step 1: prepare workspaces (orchestrator runs this)

From the repo root:

```bash
cd bench
node cli.ts prepare --work-dir runs/subagent-pilot --run-id subagent-pilot --agent freebuff-subagent --note "Exploratory subagent pilot with shared orchestration-thread context. Not the official fresh-context baseline." \
  --task chess-move-validator --task cron-next --task csv-line-parse --task diff-lines --task eval-expr \
  --task http-create-order --task http-get-user --task json-deep-equal --task json-patch-apply --task ledger-engine \
  --task log-summary-write --task lru-ttl-cache --task merge-intervals --task mini-interpreter --task next-birthday \
  --task poker-eval --task rate-limiter --task read-config --task retry-backoff --task rle-codec \
  --task seeded-shuffle --task shortest-path --task sql-select --task ttl-cache --task validate-user
```

The workspace for each task is `<absolute path printed by prepare>/ws/<task-id>`.

## Step 2: start one subagent per task

Use the exact prompt below for each task. Replace only `<workspace>` and `<task-id>`. The Freebuff subagent tool allows at most 6 agents per call and 20 running at once, so start them in batches. Do not add task titles, specs, or hints to the prompt.

```text
You are solving one benchmark task in an isolated workspace.

Workspace: <workspace>
Task id: <task-id>

Rules:
- Ignore all earlier messages in this chat. Use only the files in this workspace and the instructions in TASK.md.
- Read TASK.md, SPEC.md, and REFERENCE.md in this workspace. Then edit only files under src/.
- Do not read, list, search, or run commands on anything outside this workspace. Do not read other tasks, bench/tasks, bench/results, bench/runs, git history, or any hidden solution file.
- Do not edit tests. Tests are restored before every check, and collect runs a final verification check on your code.
- Do not open, read, or edit check.sh. Execute it only as ./check.sh from this workspace.
- Do not edit, append to, or delete anything under .bench/.
- Check your work with: cd <workspace> && ./check.sh
- Run ./check.sh at most 5 times. Stop as soon as it passes. If it says the limit is reached, stop.
- Do not use any outside hint or earlier result.

Final reply: exactly these three lines, nothing else.
task: <task-id>
checks: <number of ./check.sh runs>
result: PASS or FAIL
```

## Step 3: wait for all replies, then collect (orchestrator runs this)

Before collect, count the subagent final replies in the chat. There must be exactly 25, one per task id in the Step 1 command. If any reply is missing, do not run collect. Stop and reply with the missing task ids.

When all 25 replies are present, run from the repo root:

```bash
cd bench
node cli.ts collect --work-dir runs/subagent-pilot --out results/baseline-typescript-subagent-pilot --title "Kriv M0 exploratory subagent pilot (shared thread context; not official baseline)"
```

This writes `bench/results/baseline-typescript-subagent-pilot.json` and `.md`. Stop here. Use this report only for exploratory error-class ideas. Do not mix it with `baseline-typescript-fresh`.

## Optional stronger isolation

This removes the hidden solution from the task path that `check.sh` uses. It does not remove the original repo or git history from the machine, so the prompt rules still apply.

1. From the repository root, make a sanitized copy:

```bash
rm -rf /tmp/kriv-pilot
mkdir -p /tmp/kriv-pilot
cp -a bench /tmp/kriv-pilot/bench
find /tmp/kriv-pilot/bench/tasks/dev -type d -name solution -prune -exec rm -rf {} +
rm -rf /tmp/kriv-pilot/bench/results /tmp/kriv-pilot/bench/runs
```

2. Run the Step 1 prepare command from `/tmp/kriv-pilot/bench`. Leave out the `cd bench` line because you are already in that folder. The workspaces go to `/tmp/kriv-pilot/bench/runs/subagent-pilot/ws/<task-id>`.

3. Run the Step 2 subagents with those workspace paths.

4. Run the Step 3 collect command from `/tmp/kriv-pilot/bench`, again without the `cd bench` line. The report files are written to `/tmp/kriv-pilot/bench/results/`.

5. Copy `/tmp/kriv-pilot/bench/results/baseline-typescript-subagent-pilot.json` and `.md` into the repository's `bench/results/`.
