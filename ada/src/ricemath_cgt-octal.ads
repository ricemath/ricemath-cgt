with Interfaces;

package Ricemath_Cgt.Octal
  with SPARK_Mode => On
is
   type Value_Array is array (Natural range <>) of Interfaces.Unsigned_32;
   type Reason is
     (None, Prefix, Bad_Octal, Overflow, Mex, Hex_Prefix, Bad_Hex);
   type Game_Result (Why : Reason := None) is record
      Found         : Boolean := False;
      Start, Period : Natural := 0;
   end record;
   function To_Error (Why : Reason) return Error
   with Pre => Why /= None;
   --  G(n)=mex of reachable heap xors. Units: tokens, index relative to first.
   --  Code errors precede writes; NoValue on mex >=8192 or overflow.
   procedure Octal_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
   --  As above, with least p then start satisfying 2*start+p+digits<=length.
   --  Units: heap sizes. Same errors; Found false without a certificate.
   procedure Octal_Period
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
   --  Hexadecimal code d0.digits (d0 in 0, 4, 8, c): as Octal_Grundy, with
   --  bit 8 leaving three nonempty heaps. Rust name: octal::hex_grundy.
   procedure Hex_Grundy
     (Code : String; Values : in out Value_Array; Result : out Game_Result);
end Ricemath_Cgt.Octal;
