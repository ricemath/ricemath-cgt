with Fixture_Reader;

--  Tests of Subtraction and Surreal: fixture replay and Rust test ports.
--  Integer APIs are the same for Float and Long_Float: tolerance is zero.

package Surreal_Tests is
   procedure Replay (T : Fixture_Reader.Table);
   procedure Test_Budget;
   procedure Test_Round_Trip;
   procedure Test_Subtraction;
end Surreal_Tests;
