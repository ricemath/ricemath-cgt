with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with AUnit.Test_Suites;
with Ricemath_Cgt_Suite;

procedure Run_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite
   renames Ricemath_Cgt_Suite.Suite;

   procedure Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Run (Reporter, Status);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
