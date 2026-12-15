with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;            use Interfaces;
with Ricemath_Cgt.Dyadic_Ops;
with Ricemath_Cgt.Subtraction;
with Ricemath_Cgt.Surreal;

package body Surreal_Tests is
   use Fixture_Reader;
   package Sub renames Ricemath_Cgt.Subtraction;
   package Sur renames Ricemath_Cgt.Surreal;
   package Ops renames Ricemath_Cgt.Dyadic_Ops;
   use type Ricemath_Cgt.Dyadic;
   use type Sub.Reason;
   use type Sur.Reason;

   Name : Unbounded_String;

   function Image (N : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   function Unsigned_Image (N : Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   function Show (X : Ricemath_Cgt.Dyadic) return String
   is (if X.Exp = 0
       then Image (X.Num)
       else Image (X.Num) & "/" & Image (2**X.Exp));

   function Show (X : Ops.Option) return String
   is (if X.Present then Show (X.Value) else "none");

   function Parse (Text : String) return Ricemath_Cgt.Dyadic is
      Slash : constant Natural := Ada.Strings.Fixed.Index (Text, "/");
      Exp   : Natural := 0;
   begin
      if Slash = 0 then
         return (Long_Long_Integer'Value (Text), 0);
      end if;
      declare
         Den : Long_Long_Integer :=
           Long_Long_Integer'Value (Text (Slash + 1 .. Text'Last));
      begin
         while Den > 1 loop
            Den := Den / 2;
            Exp := Exp + 1;
         end loop;
      end;
      return (Long_Long_Integer'Value (Text (Text'First .. Slash - 1)), Exp);
   end Parse;

   function Bound (Text : String) return Ops.Option
   is (if Text = "none"
       then (Present => False, Value => <>)
       else (Present => True, Value => Parse (Text)));

   function Set_Of (Text : String) return Sub.Set_Array is
      Copy  : String := Text;
      Parts : Field_Vectors.Vector;
   begin
      if Text = "empty" then
         return (1 .. 0 => 0);
      end if;
      for C of Copy loop
         if C = ',' then
            C := ';';
         end if;
      end loop;
      Parts := Split (Copy);
      return S : Sub.Set_Array (0 .. Natural (Parts.Length) - 1) do
         for I in S'Range loop
            S (I) := Unsigned_32'Value (To_String (Parts (I + 1)));
         end loop;
      end return;
   end Set_Of;

   function Signs_Of (Text : String) return Sur.Sign_Array
   is (if Text = "empty"
       then (1 .. 0 => 0)
       else
         [for C of Text => (if C = '+' then 1 elsif C = '-' then -1 else 0)]);

   function Row (Args : Field_Vectors.Vector) return Result is
      R  : Result;
      N  : constant String := To_String (Name);
      A  : constant String :=
        (if Args.Is_Empty then "-" else To_String (Args (1)));
      Sw : Sub.Reason;
      Sr : Sur.Reason := Sur.Okay;
      D  : Ricemath_Cgt.Dyadic;
   begin
      if N = "subtraction_grundy" then
         declare
            G    :
              Sub.Grundy_Array (1 .. Natural'Value (To_String (Args (2))));
            Text : Unbounded_String;
         begin
            Sub.Subtraction_Grundy (Set_Of (A), G, Sw);
            if Sw /= Sub.Okay then
               return Failure (Sub.To_Error (Sw));
            end if;
            for V of G loop
               Append
                 (Text,
                  (if Length (Text) > 0 then "," else "")
                  & Image (Long_Long_Integer (V)));
            end loop;
            R.Values.Append
              (if G'Length = 0 then "empty" else To_String (Text));
         end;
      elsif N = "subtraction_period" then
         declare
            P : Sub.Period_Result;
         begin
            Sub.Subtraction_Period (Set_Of (A), P);
            if P.Why /= Sub.Okay then
               return Failure (Sub.To_Error (P.Why));
            end if;
            R.Values.Append (Image (Long_Long_Integer (P.Mu)));
            R.Values.Append (Image (Long_Long_Integer (P.Lambda)));
         end;
      elsif N = "birthday" then
         R.Values.Append (Unsigned_Image (Sur.Birthday (Parse (A))));
      elsif N = "simplest_between" then
         Sur.Simplest_Between (Bound (A), Bound (To_String (Args (2))), D, Sr);
         if Sr /= Sur.Okay then
            return Failure (Sur.To_Error (Sr));
         end if;
         R.Values.Append (Show (D));
      elsif N = "from_sign_expansion" then
         Sur.From_Sign_Expansion (Signs_Of (A), D, Sr);
         if Sr /= Sur.Okay then
            return Failure (Sur.To_Error (Sr));
         end if;
         R.Values.Append (Show (D));
      elsif N = "sign_expansion" then
         declare
            O    :
              Sur.Sign_Array (1 .. Natural'Value (To_String (Args (2)))) :=
                [others => 0];
            L    : Natural;
            Text : Unbounded_String;
         begin
            Sur.Sign_Expansion (Parse (A), O, L, Sr);
            if Sr /= Sur.Okay then
               return Failure (Sur.To_Error (Sr));
            end if;
            for I in 1 .. L loop
               Append (Text, (if O (I) > 0 then "+" else "-"));
            end loop;
            R.Values.Append (Image (Long_Long_Integer (L)));
            R.Values.Append (if L = 0 then "empty" else To_String (Text));
         end;
      else
         declare
            O : constant Sur.Options := Sur.Canonical_Options (Parse (A));
         begin
            R.Values.Append (Show (O.Left));
            R.Values.Append (Show (O.Right));
         end;
      end if;
      return R;
   end Row;

   --  Given the fixture rows of each function, when replayed, then all
   --  fields and errors agree.
   procedure Replay (T : Table) is
      Rep : Report;
   begin
      for N of
        Split
          ("subtraction_grundy;subtraction_period;birthday;simplest_between;"
           & "from_sign_expansion;sign_expansion;canonical_options")
      loop
         Name := N;
         Rep := Fixture_Reader.Replay (T, To_String (N), Row'Access);
         Assert (Rep.Rows > 0 and Rep.Failures = 0, To_String (N));
      end loop;
   end Replay;

   --  Port of transition_budget_accepts_limit_and_rejects_later_steps.
   procedure Test_Budget is
      Win   : Sub.Window := [others => 0];
      Steps : Long_Long_Integer := Sub.Step_Limit - 1;
      Why   : Sub.Reason;
      One   : constant Sub.Set_Array := [1];
   begin
      Sub.Advance (One, Win, 1, Steps, Why);
      Assert (Why = Sub.Okay and Steps = Sub.Step_Limit, "limit accepted");
      Assert (Win (0) = 1, "window moved");
      for Expected in Sub.Step_Limit + 1 .. Sub.Step_Limit + 2 loop
         Sub.Advance (One, Win, 1, Steps, Why);
         Assert
           (Why = Sub.Budget and Steps = Long_Long_Integer (Expected),
            "later step");
         Assert (Win (0) = 1, "window kept");
      end loop;
   end Test_Budget;

   --  Given a number, when its sign expansion is read back, then it is equal.
   procedure Test_Round_Trip is
   begin
      for K in 0 .. 5 loop
         for M in -63 .. 63 loop
            declare
               X      : constant Ricemath_Cgt.Dyadic :=
                 Ops.Make (Long_Long_Integer (M), K).Value;
               O, Neg : Sur.Sign_Array (1 .. 64) := [others => 0];
               L, N   : Natural;
               Why    : Sur.Reason;
               Back   : Ricemath_Cgt.Dyadic;
               Bounds : constant Sur.Options := Sur.Canonical_Options (X);
            begin
               Sur.Sign_Expansion (X, O, L, Why);
               Assert (Why = Sur.Okay, "expansion");
               Assert (Unsigned_64 (L) = Sur.Birthday (X), "length");
               Sur.From_Sign_Expansion (O (1 .. L), Back, Why);
               Assert (Why = Sur.Okay and Back = X, "round trip " & Show (X));
               Sur.Sign_Expansion ((-X.Num, X.Exp), Neg, N, Why);
               Assert (Why = Sur.Okay and N = L, "negative length");
               for I in 1 .. L loop
                  Assert (O (I) = -Neg (I), "negative sign");
               end loop;
               if X.Exp > 0 then
                  Assert
                    (Sur.Birthday (Bounds.Left.Value) < Sur.Birthday (X)
                     and Sur.Birthday (Bounds.Right.Value) < Sur.Birthday (X),
                     "older options");
                  Sur.Simplest_Between (Bounds.Left, Bounds.Right, Back, Why);
                  Assert (Why = Sur.Okay and Back = X, "simplest options");
               end if;
            end;
         end loop;
      end loop;
   end Test_Round_Trip;

   --  Given consecutive moves, when evaluated, then values are modular.
   procedure Test_Subtraction is
      Why   : Sub.Reason;
      P     : Sub.Period_Result;
      Empty : Sub.Grundy_Array (1 .. 0);
   begin
      for K in 1 .. 64 loop
         declare
            Set : Sub.Set_Array (1 .. K);
            G   : Sub.Grundy_Array (0 .. 199);
         begin
            for I in Set'Range loop
               Set (I) := Unsigned_32 (I);
            end loop;
            Sub.Subtraction_Grundy (Set, Empty, Why);
            Assert (Why = Sub.Okay, "empty output");
            Sub.Subtraction_Grundy (Set, G, Why);
            Assert (Why = Sub.Okay, "grundy");
            for I in G'Range loop
               Assert (G (I) = Unsigned_32 (I mod (K + 1)), "modular");
            end loop;
            Sub.Subtraction_Period (Set, P);
            Assert
              (P.Why = Sub.Okay and P.Mu = 0 and P.Lambda = K + 1,
               "modular period");
         end;
      end loop;
      for Text of Split ("empty;0;2,1;1,1;65") loop
         declare
            Set : constant Sub.Set_Array := Set_Of (To_String (Text));
            G   : Sub.Grundy_Array (1 .. 8) := [others => Unsigned_32'Last];
         begin
            Sub.Subtraction_Grundy (Set, G, Why);
            Assert (Why in Sub.Bad_Set | Sub.Empty_Set, "invalid set");
            Assert ((for all V of G => V = Unsigned_32'Last), "kept output");
            Sub.Subtraction_Grundy (Set, Empty, Why);
            Assert (Why in Sub.Bad_Set | Sub.Empty_Set, "check before empty");
            Sub.Subtraction_Period (Set, P);
            Assert (P.Why in Sub.Bad_Set | Sub.Empty_Set, "invalid period");
         end;
      end loop;
      for Text of Split ("1;2,5;1,3,4;3,17,40,63;64;1,64") loop
         declare
            Set : constant Sub.Set_Array := Set_Of (To_String (Text));
         begin
            Sub.Subtraction_Period (Set, P);
            Assert (P.Why = Sub.Okay and P.Lambda > 0, "period");
            declare
               G : Sub.Grundy_Array (0 .. 3 * (P.Mu + P.Lambda) + 63);
            begin
               Sub.Subtraction_Grundy (Set, G, Why);
               Assert (Why = Sub.Okay, "period values");
               for I in G'Range loop
                  Assert (G (I) <= Unsigned_32 (Set'Length), "mex bound");
               end loop;
               for I in P.Mu .. G'Last - P.Lambda loop
                  Assert (G (I) = G (I + P.Lambda), "repeat");
               end loop;
               if P.Mu > 0 then
                  Assert (G (P.Mu - 1) /= G (P.Mu - 1 + P.Lambda), "start");
               end if;
               for Shorter in 1 .. P.Lambda - 1 loop
                  Assert
                    ((for some I in P.Mu .. P.Mu + P.Lambda - 1 =>
                        G (I) /= G (I + Shorter)),
                     "minimal period");
               end loop;
            end;
         end;
      end loop;
   end Test_Subtraction;
end Surreal_Tests;
