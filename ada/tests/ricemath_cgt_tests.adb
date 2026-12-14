with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Cgt;     use Ricemath_Cgt;
with Ricemath_Cgt.Float_Constants;
with Ricemath_Cgt.Long_Float_Constants;

package body Ricemath_Cgt_Tests is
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

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Display (Invalid ("a", "x")) = "invalid input a: x", "invalid");
      Assert (Display (No_Value ("r")) = "no value: r", "no_value");
      Assert
        (Display (Invalid ("", "")) = "invalid input : ", "empty invalid");
      Assert (Display (No_Value ("")) = "no value: ", "empty no_value");
      Assert (Invalid ("a", "x").Kind = Invalid_Input, "kind invalid");
      Assert (No_Value ("r").Kind = No_Value, "kind no_value");
   end Test_Errors;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Max_Exp = 62, "Max_Exp");
      Assert (Max_Points = 32, "Max_Points");
      Assert (Zero.Num = 0 and then Zero.Exp = 0, "Zero");
      Assert (One.Num = 1 and then One.Exp = 0, "One");
   end Test_Constants;

   procedure Test_Real (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F renames Ricemath_Cgt.Float_Constants;
      package L renames Ricemath_Cgt.Long_Float_Constants;
   begin
      Assert (F.Max_Exp_Real = 62.0, "Float Max_Exp");
      Assert (F.Max_Points_Real = 32.0, "Float Max_Points");
      Assert (F.Zero_Real = 0.0 and then F.One_Real = 1.0, "Float Zero One");
      Assert (L.Max_Exp_Real = 62.0, "Long_Float Max_Exp");
      Assert (L.Max_Points_Real = 32.0, "Long_Float Max_Points");
      Assert (L.Zero_Real = 0.0 and then L.One_Real = 1.0, "Long_Float Zero One");
   end Test_Real;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Errors'Access, "Error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "Constants equal Rust");
      Register_Routine (T, Test_Real'Access, "Constants for Float, Long_Float");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Cgt");
   end Name;
end Ricemath_Cgt_Tests;
