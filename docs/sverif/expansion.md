# Expansion survey after release 0.1

This is a proposal, not an implementation plan transition or a change to PLAN.md.
Inputs: PLAN.md (scope, adjustments, later list, C1–C8), PROVENANCE.md,
all 14 files in spec/, src/lib.rs re-exports and docs/sverif/dod.md.
The public module functions were checked as well: a missing root re-export does
not make an implemented function new work. No reference values are supplied here.

## Evidence and source terms

SKIPPED: external mpmath 1.3.0 documentation and approved books/papers;
this run prohibits network access. No download was attempted. No upstream code,
module catalogue or docstring was read. Repository definitions support the small
drafts below; larger topics require the source reading explicitly listed below.
No candidate claims an upstream function was found. User reasons are inferred
use cases, with their repository or textbook-topic source named in the table.

Source keys apply to every table row that cites them:

- R: this repository, MIT OR Apache-2.0; exact input files named per row.
- B: Bouton, nim paper, as published; PROVENANCE.md permits citation/text reading,
  but text was not read, locator missing; reproduction/licensing terms unverified.
- W: Wythoff, game paper, as published; same unread/unverified terms as B.
- WW: Berlekamp, Conway and Guy, *Winning Ways for your Mathematical Plays*,
  as published; book text not read, locator missing; no reproduction permission claimed.
- ON: Conway, *On Numbers and Games*, as published; book text not read,
  locator missing; no reproduction permission claimed.
- GS: Guy and Smith, octal-games paper, as published; unread, locator missing;
  reproduction/licensing terms unverified.
- XW: mpmath 1.3.0 documentation, BSD-3-Clause per PROVENANCE.md;
  not consulted here; proposed external numerical oracle only for Wythoff pairs.

Licence screening uses PROVENANCE.md only; it is not a fresh external licence audit.
Implement from definitions, never copy book/paper tables or source code. No external
data set is proposed. Importing any such data requires its own terms and owner check.
Do not read CGSuite, GPL/LGPL code, Numerical Recipes or Boost. Reading a new source
requires the provenance/licence step first; this row changes no source approvals.

## Existing deferred items: do not schedule again

PLAN.md postpones hexadecimal games, wider nimbers, discrete logs and Green graph
fusion. spec/hex_games.yaml, nim128.yaml, nim_log.yaml and green_graph.yaml instead
mark these implemented, with module APIs hex_grundy, the four nim_*_128 functions,
nim_discrete_log/nim_is_primitive and green_graph_value. Thus those exclusions no
longer justify new implementations. spec/nim_variants.yaml also already supplies
staircase and Lasker nim. The original core allocation/representation constraints
still apply. The first-digit-4 restriction remains on octal_grundy, although
hex_grundy already handles splitting without taking. Thermograph binding coverage
needs a separate inventory: the done bar records checks, not proof that gaps persist.

## Candidate table

Signatures are sketches, not additions to the public API. `Error`, `Dyadic` and
`Thermograph` mean the current types; other named types below need owner design.
O is an independent Python integer/fraction oracle; S is independent exhaustive
position search or another method; X is an external oracle; P is Rust properties.
X is unavailable except XW; S and P replace it elsewhere. No route calls Rust to
produce expectations. Drafts name proposed tests, not tests already on this base.

Size counts are **medium rows**, not elapsed time: C1–C6 include Rust, spec, an
oracle/generator row and generated fixtures in 1–2 rows total. The row split must
respect the current prohibition on function rows changing tools or fixtures.
A complete surface rollout adds six separately scoped medium rows per candidate:
C, wasm/JS, pure Go, Go cgo, ctypes and pyo3 (not on this base per the done bar).
Those rows include replay, errors, docs and gate updates; shared infrastructure,
new types and research add rows stated below. No binding work is hidden in a core
estimate. Each writing row must fit 40 minutes; split further at useful boundaries.

