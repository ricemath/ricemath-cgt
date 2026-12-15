--  Surreal: birthday, simplest number, sign expansion of dyadic numbers.
--  Source of truth: src/surreal.rs. SPARK_Mode is Off: 128-bit arithmetic.

with Interfaces;
with Ricemath_Cgt.Dyadic_Ops;

package Ricemath_Cgt.Surreal
  with SPARK_Mode => Off
is
   subtype Option is Dyadic_Ops.Option;
   type Sign_Array is array (Natural range <>) of Interfaces.Integer_8;

   type Reason is (Okay, Hi_Not_Above, Out_Short, Signs_Bad, Overflow);

   --  Both canonical options of a number; each may be absent.
   type Options is record
      Left, Right : Option;
   end record;

   --  The error of a Reason other than Okay.
   function To_Error (Why : Reason) return Error
   with Pre => Why /= Okay;

   --  Days to create X: |n| if X is an integer, else (|n| >> k) + 1 + k
   --  for X = n / 2**k. Units: days. No errors.
   function Birthday (X : Dyadic) return Interfaces.Unsigned_64;

   --  Simplest dyadic with Lo < x < Hi; an absent bound is open.
   --  Errors: Hi_Not_Above if Lo >= Hi (checked first); Overflow.
   procedure Simplest_Between
     (Lo, Hi : Option; Result : out Dyadic; Why : out Reason);

   --  Signs (+1, -1) of X, Len = Birthday (X) of them, in Output.
   --  Errors: Out_Short if Output has fewer than Birthday (X) entries.
   procedure Sign_Expansion
     (X      : Dyadic;
      Output : in out Sign_Array;
      Len    : out Natural;
      Why    : out Reason);

   --  The number with the given sign expansion.
   --  Errors: Signs_Bad for an entry other than +1 or -1; Overflow.
   procedure From_Sign_Expansion
     (Signs : Sign_Array; Result : out Dyadic; Why : out Reason);

   --  The canonical left and right option of X. No errors.
   function Canonical_Options (X : Dyadic) return Options;
end Ricemath_Cgt.Surreal;
