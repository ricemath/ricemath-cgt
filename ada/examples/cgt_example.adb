with Ada.Characters.Latin_1;
with Interfaces;
with Ricemath_Cgt;
with Ricemath_Cgt.Nim;
with Ricemath_Cgt.Nimpos;
with Ricemath_Cgt.Wythoff;

package body Cgt_Example is
   use Interfaces;
   use Ricemath_Cgt;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Img (N : Unsigned_64) return String is
      S : constant String := N'Image;
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   function Report return String is
      Product : constant Nim.Nimber := Nim.Nim_Product (3, 7);
      Heaps   : constant Nimpos.Heap_Array := (3, 5, 7);
      Move    : constant Nimpos.Move := Nimpos.Nim_Winning_Move (Heaps);
      Pair    : constant Wythoff.Pair_Result := Wythoff.Wythoff_Pair (5);
      Inverse : constant Nim.Nimber_Result := Nim.Nim_Inverse (0);
   begin
      return
        "nim_product (3, 7) = " & Img (Product) & LF
        & "nim_winning_move: heap " & Img (Unsigned_64 (Move.Index))
        & " to " & Img (Move.Count) & LF
        & "wythoff_pair (5) = (" & Img (Pair.A) & ", " & Img (Pair.B) & ")"
        & LF
        & "nim_inverse (0): "
        & Display (Nim.To_Error (Inverse.Why)) & LF;
   end Report;
end Cgt_Example;
