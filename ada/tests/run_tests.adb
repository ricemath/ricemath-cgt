with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Example_Tests;
with Fixture_Reader;
with Hackenbush_Tests;
with Nim_Tests;
with Thermograph_Tests;
with Position_Tests;
with Surreal_Tests;
with Wythoff_Tests;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Cgt;     use Ricemath_Cgt;

--  The tests run in one main. A failed Assert sets the exit status.
procedure Run_Tests is
   Failed : Natural := 0;
   Ran    : Natural := 0;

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

   --  Replay itself is tested against oracle fields, not an Ada math port.
   Oracle_Row : Fixture_Reader.Row;
   Oracle_Table : constant Fixture_Reader.Table :=
     Fixture_Reader.Read (Fixture_Path);
   type Replay_Mode is
     (Exact, Wrong_Kind, Wrong_Name, Extra_Field, Missing_Field,
      Unexpected_Error, Unexpected_Value);
   Mode : Replay_Mode := Exact;

   function Oracle
     (Args : Fixture_Reader.Field_Vectors.Vector) return Fixture_Reader.Result
   is
      use Fixture_Reader;
      pragma Unreferenced (Args);
      Err : constant String := Field (Oracle_Row, Col (Oracle_Table, "error"));
      R : Result;
   begin
      if Mode = Unexpected_Error then
         return Failure (No_Value ("test reason"));
      elsif Err /= "-" and then Mode /= Unexpected_Value then
         if Mode = Wrong_Kind then
            return Failure (Invalid ("wrong", "test reason"));
         elsif Mode = Wrong_Name then
            return Failure (Invalid ("wrong", "test reason"));
         elsif Err = "NoValue" then
            return Failure (No_Value ("test reason"));
         else
            return Failure (Invalid (Err (14 .. Err'Last), "test reason"));
         end if;
      end if;
      for V of Split (Field (Oracle_Row, Col (Oracle_Table, "o"))) loop
         R.Values.Append (To_String (V));
      end loop;
      if Mode = Extra_Field then
         R.Values.Append ("extra");
      elsif Mode = Missing_Field then
         R.Values.Clear;
      end if;
      return R;
   end Oracle;

   --  Given all rows, replay accepts their O, X and typed error results.
   procedure Test_Replay_Accepts is
      use Fixture_Reader;
      T : Table := Oracle_Table;
      Checked : Natural := 0;
   begin
      Mode := Exact;
      for R of Oracle_Table.Rows loop
         Oracle_Row := R;
         T.Rows.Clear;
         T.Rows.Append (R);
         declare
            Rep : constant Report := Replay
              (T, Field (R, Col (T, "function")), Oracle'Unrestricted_Access);
            Has_Error : constant Boolean := Field (R, Col (T, "error")) /= "-";
            Has_X : constant Boolean :=
              not Has_Error and then Field (R, Col (T, "x")) /= "-";
         begin
            Assert (Rep.Rows = 1 and then Rep.Failures = 0, "oracle replay");
            Assert (Rep.Error_Rows = Boolean'Pos (Has_Error), "error count");
            Assert (Rep.X_Rows = Boolean'Pos (Has_X), "X count");
            Checked := Checked + Rep.Rows;
         end;
      end loop;
      Assert (Checked = Natural (Oracle_Table.Rows.Length), "every row replayed");
   end Test_Replay_Accepts;

   --  Given one row of each shape, corrupt each output route and error tag.
   procedure Test_Replay_Guards is
      use Fixture_Reader;
      T : Table := Oracle_Table;
      Value_Checked, X_Checked, Kind_Checked, Name_Checked : Boolean := False;

      procedure Reject (M : Replay_Mode; Failures : Positive := 1) is
         Rep : Report;
      begin
         Mode := M;
         Rep := Replay
           (T, Field (Oracle_Row, Col (T, "function")),
            Oracle'Unrestricted_Access);
         Assert (Rep.Failures = Failures, "rejected " & M'Image);
      end Reject;
   begin
      for R of Oracle_Table.Rows loop
         Oracle_Row := R;
         T.Rows.Clear;
         T.Rows.Append (R);
         declare
            Err : constant String := Field (R, Col (T, "error"));
         begin
            if Err = "-" and then not Value_Checked then
               Reject (Extra_Field);
               Reject (Missing_Field);
               Reject (Unexpected_Error);
               Value_Checked := True;
            elsif Err = "NoValue" and then not Kind_Checked then
               Reject (Wrong_Kind);
               Reject (Unexpected_Value);
               Kind_Checked := True;
            elsif Err /= "-" and then Err /= "NoValue"
              and then not Name_Checked
            then
               Reject (Wrong_Name);
               Name_Checked := True;
            end if;
            if Err = "-" and then Field (R, Col (T, "x")) /= "-"
              and then not X_Checked
            then
               Reject (Extra_Field, 2);
               Mode := Exact;
               declare
                  Changed : Row := R;
               begin
                  Changed.Fields.Replace_Element
                    (Col (T, "x"), To_Unbounded_String ("changed"));
                  T.Rows.Replace_Element (1, Changed);
                  Reject (Exact);
               end;
               X_Checked := True;
            end if;
         end;
      end loop;
      Assert (Value_Checked and X_Checked and Kind_Checked and Name_Checked,
              "all replay guards exercised");
      declare
         Rep : constant Report := Replay (T, "absent", Wrong'Unrestricted_Access);
      begin
         Assert (Rep.Rows = 0 and then Rep.Failures = 1, "missing function");
      end;
   end Test_Replay_Guards;

   procedure Test_Hackenbush_Replay is
   begin
      Hackenbush_Tests.Test_Replay (Oracle_Table);
   end Test_Hackenbush_Replay;

   procedure Test_Position_Replay is
   begin
      Position_Tests.Replay (Oracle_Table);
   end Test_Position_Replay;

   procedure Test_Hex_Replay is
      Hex_Table : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/hex_games.tsv");
   begin
      Position_Tests.Replay_Hex (Hex_Table);
   end Test_Hex_Replay;

   procedure Test_Surreal_Replay is
   begin
      Surreal_Tests.Replay (Oracle_Table);
   end Test_Surreal_Replay;

   procedure Test_Wythoff_Replay is
   begin
      Wythoff_Tests.Replay (Oracle_Table);
   end Test_Wythoff_Replay;

   procedure Test_Nim_Replay is
   begin
      Nim_Tests.Test_Replay (Oracle_Table);
   end Test_Nim_Replay;

   procedure Test_Thermograph_Replay is
   begin
      Thermograph_Tests.Test_Replay (Oracle_Table);
   end Test_Thermograph_Replay;

   procedure Run (Name : String; Test : not null access procedure) is
   begin
      Ran := Ran + 1;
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
   Run ("Replay accepts every oracle row", Test_Replay_Accepts'Access);
   Run ("Replay guards O, X and typed errors", Test_Replay_Guards'Access);
   Run ("Hackenbush fixture replay", Test_Hackenbush_Replay'Access);
   Run ("Hackenbush Blue-Red", Hackenbush_Tests.Test_Blue_Red'Access);
   Run
     ("Hackenbush tree errors", Hackenbush_Tests.Test_Green_Tree_Errors'Access);
   Run ("Hackenbush graph", Hackenbush_Tests.Test_Green_Graph'Access);
   Run
     ("Hackenbush ground low link",
      Hackenbush_Tests.Test_Ground_Low_Link'Access);
   Run ("Position replay", Test_Position_Replay'Access);
   Run ("Position properties", Position_Tests.Properties'Access);
   Run ("Hex fixture replay", Test_Hex_Replay'Access);
   Run ("Subtraction and surreal fixture replay", Test_Surreal_Replay'Access);
   Run ("Subtraction transition budget", Surreal_Tests.Test_Budget'Access);
   Run ("Surreal round trip", Surreal_Tests.Test_Round_Trip'Access);
   Run ("Subtraction properties", Surreal_Tests.Test_Subtraction'Access);
   Run ("Wythoff fixture replay", Test_Wythoff_Replay'Access);
   Run ("Wythoff properties", Wythoff_Tests.Properties'Access);
   Run
     ("Example equals docs/ada.md",
      Example_Tests.Test_Example_Matches_Page'Access);
   Run
     ("Every function is in docs/ada.md",
      Example_Tests.Test_Every_Function_Documented'Access);
   Run ("Alire index fields", Example_Tests.Test_Alire_Fields'Access);
   Run ("Nim fixture replay", Test_Nim_Replay'Access);
   Run ("Thermograph fixture replay", Test_Thermograph_Replay'Access);
   Run ("Thermograph invalid input", Thermograph_Tests.Test_Invalid_Input'Access);
   Run ("Nim small field", Nim_Tests.Test_Small_Field'Access);
   Run ("Nim Fermat squares", Nim_Tests.Test_Fermat_Squares'Access);
   Run ("Nimfield prime log", Nim_Tests.Test_Prime_Log'Access);
   Run ("Nimfield functions", Nim_Tests.Test_Field_Functions'Access);
   Run ("Nimfield 128-bit", Nim_Tests.Test_Wide'Access);
   Run ("Lasker nim", Nim_Tests.Test_Lasker_Nim'Access);
   Run ("Staircase nim", Nim_Tests.Test_Staircase'Access);
   Ada.Text_IO.Put_Line ("Ada tests run:" & Natural'Image (Ran));
   if Failed > 0 then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
