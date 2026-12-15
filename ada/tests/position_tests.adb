with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces; use Interfaces;
with Ricemath_Cgt.Nimpos; use Ricemath_Cgt.Nimpos;
with Ricemath_Cgt.Octal; use Ricemath_Cgt.Octal;
package body Position_Tests is
   Name : Unbounded_String;
   function Image (N : Unsigned_64) return String is
     (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));
   function Heaps (Text : String) return Heap_Array is
      Copy : String := Text;
      Parts : Fixture_Reader.Field_Vectors.Vector;
   begin
      if Text = "empty" then return (1 .. 0 => 0); end if;
      for C of Copy loop
         if C = ',' then C := ';'; end if; end loop;
      Parts := Fixture_Reader.Split (Copy);
      return H : Heap_Array (0 .. Natural (Parts.Length) - 1) do
         for I in H'Range loop
            H (I) := Unsigned_64'Value (To_String (Parts (I + 1))); end loop;
      end return;
   end Heaps;
   function Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is
      R : Fixture_Reader.Result;
      N : constant String := To_String (Name);
      A : constant String := To_String (Args (1));
      procedure Bool (B : Boolean) is
      begin
         R.Values.Append (if B then "true" else "false");
      end Bool;
   begin
      if N = "nim_winning_move" or N = "staircase_nim_winning_move" then
         declare
            M : constant Move := (if N = "nim_winning_move"
              then Nim_Winning_Move (Heaps (A))
              else Staircase_Nim_Winning_Move (Heaps (A)));
         begin
            if M.Found then
               R.Values.Append (Image (Unsigned_64 (M.Index)));
               R.Values.Append (Image (M.Count));
            else R.Values.Append ("none"); end if; end;
      elsif N = "misere_nim_is_p_position" then
         Bool (Misere_Nim_Is_P_Position (Heaps (A)));
      elsif N = "lasker_nim_is_p_position" then
         Bool (Lasker_Nim_Is_P_Position (Heaps (A)));
      elsif N = "lasker_nim_grundy" then
         R.Values.Append (Image (Lasker_Nim_Grundy (Unsigned_64'Value (A))));
      elsif N = "moore_nim_is_p_position" then
         declare
            B : constant Bool_Result := Moore_Nim_Is_P_Position
              (Heaps (A), Unsigned_32'Value (To_String (Args (2))));
         begin
            if not B.Ok then return Fixture_Reader.Failure (K_Error); end if;
            Bool (B.Value); end;
      else
         declare
            Values : Value_Array (1 .. Natural'Value (To_String (Args (2))));
            S : Game_Result;
            Text : Unbounded_String;
         begin
            if N = "octal_period" then Octal_Period (A, Values, S);
            elsif N = "hex_grundy" then Hex_Grundy (A, Values, S);
            else Octal_Grundy (A, Values, S); end if;
            if S.Why /= None then
               return Fixture_Reader.Failure (To_Error (S.Why)); end if;
            if N = "octal_period" then
               if S.Found then
                  R.Values.Append (Image (Unsigned_64 (S.Start)));
                  R.Values.Append (Image (Unsigned_64 (S.Period)));
               else R.Values.Append ("none"); end if;
            else
               for V of Values loop
                  if Length (Text) > 0 then Append (Text, ","); end if;
                  Append (Text, Image (Unsigned_64 (V))); end loop;
               R.Values.Append (if Values'Length = 0 then "empty"
                                else To_String (Text)); end if; end; end if;
      return R;
   end Row;
   --  Given generated rows, when replayed, then all fields and errors agree.
   --  Integer APIs are identical for Float and Long_Float: tolerance is zero.
   procedure Replay (T : Fixture_Reader.Table) is
      procedure Check (N : String; Table : Fixture_Reader.Table) is
         Rep : Fixture_Reader.Report;
      begin
         Name := To_Unbounded_String (N);
         Rep := Fixture_Reader.Replay (Table, N, Row'Access);
         Assert (Rep.Rows > 0 and Rep.Failures = 0, N);
      end Check;
   begin
      for N of Fixture_Reader.Split
        ("nim_winning_move;misere_nim_is_p_position;moore_nim_is_p_position;"
         & "octal_grundy;octal_period")
      loop Check (To_String (N), T); end loop;
      Check ("hex_grundy", Fixture_Reader.Read ("tests/data/hex_games.tsv"));
      declare
         V : Fixture_Reader.Table :=
           Fixture_Reader.Read ("tests/data/nim_variants.tsv");
      begin
         for I in V.Rows.First_Index .. V.Rows.Last_Index loop
            declare
               use Fixture_Reader;
               X : constant String := Field (V.Rows (I), Col (V, "x"));
               O : constant String := Field (V.Rows (I), Col (V, "o"));
            begin
               if X = "P" or X = "N" then
                  Assert ((X = "P") = (O = "none" or O = "true"), "P/N");
                  V.Rows (I).Fields.Replace_Element
                    (Col (V, "x"), To_Unbounded_String (O)); end if; end;
         end loop;
         Check ("staircase_nim_winning_move", V);
         Check ("lasker_nim_grundy", V);
         Check ("lasker_nim_is_p_position", V); end;
   end Replay;
end Position_Tests;
