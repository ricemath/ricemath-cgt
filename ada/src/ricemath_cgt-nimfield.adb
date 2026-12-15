package body Ricemath_Cgt.Nimfield
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_128;
   use type Nim.Reason;

   Max_Width : constant := 2589;

   type Prime_List is array (1 .. 7) of Nimber;
   Primes : constant Prime_List := [3, 5, 17, 257, 641, 65_537, 6_700_417];

   type Pair is record
      Item     : Nimber := 0;
      Exponent : Nimber := 0;
   end record;
   type Pair_Array is array (1 .. Max_Width) of Pair;

   Top : constant Nimber := Interfaces.Shift_Left (1, 63);
   Low_Mask : constant Nimber_128 := 16#FFFF_FFFF_FFFF_FFFF#;

   function Nim_Sqrt (A : Nimber) return Nimber is
      Root : Nimber := A;
   begin
      for Step in 1 .. 63 loop
         Root := Nim.Nim_Square (Root);
      end loop;
      return Root;
   end Nim_Sqrt;

   function Nim_Trace (A : Nimber) return Nimber is
      Term  : Nimber := A;
      Trace : Nimber := A;
   begin
      for Step in 2 .. 64 loop
         Term := Nim.Nim_Square (Term);
         Trace := Trace xor Term;
      end loop;
      return Trace;
   end Nim_Trace;

   --  True when the nim power a**e is 1.
   function Is_One (A, E : Nimber) return Boolean
   is (Nim.Nim_Power (A, E) = 1);

   function Nim_Order (A : Nimber) return Nim.Nimber_Result is
      Order : Nimber := Nimber'Last;
   begin
      if A = 0 then
         return (Why => Nim.Zero_Order);
      end if;
      for Prime of Primes loop
         while Order mod Prime = 0 and then Is_One (A, Order / Prime) loop
            Order := Order / Prime;
         end loop;
      end loop;
      return (Why => Nim.None, Value => Order);
   end Nim_Order;

   function Modular_Power (Base, Expo, Modulus : Nimber) return Nimber;

   --  Fermat inversion in the ordinary prime field, not nim arithmetic.
   function Modular_Power (Base, Expo, Modulus : Nimber) return Nimber is
      B : Nimber := Base;
      E : Nimber := Expo;
      V : Nimber := 1;
   begin
      while E > 0 loop
         if (E and 1) /= 0 then
            V := V * B mod Modulus;
         end if;
         B := B * B mod Modulus;
         E := Interfaces.Shift_Right (E, 1);
      end loop;
      return V;
   end Modular_Power;

   function Prime_Log (Base, A, Prime : Nimber) return Log_Result is
      Width  : Nimber := 0;
      Babies : Pair_Array;
      Value  : Nimber := 1;
      Giant  : Nimber := A;
      Step   : Nimber;
      Answer : Nimber;
   begin
      for W in 1 .. Nimber (Max_Width) loop
         if W * W >= Prime then
            Width := W;
            exit;
         end if;
      end loop;
      if Width = 0 then
         return (Found => False);
      end if;
      for J in 1 .. Natural (Width) loop
         Babies (J) := (Item => Value, Exponent => Nimber (J - 1));
         Value := Nim.Nim_Product (Value, Base);
      end loop;
      Step := Nim.Nim_Power (Base, Prime - Width mod Prime);
      for I in 0 .. Width - 1 loop
         for J in 1 .. Natural (Width) loop
            if Babies (J).Item = Giant then
               Answer := (I * Width + Babies (J).Exponent) mod Prime;
               return (Found => True, Value => Answer);
            end if;
         end loop;
         Giant := Nim.Nim_Product (Giant, Step);
      end loop;
      return (Found => False);
   end Prime_Log;

   function Nim_Discrete_Log (Base, A : Nimber) return Nim.Nimber_Result is
      Exponent : Nimber_128 := 0;
      Order    : Nimber;
   begin
      if Base = 0 then
         return (Why => Nim.Zero_Base);
      end if;
      if A = 0 then
         return (Why => Nim.Zero_Target);
      end if;
      Order := Nim_Order (Base).Value;
      for Prime of Primes loop
         if Order mod Prime = 0 then
            declare
               Cofactor : constant Nimber := Order / Prime;
               Small    : constant Nimber := Nim.Nim_Power (Base, Cofactor);
               Target   : constant Nimber := Nim.Nim_Power (A, Cofactor);
               Residue  : constant Log_Result :=
                 Prime_Log (Small, Target, Prime);
               Inverse  : Nimber;
               Term     : Nimber_128;
            begin
               if not Residue.Found then
                  return (Why => Nim.Outside_Subgroup);
               end if;
               Inverse := Modular_Power (Cofactor mod Prime, Prime - 2, Prime);
               Term := Nimber_128 (Residue.Value) * Nimber_128 (Cofactor);
               Term := Term * Nimber_128 (Inverse);
               Exponent := (Exponent + Term) mod Nimber_128 (Order);
            end;
         end if;
      end loop;
      if Exponent > Nimber_128 (Nimber'Last) then
         return (Why => Nim.Exceeds_U64);
      end if;
      if Nim.Nim_Power (Base, Nimber (Exponent)) /= A then
         return (Why => Nim.Outside_Subgroup);
      end if;
      return (Why => Nim.None, Value => Nimber (Exponent));
   end Nim_Discrete_Log;

   function Nim_Is_Primitive (A : Nimber) return Boolean is
      R : constant Nim.Nimber_Result := Nim_Order (A);
   begin
      return R.Why = Nim.None and then R.Value = Nimber'Last;
   end Nim_Is_Primitive;

   function Nim_Product_128 (A, B : Nimber_128) return Nimber_128 is
      A0  : constant Nimber := Nimber (A and Low_Mask);
      A1  : constant Nimber := Nimber (Interfaces.Shift_Right (A, 64));
      B0  : constant Nimber := Nimber (B and Low_Mask);
      B1  : constant Nimber := Nimber (Interfaces.Shift_Right (B, 64));
      Lo  : constant Nimber := Nim.Nim_Product (A0, B0);
      Hi  : constant Nimber := Nim.Nim_Product (A1, B1);
      Mid : constant Nimber := Nim.Nim_Product (A0 xor A1, B0 xor B1);
      Fix : constant Nimber := Nim.Nim_Product (Hi, Top);
      Low : constant Nimber_128 := Nimber_128 (Lo xor Fix);
   begin
      return Interfaces.Shift_Left (Nimber_128 (Mid xor Lo), 64) xor Low;
   end Nim_Product_128;

   function Nim_Square_128 (A : Nimber_128) return Nimber_128 is
      A0 : constant Nimber := Nimber (A and Low_Mask);
      A1 : constant Nimber := Nimber (Interfaces.Shift_Right (A, 64));
      Hi : constant Nimber := Nim.Nim_Square (A1);
      Fix : constant Nimber := Nim.Nim_Product (Hi, Top);
      Low : constant Nimber_128 := Nimber_128 (Nim.Nim_Square (A0) xor Fix);
   begin
      return Interfaces.Shift_Left (Nimber_128 (Hi), 64) xor Low;
   end Nim_Square_128;

   function Nim_Power_128 (A, E : Nimber_128) return Nimber_128 is
      Base   : Nimber_128 := A;
      Expo   : Nimber_128 := E;
      Result : Nimber_128 := 1;
   begin
      while Expo /= 0 loop
         if (Expo and 1) /= 0 then
            Result := Nim_Product_128 (Result, Base);
         end if;
         Base := Nim_Square_128 (Base);
         Expo := Interfaces.Shift_Right (Expo, 1);
      end loop;
      return Result;
   end Nim_Power_128;

   function Nim_Inverse_128 (A : Nimber_128) return Nimber_128_Result is
   begin
      if A = 0 then
         return (Why => Nim.Zero_Inverse);
      end if;
      return
        (Why   => Nim.None,
         Value => Nim_Power_128 (A, Nimber_128'Last - 1));
   end Nim_Inverse_128;
end Ricemath_Cgt.Nimfield;
