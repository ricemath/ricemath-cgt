Previously uncaught: 14; killed by this row: 1; equivalent: 13.

Locations below use the packet's original line numbers; function and operator
identify each mutation. Equivalence is for calls satisfying the helper's
invariants, including the actual public callers. No production code changes.

| Location | Mutation | Result and code fact |
| --- | --- | --- |
| `hackenbush::graph_bridges:176` | Delete ground `low: 1` | Killed by `ground_low_link_starts_at_its_discovery_time`: the returned ground vertex must have low link equal to its discovery time, even for an empty graph. |
| `nim::product:33:23` | Outer `^` to `\|` | Equivalent: the shifted term occupies bits at least `h`, while both remaining products are below `2^h`, so OR and XOR agree at this join. |
| `nimfield::prime_log:213:46` | `%` to `+` | Equivalent: every supplied prime is at least three and `width = ceil(sqrt(prime)) < prime`, so the new exponent `2*prime-width` differs from `prime-width` by one order of the prime-order base. |
| `nimfield::nim_product_128:265:34` | Outer `^` to `\|` | Equivalent: a shifted high half and a converted `u64` low half have no overlapping bits. |
| `nimfield::nim_square_128:281:28` | Outer `^` to `\|` | Equivalent: a shifted high half and a converted `u64` low half have no overlapping bits. |
| `nimpos::staircase_nim_winning_move:169` | `<` to `<=` | Equivalent: the early return excludes zero nim sum, so `c xor s` cannot equal `c`. |
| `nimpos::staircase_nim_winning_move:174` | `>` to `>=` | Equivalent: the early return excludes zero nim sum, so `prev xor s` cannot equal `prev`. |
| `surreal::sign_expansion:181` | `<` to `<=` | Equivalent: only zero changes sign selection and zero has an empty output prefix, so the selected sign is never written. |
| `surreal::from_sign_expansion:242` | `>` to `>=` | Equivalent: validation restricts every sign to minus one or plus one, excluding equality with zero. |
| `wythoff::sqrt_five_square:64` | `>` to `==` | Equivalent: Newton exits at the floor root; decrementing it on quotient equality is undone by the final upward correction. |
| `wythoff::sqrt_five_square:64` | `>` to `>=` | Equivalent: quotient equality causes one extra decrement from the floor root, which the final upward correction restores. |
| `wythoff::sqrt_five_square:69` | `>` to `>=` | Equivalent: after downward correction `next` exceeds the floor root, so `next*next > 5*v*v` and its quotient is strictly smaller than `next`. |
| `wythoff::consider:149` | Rank `+` to `*` | Equivalent: callers supply only Wythoff pairs, whose sums and products both strictly increase with positive pair index; swapping a pair preserves both and the first-heap tie breaker. |
| `wythoff::consider:150` | `>` to `>=` | Equivalent: equal tuple ranks determine identical heap pairs, so replacing the stored pair changes no value. |

The ground low-link test observes the private walk's returned invariant;
removing its initialization does not change the public graph nimber because
ground's low link is never used to classify an incoming bridge.
For the sum/product ranking proof, index zero has sum and product zero, and
every positive pair has two positive coordinates that strictly increase with
index. No test supplies non-P-position candidates to `consider`.

`tests/mutants_4_wythoff_nimfield.rs` also checks the zero sign path and invalid
zero signs, the zero nim-sum guard and exact staircase transfers, reduced
logarithms in the four-element field, cancellation of low field bits, and Wythoff choices against a finite game tree.
Expected values follow from mex, field distributivity and the sign definitions;
no fixture file was edited or populated by hand.

## Timeout analysis

None of these loops has a fixed iteration budget. Checked arithmetic can end
some corrupted walks with an error or panic; this is not a practical step cap.
The facts below concern the changed program, not an observed flaw in the real code.

