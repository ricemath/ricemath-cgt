with Interfaces; use Interfaces;

package body Ricemath_Cgt.Nimpos is
   function Sum (H : Heap_Array) return Token;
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
end Ricemath_Cgt.Nimpos;
