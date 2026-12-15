--  Ricemath_Cgt: the error values and the public constants of the crate.
--  Source of truth: src/ of the Rust crate (error, dyadic, thermograph).

package Ricemath_Cgt
  with SPARK_Mode => On
is
   --  Longest name or reason an error can hold.
   Max_Text : constant := 1_000_000;

   Version : constant String := "0.1.1";

   --  The kinds of Error. Same variants as the Rust enum.
   type Error_Kind is (Invalid_Input, No_Value);

   --  An error is a value. Name is empty for No_Value.
   type Error
     (Kind       : Error_Kind;
      Name_Len   : Natural;
      Reason_Len : Natural)
   is record
      Name   : String (1 .. Name_Len);
      Reason : String (1 .. Reason_Len);
   end record;

   --  The error Invalid_Input of the argument Name.
   function Invalid (Name : String; Reason : String) return Error
   with
     Pre  => Name'Length <= Max_Text and then Reason'Length <= Max_Text,
     Post =>
       Invalid'Result.Kind = Invalid_Input
       and then Invalid'Result.Name_Len = Name'Length
       and then Invalid'Result.Reason_Len = Reason'Length;

   --  The error No_Value.
   function No_Value (Reason : String) return Error
   with
     Pre  => Reason'Length <= Max_Text,
     Post =>
       No_Value'Result.Kind = No_Value
       and then No_Value'Result.Name_Len = 0
       and then No_Value'Result.Reason_Len = Reason'Length;

   --  The text of the Rust Display of the error.
   function Display (E : Error) return String
   with
     Pre  => E.Name_Len <= Max_Text and then E.Reason_Len <= Max_Text,
     Post => Display'Result'First = 1;

   --  The exact error identifier used by fixture replays across the ports.
   --  InvalidInput includes the argument name. NoValue has no argument name.
   function Identifier (E : Error) return String
   with
     Pre  => E.Name_Len <= Max_Text,
     Post => Identifier'Result'First = 1;

   --  The status of a call: a result or an error.
   type Status (Ok : Boolean) is null record;

   --  Public constants of dyadic.rs and thermograph.rs.
   Max_Exp    : constant := 62;
   Max_Points : constant := 32;

   --  A dyadic rational Num / 2**Exp.
   type Dyadic is record
      Num : Long_Long_Integer := 0;
      Exp : Natural range 0 .. Max_Exp := 0;
   end record;

   Zero : constant Dyadic := (Num => 0, Exp => 0);
   One  : constant Dyadic := (Num => 1, Exp => 0);

   --  Constants as values of the float type Real.
   generic
      type Real is digits <>;
   package Real_Constants with SPARK_Mode => Off is
      --  Rust builds a constant from an f64; here it is Real (C64).
      C64_Max_Exp : constant Long_Float := 62.0;

      Max_Exp_Real    : constant Real := Real (C64_Max_Exp);
      Max_Points_Real : constant Real := Real (Long_Float (Max_Points));
      Zero_Real       : constant Real := Real (Long_Float (Zero.Num));
      One_Real        : constant Real := Real (Long_Float (One.Num));
   end Real_Constants;

   package Float_Constants is new Real_Constants (Real => Float);
   package Long_Float_Constants is new Real_Constants (Real => Long_Float);
end Ricemath_Cgt;
