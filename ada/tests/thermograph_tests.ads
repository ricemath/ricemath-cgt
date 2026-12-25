with Fixture_Reader;

--  Replay of the thermograph_of_number rows of tests/fixtures/exact.tsv, and an
--  input that leaves the dyadic range.
package Thermograph_Tests is
   procedure Test_Replay (T : Fixture_Reader.Table);
   procedure Test_Invalid_Input;
end Thermograph_Tests;
