with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Cgt;     use Ricemath_Cgt;

--  The tests run in one main. A failed Assert sets the exit status.
procedure Run_Tests is
   Failed : Natural := 0;

   --  The version of the Cargo.toml in the repository root (the gate runs there).
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return Line (12 .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version is
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Errors is
   begin
      Assert (Display (Invalid ("a", "x")) = "invalid input a: x", "invalid");
      Assert (Display (No_Value ("r")) = "no value: r", "no_value");
      Assert
        (Display (Invalid ("", "")) = "invalid input : ", "empty invalid");
      Assert (Display (No_Value ("")) = "no value: ", "empty no_value");
      Assert (Invalid ("a", "x").Kind = Invalid_Input, "kind invalid");
      Assert (No_Value ("r").Kind = Ricemath_Cgt.No_Value, "kind no_value");
   end Test_Errors;

   procedure Test_Constants is
   begin
      Assert (Max_Exp = 62, "Max_Exp");
      Assert (Max_Points = 32, "Max_Points");
      Assert (Zero.Num = 0 and then Zero.Exp = 0, "Zero");
      Assert (One.Num = 1 and then One.Exp = 0, "One");
   end Test_Constants;

   procedure Test_Real is
      package F renames Ricemath_Cgt.Float_Constants;
      package L renames Ricemath_Cgt.Long_Float_Constants;
   begin
      Assert (F.Max_Exp_Real = 62.0, "Float Max_Exp");
      Assert (F.Max_Points_Real = 32.0, "Float Max_Points");
      Assert (F.Zero_Real = 0.0 and then F.One_Real = 1.0, "Float Zero One");
      Assert (L.Max_Exp_Real = 62.0, "Long_Float Max_Exp");
      Assert (L.Max_Points_Real = 32.0, "Long_Float Max_Points");
      Assert
        (L.Zero_Real = 0.0 and then L.One_Real = 1.0, "Long_Float Zero One");
   end Test_Real;

   procedure Run (Name : String; Test : not null access procedure) is
   begin
      Test.all;
      Ada.Text_IO.Put_Line ("OK: " & Name);
   exception
      when E : Assertion_Error =>
         Failed := Failed + 1;
         Ada.Text_IO.Put_Line
           ("FAILED: " & Name & ": " & Ada.Exceptions.Exception_Message (E));
   end Run;
begin
   Run ("Version equals Cargo.toml", Test_Version'Access);
   Run ("Error texts equal Rust", Test_Errors'Access);
   Run ("Constants equal Rust", Test_Constants'Access);
   Run ("Constants for Float, Long_Float", Test_Real'Access);
   if Failed > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
