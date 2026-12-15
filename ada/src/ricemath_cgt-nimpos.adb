with Interfaces; use Interfaces;

package body Ricemath_Cgt.Nimpos is
   function Sum (H : Heap_Array; Stair : Boolean := False) return Token;
   function Sum (H : Heap_Array; Stair : Boolean := False) return Token is
      S : Token := 0;
   begin
      for I in H'Range loop
         if not Stair or else (I - H'First) mod 2 = 0 then
            S := S xor H (I);
         end if;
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
      S       : constant Token := Sum (Coins, True);
      T, Prev : Token;
   begin
      for I in Coins'Range loop
         if (I - Coins'First) mod 2 = 0 then
            T := Coins (I) xor S;
            if T < Coins (I) then
               return (True, I - Coins'First, Coins (I) - T);
            end if;
         else
            Prev := Coins (I - 1);
            T := Prev xor S;
            if T > Prev and then T - Prev <= Coins (I) then
               return (True, I - Coins'First, T - Prev);
            end if;
         end if;
      end loop;
      return (Found => False, others => <>);
   end Staircase_Nim_Winning_Move;
   function Lasker_Nim_Grundy (N : Token) return Token
   is (if N mod 4 = 3 and N /= Token'Last
       then N + 1
       elsif N mod 4 = 0 and N > 0
       then N - 1
       else N);
   function Lasker_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean is
      S : Unsigned_128 := 0;
   begin
      for H of Heaps loop
         S :=
           S
           xor (if H = Token'Last
                then 2**64
                else Unsigned_128 (Lasker_Nim_Grundy (H)));
      end loop;
      return S = 0;
   end Lasker_Nim_Is_P_Position;
end Ricemath_Cgt.Nimpos;
