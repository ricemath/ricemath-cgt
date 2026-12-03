Implement Python part 2 over the existing ctypes factory and C ABI.
Read PLAN.md and the repository rules first; retain the current core and defer thermograph construction.
Add observable return-value and error-detail tests before binding the remaining functions.
Run focused Python validation and the declared project gate; record any blockers here.
Read the ctypes factory and C layout: four exports are absent; add exact exports and defer general thermograph per the recorded owner decision. Added the initial public API test before implementation.
Initial focused run fails for all 20 missing public functions, as intended. Added four C exports, generated their header, and added one C smoke check each; extending the existing factory next.
- 2026-12-03T15:41:04Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: capi/include/ricemath_cgt.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-d6aee30cc51a4581a4c93d094efb291f.md, python/ricemath_cgt/_native.py, python/tests/test_part2.py.
- 2026-12-03T15:42:04Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: capi/include/ricemath_cgt.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-d6aee30cc51a4581a4c93d094efb291f.md, python/ricemath_cgt/_native.py, python/tests/test_part2.py.
- 2026-12-03T15:43:05Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: capi/include/ricemath_cgt.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-d6aee30cc51a4581a4c93d094efb291f.md, python/ricemath_cgt/_native.py, python/tests/test_part2.py.
- 2026-12-03T15:44:05Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: capi/include/ricemath_cgt.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-d6aee30cc51a4581a4c93d094efb291f.md, python/ricemath_cgt/_native.py, python/tests/test_part2.py.
