--  Constants of the crate as values of the float type Real.
--  SPARK_Mode is Off: the unit does float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Cgt.Real_Constants
  with SPARK_Mode => Off
is
   --  Rust builds a constant from an f64; here it is Real (C64).
   C64_Max_Exp : constant Long_Float := 62.0;

   Max_Exp_Real    : constant Real := Real (C64_Max_Exp);
   Max_Points_Real : constant Real := Real (Long_Float (Max_Points));
   Zero_Real       : constant Real := Real (Long_Float (Zero.Num));
   One_Real        : constant Real := Real (Long_Float (One.Num));
end Ricemath_Cgt.Real_Constants;
