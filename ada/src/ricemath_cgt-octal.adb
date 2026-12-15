with Interfaces; use Interfaces;
package body Ricemath_Cgt.Octal is
   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Prefix => return Invalid ("code", "expected prefix 0.");
         when Hex_Prefix =>
            return Invalid ("code", "expected hexadecimal code d0.digits");
         when Initial =>
            return Invalid ("code", "expected initial digit 0, 4, 8 or c");
         when Bad_Octal =>
            return Invalid
              ("code", "expected 1 to 32 octal digits ending nonzero");
         when Bad_Hex =>
            return Invalid
              ("code", "expected 1 to 32 hexadecimal digits ending nonzero");
         when Mex => return No_Value ("the Grundy value is at least 8192");
         when others => return No_Value ("arithmetic overflow");
      end case;
   end To_Error;
   procedure Compute
     (Code : String; Values : in out Value_Array; Hex : Boolean;
      Result : out Game_Result);
   procedure Compute
     (Code : String; Values : in out Value_Array; Hex : Boolean;
      Result : out Game_Result)
   is
      Rules : array (1 .. 32) of Unsigned_32 := (others => 0);
      Seen : array (0 .. 127) of Unsigned_64;
      Init : Unsigned_32 := 0;
      Bad : constant Reason := (if Hex then Bad_Hex else Bad_Octal);
      R, D, V : Unsigned_32;
      N, M, Count : Natural;
      procedure Mark (Value : Unsigned_32);
      procedure Splits (Size : Natural; Digit : Unsigned_32);
      procedure Mark (Value : Unsigned_32) is
      begin
         if Value >= 8192 then Result := (Why => Overflow, others => <>);
         else
            Seen (Natural (Value / 64)) := Seen (Natural (Value / 64))
              or Shift_Left (1, Natural (Value mod 64));
         end if;
      end Mark;
      procedure Splits (Size : Natural; Digit : Unsigned_32) is
         function G (I : Natural) return Unsigned_32 is
           (Values (Values'First + I));
      begin
         if (Digit and 4) /= 0 then
            for A in 1 .. Size / 2 loop
               Mark (G (A) xor G (Size - A));
            end loop;
         end if;
         if (Digit and 8) /= 0 then
            for A in 1 .. Size / 3 loop
               for B in A .. (Size - A) / 2 loop
                  Mark (G (A) xor G (B) xor G (Size - A - B));
               end loop;
            end loop;
         end if;
      end Splits;
   begin
      Result := (Why => None, others => <>);
      if Code'Length < 2 or else Code (Code'First + 1) /= '.' then
         Result := (Why => (if Hex then Hex_Prefix else Prefix), others => <>);
         return;
      end if;
      if Hex then
         case Code (Code'First) is
            when '0' => null;
            when '4' => Init := 4;
            when '8' => Init := 8;
            when 'c' => Init := 12;
            when others => Result := (Why => Initial, others => <>); return;
         end case;
      elsif Code (Code'First) /= '0' then
         Result := (Why => Prefix, others => <>); return;
      end if;
      Count := Code'Length - 2;
      if Count not in 1 .. 32 or else
        (Code (Code'Last) = '0' and not (Hex and Init /= 0 and Count = 1))
      then Result := (Why => Bad, others => <>); return;
      end if;
      for J in 1 .. Count loop
         declare
            C : constant Character := Code (Code'First + 1 + J);
         begin
            if C in '0' .. '9' then
               D := Character'Pos (C) - Character'Pos ('0');
            elsif Hex and C in 'a' .. 'f' then
               D := Character'Pos (C) - Character'Pos ('a') + 10;
            else Result := (Why => Bad, others => <>); return;
            end if;
            if D > (if Hex then 15 else 7) then
               Result := (Why => Bad, others => <>); return;
            end if;
            Rules (J) := D;
         end;
      end loop;
      for I in Values'Range loop
         N := I - Values'First;
         Seen := (others => 0);
         Splits (N, Init);
         for J in 1 .. Natural'Min (N, Count) loop
            M := N - J;
            R := Rules (J);
            if (R and 1) /= 0 and M = 0 then Mark (0); end if;
            if (R and 2) /= 0 and M >= 1 then
               Mark (Values (Values'First + M));
            end if;
            Splits (M, R);
         end loop;
         if Result.Why /= None then return; end if;
         V := 0;
         while V < 8192 and then
           (Seen (Natural (V / 64)) and Shift_Left (1, Natural (V mod 64))) /= 0
         loop V := V + 1; end loop;
         if V = 8192 then
            Result := (Why => Mex, others => <>); return;
         end if;
         Values (I) := V;
      end loop;
   end Compute;
   procedure Octal_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result)
   is begin Compute (Code, Values, False, Result); end Octal_Grundy;
   procedure Hex_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result)
   is begin Compute (Code, Values, True, Result); end Hex_Grundy;
   procedure Octal_Period
     (Code : String; Values : in out Value_Array; Result : out Game_Result)
   is
      Start : Natural;
   begin
      Octal_Grundy (Code, Values, Result);
      if Result.Why /= None then return; end if;
      for P in 1 .. Integer (Values'Length) - 1 loop
         Start := 0;
         for N in reverse 0 .. Values'Length - P - 1 loop
            if Values (Values'First + N) /= Values (Values'First + N + P) then
               Start := N + 1; exit;
            end if;
         end loop;
         if 2 * Unsigned_64 (Start) + Unsigned_64 (P)
           + Unsigned_64 (Code'Length - 2) <= Unsigned_64 (Values'Length)
         then Result := (None, True, Start, P); return;
         end if;
      end loop;
   end Octal_Period;
end Ricemath_Cgt.Octal;
