Implement Python part 2 over the existing ctypes factory and C ABI.
Read PLAN.md and the repository rules first; retain the current core and defer thermograph construction.
Add observable return-value and error-detail tests before binding the remaining functions.
Run focused Python validation and the declared project gate; record any blockers here.
Read the ctypes factory and C layout: four exports are absent; add exact exports and defer general thermograph per the recorded owner decision. Added the initial public API test before implementation.
Initial focused run fails for all 20 missing public functions, as intended. Added four C exports, generated their header, and added one C smoke check each; extending the existing factory next.
