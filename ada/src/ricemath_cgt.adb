package body Ricemath_Cgt
  with SPARK_Mode => On
is
   function Invalid (Name : String; Reason : String) return Error is
   begin
      return
        (Kind       => Invalid_Input,
         Name_Len   => Name'Length,
         Reason_Len => Reason'Length,
         Name       => Name,
         Reason     => Reason);
   end Invalid;

   function No_Value (Reason : String) return Error is
   begin
      return
        (Kind       => Ricemath_Cgt.No_Value,
         Name_Len   => 0,
         Reason_Len => Reason'Length,
         Name       => "",
         Reason     => Reason);
   end No_Value;

   function Identifier (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input         =>
            return "InvalidInput:" & E.Name;

         when Ricemath_Cgt.No_Value =>
            return "NoValue";
      end case;
   end Identifier;

   function Display (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input         =>
            return "invalid input " & E.Name & ": " & E.Reason;

         when Ricemath_Cgt.No_Value =>
            return "no value: " & E.Reason;
      end case;
   end Display;
end Ricemath_Cgt;
