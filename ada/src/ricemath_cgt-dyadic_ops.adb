package body Ricemath_Cgt.Dyadic_Ops
  with SPARK_Mode => Off
is
   function Reduce (Num : Int128; Exp : Natural) return Option is
      N : Int128 := Num;
      E : Natural := Exp;
   begin
      while E > 0 and then N rem 2 = 0 loop
         N := N / 2;
         E := E - 1;
      end loop;
      if E > Max_Exp
        or else N
                not in Int128 (Long_Long_Integer'First)
                       .. Int128 (Long_Long_Integer'Last)
      then
         return (Present => False, Value => Zero);
      end if;
      return (Present => True, Value => (Long_Long_Integer (N), E));
   end Reduce;

   function Make (Num : Long_Long_Integer; Exp : Natural) return Option
   is (Reduce (Int128 (Num), Exp));

   procedure Align (A, B : Dyadic; X, Y : out Int128; E : out Natural);

   --  Both numerators on the larger exponent, as the Rust aligned.
   procedure Align (A, B : Dyadic; X, Y : out Int128; E : out Natural) is
   begin
      E := Natural'Max (A.Exp, B.Exp);
      X := Int128 (A.Num) * 2 ** (E - A.Exp);
      Y := Int128 (B.Num) * 2 ** (E - B.Exp);
   end Align;

   function "<" (A, B : Dyadic) return Boolean is
      X, Y : Int128;
      E    : Natural;
   begin
      Align (A, B, X, Y, E);
      return X < Y;
   end "<";

   function Add (A, B : Dyadic) return Option is
      X, Y : Int128;
      E    : Natural;
   begin
      Align (A, B, X, Y, E);
      return Reduce (X + Y, E);
   end Add;

   function Sub (A, B : Dyadic) return Option is
      X, Y : Int128;
      E    : Natural;
   begin
      Align (A, B, X, Y, E);
      return Reduce (X - Y, E);
   end Sub;

   function Half (A : Dyadic) return Option
   is (Reduce (Int128 (A.Num), A.Exp + 1));

   function Floor_Div (N : Int128; E : Natural) return Int128 is
      D : constant Int128 := 2 ** E;
      Q : constant Int128 := N / D;
   begin
      return (if N < 0 and then N rem D /= 0 then Q - 1 else Q);
   end Floor_Div;

   function Floor (A : Dyadic) return Long_Long_Integer
   is (Long_Long_Integer (Floor_Div (Int128 (A.Num), A.Exp)));
end Ricemath_Cgt.Dyadic_Ops;