| Location | Mutation | Iteration limit and termination fact |
| --- | --- | --- |
| `hackenbush::graph_bridges:199` | Cursor `+` to `*` | No limit: `edge * 1` revisits the same edge instead of advancing past it. |
| `hackenbush::graph_class:230` | `==` to `!=` | No limit: a representative with `parent == vertex` repeats forever. |
| `nim::nim_power:119` | `>` to `>=` | No limit: after shifting to zero the exponent stays zero and still satisfies the loop guard. |
| `nimfield::nim_order:133` | `/=` to `%=` | No limit: a successful reduction sets order to zero and subsequent zero-order power tests remain one. |
| `nimfield::modular_power:193` | `>` to `>=` | No limit: exponent zero remains zero under right shift. |
| `nimfield::nim_power_128:295` | `!=` to `==` | No limit for exponent zero: squaring and shifting leave the zero exponent unchanged. |
| `wythoff::quotient:43` | First `/` to `*` | No iteration budget in callers: increasing roots can keep the corrupted quotient above them; checked arithmetic or overflow may eventually abort. |
| `wythoff::quotient:45` | Remainder `/` to `*` | No iteration budget in callers: the enlarged remainder term invalidates the root estimate and the upward exit proof; arithmetic checks may abort. |
| `wythoff::sqrt_five_square:58` | Newton `/` to `*` | No fixed budget, but the first Newton comparison exits since twice the sum exceeds root, and unchanged correction loops then monotonically reach the floor root. |
| `wythoff::sqrt_five_square:59` | `>=` to `<` | No fixed budget, but for every nonzero input the first descending iterate exits early at `3*v`, leaving up to order `v` unit downward corrections; zero returns before the loop. |
| `wythoff::sqrt_five_square:69` | `>` to `<` | No practical limit: above the floor root the quotient is smaller, so upward iteration continues until checked arithmetic aborts. |
| `wythoff::sqrt_five_square:69` | `>` to `==` | No practical limit: above the floor root equality is impossible, so upward iteration continues until checked arithmetic aborts. |

## Validation

The focused run additionally exposed deletion of `GraphVertex.incoming` at
`hackenbush::graph_bridges:177`; the bridge-count assertion now checks that
the ground walk visits edge zero instead of treating it as an incoming edge.
This additional mutation is outside the fourteen in the headline count.

The focused test subset also exposed these additional OR substitutions,
which the full existing fixture tests already cover; the new tests now
exercise their overlap directly.

| Location | Mutation | Regression assertion |
| --- | --- | --- |
| `nimfield::nim_product_128:264:30` | Input-half `^` to `\|` | Multiplication of `2^64 xor 1` by one must preserve every bit. |
| `nimfield::nim_product_128:264:39` | Input-half `^` to `\|` | Multiplication of one by `2^64 xor 1` must preserve every bit. |
| `nimfield::nim_product_128:265:21` | Cross-term `^` to `\|` | Multiplication of one by one must give one without setting bit 64. |
| `nimfield::nim_product_128:265:50` | Low correction `^` to `\|` | Squaring by multiplication must equal the square operation even when low bits cancel. |
| `nimfield::nim_square_128:281:56` | Low correction `^` to `\|` | Squaring must distribute over XOR even when the two low results overlap. |

With cargo-mutants 27.1.0, the isolated ground-struct run completed with
three caught mutations: deletion of `time`, `low`, and `incoming`; its
unmutated baseline passed, and all changed programs failed the unit tests.
The original `low` deletion accounts for the headline kill; the other two
are outside the packet list.

The initial broad run discovered 444 mutations and passed its unmutated
baseline (20 seconds build, 42 seconds tests), but was interrupted.
The second broad attempt also passed its baseline (29 seconds build,
74 seconds tests), but was interrupted to leave time for the gate; its
automatic per-test timeout was 371 seconds. Two complete 444-case sweeps
could not fit the 40-minute session, so their full results remain unverified.
The additional focused run was interrupted after finding the `incoming`
miss, which the completed isolated rerun then caught.

The 29-case focused run completed with 10 caught, 18 missed and one
120-second timeout (`sqrt_five_square:69`, `>` to `==`). The 18 misses
are the thirteen equivalents in the main table and the five overlapping
128-bit substitutions in the additional table. Those five prompted the
final identity and squaring-law assertions and a separate seven-case rerun.
That rerun completed with five caught and two missed: every overlapping
substitution was caught, and only the two documented disjoint outer joins
survived. Its unmutated baseline passed.
An earlier five-second-cap attempt was inconclusive (28 unviable, one
documented equivalent missed), so it supplies no kill evidence.

The first gate attempt stopped in Perl path enumeration because the
environment find shim inserted a truncation marker into its output. The
unchanged gate was restarted with an exported shell function delegating
find to `/usr/bin/find`; the full rerun passed core Rust, no_std, clippy, documentation, C, Go,
Perl and WebAssembly checks, but failed the pre-existing Python thread
test timing threshold (22.35 seconds versus 20); its result equality
assertion passed, as did the other 103 Python tests. The Python retry again passed result equality but took 24.63 seconds;
a single-CPU retry took 33.63 seconds, also above the unchanged threshold.
No Python test or implementation was changed. MATLAB-and-later stages
were started separately for supplemental coverage: generation, style,
lint, metrics, MEX C lint and all Octave tests passed (2,331 native
rows, 2,301 bound rows replayed, zero differences). Excel metadata
validation passed; execution was interrupted during Excel type checks
at the session deadline, leaving later stages unverified. A full `GATE GREEN`
run was not obtained within the session.

All requested test and report changes are written; the remaining
verification requires enough runtime for the two full mutation sweeps
and an environment that meets the existing Python thread timing limit.
No production correctness defect was identified.
