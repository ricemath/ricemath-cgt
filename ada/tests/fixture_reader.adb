with Ada.Containers;
with Ada.Text_IO;
with Ada.Strings.Fixed;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;

   function Split_Tabs (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split_Tabs;

   function Image (N : Natural) return String is
     (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Left));

   function Parse (Name : String; Text : String) return Table is
      Result  : Table;
      Last    : Natural := Text'Last;
      Start   : Positive := Text'First;
      Line_No : Natural := 0;

      procedure Handle (Raw : String) is
         Line_End : Natural := Raw'Last;
      begin
         Line_No := Line_No + 1;
         if Line_End >= Raw'First and then Raw (Line_End) = ASCII.CR then
            Line_End := Line_End - 1;
         end if;
         declare
            Line : constant String := Raw (Raw'First .. Line_End);
         begin
            if Line'Length > 0 and then Line (Line'First) = '#' then
               return;
            end if;
            if Result.Columns.Is_Empty then
               if Line'Length = 0 then
                  raise Fixture_Error
                    with Name & " line " & Image (Line_No) & ": empty header";
               end if;
               Result.Columns := Split_Tabs (Line);
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split_Tabs (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     raise Fixture_Error
                       with
                         Name
                         & " line "
                         & Image (Line_No)
                         & ": got "
                         & Image (Natural (Fields.Length))
                         & " fields, want "
                         & Image (Natural (Result.Columns.Length));
                  end if;
                  Result.Rows.Append (Row'(Fields => Fields));
               end;
            end if;
         end;
      end Handle;
   begin
      Result.Name := To_Unbounded_String (Name);
      if Last >= Text'First and then Text (Last) = ASCII.LF then
         Last := Last - 1;
      end if;
      if Text'Length > 0 then
         for I in Text'First .. Last loop
            if Text (I) = ASCII.LF then
               Handle (Text (Start .. I - 1));
               Start := I + 1;
            end if;
         end loop;
         Handle (Text (Start .. Last));
      end if;
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Name & ": no column header";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Buffer : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Buffer, Ada.Text_IO.Get_Line (File));
         Append (Buffer, ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, To_String (Buffer));
   exception
      when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
         raise Fixture_Error with Path & ": cannot read the file";
   end Read;

   function Col (T : Table; Column : String) return Positive is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Column then
            return I;
         end if;
      end loop;
      raise Fixture_Error with To_String (T.Name) & ": no column " & Column;
   end Col;

   function Field (R : Row; Index : Positive) return String is
     (To_String (R.Fields (Index)));

   function Split (Value : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Value'First;
   begin
      if Value = "-" then
         return Result;
      end if;
      for I in Value'Range loop
         if Value (I) = ';' then
            Result.Append (To_Unbounded_String (Value (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Value (Start .. Value'Last)));
      return Result;
   end Split;

   function Same
     (Got : String_Vectors.Vector; Want : Field_Vectors.Vector) return Boolean
   is
   begin
      if Got.Length /= Want.Length then
         return False;
      end if;
      for I in 1 .. Natural (Got.Length) loop
         if Got (I) /= To_String (Want (I)) then
            return False;
         end if;
      end loop;
      return True;
   end Same;

   function Failure (E : Ricemath_Cgt.Error) return Result is
     ((Values => String_Vectors.Empty_Vector,
       Error  => To_Unbounded_String (Ricemath_Cgt.Identifier (E))));

   function Replay
     (T : Table; Function_Name : String; F : Function_Under_Test) return Report
   is
      Cf : constant Positive := Col (T, "function");
      Cc : constant Positive := Col (T, "case");
      Ca : constant Positive := Col (T, "args");
      Ce : constant Positive := Col (T, "error");
      Co : constant Positive := Col (T, "o");
      Cx : constant Positive := Col (T, "x");
      Rep : Report;

      procedure Fail (R : Row; Text : String) is
      begin
         Rep.Failures := Rep.Failures + 1;
         Ada.Text_IO.Put_Line
           (Ada.Text_IO.Standard_Error,
            To_String (T.Name) & " " & Function_Name
            & " case=" & Field (R, Cc) & " args=" & Field (R, Ca)
            & ": " & Text);
      end Fail;
   begin
      for R of T.Rows loop
         if Field (R, Cf) = Function_Name then
            Rep.Rows := Rep.Rows + 1;
            declare
               Got : constant Result := F (Split (Field (R, Ca)));
               Err : constant String := Field (R, Ce);
            begin
               if Err /= "-" then
                  Rep.Error_Rows := Rep.Error_Rows + 1;
                  if To_String (Got.Error) /= Err then
                     Fail (R, "expected " & Err & ", got "
                           & To_String (Got.Error));
                  end if;
               elsif Length (Got.Error) > 0 then
                  Fail (R, "expected a value, got " & To_String (Got.Error));
               else
                  if not Same (Got.Values, Split (Field (R, Co))) then
                     Fail (R, "route O: oracle " & Field (R, Co));
                  end if;
                  if Field (R, Cx) /= "-" then
                     Rep.X_Rows := Rep.X_Rows + 1;
                     if not Same (Got.Values, Split (Field (R, Cx))) then
                        Fail (R, "route X: x " & Field (R, Cx));
                     end if;
                  end if;
               end if;
            end;
         end if;
      end loop;
      if Rep.Rows = 0 then
         Rep.Failures := Rep.Failures + 1;
         Ada.Text_IO.Put_Line
           (Ada.Text_IO.Standard_Error,
            To_String (T.Name) & ": no rows of " & Function_Name);
      end if;
      return Rep;
   end Replay;
end Fixture_Reader;