| ID / kind | Name and Rust signature sketch | User reason and source | Source / licence | Oracle routes | Size: core; full surfaces | Needs and scope decision |
|---|---|---|---|---|---|---|
| C1 Convenience | `nim_sum(heaps: &[u64]) -> u64` | Callers holding heaps need their combined nimber, not only a move; spec/nimpos.yaml nim-sum rule. | R (spec/nimpos.yaml), B | O bit counts; S small multiset games; P xor laws; X none | 1–2; +6 | No tools, checker, dependency or research; empty list is the identity. DISC-5. |
| C2 Convenience | `misere_nim_winning_move(heaps: &[u64]) -> Option<(usize, u64)>` | A player needs an actual move after the existing misere predicate; spec/nimpos.yaml. | R (spec/nimpos.yaml), B | O parity rule; S misere position search; P legal deterministic move; X none | 1–2; +6 | No new tools/dependency; agree terminal convention and tie rule in draft. DISC-5. |
| C3 Convenience | `subtraction_value(set: &[u32], n: usize, work: &mut [u32]) -> Result<u32, Error>` | Users with one heap should not manually index a generated prefix; spec/subtraction.yaml. | R (spec/subtraction.yaml), WW | O mex recurrence; S game plus nim heap; P prefix/workspace laws; X none | 1–2; +6 | No new tools/dependency; caller workspace keeps no allocation; approve validation order. DISC-5. |
| C4 Convenience | `wythoff_pairs(start: u64, out: &mut [(u64, u64)]) -> Result<(), Error>` | A table or calculator needs a range rather than repeated scalar calls; spec/wythoff.yaml. | R (spec/wythoff.yaml), W, XW | O integer isqrt; S mex pairs; X mpmath; P complementarity | 1–2; +6 | Existing generator's mpmath only; no Rust dependency; specify empty/overflow writes. DISC-5. |
| C5 Convenience | `thermograph_at(g: &Thermograph, t: Dyadic) -> Result<(Dyadic, Dyadic), Error>` | Plotters need wall values at a temperature instead of interpolating exposed points; spec/thermograph.yaml and C6. | R (spec/thermograph.yaml), ON | O fraction interpolation; S pointwise scaffolds; P endpoints/mast; X none | 1–2; +6 plus constructor infrastructure if absent | No new checker/dependency; restrict t to at least -1, retain Dyadic errors; no general cooling claim. DISC-5. |
| C6 Sibling | `octal_split_grundy(code: &str, out: &mut [u32]) -> Result<(), Error>` | Octal users should not need to discover the hex entry point for leading 4; PLAN adjustment 5. | R (spec/octal.yaml, spec/hex_games.yaml), GS, WW | O legal splits; S full position mex; P hex agreement; X none | 1–2; +6 | Exclusion partly obsolete: engine exists, parser/API restriction persists. Decide alias versus extending existing API; no period theorem extension. DISC-5. |
| C7 Sibling | `short_game_compare(games: &[ShortGameNode], a: u32, b: u32, work: &mut [u8]) -> Result<GameOrder, Error>` | General short-game users need equality/order including fuzzy outcomes, beyond Dyadic order; PLAN later list. | R (PLAN.md), ON, WW | O recursive comparison; S bounded game-tree search; P negation/order laws; X none | 4–6; +6 plus shared game types | PLAN deferral still holds: general games need representation/canonicalisation research; owner must choose bounded arena versus alloc feature. No dependency assumed. DISC-5. |
| C8 Sibling | `misere_quotient(games: &[ImpartialNode], out: &mut [u32], work: &mut [u32]) -> Result<usize, Error>` | Misere heap sums need indistinguishability classes beyond Bouton's special case; PLAN later list. | R (PLAN.md), WW | O finite-universe equivalence; S exhaustive contexts; P congruence; X none | research 2–3 then 4–6; +6 plus types | Deferral still holds; define a finite closed universe and certificate, never claim a finite sample proves an unrestricted quotient. Source/termination research, no assumed dependency. DISC-5. |
| C9 Sibling | `loopy_outcome(nodes: &[LoopyNode], root: u32, work: &mut [u8]) -> Result<Outcome, Error>` | Cyclic play requires a draw/outcome model absent from finite-birthday APIs; PLAN later list. | R (PLAN.md), ON, WW | O retrograde fixed point; S bounded strategy enumeration; P relabelling; X none | research 1–2 then 3–5; +6 plus types | Deferral still holds: choose impartial/partizan rules and infinite-play convention first; graph capacity and new type design, no dependency assumed. DISC-5. |
| C10 Sibling | `short_game_sum(games: &[ShortGameNode], a: u32, b: u32, out: &mut [ShortGameNode]) -> Result<u32, Error>` | Users need disjunctive sums of non-number games beyond thermograph scaffolds; PLAN later list. | R (PLAN.md), ON, WW | O explicit product game; S strategy outcomes; P zero/commutation via comparison; X none | research/design 1–2 then 3–5; +6 plus shared types | Allocation deferral still holds; depends on C7 representation, bounded output policy and canonical-form decision. No alloc feature without owner approval. DISC-5. |
| C11 Adjacent | `dag_grundy(offsets: &[u32], edges: &[u32], out: &mut [u32]) -> Result<(), Error>` | Finite puzzle move DAGs need Grundy values without a heap-code encoding; mex topic in spec/subtraction.yaml. | R (spec/subtraction.yaml), WW | O recursive mex; S node plus nim-heap outcomes; P edge order/duplicates; X none | 2–3; +6 | Owner DISC-5, not a generic graph utility; define topologically ordered CSR and stack/mex capacities. No new crate/checker; read approved theory before final spec. |
| C12 Adjacent | `blue_red_tree_value(parent: &[u32], blue: &[bool]) -> Result<Dyadic, Error>` | Hackenbush users have branching coloured trees, not just strings or all-green trees; spec/hackenbush.yaml topics. | R (spec/hackenbush.yaml), WW, ON | O edge-cut number recursion; S bounded option/simplicity enumeration; P colour reversal/stalk reduction; X none | research 1–2 then 2–4; +6 | Owner DISC-5; research efficient tree method and prove number-valued domain, bound edges and exact intermediate range; no new crate assumed. |

