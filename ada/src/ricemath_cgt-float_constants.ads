with Ricemath_Cgt.Real_Constants;

--  The instance has no SPARK_Mode: it holds float values, so gnatprove skips it.
package Ricemath_Cgt.Float_Constants is
  new Ricemath_Cgt.Real_Constants (Real => Float);
