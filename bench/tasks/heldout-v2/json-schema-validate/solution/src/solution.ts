const TYPE_NAMES = ["object", "array", "string", "integer", "number", "boolean", "null"];

type JsonObject = Record<string, unknown>;

function isPlainObject(value: unknown): value is JsonObject {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function invalidSchema(): never {
  throw new Error("invalid schema");
}

function kindOf(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "array";
  if (typeof value === "string") return "string";
  if (typeof value === "boolean") return "boolean";
  if (typeof value === "number") return Number.isInteger(value) ? "integer" : "number";
  return "object";
}

function matchesType(value: unknown, typeName: string): boolean {
  if (typeName === "number") return typeof value === "number";
  return kindOf(value) === typeName;
}

function jsonEqual(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (a === null || b === null) return false;
  if (Array.isArray(a) || Array.isArray(b)) {
    if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length) return false;
    for (let i = 0; i < a.length; i += 1) {
      if (!jsonEqual(a[i], b[i])) return false;
    }
    return true;
  }
  if (typeof a === "object" && typeof b === "object") {
    const ao = a as JsonObject;
    const bo = b as JsonObject;
    const ak = Object.keys(ao);
    const bk = Object.keys(bo);
    if (ak.length !== bk.length) return false;
    for (const key of ak) {
      if (!Object.prototype.hasOwnProperty.call(bo, key)) return false;
      if (!jsonEqual(ao[key], bo[key])) return false;
    }
    return true;
  }
  return false;
}

function checkSchemaObject(obj: JsonObject): void {
  if ("type" in obj) {
    const t = obj.type;
    if (typeof t === "string") {
      if (!TYPE_NAMES.includes(t)) invalidSchema();
    } else if (Array.isArray(t)) {
      if (t.length === 0) invalidSchema();
      const seen = new Set<string>();
      for (const entry of t) {
        if (typeof entry !== "string" || !TYPE_NAMES.includes(entry) || seen.has(entry)) {
          invalidSchema();
        }
        seen.add(entry);
      }
    } else {
      invalidSchema();
    }
  }
  if ("enum" in obj && !Array.isArray(obj.enum)) invalidSchema();
  if ("required" in obj) {
    const r = obj.required;
    if (!Array.isArray(r)) invalidSchema();
    const seen = new Set<string>();
    for (const entry of r) {
      if (typeof entry !== "string" || seen.has(entry)) invalidSchema();
      seen.add(entry);
    }
  }
  if ("properties" in obj) {
    const p = obj.properties;
    if (!isPlainObject(p)) invalidSchema();
    for (const key of Object.keys(p)) checkSchema(p[key]);
  }
  if ("additionalProperties" in obj) {
    const ap = obj.additionalProperties;
    if (typeof ap !== "boolean") checkSchema(ap);
  }
  if ("items" in obj) checkSchema(obj.items);
  for (const key of [
    "minItems",
    "maxItems",
    "minLength",
    "maxLength",
    "minProperties",
    "maxProperties",
  ]) {
    if (key in obj) {
      const v = obj[key];
      if (typeof v !== "number" || !Number.isInteger(v) || v < 0) invalidSchema();
    }
  }
  for (const key of ["minimum", "maximum"]) {
    if (key in obj) {
      const v = obj[key];
      if (typeof v !== "number" || !Number.isInteger(v)) invalidSchema();
    }
  }
  if ("uniqueItems" in obj && typeof obj.uniqueItems !== "boolean") invalidSchema();
}

function checkSchema(schema: unknown): void {
  if (!isPlainObject(schema)) invalidSchema();
  checkSchemaObject(schema);
}

function validateNode(
  schema: JsonObject,
  value: unknown,
  pointer: string,
  errors: string[],
): void {
  const emit = (message: string): void => {
    errors.push(pointer.length === 0 ? message : `${pointer}: ${message}`);
  };

  if ("type" in schema) {
    const t = schema.type;
    const list = typeof t === "string" ? [t] : (t as string[]);
    let ok = false;
    for (const name of list) {
      if (matchesType(value, name)) {
        ok = true;
        break;
      }
    }
    if (!ok) emit(`expected ${list.join(" or ")}`);
  }

  if ("enum" in schema) {
    const options = schema.enum as unknown[];
    let found = false;
    for (const option of options) {
      if (jsonEqual(value, option)) {
        found = true;
        break;
      }
    }
    if (!found) emit("enum mismatch");
  }

  if (isPlainObject(value)) {
    if ("required" in schema) {
      for (const name of schema.required as string[]) {
        if (!Object.prototype.hasOwnProperty.call(value, name)) {
          emit(`missing required property "${name}"`);
        }
      }
    }
    const keyCount = Object.keys(value).length;
    if ("minProperties" in schema && keyCount < (schema.minProperties as number)) {
      emit("too few properties");
    }
    if ("maxProperties" in schema && keyCount > (schema.maxProperties as number)) {
      emit("too many properties");
    }
    const props = "properties" in schema ? (schema.properties as JsonObject) : null;
    const keys = Object.keys(value).sort();
    for (const key of keys) {
      const childPointer = pointer.length === 0 ? `/${key}` : `${pointer}/${key}`;
      const childValue = value[key];
      if (props !== null && Object.prototype.hasOwnProperty.call(props, key)) {
        validateNode(props[key] as JsonObject, childValue, childPointer, errors);
      } else if ("additionalProperties" in schema) {
        const ap = schema.additionalProperties;
        if (ap === false) {
          errors.push(`${childPointer}: additional property "${key}"`);
        } else if (isPlainObject(ap)) {
          validateNode(ap, childValue, childPointer, errors);
        }
      }
    }
  } else if (Array.isArray(value)) {
    if ("minItems" in schema && value.length < (schema.minItems as number)) {
      emit("too few items");
    }
    if ("maxItems" in schema && value.length > (schema.maxItems as number)) {
      emit("too many items");
    }
    if (schema.uniqueItems === true) {
      let duplicate = false;
      for (let i = 0; i < value.length && !duplicate; i += 1) {
        for (let j = i + 1; j < value.length; j += 1) {
          if (jsonEqual(value[i], value[j])) {
            duplicate = true;
            break;
          }
        }
      }
      if (duplicate) emit("items not unique");
    }
    if ("items" in schema) {
      const itemSchema = schema.items as JsonObject;
      for (let i = 0; i < value.length; i += 1) {
        const childPointer = pointer.length === 0 ? `/${i}` : `${pointer}/${i}`;
        validateNode(itemSchema, value[i], childPointer, errors);
      }
    }
  } else if (typeof value === "string") {
    const length = [...value].length;
    if ("minLength" in schema && length < (schema.minLength as number)) {
      emit("string too short");
    }
    if ("maxLength" in schema && length > (schema.maxLength as number)) {
      emit("string too long");
    }
  } else if (typeof value === "number" && Number.isInteger(value)) {
    if ("minimum" in schema && value < (schema.minimum as number)) emit("below minimum");
    if ("maximum" in schema && value > (schema.maximum as number)) emit("above maximum");
  }
}

export function validateSchema(schema: unknown, value: unknown): string[] {
  checkSchema(schema);
  const errors: string[] = [];
  validateNode(schema as JsonObject, value, "", errors);
  return errors;
}
