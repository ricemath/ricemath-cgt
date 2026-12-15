--  Dyadic_Ops: the arithmetic of dyadic.rs that surreal.rs calls.
--  Units: exact rationals Num / 2**Exp; no float.
--  A failure is Present = False.

package Ricemath_Cgt.Dyadic_Ops
  with SPARK_Mode => Off  --  128-bit intermediates are not proved
is
   type Int128 is range -2 ** 127 .. 2 ** 127 - 1;

   --  A dyadic or nothing (Rust Option<Dyadic>).
   type Option (Present : Boolean := False) is record
      Value : Dyadic := Zero;
   end record;

   --  Lowest terms of Num / 2**Exp; absent if the exponent is above 62 or
   --  the numerator is outside i64.
   function Reduce (Num : Int128; Exp : Natural) return Option;

   --  Dyadic::new: absent when the lowest terms do not fit.
   function Make (Num : Long_Long_Integer; Exp : Natural) return Option;

   --  The order of Rust Ord for Dyadic.
   function "<" (A, B : Dyadic) return Boolean;

   --  A + B, A - B and A / 2; absent on overflow.
   function Add (A, B : Dyadic) return Option;
   function Sub (A, B : Dyadic) return Option;
   function Half (A : Dyadic) return Option;

   function Is_Integer (A : Dyadic) return Boolean
   is (A.Exp = 0);

   --  Largest integer not above A.
   function Floor (A : Dyadic) return Long_Long_Integer;

   --  Floor of N / 2**E.
   function Floor_Div (N : Int128; E : Natural) return Int128;
end Ricemath_Cgt.Dyadic_Ops;
