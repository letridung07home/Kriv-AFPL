# Validate a chess move

Implement `is_legal_move` with:

```kriv
type Side = White | Black

type Position = { pieces: Map<String> }

fn is_legal_move(position: Position, side: Side, move: String) -> Bool
```

`position.pieces` maps a square (`a1`-`h8`) to a piece string: color `w` or `b` plus one of `P N B R Q K` (for example `wP`, `bK`). Squares not in the map are empty. Files are `a`-`h` (left to right from white's view); ranks are `1`-`8`, with white pawns moving toward rank 8.

## Input validation
- Every key in `position.pieces` must match `^[a-h][1-8]$`, and every value must match `^[wb][PNBRQK]$`. Otherwise fail with `"invalid position"`.
- `move` must match `^[a-h][1-8]-[a-h][1-8](=[QRBN])?$`. Otherwise fail with `"invalid move"`.

## Move rules
- `side` must own the piece on the `from` square (`w` for `Side.White`, `b` for `Side.Black`). Otherwise return `false`.
- The `to` square must not contain a piece of the same side. It may be empty or contain an enemy piece (capture).
- `from` and `to` must differ.
- Pawn (`P`): moves forward one rank (white +1, black -1) to an empty square; or forward two ranks from its starting rank (rank 2 for white, rank 7 for black) to an empty square with the intermediate square also empty. A pawn captures one rank forward and one file left or right, only when the destination holds an enemy piece. No en passant.
- Knight (`N`): a (±1, ±2) or (±2, ±1) jump; pieces in between are ignored.
- Bishop (`B`): any non-zero number of squares diagonally with all squares strictly between empty.
- Rook (`R`): any non-zero number of squares along a rank or file with all squares strictly between empty.
- Queen (`Q`): any rook or bishop move.
- King (`K`): one square in any direction. Castling is not supported.
- Promotion: when a pawn moves to its last rank (rank 8 for white, rank 1 for black), a suffix `=Q`, `=R`, `=B`, or `=N` is required. If the suffix is missing there, return `false`. If a suffix is present on any other move, return `false`.
- Check and checkmate rules are NOT part of this task; validate movement only.

## Examples
- `{ "e2": "wP" }`: white `e2-e4` -> `true`, white `e2-e5` -> `false`, black `e2-e3` -> `false`.
- `{ "a1": "wR", "a3": "bP" }`: white `a1-a4` -> `false`, white `a1-a3` -> `true`.
- `{ "e7": "wP" }`: white `e7-e8` -> `false`, white `e7-e8=Q` -> `true`, white `e7-e8=N` -> `true`.
- `{ "b1": "wN", "b2": "wP", "a3": "wP" }`: white `b1-c3` -> `true`, white `b1-a3` -> `false`.

The function is pure.

## Kriv translation notes
- `Side` is a tagged union: use `Side.White` and `Side.Black` (there are no `"white"`/`"black"` string literals).
- `Position.pieces` is `Map<String>`.
- Invalid input fails with the exact message from the TypeScript `Error`: `fail "invalid position"` or `fail "invalid move"`. Tests use `expect_fail` with that message.
