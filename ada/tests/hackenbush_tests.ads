with Fixture_Reader;

--  Tests of Ricemath_Cgt.Hackenbush: fixture replay and ports of the Rust
--  tests. The unit uses no float arithmetic, so one run covers the f64 and f32
--  instances: no Real type is used.
package Hackenbush_Tests is
   --  Given the fixture rows of the three functions, when replayed in Ada,
   --  then every row passes, error rows by error kind and input name.
   procedure Test_Replay (T : Fixture_Reader.Table);

   --  Given short strings and the 62 and 63 edge limits, when evaluated, then
   --  the values and the No_Value error equal Rust.
   procedure Test_Blue_Red;

   --  Given trees with bad parents or too many edges, when evaluated, then
   --  the error order equals Rust.
   procedure Test_Green_Tree_Errors;

   --  Given graphs with bridges and cycles, when evaluated, then the
   --  nimbers and errors equal Rust.
   procedure Test_Green_Graph;

   --  Port of the Rust test: the ground low link starts at its time, one.
   procedure Test_Ground_Low_Link;
end Hackenbush_Tests;
