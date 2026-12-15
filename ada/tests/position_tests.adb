with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces; use Interfaces;
with Ricemath_Cgt.Nimpos; use Ricemath_Cgt.Nimpos;
with Ricemath_Cgt.Octal; use Ricemath_Cgt.Octal;
package body Position_Tests is
   use Fixture_Reader;
   Name : Unbounded_String;
   function Image (N : Unsigned_64) return String is
     (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));
   function Heaps (Text : String) return Heap_Array is
      Copy : String := Text;
      Parts : Field_Vectors.Vector;
   begin
      if Text = "empty" then return (1 .. 0 => 0); end if;
      for C of Copy loop
         if C = ',' then C := ';'; end if; end loop;
      Parts := Split (Copy);
      return H : Heap_Array (0 .. Natural (Parts.Length) - 1) do
         for I in H'Range loop
            H (I) := Unsigned_64'Value (To_String (Parts (I + 1))); end loop;
      end return; end Heaps;
   function Row (Args : Field_Vectors.Vector) return Result is
      R : Result;
      N : constant String := To_String (Name);
      A : constant String := To_String (Args (1));
      procedure Bool (B : Boolean) is
      begin
         R.Values.Append (if B then "true" else "false");
      end Bool;
   begin
      if N = "nim_winning_move" then
         declare
            M : constant Move := Nim_Winning_Move (Heaps (A));
         begin
            if M.Found then
               R.Values.Append (Image (Unsigned_64 (M.Index)));
               R.Values.Append (Image (M.Count));
            else R.Values.Append ("none"); end if; end;
      elsif N = "misere_nim_is_p_position" then
         Bool (Misere_Nim_Is_P_Position (Heaps (A)));
      elsif N = "moore_nim_is_p_position" then
         declare
            B : constant Bool_Result := Moore_Nim_Is_P_Position
              (Heaps (A), Unsigned_32'Value (To_String (Args (2))));
         begin
            if not B.Ok then return Failure (K_Error); end if;
            Bool (B.Value); end;
      else
         declare
            Values : Value_Array (1 .. Natural'Value (To_String (Args (2))));
            S : Game_Result;
            Text : Unbounded_String;
         begin
            if N = "octal_period" then Octal_Period (A, Values, S);
            else Octal_Grundy (A, Values, S); end if;
            if S.Why /= None then
               return Failure (To_Error (S.Why)); end if;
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
      return R; end Row;
   --  Given generated rows, when replayed, then all fields and errors agree.
   --  Integer APIs are identical for Float and Long_Float: tolerance is zero.
   procedure Replay (T : Table) is
      procedure Check (N : String; Data : Table) is
         Rep : Report;
      begin
         Name := To_Unbounded_String (N);
         Rep := Fixture_Reader.Replay (Data, N, Row'Access);
         Assert (Rep.Rows > 0 and Rep.Failures = 0, N); end Check;
   begin
      for N of Split
        ("nim_winning_move;misere_nim_is_p_position;moore_nim_is_p_position;"
         & "octal_grundy;octal_period")
      loop Check (To_String (N), T); end loop;
   end Replay;
   --  Given small positions, winning moves reduce one heap to zero xor.
   procedure Properties is
      H : Heap_Array (0 .. 2);
      G, P : Value_Array (0 .. 199);
      S : Game_Result;
   begin
      for A in Unsigned_64 range 0 .. 7 loop
         for B in Unsigned_64 range 0 .. 7 loop
            for C in Unsigned_64 range 0 .. 7 loop
               H := (A, B, C);
               declare
                  M : constant Move := Nim_Winning_Move (H);
               begin
                  Assert (M.Found = ((A xor B xor C) /= 0), "move exists");
                  if M.Found then
                     Assert (M.Count < H (M.Index), "legal move");
                     H (M.Index) := M.Count;
                     Assert ((H (0) xor H (1) xor H (2)) = 0, "zero sum");
                  end if;
                  Assert (Moore_Nim_Is_P_Position ((A, B, C), 1).Value
                          = ((A xor B xor C) = 0), "Moore one");
                  Assert (Misere_Nim_Is_P_Position ((A, B, C, 2))
                          = ((A xor B xor C xor 2) = 0), "misere");
               end;
            end loop;
         end loop;
      end loop;
      Octal_Grundy ("0.77", G, S);
      Octal_Period ("0.77", P, S);
      Assert (G = P and S.Found and S.Start = 71 and S.Period = 12, "Kayles");
   end Properties;
end Position_Tests;
