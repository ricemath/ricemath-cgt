with AUnit.Assertions;          use AUnit.Assertions;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;     use Ada.Strings.Unbounded;
with Ricemath_Cgt;              use Ricemath_Cgt;
with Ricemath_Cgt.Thermographs; use Ricemath_Cgt.Thermographs;

package body Thermograph_Tests is

   --  Parses "n" or "n/2**k" (the fixture form) into a dyadic.
   function Parse (Text : String) return Dyadic is
      Slash : Natural := 0;
      Den   : Long_Long_Integer := 1;
      E     : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = '/' then
            Slash := I;
         end if;
      end loop;
      if Slash = 0 then
         return (Num => Long_Long_Integer'Value (Text), Exp => 0);
      end if;
      Den := Long_Long_Integer'Value (Text (Slash + 1 .. Text'Last));
      while Den > 1 loop
         Den := Den / 2;
         E := E + 1;
      end loop;
      return
        (Num => Long_Long_Integer'Value (Text (Text'First .. Slash - 1)),
         Exp => E);
   end Parse;

   function Num_Text (N : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim (Long_Long_Integer'Image (N), Ada.Strings.Left));

   function Image (X : Dyadic) return String is
   begin
      if X.Exp = 0 then
         return Num_Text (X.Num);
      end if;
      return Num_Text (X.Num) & "/" & Num_Text (Long_Long_Integer (2)**X.Exp);
   end Image;

   --  The points t:v of a wall, comma separated, from t = -1.
   function Wall_Text (W : Wall; N : Natural) return String is
      Text : Unbounded_String;
   begin
      for I in 1 .. N loop
         if I > 1 then
            Append (Text, ",");
         end if;
         Append (Text, Image (W (I) (1)) & ":" & Image (W (I) (2)));
      end loop;
      return To_String (Text);
   end Wall_Text;

   --  The fixture form: mast;temperature;left wall;right wall.
   function Describe (G : Thermograph) return String is
   begin
      return
        Image (G.Mast)
        & ";"
        & Image (G.Temperature)
        & ";"
        & Wall_Text (G.Left, G.Nl)
        & ";"
        & Wall_Text (G.Right, G.Nr);
   end Describe;

   function Row
     (Args : Fixture_Reader.Field_Vectors.Vector) return Fixture_Reader.Result
   is
      R   : Fixture_Reader.Result;
      Res : constant Thermograph_Result :=
        Thermograph_Of_Number (Parse (To_String (Args (1))));
   begin
      if not Res.Ok then
         return Fixture_Reader.Failure (No_Value ("thermograph has no value"));
      end if;
      R.Values.Append (Image (Res.Value.Mast));
      R.Values.Append (Image (Res.Value.Temperature));
      R.Values.Append (Wall_Text (Res.Value.Left, Res.Value.Nl));
      R.Values.Append (Wall_Text (Res.Value.Right, Res.Value.Nr));
      return R;
   end Row;

   procedure Test_Replay (T : Fixture_Reader.Table) is
      Rep : constant Fixture_Reader.Report :=
        Fixture_Reader.Replay (T, "thermograph_of_number", Row'Access);
   begin
      Assert
        (Rep.Rows > 0 and Rep.Failures = 0,
         "thermograph_of_number fixture replay");
   end Test_Replay;

   --  The top of the range is still exact: a large numerator gives a value.
   procedure Test_Invalid_Input is
      R       : constant Thermograph_Result :=
        Thermograph_Of_Number ((Num => Long_Long_Integer'Last, Exp => 62));
      Bad_Exp : constant Integer := Integer'Value ("63");
   begin
      Assert (R.Ok, "large numerator gives a value");
      --  An exponent above 62 is not a Dyadic: the caller gets Constraint_Error.
      begin
         declare
            Bad : constant Dyadic := (Num => 1, Exp => Bad_Exp);
         begin
            Assert
              (False,
               "exponent 63 must be rejected: " & Integer'Image (Bad.Exp));
         end;
      exception
         when Constraint_Error =>
            Assert (True, "exponent 63 rejected");
      end;
   end Test_Invalid_Input;

end Thermograph_Tests;
