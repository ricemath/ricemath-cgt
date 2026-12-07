# Changelog

## Unreleased

- Local Python ctypes package, with exact fixture replay, concurrent calls and an example checked against docs/python.md; not published.
- WebAssembly module and private JavaScript wrapper, with build instructions and a Node example checked against docs/wasm.md by the gate.
- C library `capi/` (static and shared; its original release had 25 functions, not `thermograph`, stateless status codes and error details; generated header `capi/include/ricemath_cgt.h`; not published).
- Module functions beyond the original 26 root functions: 11 functions (`nim_discrete_log`, `nim_is_primitive`, `nim_product_128`, `nim_square_128`, `nim_power_128`, `nim_inverse_128`, `staircase_nim_winning_move`, `lasker_nim_grundy`, `lasker_nim_is_p_position`, `hex_grundy`, `green_graph_value`), so 37 specified functions in all; they are not re-exported at the root.
- The current C header declares 39 exports: 36 functions (all 37 except `thermograph`) and 3 helpers (`rm_cgt_error_kind`, `rm_cgt_error_kind_name`, `rm_cgt_version`).
- Documentation: the hidden-number limitation of `thermograph` (PLAN.md adjustment 3: a form such as `{-5 | 5}` gives `NoValue`) is stated in the README.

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
