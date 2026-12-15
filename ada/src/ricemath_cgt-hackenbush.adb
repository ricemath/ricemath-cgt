with Interfaces; use Interfaces;

--  The body has no proof: it walks arrays with wide sums.
package body Ricemath_Cgt.Hackenbush
  with SPARK_Mode => Off
is
   Vertices : constant := Max_Edges + 1;

   Too_Many_Text  : constant String :=
     "a green Hackenbush tree has at most 256 edges";
   Bad_Index_Text : constant String :=
     "a parent index is at or above its vertex";
   Bad_Edges_Text : constant String :=
     "at most 256 edges with vertex labels at most 256";
   Overflow_Text  : constant String :=
     "the result or an intermediate value does not fit its type";

   function To_Error (Why : Reason) return Error is
   begin
      case Why is
         when Too_Many_Edges =>
            return Invalid ("parent", Too_Many_Text);

         when Bad_Parent =>
            return Invalid ("parent", Bad_Index_Text);

         when Bad_Edges =>
            return Invalid ("edges", Bad_Edges_Text);

         when others =>
            return No_Value (Overflow_Text);
      end case;
   end To_Error;

   function Edge_Sign (Blue_Edge : Boolean) return Long_Long_Integer;
   function Try_Add (A, B : Dyadic) return Dyadic_Result;
   function Check_Parents (Parent : Parent_Array) return Reason;

   --  +1 for a blue edge and -1 for a red edge.
   function Edge_Sign (Blue_Edge : Boolean) return Long_Long_Integer is
     (if Blue_Edge then 1 else -1);

   --  Dyadic sum, exact. Overflow when the numerator leaves 64 bits.
   function Try_Add (A, B : Dyadic) return Dyadic_Result is
      subtype Wide is Long_Long_Long_Integer;
      E   : constant Natural := Natural'Max (A.Exp, B.Exp);
      Sum : Wide :=
        Wide (A.Num) * 2 ** (E - A.Exp) + Wide (B.Num) * 2 ** (E - B.Exp);
      Exp : Natural := E;
   begin
      while Exp > 0 and then Sum mod 2 = 0 loop
         Sum := Sum / 2;
         Exp := Exp - 1;
      end loop;
      if Sum < Wide (Long_Long_Integer'First)
        or else Sum > Wide (Long_Long_Integer'Last)
      then
         return (Why => Overflow);
      end if;
      return (Why => None, Value => (Num => Long_Long_Integer (Sum),
                                     Exp => Exp));
   end Try_Add;

   function Blue_Red_String_Value (Blue : Bool_Array) return Dyadic_Result is
      First : constant Natural := Blue'First;
      Run   : Natural := 1;
      Value : Dyadic;
   begin
      if Blue'Length = 0 then
         return (Why => None, Value => Zero);
      end if;
      while Run < Blue'Length and then Blue (First + Run) = Blue (First) loop
         Run := Run + 1;
      end loop;
      Value := (Num => Edge_Sign (Blue (First)) * Long_Long_Integer (Run),
                Exp => 0);
      for I in Run .. Blue'Length - 1 loop
         declare
            Exp  : constant Natural := I + 1 - Run;
            Term : Dyadic;
            Sum  : Dyadic_Result;
         begin
            --  Above 62 the term does not fit: No_Value, as in Rust.
            if Exp > Max_Exp then
               return (Why => Overflow);
            end if;
            Term := (Num => Edge_Sign (Blue (First + I)), Exp => Exp);
            Sum := Try_Add (Value, Term);
            if Sum.Why /= None then
               return Sum;
            end if;
            Value := Sum.Value;
         end;
      end loop;
      return (Why => None, Value => Value);
   end Blue_Red_String_Value;

   --  Rejects a parent list that is not a tree of at most 256 edges.
   function Check_Parents (Parent : Parent_Array) return Reason is
   begin
      if Parent'Length > Max_Edges then
         return Too_Many_Edges;
      end if;
      for K in 0 .. Parent'Length - 1 loop
         if Parent (Parent'First + K) >= Unsigned_32 (K + 1) then
            return Bad_Parent;
         end if;
      end loop;
      return None;
   end Check_Parents;

   function Green_Tree_Value (Parent : Parent_Array) return Nimber_Result is
      Val : array (0 .. Vertices - 1) of Unsigned_64 := [others => 0];
      Bad : constant Reason := Check_Parents (Parent);
   begin
      if Bad = Too_Many_Edges then
         return (Why => Too_Many_Edges);
      elsif Bad = Bad_Parent then
         return (Why => Bad_Parent);
      end if;
      for Vertex in reverse 1 .. Parent'Length loop
         if Val (Vertex) = Unsigned_64'Last then
            return (Why => Overflow);
         end if;
         declare
            P : constant Natural :=
              Natural (Parent (Parent'First + Vertex - 1));
         begin
            --  Colon step: ordinary successor, then nim-sum into the parent.
            Val (P) := Val (P) xor (Val (Vertex) + 1);
         end;
      end loop;
      return (Why => None, Value => Val (0));
   end Green_Tree_Value;

   type Graph_Vertex is record
      Time     : Natural := 0;
      Low      : Natural := 0;
      Parent   : Natural := 0;
      Incoming : Natural := 0;
      Next     : Natural := 0;
   end record;
   type Node_Array is array (0 .. Vertices - 1) of Graph_Vertex;
   type Bridge_Array is array (0 .. Max_Edges) of Boolean;
   type Pair is record
      U : Natural;
      V : Natural;
   end record;
   type Pair_Array is array (0 .. Max_Edges - 1) of Pair;

   type Class_Array is array (0 .. Vertices - 1) of Natural;

   procedure Next_Edge
     (Edges   : Pair_Array;
      Count   : Natural;
      Current : Natural;
      Node    : Graph_Vertex;
      Found   : out Boolean;
      Edge_No : out Natural;
      Other   : out Natural);
   procedure Graph_Bridges
     (Edges   : Pair_Array;
      Count   : Natural;
      Nodes   : out Node_Array;
      Bridges : out Bridge_Array);
   function Graph_Class
     (Classes : Class_Array; Start : Natural) return Natural;
   function Convert
     (Edges : Edge_Array; Pairs : out Pair_Array) return Boolean;

   --  The first edge from Current at an index of Node.Next or more, not the
   --  incoming one. Other is the far end; Found is False when none is left.
   procedure Next_Edge
     (Edges   : Pair_Array;
      Count   : Natural;
      Current : Natural;
      Node    : Graph_Vertex;
      Found   : out Boolean;
      Edge_No : out Natural;
      Other   : out Natural) is
   begin
      Found := False;
      Edge_No := 0;
      Other := 0;
      for I in Node.Next .. Count - 1 loop
         if I /= Node.Incoming then
            if Edges (I).U = Current then
               Found := True;
               Other := Edges (I).V;
            elsif Edges (I).V = Current then
               Found := True;
               Other := Edges (I).U;
            end if;
            if Found then
               Edge_No := I;
               return;
            end if;
         end if;
      end loop;
   end Next_Edge;

   --  Depth-first walk from the ground; marks the bridge of each tree edge.
   procedure Graph_Bridges
     (Edges   : Pair_Array;
      Count   : Natural;
      Nodes   : out Node_Array;
      Bridges : out Bridge_Array)
   is
      Current : Natural := 0;
      Clock   : Natural := 1;
   begin
      Nodes := [others => (others => 0)];
      Bridges := [others => False];
      Nodes (0) := (Time => 1, Low => 1, Incoming => Max_Edges, others => 0);
      loop
         declare
            Node           : constant Graph_Vertex := Nodes (Current);
            Found          : Boolean;
            Edge_No, Other : Natural;
         begin
            Next_Edge (Edges, Count, Current, Node, Found, Edge_No, Other);
            if Found then
               Nodes (Current).Next := Edge_No + 1;
               if Nodes (Other).Time = 0 then
                  Clock := Clock + 1;
                  Nodes (Other) :=
                    (Time     => Clock,
                     Low      => Clock,
                     Parent   => Current,
                     Incoming => Edge_No,
                     Next     => 0);
                  Current := Other;
               else
                  Nodes (Current).Low :=
                    Natural'Min (Node.Low, Nodes (Other).Time);
               end if;
            else
               exit when Current = 0;
               Bridges (Node.Incoming) := Node.Low > Nodes (Node.Parent).Time;
               Nodes (Node.Parent).Low :=
                 Natural'Min (Nodes (Node.Parent).Low, Node.Low);
               Current := Node.Parent;
            end if;
         end;
      end loop;
   end Graph_Bridges;

   function Graph_Class
     (Classes : Class_Array; Start : Natural) return Natural
   is
      Vertex : Natural := Start;
   begin
      while Classes (Vertex) /= Vertex loop
         Vertex := Classes (Vertex);
      end loop;
      return Vertex;
   end Graph_Class;

   --  Copies the edges to Pairs. False if too many or a label above 256.
   function Convert
     (Edges : Edge_Array; Pairs : out Pair_Array) return Boolean is
   begin
      Pairs := [others => (0, 0)];
      if Edges'Length > Max_Edges then
         return False;
      end if;
      for K in 0 .. Edges'Length - 1 loop
         declare
            E : constant Edge := Edges (Edges'First + K);
         begin
            if E.U > 256 or else E.V > 256 then
               return False;
            end if;
            Pairs (K) := (Natural (E.U), Natural (E.V));
         end;
      end loop;
      return True;
   end Convert;

   function Green_Graph_Value (Edges : Edge_Array) return Nimber_Result is
      Pairs   : Pair_Array;
      Count   : constant Natural := Edges'Length;
      Nodes   : Node_Array;
      Bridges : Bridge_Array;
      Classes : Class_Array;
      Values  : array (0 .. Vertices - 1) of Unsigned_64 := [others => 0];
   begin
      if not Convert (Edges, Pairs) then
         return (Why => Bad_Edges);
      end if;
      Graph_Bridges (Pairs, Count, Nodes, Bridges);
      for I in Classes'Range loop
         Classes (I) := I;
      end loop;
      for K in 0 .. Count - 1 loop
         if not Bridges (K) and then Nodes (Pairs (K).U).Time /= 0 then
            Classes (Graph_Class (Classes, Pairs (K).U)) :=
              Graph_Class (Classes, Pairs (K).V);
         end if;
      end loop;
      for K in 0 .. Count - 1 loop
         if not Bridges (K) and then Nodes (Pairs (K).U).Time /= 0 then
            declare
               C : constant Natural := Graph_Class (Classes, Pairs (K).U);
            begin
               Values (C) := Values (C) xor 1;
            end;
         end if;
      end loop;
      --  Reverse discovery order evaluates every bridge child before its
      --  parent.
      for Time in reverse 2 .. Vertices loop
         for Vertex in Nodes'Range loop
            if Nodes (Vertex).Time = Time then
               if Bridges (Nodes (Vertex).Incoming) then
                  declare
                     Child  : constant Natural :=
                       Graph_Class (Classes, Vertex);
                     Parent : constant Natural :=
                       Graph_Class (Classes, Nodes (Vertex).Parent);
                  begin
                     if Values (Child) = Unsigned_64'Last then
                        return (Why => Overflow);
                     end if;
                     Values (Parent) :=
                       Values (Parent) xor (Values (Child) + 1);
                  end;
               end if;
               exit;
            end if;
         end loop;
      end loop;
      return (Why => None, Value => Values (Graph_Class (Classes, 0)));
   end Green_Graph_Value;

   procedure Walk_Summary
     (Edges        : Edge_Array;
      Bridge_Count : out Natural;
      Ground_Time  : out Natural;
      Ground_Low   : out Natural)
   is
      Pairs   : Pair_Array;
      Nodes   : Node_Array;
      Bridges : Bridge_Array;
      Ok      : constant Boolean := Convert (Edges, Pairs);
   begin
      Bridge_Count := 0;
      Graph_Bridges (Pairs, (if Ok then Edges'Length else 0), Nodes, Bridges);
      for B of Bridges loop
         if B then
            Bridge_Count := Bridge_Count + 1;
         end if;
      end loop;
      Ground_Time := Nodes (0).Time;
      Ground_Low := Nodes (0).Low;
   end Walk_Summary;
end Ricemath_Cgt.Hackenbush;
