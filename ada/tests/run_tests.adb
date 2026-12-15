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

   --  Given typed errors, their identifiers preserve the kind and input name.
   procedure Test_Error_Identifiers is
   begin
      Assert
        (Identifier (Invalid ("out", "short")) = "InvalidInput:out",
         "identifier keeps the input name");
      Assert
        (Identifier (Invalid ("", "")) = "InvalidInput:",
         "identifier keeps an empty input name");
      Assert
        (Identifier (No_Value ("overflow")) = "NoValue",
         "identifier keeps the no-value kind");
      Assert
        (Identifier (No_Value ("")) = Identifier (No_Value ("overflow")),
         "identifier does not compare reasons");
   end Test_Error_Identifiers;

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

   Fixture_Path : constant String := "tests/fixtures/exact.tsv";

   --  The row count named in the file header and the count of other lines, as the
   --  Go reader finds them (comment lines skipped, the column line not a row).
   procedure Count_Lines (Header_Rows : out Natural; Data_Rows : out Integer) is
      File : Ada.Text_IO.File_Type;
   begin
      Header_Rows := 0;
      Data_Rows := -1;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture_Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : constant Natural := Ada.Strings.Fixed.Index (Line, " rows");
         begin
            if Line (Line'First) /= '#' then
               Data_Rows := Data_Rows + 1;
            elsif Line'Length > 8 and then Line (1 .. 8) = "# file: " then
               declare
                  Semi : constant Natural :=
                    Ada.Strings.Fixed.Index
                      (Line, ";", Going => Ada.Strings.Backward);
               begin
                  Header_Rows := Natural'Value (Line (Semi + 1 .. Stop - 1));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Count_Lines;

   procedure Test_Fixture_Rows is
      Header_Rows : Natural;
      Data_Rows   : Integer;
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path);
   begin
      Count_Lines (Header_Rows, Data_Rows);
      Assert (Header_Rows > 1000, "header row count");
      Assert (Natural (T.Rows.Length) = Data_Rows, "rows equal data lines");
      Assert (Natural (T.Rows.Length) = Header_Rows, "rows equal header count");
      Assert (Natural (T.Columns.Length) = 6, "six columns");
      Assert (Fixture_Reader.Col (T, "x") = 6, "column x");
   end Test_Fixture_Rows;

   procedure Test_Bad_Row is
      use type Ada.Containers.Count_Type;
      Tab : constant Character := ASCII.HT;
   begin
      declare
         T : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             ("t.tsv",
              "# c" & ASCII.LF & "a" & Tab & "b" & ASCII.CR & ASCII.LF
              & Tab & "NaN" & ASCII.LF & "-inf" & Tab & ASCII.LF);
      begin
         Assert (T.Rows.Length = 2, "two rows");
         Assert (Fixture_Reader.Field (T.Rows (1), 1) = "", "empty field");
         Assert (Fixture_Reader.Field (T.Rows (1), 2) = "NaN", "NaN text");
         Assert (Fixture_Reader.Field (T.Rows (2), 1) = "-inf", "inf text");
         Assert (Fixture_Reader.Field (T.Rows (2), 2) = "", "last empty");
      end;
      begin
         declare
            T : constant Fixture_Reader.Table :=
              Fixture_Reader.Parse
                ("t.tsv", "# c" & ASCII.LF & "a" & Tab & "b" & ASCII.LF
                 & "1" & Tab & "2" & ASCII.LF & "3" & ASCII.LF);
         begin
            Assert (False, "bad row accepted" & T.Rows.Length'Image);
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = "t.tsv line 4: got 1 fields, want 2",
               "message: " & Ada.Exceptions.Exception_Message (E));
      end;
   end Test_Bad_Row;

   function Wrong
     (Args : Fixture_Reader.Field_Vectors.Vector) return Fixture_Reader.Result
   is
      pragma Unreferenced (Args);
      R : Fixture_Reader.Result;
   begin
      R.Values.Append ("wrong");
      return R;
   end Wrong;

   procedure Test_Replay is
      T   : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path);
      Rep : constant Fixture_Reader.Report :=
        Fixture_Reader.Replay (T, "nim_product", Wrong'Unrestricted_Access);
   begin
      Assert (Rep.Rows > 0, "replay found rows");
      Assert
        (Rep.Failures >= Rep.Rows - Rep.Error_Rows
         and then Rep.Failures <= Rep.Rows + Rep.X_Rows,
         "wrong function fails every value row");
   end Test_Replay;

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
   Run ("Typed error identifiers", Test_Error_Identifiers'Access);
   Run ("Constants equal Rust", Test_Constants'Access);
   Run ("Constants for Float, Long_Float", Test_Real'Access);
   Run ("Fixture reader row counts", Test_Fixture_Rows'Access);
   Run ("Fixture reader bad row", Test_Bad_Row'Access);
   Run ("Replay rejects wrong results", Test_Replay'Access);
   if Failed > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
