with Ricemath_Cgt.Dyadic_Ops;

package body Ricemath_Cgt.Thermographs
  with SPARK_Mode => Off
is
   Max_Times : constant := 1024;

   type Times is array (1 .. Max_Times) of Dyadic;
   type Thermograph_Array is array (Positive range <>) of Thermograph;

   Minus_One : constant Dyadic := (Num => -1, Exp => 0);

   --  Raised inside the computation; the caller gets NoValue.
   Fail_Error : exception;

   function Plus (A, B : Dyadic) return Dyadic;
   function Minus (A, B : Dyadic) return Dyadic;
   function Halve (A : Dyadic) return Dyadic;
   function Less (A, B : Dyadic) return Boolean;
   function Max_Of (A, B : Dyadic) return Dyadic;
   function Min_Of (A, B : Dyadic) return Dyadic;
   function Order (A, B : Dyadic) return Integer;
   function Slide (V0, V1, D : Dyadic) return Dyadic;
   function Wall_At (W : Wall; N : Natural; T : Dyadic) return Dyadic;
   function Line_At
     (G : Thermograph; Left_Side : Boolean; T : Dyadic) return Dyadic;
   function Scaffold
     (Opts : Thermograph_Array; Left_Side : Boolean; T : Dyadic) return Dyadic;
   procedure Crossing
     (Opts      : Thermograph_Array;
      Left_Side : Boolean;
      A, B      : Dyadic;
      Found     : out Boolean;
      T         : out Dyadic);
   procedure Normalize (Ts : in out Times; N : in out Natural);
   procedure Push_Time (Ts : in out Times; N : in out Natural; V : Dyadic);
   procedure Push_Point (W : in out Wall; N : in out Natural; T, V : Dyadic);
   function Build (Left, Right : Thermograph_Array) return Thermograph;
   pragma
     Annotate
       (gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "the method recurses on the exponent, which falls by one per call to 0");
   function Compute (X : Dyadic) return Thermograph;
   pragma Annotate (gnatcheck, Exempt_Off, "Recursive_Subprograms");

   function Plus (A, B : Dyadic) return Dyadic is
      R : constant Dyadic_Ops.Option := Dyadic_Ops.Add (A, B);
   begin
      if not R.Present then
         raise Fail_Error;
      end if;
      return R.Value;
   end Plus;

   function Minus (A, B : Dyadic) return Dyadic is
      R : constant Dyadic_Ops.Option := Dyadic_Ops.Sub (A, B);
   begin
      if not R.Present then
         raise Fail_Error;
      end if;
      return R.Value;
   end Minus;

   function Halve (A : Dyadic) return Dyadic is
      R : constant Dyadic_Ops.Option := Dyadic_Ops.Half (A);
   begin
      if not R.Present then
         raise Fail_Error;
      end if;
      return R.Value;
   end Halve;

   function Less (A, B : Dyadic) return Boolean
   is (Dyadic_Ops."<" (A, B));

   function Max_Of (A, B : Dyadic) return Dyadic
   is (if Less (A, B) then B else A);

   function Min_Of (A, B : Dyadic) return Dyadic
   is (if Less (A, B) then A else B);

   --  Order of Rust cmp: -1, 0 or 1.
   function Order (A, B : Dyadic) return Integer
   is (if Less (A, B) then -1 elsif Less (A => B, B => A) then 1 else 0);

   function Slide (V0, V1, D : Dyadic) return Dyadic is
   begin
      if Less (V0, V1) then
         return Plus (V0, D);
      elsif Less (V1, V0) then
         return Minus (V0, D);
      else
         return V0;
      end if;
   end Slide;

   --  The value of a wall of N points at time T (linear between points).
   function Wall_At (W : Wall; N : Natural; T : Dyadic) return Dyadic is
      Have_Prev : Boolean := False;
      Prev      : Point := [Zero, Zero];
   begin
      for I in 1 .. N loop
         if not Less (W (I) (1), T) then
            if not Have_Prev then
               return W (I) (2);
            end if;
            return Slide (Prev (2), W (I) (2), Minus (T, Prev (1)));
         end if;
         Prev := W (I);
         Have_Prev := True;
      end loop;
      if not Have_Prev then
         raise Fail_Error;
      end if;
      return Prev (2);
   end Wall_At;

   --  The wall of G facing the side (left options use the right wall).
   function Line_At
     (G : Thermograph; Left_Side : Boolean; T : Dyadic) return Dyadic
   is
      V : constant Dyadic :=
        (if Left_Side
         then Wall_At (G.Right, G.Nr, T)
         else Wall_At (G.Left, G.Nl, T));
   begin
      if Left_Side then
         return Minus (V, T);
      else
         return Plus (V, T);
      end if;
   end Line_At;

   function Scaffold
     (Opts : Thermograph_Array; Left_Side : Boolean; T : Dyadic) return Dyadic
   is
      Best  : Dyadic := Zero;
      First : Boolean := True;
      V     : Dyadic;
   begin
      for G of Opts loop
         V := Line_At (G, Left_Side, T);
         if First then
            Best := V;
            First := False;
         elsif Left_Side then
            Best := Max_Of (Best, V);
         else
            Best := Min_Of (Best, V);
         end if;
      end loop;
      if First then
         raise Fail_Error;
      end if;
      return Best;
   end Scaffold;

   --  A time in (A, B) where a flat and a sloped scaffold line cross, if any.
   procedure Crossing
     (Opts      : Thermograph_Array;
      Left_Side : Boolean;
      A, B      : Dyadic;
      Found     : out Boolean;
      T         : out Dyadic)
   is
      Have_Flat, Have_Sloped : Boolean := False;
      Flat, Sloped           : Dyadic := Zero;
      VA, VB                 : Dyadic;
   begin
      Found := False;
      T := Zero;
      for G of Opts loop
         VA := Line_At (G, Left_Side, A);
         VB := Line_At (G, Left_Side, B);
         if VA = VB then
            if not Have_Flat then
               Flat := VA;
               Have_Flat := True;
            elsif Left_Side then
               Flat := Max_Of (Flat, VA);
            else
               Flat := Min_Of (Flat, VA);
            end if;
         else
            if not Have_Sloped then
               Sloped := VA;
               Have_Sloped := True;
            elsif Left_Side then
               Sloped := Max_Of (Sloped, VA);
            else
               Sloped := Min_Of (Sloped, VA);
            end if;
         end if;
      end loop;
      if not (Have_Flat and Have_Sloped) then
         return;
      end if;
      declare
         Gap : constant Dyadic :=
           (if Left_Side then Minus (Sloped, Flat) else Minus (Flat, Sloped));
      begin
         if not Less (Zero, Gap) then
            return;
         end if;
         declare
            Candidate : constant Dyadic := Plus (A, Gap);
         begin
            if Less (Candidate, B) then
               Found := True;
               T := Candidate;
            end if;
         end;
      end;
   end Crossing;

   --  Sorts the first N times and removes equal neighbours.
   procedure Normalize (Ts : in out Times; N : in out Natural) is
      Key : Dyadic;
      J   : Natural;
      W   : Natural := 0;
   begin
      for I in 2 .. N loop
         Key := Ts (I);
         J := I;
         while J > 1 and then Less (Key, Ts (J - 1)) loop
            Ts (J) := Ts (J - 1);
            J := J - 1;
         end loop;
         Ts (J) := Key;
      end loop;
      for R in 1 .. N loop
         if W = 0 or else Ts (W) /= Ts (R) then
            W := W + 1;
            Ts (W) := Ts (R);
         end if;
      end loop;
      N := W;
   end Normalize;

   procedure Push_Time (Ts : in out Times; N : in out Natural; V : Dyadic) is
   begin
      if N >= Max_Times then
         raise Fail_Error;
      end if;
      N := N + 1;
      Ts (N) := V;
   end Push_Time;

   --  Adds a wall point; a point on the segment before it replaces it.
   procedure Push_Point (W : in out Wall; N : in out Natural; T, V : Dyadic) is
   begin
      if N >= 2
        and then Order (W (N) (2), W (N - 1) (2)) = Order (V, W (N) (2))
      then
         N := N - 1;
      end if;
      if N >= Max_Points then
         raise Fail_Error;
      end if;
      N := N + 1;
      W (N) := [T, V];
   end Push_Point;

   --  The thermograph of {Left | Right} from the thermographs of the options.
   function Build (Left, Right : Thermograph_Array) return Thermograph is
      Ts       : Times := [others => Zero];
      N        : Natural := 0;
      Base     : Natural;
      Found    : Boolean;
      T        : Dyadic;
      Prev_T   : Dyadic;
      Prev_D   : Dyadic;
      D        : Dyadic;
      Temp     : Dyadic;
      Has_Temp : Boolean;
      Step     : Dyadic;
      Result   : Thermograph;

      function Diff (X : Dyadic) return Dyadic
      is (Minus (Scaffold (Left, True, X), Scaffold (Right, False, X)));
   begin
      Push_Time (Ts, N, Minus_One);
      for G of Left loop
         for I in 1 .. G.Nr loop
            Push_Time (Ts, N, G.Right (I) (1));
         end loop;
      end loop;
      for G of Right loop
         for I in 1 .. G.Nl loop
            Push_Time (Ts, N, G.Left (I) (1));
         end loop;
      end loop;
      Normalize (Ts, N);
      Base := N;
      for I in 2 .. Base loop
         Crossing (Left, True, Ts (I - 1), Ts (I), Found, T);
         if Found then
            Push_Time (Ts, N, T);
         end if;
         Crossing (Right, False, Ts (I - 1), Ts (I), Found, T);
         if Found then
            Push_Time (Ts, N, T);
         end if;
      end loop;
      Normalize (Ts, N);

      if Less
           (Scaffold (Left, True, Minus_One),
            Scaffold (Right, False, Minus_One))
      then
         raise Fail_Error;
      end if;

      Prev_T := Minus_One;
      Prev_D := Diff (Minus_One);
      Has_Temp := not Less (Zero, Prev_D);
      Temp := Minus_One;
      for I in 2 .. N loop
         T := Ts (I);
         D := Diff (T);
         if not Has_Temp and then not Less (Zero, D) then
            if Minus (Prev_D, D) = Minus (T, Prev_T) then
               Step := Prev_D;
            else
               Step := Halve (Prev_D);
            end if;
            Temp := Plus (Prev_T, Step);
            Has_Temp := True;
         end if;
         Prev_T := T;
         Prev_D := D;
      end loop;
      if not Has_Temp then
         Temp := Plus (Prev_T, Halve (Prev_D));
      end if;

      Result.Temperature := Temp;
      Result.Mast := Scaffold (Left, True, Temp);
      for I in 1 .. N loop
         T := Ts (I);
         if Less (T, Temp) then
            Push_Point (Result.Left, Result.Nl, T, Scaffold (Left, True, T));
            Push_Point
              (Result.Right, Result.Nr, T, Scaffold (Right, False, T));
         end if;
      end loop;
      Push_Point (Result.Left, Result.Nl, Temp, Result.Mast);
      Push_Point (Result.Right, Result.Nr, Temp, Result.Mast);
      return Result;
   end Build;

   function Compute (X : Dyadic) return Thermograph is
      Result : Thermograph;
   begin
      if X.Exp = 0 then
         Result.Mast := X;
         Result.Temperature := Minus_One;
         Result.Left (1) := [Minus_One, X];
         Result.Right (1) := [Minus_One, X];
         Result.Nl := 1;
         Result.Nr := 1;
         return Result;
      end if;
      declare
         D  : constant Dyadic := (Num => 1, Exp => X.Exp);
         Lo : constant Thermograph := Compute (Minus (X, D));
         Hi : constant Thermograph := Compute (Plus (X, D));
      begin
         return Build ([Lo], [Hi]);
      end;
   end Compute;

   function Thermograph_Of_Number (X : Dyadic) return Thermograph_Result is
   begin
      return (Ok => True, Value => Compute (X));
   exception
      when Fail_Error =>
         return (Ok => False, Kind => No_Value);
   end Thermograph_Of_Number;

end Ricemath_Cgt.Thermographs;
