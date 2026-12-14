with Ricemath_Cgt.Real_Constants;

--  SPARK_Mode is Off: the instance holds float values.
package Ricemath_Cgt.Long_Float_Constants
  with SPARK_Mode => Off
is new Ricemath_Cgt.Real_Constants (Real => Long_Float);
