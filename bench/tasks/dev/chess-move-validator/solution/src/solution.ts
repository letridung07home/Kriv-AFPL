export type Side = "white" | "black";
export interface Position {
  pieces: Record<string, string>;
}

const SQUARE_RE = /^[a-h][1-8]$/;
const PIECE_RE = /^[wb][PNBRQK]$/;
const MOVE_RE = /^([a-h][1-8])-([a-h][1-8])(?:=([QRBN]))?$/;

interface Coords {
  file: number;
  rank: number;
}

function toCoords(square: string): Coords {
  return {
    file: square.charCodeAt(0) - 97,
    rank: Number(square[1]),
  };
}

function toSquare(file: number, rank: number): string {
  return String.fromCharCode(97 + file) + String(rank);
}

export function isLegalMove(position: Position, side: Side, move: string): boolean {
  const pieces: Record<string, string | undefined> = position.pieces;
  for (const key of Object.keys(pieces)) {
    const value = pieces[key];
    if (!SQUARE_RE.test(key) || typeof value !== "string" || !PIECE_RE.test(value)) {
      throw new Error("invalid position");
    }
  }

  const match = MOVE_RE.exec(move);
  if (!match) {
    throw new Error("invalid move");
  }
  const from = match[1];
  const to = match[2];
  const promotion = match[3] ?? null;

  if (from === to) return false;
  const moving = pieces[from];
  if (moving === undefined) return false;

  const color = moving[0];
  const kind = moving[1];
  const ownColor = side === "white" ? "w" : "b";
  if (color !== ownColor) return false;

  const target = pieces[to];
  if (target !== undefined && target[0] === color) return false;
  const targetEnemy = target !== undefined;

  const fromCoords = toCoords(from);
  const toCoordsValue = toCoords(to);
  const df = toCoordsValue.file - fromCoords.file;
  const dr = toCoordsValue.rank - fromCoords.rank;
  const adf = Math.abs(df);
  const adr = Math.abs(dr);

  const pathClear = (): boolean => {
    const stepF = Math.sign(df);
    const stepR = Math.sign(dr);
    let f = fromCoords.file + stepF;
    let r = fromCoords.rank + stepR;
    while (f !== toCoordsValue.file || r !== toCoordsValue.rank) {
      if (pieces[toSquare(f, r)] !== undefined) return false;
      f += stepF;
      r += stepR;
    }
    return true;
  };

  if (kind === "P") {
    const dir = color === "w" ? 1 : -1;
    let valid = false;
    if (df === 0) {
      if (dr === dir) {
        valid = !targetEnemy;
      } else if (dr === 2 * dir) {
        const startRank = color === "w" ? 2 : 7;
        const midSquare = toSquare(fromCoords.file, fromCoords.rank + dir);
        valid =
          fromCoords.rank === startRank && !targetEnemy && pieces[midSquare] === undefined;
      }
    } else if (adf === 1 && dr === dir) {
      valid = targetEnemy;
    }
    if (!valid) return false;
    const promotionRank = color === "w" ? 8 : 1;
    const reachesLastRank = toCoordsValue.rank === promotionRank;
    return reachesLastRank ? promotion !== null : promotion === null;
  }

  if (promotion !== null) return false;

  if (kind === "N") {
    return (adf === 1 && adr === 2) || (adf === 2 && adr === 1);
  }
  if (kind === "B") {
    return adf === adr && adf > 0 && pathClear();
  }
  if (kind === "R") {
    return ((df === 0 && dr !== 0) || (dr === 0 && df !== 0)) && pathClear();
  }
  if (kind === "Q") {
    const diagonal = adf === adr && adf > 0;
    const straight = (df === 0 && dr !== 0) || (dr === 0 && df !== 0);
    return (diagonal || straight) && pathClear();
  }
  if (kind === "K") {
    return adf <= 1 && adr <= 1 && adf + adr > 0;
  }
  return false;
}
