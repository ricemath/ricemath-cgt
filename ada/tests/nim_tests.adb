with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Cgt;          use Ricemath_Cgt;
with Ricemath_Cgt.Nim;      use Ricemath_Cgt.Nim;
with Ricemath_Cgt.Nimfield; use Ricemath_Cgt.Nimfield;

package body Nim_Tests is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_128;

   subtype Nimber is Ricemath_Cgt.Nim.Nimber;

   function Image (N : Nimber) return String;
   function Arg (Args : Fixture_Reader.Field_Vectors.Vector; I : Positive)
      return Nimber;
   function Done (R : Nimber_Result) return Fixture_Reader.Result;
   function Product_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Square_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Power_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Inverse_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Sqrt_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Trace_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Order_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;

   function Image (N : Nimber) return String is
      Text : constant String := N'Image;
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Arg (Args : Fixture_Reader.Field_Vectors.Vector; I : Positive)
      return Nimber
   is (Nimber'Value (To_String (Args (I))));

   function Ok (N : Nimber) return Fixture_Reader.Result is
      R : Fixture_Reader.Result;
   begin
      R.Values.Append (Image (N));
      return R;
   end Ok;

   function Done (R : Nimber_Result) return Fixture_Reader.Result is
   begin
      if R.Why /= None then
         return Fixture_Reader.Failure (To_Error (R.Why));
      end if;
      return Ok (R.Value);
   end Done;

   function Product_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Ok (Nim_Product (Arg (Args, 1), Arg (Args, 2))));

   function Square_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Ok (Nim_Square (Arg (Args, 1))));

   function Power_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Ok (Nim_Power (Arg (Args, 1), Arg (Args, 2))));

   function Inverse_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Done (Nim_Inverse (Arg (Args, 1))));

   function Sqrt_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Ok (Nim_Sqrt (Arg (Args, 1))));

   function Trace_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Ok (Nim_Trace (Arg (Args, 1))));

   function Order_Row (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is (Done (Nim_Order (Arg (Args, 1))));

   --  Given each fixture row of these functions, every row passes.
   procedure Test_Replay (T : Fixture_Reader.Table) is
      procedure Check
        (Name : String; F : Fixture_Reader.Function_Under_Test;
         Errors : Natural)
      is
         Rep : constant Fixture_Reader.Report :=
           Fixture_Reader.Replay (T, Name, F);
      begin
         Assert (Rep.Rows > 0 and then Rep.Failures = 0, Name & " replay");
         Assert (Rep.Error_Rows >= Errors, Name & " error rows");
      end Check;
   begin
      Check ("nim_product", Product_Row'Unrestricted_Access, 0);
      Check ("nim_square", Square_Row'Unrestricted_Access, 0);
      Check ("nim_power", Power_Row'Unrestricted_Access, 0);
      Check ("nim_inverse", Inverse_Row'Unrestricted_Access, 1);
      Check ("nim_sqrt", Sqrt_Row'Unrestricted_Access, 0);
      Check ("nim_trace", Trace_Row'Unrestricted_Access, 0);
      Check ("nim_order", Order_Row'Unrestricted_Access, 1);
   end Test_Replay;

   --  Port of small_field of src/nim.rs.
   procedure Test_Small_Field is
   begin
      Assert (Nim_Product (2, 3) = 1, "2 x 3");
      Assert (Nim_Product (3, 3) = 2, "3 x 3");
      Assert (Nim_Square (3) = 2, "square 3");
      Assert (Nim_Product (1, Nimber'Last) = Nimber'Last, "unit");
      Assert (Nim_Product (0, Nimber'Last) = 0, "zero");
      Assert (Nim_Power (3, 3) = 1, "power");
      Assert (Nim_Power (0, 0) = 1, "0 to the 0");
      Assert (Nim_Inverse (1).Why = None, "inverse of 1 is ok");
      Assert (Nim_Inverse (1).Value = 1, "inverse of 1");
      Assert (Nim_Inverse (0).Why = Zero_Inverse, "inverse of 0");
      Assert
        (Identifier (To_Error (Zero_Inverse)) = "InvalidInput:a",
         "inverse error name");
   end Test_Small_Field;

   --  Port of fermat_squares of src/nim.rs.
   procedure Test_Fermat_Squares is
   begin
      for K in 0 .. 5 loop
         declare
            F : constant Nimber := Interfaces.Shift_Left (1, 2 ** K);
         begin
            Assert
              (Nim_Product (F, F) = (F xor Interfaces.Shift_Right (F, 1)),
               "Fermat square" & K'Image);
         end;
      end loop;
   end Test_Fermat_Squares;

   --  Port of prime_log_returns_the_reduced_exponent of src/nimfield.rs.
   procedure Test_Prime_Log is
   begin
      for Target in Nimber range 1 .. 3 loop
         declare
            R : constant Log_Result := Prime_Log (2, Target, 3);
         begin
            Assert (R.Found and then R.Value = Target - 1, "prime log");
         end;
      end loop;
   end Test_Prime_Log;

   --  The examples of the doc comments of src/nimfield.rs.
   procedure Test_Field_Functions is
      X : Nimber;
   begin
      Assert (Nim_Sqrt (3) = 2, "sqrt 3");
      Assert (Nim_Trace (1) = 0, "trace 1");
      Assert (Nim_Order (2).Value = 3, "order 2");
      Assert (Nim_Order (0).Why = Zero_Order, "order 0");
      Assert (Nim_Discrete_Log (2, 3).Value = 2, "log");
      Assert (Nim_Discrete_Log (0, 3).Why = Zero_Base, "base first");
      Assert (Nim_Discrete_Log (0, 0).Why = Zero_Base, "base before a");
      Assert (Nim_Discrete_Log (2, 0).Why = Zero_Target, "target");
      Assert (Nim_Discrete_Log (2, 4).Why = Outside_Subgroup, "outside");
      Assert (not Nim_Is_Primitive (0), "0 not primitive");
      Assert (not Nim_Is_Primitive (1), "1 not primitive");
      X := Nim_Inverse (1_000_003).Value;
      Assert (Nim_Product (X, 1_000_003) = 1, "inverse identity");
      Assert
        (Display (To_Error (Outside_Subgroup))
         = "no value: the target is outside the base subgroup",
         "outside text");
   end Test_Field_Functions;

   --  The examples of the 128-bit functions of src/nimfield.rs.
   procedure Test_Wide is
      One_64 : constant Nimber_128 := Interfaces.Shift_Left (1, 64);
      R      : constant Nimber_128_Result := Nim_Inverse_128 (2);
   begin
      Assert
        (Nim_Product_128 (One_64, One_64) = Interfaces.Shift_Left (3, 63),
         "product 128");
      Assert (Nim_Square_128 (2) = 3, "square 128");
      Assert (Nim_Power_128 (0, 0) = 1, "power 128");
      Assert (R.Why = None and then R.Value = 3, "inverse 128");
      Assert (Nim_Inverse_128 (0).Why = Zero_Inverse, "inverse 0 128");
      Assert
        (Nim_Product_128 (Nimber_128 (7), 9) = Nim_Product_128 (9, 7),
         "commutes 128");
   end Test_Wide;

   procedure Test_Lasker_Nim is
      use Ricemath_Cgt.Nimpos;
   begin
      --  Values by hand from the Rust doc examples and the mod 4 rule.
      Assert (Lasker_Nim_Grundy (0) = 0, "lasker 0");
      Assert (Lasker_Nim_Grundy (3) = 4, "lasker 3");
      Assert (Lasker_Nim_Grundy (4) = 3, "lasker 4");
      Assert (Lasker_Nim_Grundy (5) = 5, "lasker 5");
      Assert (Lasker_Nim_Grundy (6) = 7, "lasker 6");
      Assert
        (Lasker_Nim_Grundy (Interfaces.Unsigned_64'Last) = Interfaces.Unsigned_64'Last,
         "lasker max saturates");
      Assert (Lasker_Nim_Is_P_Position ((5, 5)), "lasker p 5 5");
      Assert (not Lasker_Nim_Is_P_Position ((3, 0)), "lasker 3 is not p");
      Assert (Lasker_Nim_Is_P_Position ((1 .. 0 => 0)), "lasker empty is p");
   end Test_Lasker_Nim;

   procedure Test_Staircase is
      use Ricemath_Cgt.Nimpos;
      Zero : constant Heap_Array (0 .. 1) := (0, 0);
      One  : constant Heap_Array (0 .. 0) := (0 => 1);
      M    : Move;
   begin
      M := Staircase_Nim_Winning_Move (One);
      Assert (M.Found and then M.Index = 0 and then M.Count = 1, "stair one");
      Assert (not Staircase_Nim_Winning_Move (Zero).Found, "stair zero no move");
   end Test_Staircase;
end Nim_Tests;
