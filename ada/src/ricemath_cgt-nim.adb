package body Ricemath_Cgt.Nim
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_64;

   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Zero_Inverse       =>
            return Invalid ("a", "the nimber 0 has no inverse");

         when Zero_Order         =>
            return Invalid ("a", "the nimber 0 has no multiplicative order");

         when Zero_Base          =>
            return Invalid ("base", "the logarithm base must be nonzero");

         when Zero_Target        =>
            return Invalid ("a", "the logarithm target must be nonzero");

         when Outside_Subgroup   =>
            return No_Value ("the target is outside the base subgroup");

         when Exceeds_U64 | None =>
            return No_Value ("the logarithm exceeds u64");
      end case;
   end To_Error;

   function Product (A, B : Nimber; Bits : Positive) return Nimber is
   begin
      goto L;
      <<L>> null;
      if Bits = 1 then
         return A and B;
      end if;
      declare
         H    : constant Natural := Bits / 2;
         Mask : constant Nimber := Interfaces.Shift_Left (1, H) - 1;
         A0   : constant Nimber := A and Mask;
         A1   : constant Nimber := Interfaces.Shift_Right (A, H);
         B0   : constant Nimber := B and Mask;
         B1   : constant Nimber := Interfaces.Shift_Right (B, H);
         Lo   : constant Nimber := Product (A0, B0, H);
         Hi   : constant Nimber := Product (A1, B1, H);
         Mid  : constant Nimber := Product (A0 xor A1, B0 xor B1, H);
      begin
         return
           Interfaces.Shift_Left (Mid xor Lo, H)
           xor Lo
           xor Product (Hi, Interfaces.Shift_Left (1, H - 1), H);
      end;
   end Product;

   function Nim_Product (A, B : Nimber) return Nimber
   is (Product (A, B, 64));

   function Nim_Square (A : Nimber) return Nimber
   is (Product (A, A, 64));

   function Nim_Power (A, E : Nimber) return Nimber is
      Base   : Nimber := A;
      Expo   : Nimber := E;
      Result : Nimber := 1;
   begin
      while Expo > 0 loop
         if (Expo and 1) = 1 then
            Result := Product (Result, Base, 64);
         end if;
         Base := Product (Base, Base, 64);
         Expo := Interfaces.Shift_Right (Expo, 1);
      end loop;
      return Result;
   end Nim_Power;

   function Nim_Inverse (A : Nimber) return Nimber_Result is
   begin
      if A = 0 then
         return (Why => Zero_Inverse);
      end if;
      return (Why => None, Value => Nim_Power (A, Nimber'Last - 1));
   end Nim_Inverse;
end Ricemath_Cgt.Nim;
