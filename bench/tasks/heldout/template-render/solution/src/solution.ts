const NAME_RE = /^[A-Za-z_][A-Za-z0-9_]*$/;

export function renderTemplate(template: string, values: Record<string, string>): string {
  let out = "";
  let i = 0;
  while (i < template.length) {
    if (template[i] === "{" && template[i + 1] === "{") {
      const close = template.indexOf("}}", i + 2);
      if (close === -1) {
        throw new Error("invalid template");
      }
      const name = template.slice(i + 2, close);
      if (!NAME_RE.test(name)) {
        throw new Error("invalid template");
      }
      if (!Object.prototype.hasOwnProperty.call(values, name)) {
        throw new Error("missing value: " + name);
      }
      out += values[name];
      i = close + 2;
    } else {
      out += template[i];
      i += 1;
    }
  }
  return out;
}