## Draft boundary and verification

The five linked YAML files have the same top-level fields as spec/ and
`status: proposed`; they belong here because tools/check_specs.py checks implemented
module functions in spec/. Proposed fixture labels are reservations only: a later
owner-authorized oracle row must generate them and their MANIFEST; never hand-enter
values or alter existing fixtures in a function row. O/S expectations must not call
the crate, including when the proposed implementation delegates to existing APIs.
The drafts fix observable edge behaviour to make implementation reviewable.
For every future row: Given its inputs, when its named Rust tests run, then they
finish under one minute, use no whole-board reads and require no Petri-net change.
No settings, runtime state, test selection or file inventory is introduced here.
Only proposal documents are added; the session-required worker note is the explicit
exception under docs/worker-notes/. No existing plan, API, fixture or spec is changed.

## Ranked list and decisions before starting

1. C1 [nim_sum](proposed/nim_sum.yaml): approve the public name and empty-list identity; start with the core/oracle split.
2. C2 [misere_nim_winning_move](proposed/misere_nim_winning_move.yaml): approve first-heap/least-remainder tie rule and terminal `None`.
3. C4 [wythoff_pairs](proposed/wythoff_pairs.yaml): approve batch name and preflight overflow with unchanged output.
4. C3 [subtraction_value](proposed/subtraction_value.yaml): approve caller-workspace shape and validation order.
5. C5 [thermograph_at](proposed/thermograph_at.yaml): approve interpolation domain/name and determine constructor work for each binding.
6. C6 octal_split_grundy: choose a discoverability alias or an intentional expansion of octal_grundy's accepted language.
7. C11 dag_grundy: approve DISC-5 ownership, CSR input order, node/mex limits and approved-source reading.
8. C12 blue_red_tree_value: require a read source, a bounded exact algorithm and a domain proof before implementation sizing is final.
9. C7 short_game_compare: approve bounded arenas or alloc and define four-way order; scope canonical forms separately.
10. C10 short_game_sum: settle C7 types, caller-output capacity and whether canonicalisation is required.
11. C9 loopy_outcome: define play/termination conventions and bounded graph representation before research produces a final spec.
12. C8 misere_quotient: define the closed universe and certificate, then approve research before committing implementation rows.
