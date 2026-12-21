export type Side = "white" | "black";
export interface Position {
  pieces: Record<string, string>;
}

export function isLegalMove(position: Position, side: Side, move: string): boolean {
  void position;
  void side;
  void move;
  return false;
}
