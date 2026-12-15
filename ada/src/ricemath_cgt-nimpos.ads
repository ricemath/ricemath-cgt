with Interfaces;
package Ricemath_Cgt.Nimpos with SPARK_Mode => On is
   subtype Token is Interfaces.Unsigned_64;
   type Heap_Array is array (Natural range <>) of Token;
   type Move (Found : Boolean := False) is record
      Index : Natural := 0;
      Count : Token := 0;
   end record;
   type Bool_Result (Ok : Boolean := True) is record
      Value : Boolean := False;
   end record;
   K_Error : constant Error := Invalid ("k", "k must be at least 1");
   --  First h xor sum < h; index is zero based, Count is the new token count.
   --  No errors; Found is false for sum zero, including empty heaps.
   function Nim_Winning_Move (Heaps : Heap_Array) return Move;
   --  Odd unit-heap parity loses; otherwise xor zero loses. Units: tokens.
   --  All inputs valid; no errors.
   function Misere_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean;
   --  Each bit count is divisible by k+1. Units: tokens, k counts heaps.
   --  Ok is false for k=0 (K_Error), before computation.
   function Moore_Nim_Is_P_Position
     (Heaps : Heap_Array; K : Interfaces.Unsigned_32) return Bool_Result;
   --  First transfer that zeros xor of even indexes. Count is coins moved.
   --  Zero based step index; no errors, Found false for zero xor.
   function Staircase_Nim_Winning_Move (Coins : Heap_Array) return Move;
   --  n mod 4: 3 maps to n+1, nonzero 0 to n-1, else n. Units: tokens.
   --  No errors; saturates at Token'Last.
   function Lasker_Nim_Grundy (N : Token) return Token;
   --  Exact 65-bit Grundy xor equals zero. Units: tokens; no errors.
   function Lasker_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean;
end Ricemath_Cgt.Nimpos;
