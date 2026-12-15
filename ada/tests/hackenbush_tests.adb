with AUnit.Assertions; use AUnit.Assertions;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;
with Ricemath_Cgt;            use Ricemath_Cgt;
with Ricemath_Cgt.Hackenbush; use Ricemath_Cgt.Hackenbush;

package body Hackenbush_Tests is
   use type Interfaces.Unsigned_64;

   function Image (N : Long_Long_Integer) return String;
   function Fail (Why : Reason) return Fixture_Reader.Result;
   function Blue_Red
     (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;
   function Green_Tree
     (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result;

   function Image (N : Long_Long_Integer) return String is
      Text : constant String := N'Image;
   begin
      return (if N < 0 then Text else Text (Text'First + 1 .. Text'Last));
   end Image;

   function Fail (Why : Reason) return Fixture_Reader.Result is
     (Fixture_Reader.Failure (To_Error (Why)));

   function Blue_Red
     (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is
      Text  : constant String := To_String (Args.First_Element);
      Count : constant Natural := (if Text = "empty" then 0 else Text'Length);
      Edges : Bool_Array (0 .. Count - 1);
   begin
      for I in Edges'Range loop
         Edges (I) := Text (Text'First + I) = 'B';
      end loop;
      declare
         R     : constant Dyadic_Result := Blue_Red_String_Value (Edges);
         Out_R : Fixture_Reader.Result;
      begin
         if R.Why /= None then
            return Fail (R.Why);
         end if;
         Out_R.Values.Append
           (if R.Value.Exp = 0
            then Image (R.Value.Num)
            else Image (R.Value.Num) & "/" & Image (2 ** R.Value.Exp));
         return Out_R;
      end;
   end Blue_Red;

   function Green_Tree
     (Args : Fixture_Reader.Field_Vectors.Vector)
      return Fixture_Reader.Result
   is
      Text  : constant String := To_String (Args.First_Element);
      Items : Parent_Array (0 .. 299);
      Count : Natural := 0;
      Start : Positive := Text'First;
   begin
      if Text /= "empty" then
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               Items (Count) :=
                 Interfaces.Unsigned_32'Value (Text (Start .. I - 1));
               Count := Count + 1;
               Start := I + 1;
            end if;
         end loop;
      end if;
      declare
         R     : constant Nimber_Result :=
           Green_Tree_Value (Items (0 .. Count - 1));
         Out_R : Fixture_Reader.Result;
      begin
         if R.Why /= None then
            return Fail (R.Why);
         end if;
         Out_R.Values.Append (Image (Long_Long_Integer (R.Value)));
         return Out_R;
      end;
   end Green_Tree;

   procedure Test_Replay (T : Fixture_Reader.Table) is
      Rep : Fixture_Reader.Report;
   begin
      Rep :=
        Fixture_Reader.Replay
          (T, "blue_red_string_value", Blue_Red'Unrestricted_Access);
      Assert (Rep.Rows > 10 and then Rep.Failures = 0, "blue_red replay");
      Assert (Rep.Error_Rows >= 2, "blue_red error rows");
      Rep :=
        Fixture_Reader.Replay
          (T, "green_tree_value", Green_Tree'Unrestricted_Access);
      Assert (Rep.Rows > 20 and then Rep.Failures = 0, "green_tree replay");
      Assert (Rep.Error_Rows >= 3, "green_tree error rows");
   end Test_Replay;

   procedure Test_Blue_Red is
      Reds : constant Bool_Array (1 .. 62) := [others => False];
      Long : constant Bool_Array := [True] & Reds;
      Over : constant Bool_Array := Long & [False];
      R    : Dyadic_Result := Blue_Red_String_Value ([True, False]);
   begin
      Assert (R.Why = None and then R.Value = (1, 1), "BR is 1/2");
      R := Blue_Red_String_Value ([1 .. 0 => True]);
      Assert (R.Why = None and then R.Value = Zero, "empty is 0");
      R := Blue_Red_String_Value (Long);
      Assert (R.Why = None and then R.Value = (1, 62), "exponent 62 fits");
      R := Blue_Red_String_Value (Over);
      Assert (R.Why = Overflow, "exponent 63 is No_Value");
      Assert (To_Error (Overflow).Kind = No_Value, "overflow kind");
   end Test_Blue_Red;

   procedure Test_Green_Tree_Errors is
      Many : constant Parent_Array (0 .. 256) := [others => 5];
      Wide : constant Parent_Array (0 .. 255) := [others => 0];
      Stalk : Parent_Array (0 .. 255);
   begin
      Assert (Green_Tree_Value ([0, 2]).Why = Bad_Parent, "self parent");
      Assert (Green_Tree_Value (Many).Why = Too_Many_Edges, "size first");
      Assert (Green_Tree_Value (Wide).Why = None, "256 edges fit");
      Assert
        (Green_Tree_Value (Wide).Why = None
         and then Green_Tree_Value (Wide).Value = 0,
         "star of 256");
      for I in Stalk'Range loop
         Stalk (I) := Interfaces.Unsigned_32 (I);
      end loop;
      Assert
        (Green_Tree_Value (Stalk).Why = None
         and then Green_Tree_Value (Stalk).Value = 256,
         "stalk of 256");
      Assert
        (Identifier (To_Error (Bad_Parent)) = "InvalidInput:parent",
         "error name parent");
      Assert
        (Identifier (To_Error (Bad_Edges)) = "InvalidInput:edges",
         "error name edges");
   end Test_Green_Tree_Errors;

   procedure Test_Green_Graph is
      Triangle : constant Edge_Array := [(0, 1), (1, 2), (2, 0)];
      Many     : constant Edge_Array (0 .. 256) := [others => (0, 1)];
      Empty    : constant Edge_Array (1 .. 0) := [];
   begin
      Assert (Green_Graph_Value (Empty).Value = 0, "empty");
      Assert (Green_Graph_Value ([(0, 1)]).Value = 1, "one edge");
      Assert (Green_Graph_Value ([(0, 1), (1, 2)]).Value = 2, "path");
      Assert (Green_Graph_Value (Triangle).Value = 1, "odd cycle is one edge");
      Assert
        (Green_Graph_Value ([(0, 1), (1, 0)]).Value = 0,
         "double edge is a cycle of two");
      Assert (Green_Graph_Value ([(0, 257)]).Why = Bad_Edges, "label 257");
      Assert (Green_Graph_Value (Many).Why = Bad_Edges, "257 edges");
      Assert (Green_Graph_Value ([(5, 6)]).Value = 0, "off the ground");
   end Test_Green_Graph;

   procedure Test_Ground_Low_Link is
      Count, Time, Low : Natural;
      Empty            : constant Edge_Array (1 .. 0) := [];
   begin
      Walk_Summary (Empty, Count, Time, Low);
      Assert (Count = 0 and then Time = 1 and then Low = 1, "empty");
      Walk_Summary ([(0, 1)], Count, Time, Low);
      Assert (Count = 1 and then Time = 1 and then Low = 1, "bridge");
      Walk_Summary ([(0, 1), (1, 2), (2, 0)], Count, Time, Low);
      Assert (Count = 0 and then Time = 1 and then Low = 1, "cycle");
   end Test_Ground_Low_Link;
end Hackenbush_Tests;
