--  Thermographs: the thermograph of a dyadic number (Rust thermograph.rs).
--  Units: exact dyadics Num / 2**Exp; times and values are game values.
--  Errors: NoValue when an intermediate sum leaves the dyadic range.

package Ricemath_Cgt.Thermographs
  with SPARK_Mode => Off  --  128-bit intermediates are not proved
is
   type Point is array (1 .. 2) of Dyadic;
   type Wall is array (1 .. Max_Points) of Point;

   --  The mast, the temperature and the two walls; Nl and Nr count the points.
   type Thermograph is record
      Mast        : Dyadic := Zero;
      Temperature : Dyadic := Zero;
      Left        : Wall := [others => [others => Zero]];
      Right       : Wall := [others => [others => Zero]];
      Nl          : Natural := 0;
      Nr          : Natural := 0;
   end record;

   type Thermograph_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Thermograph;

         when False =>
            Kind : Error_Kind;
      end case;
   end record;

   --  Rust name: thermograph::thermograph_of_number. Integers have the mast
   --  n from t = -1; x = m / 2**k is {x - 1/2**k | x + 1/2**k}.
   function Thermograph_Of_Number (X : Dyadic) return Thermograph_Result;
end Ricemath_Cgt.Thermographs;
