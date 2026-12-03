# Changelog

## Unreleased

- Local Python ctypes package, with exact fixture replay, concurrent calls and an example checked against docs/python.md; not published.
- WebAssembly module and private JavaScript wrapper, with build instructions and a Node example checked against docs/wasm.md by the gate.
- C library `capi/` (static and shared, 25 functions, not `thermograph`, stateless status codes and error details; generated header `capi/include/ricemath_cgt.h`; not published).

## 0.1.0

- Repository gate, licences, provenance, exact oracle fixtures and lint standard v1.
- Shared API: `Dyadic` (exact dyadic rationals, checked arithmetic, ordering and text form),
  `Error`, and `VERSION`.
- `nim`: `nim_product`, `nim_square`, `nim_power`, `nim_inverse` for nimbers below `2^64`.
- `nimfield`: `nim_sqrt`, `nim_trace`, `nim_order`.
- `nimpos`: `nim_winning_move`, `misere_nim_is_p_position`, `moore_nim_is_p_position`.
- `subtraction`: `subtraction_grundy`, `subtraction_period`.
- `octal`: `octal_grundy`, `octal_period` with a periodicity certificate.
- `surreal`: `birthday`, `simplest_between`, `sign_expansion`, `from_sign_expansion`,
  `canonical_options`.
- `hackenbush`: `blue_red_string_value`, `green_tree_value`.
- `wythoff`: `wythoff_pair`, `is_wythoff_p_position`, `wythoff_winning_move`.
- `thermograph`: `Thermograph`, `thermograph_of_number`, `thermograph`, and `MAX_POINTS`.
- All 26 functions re-exported at the crate root; exact fixture replay and route P tests,
  validation report and example, default and `no_std` host checks in the gate.
- README function ranges and validation counts, synchronized 0.1.0 metadata, and an owner
  release checklist. Publishing remains disabled until the owner acts.
