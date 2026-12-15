with Interfaces; use Interfaces;

package body Ricemath_Cgt.Octal is
   type Rules is array (Natural range 0 .. 32) of Unsigned_32;
   function Parse (Code : String; D : out Rules) return Reason;
   procedure Fill
     (D : Rules; Values : in out Value_Array; Result : out Game_Result);
   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Prefix    =>
            return Invalid ("code", "expected prefix 0.");

         when Bad_Octal =>
            return
              Invalid ("code", "expected 1 to 32 octal digits ending nonzero");

         when Mex       =>
            return No_Value ("the Grundy value is at least 8192");

         when others    =>
            return No_Value ("arithmetic overflow");
      end case;
   end To_Error;
   function Parse (Code : String; D : out Rules) return Reason is
   begin
      D := [others => 0];
      if Code'Length < 2 or else Code (Code'First .. Code'First + 1) /= "0."
      then
         return Prefix;
      end if;
      if Code'Length not in 3 .. 34 or else Code (Code'Last) = '0' then
         return Bad_Octal;
      end if;
      for J in 1 .. Code'Length - 2 loop
         declare
            C : constant Character := Code (Code'First + J + 1);
         begin
            if C not in '0' .. '7' then
               return Bad_Octal;
            end if;
            D (J) := Character'Pos (C) - Character'Pos ('0');
         end;
      end loop;
      return None;
   end Parse;
   procedure Fill
     (D : Rules; Values : in out Value_Array; Result : out Game_Result)
   is
      Seen : array (0 .. 127) of Unsigned_64;
      V    : Unsigned_32;
      N, M : Natural;
      procedure Mark (Value : Unsigned_32);
      function G (I : Natural) return Unsigned_32
      is (Values (Values'First + I));
      procedure Mark (Value : Unsigned_32) is
      begin
         if Value >= 8192 then
            Result := (Why => Overflow, others => <>);
         else
            Seen (Natural (Value / 64)) :=
              Seen (Natural (Value / 64))
              or Shift_Left (1, Natural (Value mod 64));
         end if;
      end Mark;
   begin
      Result := (Why => None, others => <>);
      for I in Values'Range loop
         N := I - Values'First;
         Seen := [others => 0];
         for J in 0 .. Natural'Min (N, 32) loop
            M := N - J;
            if J > 0 then
               if (D (J) and 1) /= 0 and M = 0 then
                  Mark (0);
               end if;
               if (D (J) and 2) /= 0 and M >= 1 then
                  Mark (G (M));
               end if;
            end if;
            if (D (J) and 4) /= 0 then
               for A in 1 .. M / 2 loop
                  Mark (G (A) xor G (M - A));
               end loop;
            end if;

         end loop;
         if Result.Why /= None then
            return;
         end if;
         V := 0;
         while V < 8192
           and then (Seen (Natural (V / 64))
                     and Shift_Left (1, Natural (V mod 64)))
                    /= 0
         loop
            V := V + 1;
         end loop;
         if V = 8192 then
            Result := (Why => Mex, others => <>);
            return;
         end if;
         Values (I) := V;
      end loop;
   end Fill;
   procedure Octal_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result)
   is
      D   : Rules;
      Why : constant Reason := Parse (Code, D);
   begin
      Result := (Why => Why, others => <>);
      if Why = None then
         Fill (D, Values, Result);
      end if;
   end Octal_Grundy;
   procedure Octal_Period
     (Code : String; Values : in out Value_Array; Result : out Game_Result)
   is
      Start : Natural;
   begin
      Octal_Grundy (Code, Values, Result);
      if Result.Why /= None then
         return;
      end if;
      for P in 1 .. Integer (Values'Length) - 1 loop
         Start := 0;
         for N in reverse 0 .. Values'Length - P - 1 loop
            if Values (Values'First + N) /= Values (Values'First + N + P) then
               Start := N + 1;
               exit;
            end if;
         end loop;
         if 2
           * Unsigned_64 (Start)
           + Unsigned_64 (P)
           + Unsigned_64 (Code'Length - 2)
           <= Unsigned_64 (Values'Length)
         then
            Result := (None, True, Start, P);
            return;
         end if;
      end loop;
   end Octal_Period;
end Ricemath_Cgt.Octal;
