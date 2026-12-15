with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;            use Interfaces;
with Ada.Containers;
use type Ada.Containers.Count_Type;
with Ricemath_Cgt;
with Ricemath_Cgt.Wythoff;  use Ricemath_Cgt.Wythoff;

package body Wythoff_Tests is
   use Fixture_Reader;
   Name : Unbounded_String;
   function Image (N : Unsigned_64) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   function Row (Args : Field_Vectors.Vector) return Result is
      A : constant Unsigned_64 := Unsigned_64'Value (To_String (Args (1)));
      B : constant Unsigned_64 :=
        (if Args.Length = 1
         then 0
         else Unsigned_64'Value (To_String (Args (2))));
      R : Result;
      P : Pair_Result;
      M : Move_Result;
   begin
      if To_String (Name) = "wythoff_pair" then
         P := Wythoff_Pair (A);
         if not P.Ok then
            return Failure (Pair_Error);
         end if;
         R.Values.Append (Image (P.A));
         R.Values.Append (Image (P.B));
      elsif To_String (Name) = "is_wythoff_p_position" then
         R.Values.Append
           (if Is_Wythoff_P_Position (A, B) then "true" else "false");
      else
         M := Wythoff_Winning_Move (A, B);
         if M.Found then
            R.Values.Append (Image (M.A));
            R.Values.Append (Image (M.B));
         else
            R.Values.Append ("none");
         end if;
      end if;
      return R;
   end Row;

   --  Given each fixture row, when replayed, then every O/X field and error
   --  agrees exactly. No Real arithmetic occurs, so both profiles share this.
   procedure Replay (T : Table) is
      Rep      : Report;
      Expected : Natural;
   begin
      for N of
        Split ("wythoff_pair;is_wythoff_p_position;wythoff_winning_move")
      loop
         Name := N;
         Rep := Fixture_Reader.Replay (T, To_String (N), Row'Access);
         Expected := (if To_String (N) = "wythoff_pair" then 32 else 206);
         Assert (Rep.Rows = Expected and Rep.Failures = 0, To_String (N));
         Assert
           (Rep.Error_Rows = (if To_String (N) = "wythoff_pair" then 3 else 0),
            "error coverage");
      end loop;
   end Replay;

   function Legal (A, B, X, Y : Unsigned_64) return Boolean
   is (X <= A
       and then Y <= B
       and then (X /= A or Y /= B)
       and then (X = A or else Y = B or else A - X = B - Y));

   --  Given small heaps, when compared with exhaustive legal destinations,
   --  then the move keeps the most tokens and breaks ties by the first heap.
   procedure Small_Positions is
      Best, Found : Move_Result;
   begin
      for A in Unsigned_64 range 0 .. 39 loop
         for B in Unsigned_64 range 0 .. 39 loop
            Best := (Found => False);
            Assert
              (Is_Wythoff_P_Position (A, B) = Is_Wythoff_P_Position (B, A),
               "symmetry");
            for X in 0 .. A loop
               for Y in 0 .. B loop
                  if Legal (A, B, X, Y)
                    and then Is_Wythoff_P_Position (X, Y)
                    and then (not Best.Found
                              or else X + Y > Best.A + Best.B
                              or else (X + Y = Best.A + Best.B and X > Best.A))
                  then
                     Best := (True, X, Y);
                  end if;
               end loop;
            end loop;
            Found := Wythoff_Winning_Move (A, B);
            Assert (Found = Best, "best move " & Image (A) & "," & Image (B));
            Assert
              (not Found.Found = Is_Wythoff_P_Position (A, B), "P iff none");
         end loop;
      end loop;
   end Small_Positions;

   --  Ports of complementary_pairs and full_width_boundaries in Rust.
   procedure Properties is
      Counts : array (Unsigned_64 range 1 .. 5_999) of Natural :=
        [others => 0];
      P      : Pair_Result;
      M      : Move_Result;
      type Heaps is array (Positive range <>) of Unsigned_64;
      Inputs : constant Heaps :=
        [0, Unsigned_64'Last, Unsigned_64'Last, Unsigned_64'Last - 1, 1];
   begin
      for K in Unsigned_64 range 1 .. 2_000 loop
         P := Wythoff_Pair (K);
         Assert (P.Ok and then P.B - P.A = K, "pair difference");
         for V of Heaps'[P.A, P.B] loop
            if V in Counts'Range then
               Counts (V) := Counts (V) + 1;
            end if;
         end loop;
      end loop;
      for V in Counts'Range loop
         if V <= 3_000 then
            Assert (Counts (V) <= 1, "disjoint sequences");
         end if;
         if V < P.A then
            Assert (Counts (V) = 1, "complementary sequences");
         end if;
      end loop;
      Assert (not Wythoff_Pair (Unsigned_64'Last).Ok, "overflow");
      Assert
        (Ricemath_Cgt.Display (Pair_Error)
         = "no value: the result or an intermediate value does not fit its type",
         "Rust overflow text");
      for I in Inputs'Range loop
         declare
            A : constant Unsigned_64 := Inputs (I);
            B : constant Unsigned_64 :=
              (if I = 2 then 0 else Unsigned_64'Last);
         begin
            Assert
              (Is_Wythoff_P_Position (A, B) = Is_Wythoff_P_Position (B, A),
               "wide symmetry");
            M := Wythoff_Winning_Move (A, B);
            Assert
              (M.Found
               and then Legal (A, B, M.A, M.B)
               and then Is_Wythoff_P_Position (M.A, M.B),
               "wide move");
         end;
      end loop;
      Small_Positions;
   end Properties;
end Wythoff_Tests;
