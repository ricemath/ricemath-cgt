with Interfaces;
package Ricemath_Cgt.Octal with SPARK_Mode => On is
   type Value_Array is array (Natural range <>) of Interfaces.Unsigned_32;
   type Reason is
     (None, Prefix, Hex_Prefix, Initial, Bad_Octal, Bad_Hex, Overflow, Mex);
   type Game_Result (Why : Reason := None) is record
      Found : Boolean := False;
      Start, Period : Natural := 0;
   end record;
   --  Error values and exact Rust texts; None is not an error.
   function To_Error (Why : Reason) return Error with Pre => Why /= None;
   --  G(n)=mex of reachable heap xors. Units: tokens, index relative to first.
   --  Code errors precede writes; NoValue on mex >=8192 or overflow.
   procedure Octal_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
   --  As above, with least p then start satisfying 2*start+p+digits<=length.
   --  Units: heap sizes. Same errors; Found false without a certificate.
   procedure Octal_Period
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
   --  Mex with 0..3 remaining heaps, plus initial splits. Units: tokens.
   --  Code errors precede writes; NoValue on mex >=8192 or overflow.
   procedure Hex_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
end Ricemath_Cgt.Octal;
