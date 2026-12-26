with Ricemath_Cgt.Dyadic_Ops; use Ricemath_Cgt.Dyadic_Ops;

package body Ricemath_Cgt.Surreal
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_8;

   None : constant Option := (Present => False, Value => Zero);

   function Just (X : Dyadic) return Option
   is (Present => True, Value => X);

   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Hi_Not_Above =>
            return Invalid ("hi", "must be above lo");

         when Out_Short    =>
            return Invalid ("out", "shorter than the birthday of x");

         when Signs_Bad    =>
            return Invalid ("signs", "each entry must be +1 or -1");

         when others       =>
            return
              No_Value
                ("the result or an intermediate value does not fit its type");
      end case;
   end To_Error;

   function Magnitude (X : Dyadic) return Interfaces.Unsigned_64
   is (Interfaces.Unsigned_64 (abs Int128 (X.Num)));

   function Birthday (X : Dyadic) return Interfaces.Unsigned_64 is
      M : constant Interfaces.Unsigned_64 := Magnitude (X);
   begin
      if X.Exp = 0 then
         return M;
      end if;
      return
        Interfaces.Shift_Right (M, X.Exp) + 1 + Interfaces.Unsigned_64 (X.Exp);
   end Birthday;

   function Above_Lo (Lo : Option; X : Dyadic) return Boolean
   is (not Lo.Present or else Lo.Value < X);

   function Below_Hi (Hi : Option; X : Dyadic) return Boolean
   is (not Hi.Present or else X < Hi.Value);

   procedure Scan_Exponents
     (Lo, Hi : Option; Result : in out Dyadic; Why : in out Reason);

   procedure Scan_Exponents
     (Lo, Hi : Option; Result : in out Dyadic; Why : in out Reason)
   is
      Next : Option;
   begin
      for K in 1 .. Max_Exp loop
         declare
            L      : constant Dyadic := Lo.Value;
            Scaled : constant Int128 :=
              (if K >= L.Exp
               then Int128 (L.Num) * 2**(K - L.Exp)
               else Floor_Div (Int128 (L.Num), L.Exp - K));
         begin
            Next := Reduce (Scaled + 1, K);
            if not Next.Present
              or else (Scaled + 1)
                      not in Int128 (Long_Long_Integer'First)
                           .. Int128 (Long_Long_Integer'Last)
            then
               return;
            end if;
            if Next.Value < Hi.Value then
               Result := Next.Value;
               Why := Okay;
               return;
            end if;
         end;
      end loop;
   end Scan_Exponents;

   procedure Simplest_Between
     (Lo, Hi : Option; Result : out Dyadic; Why : out Reason)
   is
      Int : Option;
   begin
      Result := Zero;
      Why := Okay;
      if Lo.Present and then Hi.Present and then not (Lo.Value < Hi.Value) then
         Why := Hi_Not_Above;
         return;
      end if;
      if Above_Lo (Lo, Zero) and then Below_Hi (Hi, Zero) then
         return;
      end if;
      Why := Overflow;
      if Lo.Present and then not (Lo.Value < Zero) then
         Int := Add (Make (Floor (Lo.Value), 0).Value, One);
      elsif Hi.Present and then Is_Integer (Hi.Value) then
         Int := Sub (Make (Floor (Hi.Value), 0).Value, One);
      elsif Hi.Present then
         Int := Make (Floor (Hi.Value), 0);
      else
         return;
      end if;
      if not Int.Present then
         return;
      end if;
      if Above_Lo (Lo, Int.Value) and then Below_Hi (Hi, Int.Value) then
         Result := Int.Value;
         Why := Okay;
         return;
      end if;
      if not (Lo.Present and then Hi.Present) then
         return;
      end if;
      Scan_Exponents (Lo, Hi, Result, Why);
   end Simplest_Between;

   procedure Sign_Expansion
     (X      : Dyadic;
      Output : in out Sign_Array;
      Len    : out Natural;
      Why    : out Reason)
   is
      B    : constant Interfaces.Unsigned_64 := Birthday (X);
      Sign : constant Interfaces.Integer_8 := (if X.Num < 0 then -1 else 1);
      M    : constant Interfaces.Unsigned_64 := Magnitude (X);
      Head : Natural;
   begin
      Len := 0;
      Why := Okay;
      if B > Interfaces.Unsigned_64 (Output'Length) then
         Why := Out_Short;
         return;
      end if;
      Len := Natural (B);
      Head := Output'First + Len - X.Exp;
      for I in Output'First .. Head - 1 loop
         Output (I) := Sign;
      end loop;
      if X.Exp > 0 then
         Output (Head) := -Sign;
         for J in 1 .. X.Exp - 1 loop
            Output (Head + J) :=
              (if (Interfaces.Shift_Right (M, X.Exp - J) and 1) = 1
               then Sign
               else -Sign);
         end loop;
      end if;
   end Sign_Expansion;

   procedure From_Sign_Expansion
     (Signs : Sign_Array; Result : out Dyadic; Why : out Reason)
   is
      Lo, Hi : Option := None;
      X      : Dyadic := Zero;
      Next   : Option;
   begin
      Result := Zero;
      Why := Okay;
      if (for some S of Signs => S /= 1 and then S /= -1) then
         Why := Signs_Bad;
         return;
      end if;
      for S of Signs loop
         if S > 0 then
            Lo := Just (X);
         else
            Hi := Just (X);
         end if;
         if Lo.Present and then Hi.Present then
            Next := Add (Lo.Value, Hi.Value);
            if Next.Present then
               Next := Half (Next.Value);
            end if;
         elsif Lo.Present then
            Next := Add (Lo.Value, One);
         elsif Hi.Present then
            Next := Sub (Hi.Value, One);
         else
            Next := Just (Zero);
         end if;
         if not Next.Present then
            Why := Overflow;
            return;
         end if;
         X := Next.Value;
      end loop;
      Result := X;
   end From_Sign_Expansion;

   function Canonical_Options (X : Dyadic) return Options is
   begin
      if Is_Integer (X) then
         declare
            Toward : constant Dyadic :=
              (Num =>
                 X.Num
                 - Long_Long_Integer (Boolean'Pos (X.Num > 0))
                 + Long_Long_Integer (Boolean'Pos (X.Num < 0)),
               Exp => 0);
         begin
            return
              (if X.Num > 0
               then (Just (Toward), None)
               elsif X.Num < 0
               then (None, Just (Toward))
               else (None, None));
         end;
      end if;
      declare
         Step : constant Dyadic := Make (1, X.Exp).Value;
      begin
         return (Sub (X, Step), Add (X, Step));
      end;
   end Canonical_Options;
end Ricemath_Cgt.Surreal;
