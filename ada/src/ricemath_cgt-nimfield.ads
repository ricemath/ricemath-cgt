--  Nimfield: square root, trace, order and logarithm of nimbers below 2**64,
--  and product, square, power and inverse below 2**128.
--  Source of truth: src/nimfield.rs of the Rust crate.

with Interfaces;
with Ricemath_Cgt.Nim;

package Ricemath_Cgt.Nimfield
  with SPARK_Mode => On
is
   subtype Nimber is Nim.Nimber;
   subtype Nimber_128 is Interfaces.Unsigned_128;

   type Nimber_128_Result (Why : Nim.Reason := Nim.None) is record
      case Why is
         when Nim.None =>
            Value : Nimber_128;

         when others =>
            null;
      end case;
   end record;

   --  A reduced exponent that may be absent.
   type Log_Result (Found : Boolean := False) is record
      case Found is
         when True =>
            Value : Nimber;

         when False =>
            null;
      end case;
   end record;

   --  The one nimber s with s (x) s = a. Formula: a**(2**63), by 63 nim
   --  squarings. Units: none. Errors: none (every input is valid).
   function Nim_Sqrt (A : Nimber) return Nimber;

   --  The trace to GF(2): the nim sum of a, a**2, a**4, ..., a**(2**63).
   --  Units: none. The result is 0 or 1. Errors: none.
   function Nim_Trace (A : Nimber) return Nimber;

   --  The least n >= 1 with a**n = 1. Formula: start with n = 2**64 - 1;
   --  for each prime p of n, while p divides n and a**(n / p) = 1, n = n / p.
   --  Units: none. Errors: Zero_Order (InvalidInput a) when A is 0.
   function Nim_Order (A : Nimber) return Nim.Nimber_Result;

   --  The least e >= 0 with base**e = a, by Pohlig-Hellman, baby-step
   --  giant-step per prime and the Chinese remainder theorem.
   --  Units: none. Errors, in this order: Zero_Base (InvalidInput base),
   --  Zero_Target (InvalidInput a), Zero_Order cannot occur, then
   --  Outside_Subgroup (NoValue) and Exceeds_U64 (NoValue).
   function Nim_Discrete_Log (Base, A : Nimber) return Nim.Nimber_Result;

   --  The baby-step giant-step log of a to base in a group of order Prime.
   --  Formula: width w with w*w >= Prime; result i*w + j (mod Prime).
   --  Units: none. Not found: Found is False.
   function Prime_Log (Base, A, Prime : Nimber) return Log_Result;

   --  Whether a has order 2**64 - 1. Zero gives False.
   --  Units: none. Errors: none.
   function Nim_Is_Primitive (A : Nimber) return Boolean;

   --  The nim product of two nimbers below 2**128 (half split, h = 64).
   --  Units: none. Errors: none.
   function Nim_Product_128 (A, B : Nimber_128) return Nimber_128;

   --  The nim square a (x) a below 2**128. Units: none. Errors: none.
   function Nim_Square_128 (A : Nimber_128) return Nimber_128;

   --  The nim power a**e below 2**128; a**0 = 1, also for a = 0.
   --  Formula: square and multiply, lowest bit first. Errors: none.
   function Nim_Power_128 (A, E : Nimber_128) return Nimber_128;

   --  The nim inverse a**(2**128 - 2). Units: none.
   --  Errors: Zero_Inverse (InvalidInput a) when A is 0.
   function Nim_Inverse_128 (A : Nimber_128) return Nimber_128_Result;
end Ricemath_Cgt.Nimfield;
