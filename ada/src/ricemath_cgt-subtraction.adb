with Interfaces; use Interfaces;

package body Ricemath_Cgt.Subtraction
  with SPARK_Mode => Off
is
   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Bad_Set   =>
            return
              Invalid
                ("set", "must be strictly increasing with entries in 1..=64");

         when Empty_Set =>
            return Invalid ("set", "must not be empty");

         when Budget    =>
            return No_Value ("subtraction cycle search exceeded 2^24 steps");

         when others    =>
            return
              No_Value
                ("the result or an intermediate value does not fit its type");
      end case;
   end To_Error;

   procedure Width (Set : Set_Array; W : out Natural; Why : out Reason);
   function Mex (Options : Unsigned_128) return Unsigned_32;

   --  The largest entry, after the checks of the Rust width.
   procedure Width (Set : Set_Array; W : out Natural; Why : out Reason) is
      Previous : Unsigned_32 := 0;
   begin
      W := 0;
      Why := Okay;
      for S of Set loop
         if S <= Previous or else S > 64 then
            Why := Bad_Set;
            return;
         end if;
         Previous := S;
      end loop;
      if Previous = 0 then
         Why := Empty_Set;
      else
         W := Natural (Previous);
      end if;
   end Width;

   --  Number of low one bits, as trailing_ones.
   function Mex (Options : Unsigned_128) return Unsigned_32 is
      N : Natural := 0;
   begin
      while N < 128 and then (Shift_Right (Options, N) and 1) = 1 loop
         N := N + 1;
      end loop;
      return Unsigned_32 (N);
   end Mex;

   procedure Subtraction_Grundy
     (Set : Set_Array; Output : in out Grundy_Array; Why : out Reason)
   is
      W       : Natural;
      Options : Unsigned_128;
   begin
      Width (Set, W, Why);
      if Why /= Okay then
         return;
      end if;
      for N in Output'Range loop
         Options := 0;
         for S of Set loop
            exit when Natural (S) > N - Output'First;
            declare
               G : constant Unsigned_32 := Output (N - Natural (S));
            begin
               if G >= 128 then
                  Why := Overflow;
                  return;
               end if;
               Options :=
                 Options or Shift_Left (Unsigned_128 (1), Natural (G));
            end;
         end loop;
         Output (N) := Mex (Options);
      end loop;
   end Subtraction_Grundy;

   procedure Advance
     (Set   : Set_Array;
      Win   : in out Window;
      W     : Positive;
      Steps : in out Long_Long_Integer;
      Why   : out Reason)
   is
      Options : Unsigned_128 := 0;
   begin
      Steps := Steps + 1;
      Why := Okay;
      if Steps > Step_Limit then
         Why := Budget;
         return;
      end if;
      for S of Set loop
         if Natural (S) > W or else Win (W - Natural (S)) >= 128 then
            Why := Overflow;
            return;
         end if;
         Options :=
           Options
           or Shift_Left (Unsigned_128 (1), Natural (Win (W - Natural (S))));
      end loop;
      for I in 0 .. W - 2 loop
         Win (I) := Win (I + 1);
      end loop;
      Win (W - 1) := Unsigned_8 (Mex (Options));
   end Advance;

   procedure Subtraction_Period (Set : Set_Array; Result : out Period_Result)
   is
      W                 : Natural;
      Why               : Reason;
      Steps             : Long_Long_Integer := 0;
      Initial           : Window := [others => 0];
      Tortoise, Hare    : Window;
      Power, Lambda, Mu : Natural;

      procedure Step (Win : in out Window);
      procedure Step (Win : in out Window) is
      begin
         Advance (Set, Win, W, Steps, Why);
      end Step;
   begin
      Width (Set, W, Why);
      if Why = Okay then
         declare
            Values : Grundy_Array (0 .. W - 1);
         begin
            Subtraction_Grundy (Set, Values, Why);
            for I in Values'Range loop
               Initial (I) := Unsigned_8 (Values (I));
            end loop;
         end;
      end if;
      Tortoise := Initial;
      Hare := Initial;
      if Why = Okay then
         Step (Hare);
      end if;
      Power := 1;
      Lambda := 1;
      while Why = Okay and then Tortoise /= Hare loop
         if Power = Lambda then
            Tortoise := Hare;
            Power := Power * 2;
            Lambda := 0;
         end if;
         Step (Hare);
         Lambda := Lambda + 1;
      end loop;
      Tortoise := Initial;
      Hare := Initial;
      for Unused in 1 .. Lambda loop
         exit when Why /= Okay;
         Step (Hare);
      end loop;
      Mu := 0;
      while Why = Okay and then Tortoise /= Hare loop
         Step (Tortoise);
         if Why = Okay then
            Step (Hare);
         end if;
         Mu := Mu + 1;
      end loop;
      Result :=
        (if Why = Okay
         then (Why => Okay, Mu => Mu, Lambda => Lambda)
         else (Why => Why, others => 0));
   end Subtraction_Period;
end Ricemath_Cgt.Subtraction;
