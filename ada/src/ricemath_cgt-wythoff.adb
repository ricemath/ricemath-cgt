package body Ricemath_Cgt.Wythoff
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_128;
   subtype Wide is Interfaces.Unsigned_128;

   --  Split 5*s/r before multiplication: 5*v*v can need 131 bits.
   function Quotient (Square, Root : Wide) return Wide
     with Pre => Root /= 0;
   function Quotient (Square, Root : Wide) return Wide
   is ((Square / Root) * 5 + ((Square mod Root) * 5) / Root);

   function Root_Five_Square (V : Heap) return Wide;
   function Root_Five_Square (V : Heap) return Wide is
      W      : constant Wide := Wide (V);
      Square : constant Wide := W * W;
      Root   : Wide := 3 * W;
      Next   : Wide;
   begin
      if V = 0 then
         return 0;
      end if;
      loop
         pragma Loop_Variant (Decreases => Root);
         Next := (Root + Quotient (Square, Root)) / 2;
         exit when Next >= Root;
         Root := Next;
      end loop;
      while Root > Quotient (Square, Root) loop
         pragma Loop_Variant (Decreases => Root);
         Root := Root - 1;
      end loop;
      loop
         pragma Loop_Variant (Increases => Root);
         Next := Root + 1;
         exit when Next > Quotient (Square, Next);
         Root := Next;
      end loop;
      return Root;
   end Root_Five_Square;

   function Wythoff_Pair (K : Heap) return Pair_Result is
      A : constant Wide := (Wide (K) + Root_Five_Square (K)) / 2;
      B : constant Wide := A + Wide (K);
   begin
      if A > Wide (Heap'Last) or B > Wide (Heap'Last) then
         return (Ok => False);
      end if;
      return (True, Heap (A), Heap (B));
   end Wythoff_Pair;

   function Pair_Error return Error
   is (No_Value ("the result or an intermediate value does not fit its type"));

   function Is_Wythoff_P_Position (A, B : Heap) return Boolean is
      X : constant Heap := Heap'Min (A, B);
      P : constant Pair_Result := Wythoff_Pair (Heap'Max (A, B) - X);
   begin
      return P.Ok and then P.A = X;
   end Is_Wythoff_P_Position;

   function Wythoff_Winning_Move (A, B : Heap) return Move_Result is
      Best : Move_Result := (Found => False);
      type Heap_Array is array (Positive range <>) of Heap;
      type Wide_Array is array (Positive range <>) of Wide;
      procedure Consider (X, Y : Heap);
      procedure Consider_Pair (K : Heap);
      procedure Consider (X, Y : Heap) is
         Total : constant Wide := Wide (X) + Wide (Y);
      begin
         if X > A or Y > B or (X = A and Y = B) then
            return;
         end if;
         if X /= A and then Y /= B and then A - X /= B - Y then
            return;
         end if;
         if not Best.Found
           or else Total > Wide (Best.A) + Wide (Best.B)
           or else (Total = Wide (Best.A) + Wide (Best.B) and X > Best.A)
         then
            Best := (True, X, Y);
         end if;
      end Consider;
      procedure Consider_Pair (K : Heap) is
         P : constant Pair_Result := Wythoff_Pair (K);
      begin
         if P.Ok then
            Consider (P.A, P.B);
            Consider (P.B, P.A);
         end if;
      end Consider_Pair;
   begin
      if Is_Wythoff_P_Position (A, B) then
         return Best;
      end if;
      Consider_Pair (Heap'Max (A, B) - Heap'Min (A, B));
      for V of Heap_Array'[A, B] loop
         declare
            Root : constant Wide := Root_Five_Square (V);
            W    : constant Wide := Wide (V);
         begin
            for Estimate of Wide_Array'[(Root - W) / 2, (3 * W - Root) / 2]
            loop
               if Estimate > Wide (Heap'Last) then
                  return (Found => False);
               end if;
               declare
                  J  : constant Heap := Heap (Estimate);
                  Lo : constant Heap := (if J < 3 then 0 else J - 3);
                  Hi : constant Heap :=
                    (if J > Heap'Last - 3 then Heap'Last else J + 3);
               begin
                  for K in Lo .. Hi loop
                     Consider_Pair (K);
                  end loop;
               end;
            end loop;
         end;
      end loop;
      return Best;
   end Wythoff_Winning_Move;
end Ricemath_Cgt.Wythoff;
