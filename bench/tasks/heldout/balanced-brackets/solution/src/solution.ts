export function isBalanced(text: string): boolean {
  const stack: string[] = [];
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (ch === " " || ch === "\t" || ch === "\n" || ch === "\r") {
      continue;
    }
    if (ch === "(" || ch === "[" || ch === "{") {
      stack.push(ch);
      continue;
    }
    if (ch === ")" || ch === "]" || ch === "}") {
      const top = stack.pop();
      if (
        (ch === ")" && top !== "(") ||
        (ch === "]" && top !== "[") ||
        (ch === "}" && top !== "{")
      ) {
        return false;
      }
      continue;
    }
    return false;
  }
  return stack.length === 0;
}
