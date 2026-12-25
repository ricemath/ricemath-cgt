with Fixture_Reader;

--  Replay of the nim and nimfield fixture rows, and ports of the Rust tests.
package Nim_Tests is
   procedure Test_Replay (T : Fixture_Reader.Table);
   procedure Test_Small_Field;
   procedure Test_Fermat_Squares;
   procedure Test_Prime_Log;
   procedure Test_Field_Functions;
   procedure Test_Wide;
   procedure Test_Lasker_Nim;
   procedure Test_Staircase;
end Nim_Tests;
