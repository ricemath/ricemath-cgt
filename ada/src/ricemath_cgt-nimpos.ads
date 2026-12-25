with Interfaces;

package Ricemath_Cgt.Nimpos
  with SPARK_Mode => On
is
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
   --  First h xor sum < h: zero based index, new tokens; no errors.
   function Nim_Winning_Move (Heaps : Heap_Array) return Move;
   --  Odd unit parity loses, else xor zero. Units: tokens; no errors.
   function Misere_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean;
   --  Each bit count divisible by k+1. Units: tokens, k counts heaps.
   --  k=0 gives K_Error (Ok false), checked first.
   function Moore_Nim_Is_P_Position
     (Heaps : Heap_Array; K : Interfaces.Unsigned_32) return Bool_Result;
   --  Staircase nim: even offsets form the nim heaps; no errors.
   --  Rust name: nimpos::staircase_nim_winning_move.
   function Staircase_Nim_Winning_Move (Coins : Heap_Array) return Move;
   --  Grundy value of one heap of Lasker's nim; u64 max saturates (no error).
   --  Rust name: nimpos::lasker_nim_grundy.
   function Lasker_Nim_Grundy (N : Token) return Token;
   --  P-position test of Lasker's nim: XOR of Grundy values is zero; no errors.
   --  Rust name: nimpos::lasker_nim_is_p_position.
   function Lasker_Nim_Is_P_Position (Heaps : Heap_Array) return Boolean;
end Ricemath_Cgt.Nimpos;
