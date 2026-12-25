with Fixture_Reader;
package Position_Tests is
   procedure Replay (T : Fixture_Reader.Table);
   --  Replays the hex_grundy rows of tests/data/hex_games.tsv.
   procedure Replay_Hex (T : Fixture_Reader.Table);
   procedure Properties;
end Position_Tests;
