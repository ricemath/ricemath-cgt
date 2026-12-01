# Choose a combinatorial game theory function

Find exact nimber arithmetic, winning moves, Grundy values, surreal numbers, Hackenbush values and thermograph functions by task or common question.
All results use integers, nimbers or dyadic rationals; no physical units apply.

## What you can compute

The task groups below follow the [README](../../README.md) order.

- [Multiply, invert and take square roots of nimbers](nimber-arithmetic.md): Compute field products, inverses, roots, trace and order.
- [Find winning nim moves and test nim variants](nim-winning-moves.md): Use normal play, Bouton's misere rule or Moore's Nim_k.
- [Compute subtraction-game Grundy values and periods](subtraction-game-grundy-values.md): Fill a nim-value table and find its exact eventual cycle.
- [Compute octal-game Grundy values and certified periods](octal-game-grundy-values.md): Evaluate Kayles and other octal rules with a Guy-Smith period certificate.
- [Work with finite-birthday surreal numbers](surreal-numbers.md): Convert dyadic numbers to signs, birthdays and canonical options.
- [Evaluate Hackenbush strings and trees](hackenbush-values.md): Compute Blue-Red values and Green-tree nimbers.
- [Find Wythoff P-positions and winning moves](wythoff-winning-moves.md): Test two-heap losing positions and select a legal winning move.
- [Construct thermographs from game options](thermograph-mean-and-temperature.md): Read exact mean, temperature and wall points.

## Which function do I need?

| Question or synonym | Function | Guide |
|---|---|---|
| How do I multiply or divide nimbers, or take a field square root? | `nim_product`, `nim_inverse`, `nim_sqrt` | [Nimber arithmetic](nimber-arithmetic.md) |
| How do I square or exponentiate a nimber, or find its trace or multiplicative order? | `nim_square`, `nim_power`, `nim_trace`, `nim_order` | [Nimber fields](nimber-arithmetic.md) |
| What heap should I cut in normal nim? What is the nim sum or XOR strategy? | `nim_winning_move` | [Nim moves](nim-winning-moves.md) |
| Does taking the last token lose? How do I test Bouton's misere nim or Moore's Nim_k? | `misere_nim_is_p_position`, `moore_nim_is_p_position` | [Nim variants](nim-winning-moves.md) |
| What are the Sprague-Grundy values, nim-values or eventual period for a subtraction set? | `subtraction_grundy`, `subtraction_period` | [Subtraction games](subtraction-game-grundy-values.md) |
| How do I compute Kayles or Dawson's Kayles and prove an octal period? | `octal_grundy`, `octal_period` | [Octal games](octal-game-grundy-values.md) |
| What is a surreal birthday, simplest dyadic between bounds, sign sequence or canonical option? | `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`, `canonical_options` | [Surreal numbers](surreal-numbers.md) |
| What is a Blue-Red string worth? What nimber represents a Green tree? | `blue_red_string_value`, `green_tree_value` | [Hackenbush](hackenbush-values.md) |
| Which two heaps form a Wythoff losing position or golden-ratio Beatty pair? What move wins? | `wythoff_pair`, `is_wythoff_p_position`, `wythoff_winning_move` | [Wythoff moves](wythoff-winning-moves.md) |
| What are the mean, mast, temperature or cooling walls of a number or game? | `thermograph_of_number`, `thermograph` | [Thermographs](thermograph-mean-and-temperature.md) |

See [validation results](../validation-report.json) for exact-output checks and the [README function index](../../README.md#find-a-public-function) for signatures and limits.
