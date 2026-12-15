--  Subtraction: Grundy values and period of a subtraction game.
--  Source of truth: src/subtraction.rs. SPARK_Mode is Off: 128-bit masks.

with Interfaces;

package Ricemath_Cgt.Subtraction
  with SPARK_Mode => Off
is
   type Set_Array is array (Natural range <>) of Interfaces.Unsigned_32;
   type Grundy_Array is array (Natural range <>) of Interfaces.Unsigned_32;

   type Reason is (Okay, Bad_Set, Empty_Set, Overflow, Budget);

   type Window is array (0 .. 63) of Interfaces.Unsigned_8;

   Step_Limit : constant := 2 ** 24;

   type Period_Result (Why : Reason := Okay) is record
      Mu, Lambda : Natural := 0;
   end record;

   --  The error of a Reason other than Okay.
   function To_Error (Why : Reason) return Error
   with Pre => Why /= Okay;

   --  Grundy value of each size 0 .. Output'Length - 1, Output (n) from
   --  the options Output (n - s). Units: tokens. Errors: Bad_Set when the
   --  set is not strictly increasing in 1 .. 64, Empty_Set when empty.
   procedure Subtraction_Grundy
     (Set : Set_Array; Output : in out Grundy_Array; Why : out Reason);

   --  One step of the cycle search on the first W entries of Win.
   --  Errors: Budget after Step_Limit steps; Steps is counted first.
   procedure Advance
     (Set   : Set_Array;
      Win   : in out Window;
      W     : Positive;
      Steps : in out Long_Long_Integer;
      Why   : out Reason);

   --  Preperiod Mu and period Lambda of the Grundy sequence (Brent).
   --  Units: tokens. Errors: those of Subtraction_Grundy, Budget.
   procedure Subtraction_Period (Set : Set_Array; Result : out Period_Result);
end Ricemath_Cgt.Subtraction;
