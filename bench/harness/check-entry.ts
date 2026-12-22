import path from "node:path";
import { loadTask, DEFAULT_MAX_FIX_ROUNDS } from "./tasks.ts";
import { performLoggedCheck } from "./checker.ts";

function parseArgs(argv: string[]): Record<string, string> {
  const out: Record<string, string> = {};
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg.startsWith("--")) {
      const key = arg.slice(2);
      const next = argv[i + 1];
      if (next === undefined || next.startsWith("--")) {
        out[key] = "true";
        continue;
      }
      out[key] = next;
      i += 1;
    }
  }
  return out;
}

const args = parseArgs(process.argv.slice(2));
if (!args.task || !args.workspace || !args.log) {
  console.error(
    "Usage: check-entry.ts --task <dir> --workspace <dir> --log <file> [--lang typescript|kriv] [--max-fix-rounds N] [--no-fix]",
  );
  process.exit(2);
}

if (args.lang && args.lang !== "typescript" && args.lang !== "kriv") {
  console.error(`Unknown language: ${args.lang}`);
  process.exit(2);
}
const language = args.lang === "kriv" ? "kriv" : "typescript";

const task = loadTask(path.resolve(args.task), language);
const workspace = path.resolve(args.workspace);
const logPath = path.resolve(args.log);
const maxFixRounds = args["max-fix-rounds"]
  ? Number(args["max-fix-rounds"])
  : DEFAULT_MAX_FIX_ROUNDS;
const noFix = args["no-fix"] === "true" || args["no-fix"] === "1";

const outcome = await performLoggedCheck(task, workspace, logPath, maxFixRounds, { noFix });
console.log(outcome.message);
if (outcome.refused === "limit-reached") process.exit(1);
if (outcome.entry) process.exit(outcome.entry.pass ? 0 : 1);
process.exit(0);
