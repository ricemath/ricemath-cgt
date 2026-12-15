with Fixture_Reader;

--  Exact integer APIs serve both Float and Long_Float profiles: zero tolerance.

package Wythoff_Tests is
   procedure Replay (T : Fixture_Reader.Table);
   procedure Properties;
end Wythoff_Tests;
