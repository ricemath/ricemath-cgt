with Interfaces;

--  Exact Wythoff positions. Integer APIs are shared by both Real profiles.

package Ricemath_Cgt.Wythoff
  with SPARK_Mode => On
is
   subtype Heap is Interfaces.Unsigned_64;
   type Pair_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            A, B : Heap;

         when False =>
            null;
      end case;
   end record;
   type Move_Result (Found : Boolean := False) is record
      case Found is
         when True =>
            A, B : Heap;

         when False =>
            null;
      end case;
   end record;

   --  a = floor(k*phi), b = a+k, phi = (1+sqrt(5))/2. Units: tokens.
   --  All indices are valid. Not Ok means NoValue, exact type overflow.
   function Wythoff_Pair (K : Heap) return Pair_Result;
   --  Error of an unrepresentable pair. Same reason as Rust overflow().
   function Pair_Error return Error;
   --  min(a,b) = floor(abs(a-b)*phi). Units: tokens. Errors: none.
   function Is_Wythoff_P_Position (A, B : Heap) return Boolean;
   --  Maximize (x+y,x) over reachable P-positions, in input heap order.
   --  Units: remaining tokens. Errors: none; Found is False on P-positions.
   function Wythoff_Winning_Move (A, B : Heap) return Move_Result;
end Ricemath_Cgt.Wythoff;
