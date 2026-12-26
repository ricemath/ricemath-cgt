--  Nim: the product, square, power and inverse of nimbers below 2**64.
--  Source of truth: src/nim.rs of the Rust crate.

with Interfaces;

package Ricemath_Cgt.Nim
  with SPARK_Mode => On
is
   subtype Nimber is Interfaces.Unsigned_64;

   --  Why a call fails. None means that it did not fail.
   type Reason is
     (None,
      Zero_Inverse,
      Zero_Order,
      Zero_Base,
      Zero_Target,
      Outside_Subgroup,
      Exceeds_U64);

   --  The library error of a reason (Rust texts); Pre: Why /= None.
   function To_Error (Why : Reason) return Error
   with Pre => Why /= None;

   type Nimber_Result (Why : Reason := None) is record
      case Why is
         when None =>
            Value : Nimber;

         when others =>
            null;
      end case;
   end record;

   --  The nim product of A and B, both below 2**Bits (Bits a power of two).
   --  Formula: a1*F + a0 and b1*F + b0 with F = 2**h, h = Bits / 2:
   --  ((a0+a1)(b0+b1) + a0 b0) F + a0 b0 + (a1 b1) (x) 2**(h-1).
   --  One bit: a and b. Units: none. Errors: none.
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "the method halves Bits on each call; Bits is at most 64");
   function Product (A, B : Nimber; Bits : Positive) return Nimber
   with
     Pre                => Bits in 1 | 2 | 4 | 8 | 16 | 32 | 64,
     Subprogram_Variant => (Decreases => Bits);
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");

   --  The nim product a (x) b of two nimbers below 2**64.
   --  Formula: the half split with Bits = 64. Units: none. Errors: none.
   function Nim_Product (A, B : Nimber) return Nimber;

   --  The nim square a (x) a. Formula: Product (A, A, 64).
   --  Units: none. Errors: none.
   function Nim_Square (A : Nimber) return Nimber;

   --  The nim power a**e; a**0 = 1, also for a = 0.
   --  Formula: square and multiply over the bits of E, lowest bit first.
   --  Units: none. Errors: none.
   function Nim_Power (A, E : Nimber) return Nimber;

   --  The nim inverse x with a (x) x = 1.
   --  Formula: a**(2**64 - 2). Units: none.
   --  Errors: Zero_Inverse (InvalidInput a) when A is 0.
   function Nim_Inverse (A : Nimber) return Nimber_Result;
end Ricemath_Cgt.Nim;
