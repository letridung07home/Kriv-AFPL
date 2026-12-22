# Compare poker hands

Implement `fn compare_hands(a: [String], b: [String]) -> Int`.

Each hand is a list of exactly 7 cards. A card is a 2-character string: rank followed by suit.
- Ranks: `2 3 4 5 6 7 8 9 T J Q K A` (T = 10, J = 11, Q = 12, K = 13, A = 14).
- Suits: `c`, `d`, `h`, `s`.
- Validate each hand on its own: it must have exactly 7 cards, every card must be valid, and no card may repeat within the same hand. Otherwise fail with `"invalid hand"`. (The same card may appear in both hands.)

Each hand's value is its best 5-card poker hand (the maximum over all 5-card subsets). A 5-card hand is ranked by a category and a list of tie-break ranks:

| Category (strongest first) | Tie-break ranks |
| --- | --- |
| 8. Straight flush | high card of the straight |
| 7. Four of a kind | quad rank, kicker rank |
| 6. Full house | trip rank, pair rank |
| 5. Flush | 5 ranks descending |
| 4. Straight | high card of the straight |
| 3. Three of a kind | trip rank, two kickers descending |
| 2. Two pair | higher pair, lower pair, kicker |
| 1. One pair | pair rank, three kickers descending |
| 0. High card | 5 ranks descending |

Rules:
- A straight is five consecutive ranks. Ace may be high (`10 J Q K A`, high card 14) or low (`A 2 3 4 5`, which counts as high card 5). Any other wrap-around is not a straight.
- A flush is five cards of one suit. A straight flush is five cards of one suit that also form a straight.
- Compare hands by category first. If categories are equal, compare the tie-break rank lists lexicographically (first difference decides). Suits never break ties.
- Return `1` if `a` is stronger, `-1` if `b` is stronger, and `0` for a tie.

Examples:
- `a = ["As","Ks","Qs","Js","Ts","2c","3d"]`, `b = ["9h","9d","9s","9c","Ac","Kd","2s"]` -> `1` (straight flush beats four of a kind)
- `a = ["As","2d","3c","4h","5s","9c","9d"]`, `b = ["2s","3d","4c","5h","6s","Kc","Qd"]` -> `-1` (5-high straight loses to 6-high straight)
- `a = ["Ah","Ad","Kc","Ks","Qd","2c","3s"]`, `b = ["Ac","As","Kh","Kd","Jd","2d","3h"]` -> `1` (same two pair ranks, Q kicker beats J kicker)

The function is pure.

## Kriv translation notes

- An invalid hand fails with `fail "invalid hand"` (runtime message `"invalid hand"`). The TypeScript tests that expect a throw use `expect_fail` with this message.
- Lists are `[String]`; the function name is `compare_hands`.
