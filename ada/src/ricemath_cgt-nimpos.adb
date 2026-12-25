with Interfaces; use Interfaces;

package body Ricemath_Cgt.Nimpos is
   function Sum (H : Heap_Array) return Token;
   function Lasker_Value (N : Token) return Token;
   function Sum (H : Heap_Array) return Token is
      S : Token := 0;
   begin
      for Value of H loop
         S := S xor Value;
      end loop;
      return S;
   end Sum;
   function Nim_Winning_Move (Heaps : Heap_Array) return Move is
      S : constant Token := Sum (Heaps);
   begin
      for I in Heaps'Range loop
         if (Heaps (I) xor S) < Heaps (I) then
            return (True, I - Heaps'First, Heaps (I) xor S);
         end if;
      end loop;
      return (Found => False, others => <>);
   end Nim_Winning_Move;
   function Misere_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean
   is (if (for all H of Heaps => H <= 1)
       then Sum (Heaps) = 1
       else Sum (Heaps) = 0);
   function Moore_Nim_Is_P_Position
     (Heaps : Heap_Array; K : Unsigned_32) return Bool_Result
   is
      Count : Token;
   begin
      if K = 0 then
         return (Ok => False, others => <>);
      end if;
      for B in 0 .. 63 loop
         Count := 0;
         for H of Heaps loop
            Count := Count + (Shift_Right (H, B) and 1);
         end loop;
         if Count mod (Token (K) + 1) /= 0 then
            return (True, False);
         end if;
      end loop;
      return (True, True);
   end Moore_Nim_Is_P_Position;

   function Staircase_Nim_Winning_Move (Coins : Heap_Array) return Move is
      S : Token := 0;
   begin
      for I in Coins'Range loop
         if (I - Coins'First) mod 2 = 0 then
            S := S xor Coins (I);
         end if;
      end loop;
      if S = 0 then
         return (Found => False, others => <>);
      end if;
      for I in Coins'Range loop
         declare
            J : constant Natural := I - Coins'First;
         begin
            if J mod 2 = 0 then
               declare
                  T : constant Token := Coins (I) xor S;
               begin
                  if T < Coins (I) then
                     return (True, J, Coins (I) - T);
                  end if;
               end;
            else
               declare
                  Prev : constant Token := Coins (I - 1);
                  T    : constant Token := Prev xor S;
               begin
                  if T > Prev and then T - Prev <= Coins (I) then
                     return (True, J, T - Prev);
                  end if;
               end;
            end if;
         end;
      end loop;
      return (Found => False, others => <>);
   end Staircase_Nim_Winning_Move;

   function Lasker_Value (N : Token) return Token is
   begin
      if N mod 4 = 3 then
         --  N + 1 does not fit for the largest token: saturate, as Rust does.
         return (if N = Token'Last then Token'Last else N + 1);
      elsif N mod 4 = 0 and then N > 0 then
         return N - 1;
      else
         return N;
      end if;
   end Lasker_Value;

   function Lasker_Nim_Grundy (N : Token) return Token is
   begin
      return Lasker_Value (N);
   end Lasker_Nim_Grundy;

   function Lasker_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean is
      S : Token := 0;
   begin
      for H of Heaps loop
         S := S xor Lasker_Value (H);
      end loop;
      return S = 0;
   end Lasker_Nim_Is_P_Position;
end Ricemath_Cgt.Nimpos;
