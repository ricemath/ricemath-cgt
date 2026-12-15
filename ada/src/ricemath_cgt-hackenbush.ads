--  Hackenbush: Blue-Red strings, Green trees and Green graphs.
--  Source of truth: src/hackenbush.rs of the Rust crate.

with Interfaces;

package Ricemath_Cgt.Hackenbush
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_32;

   --  Largest number of edges of a Green Hackenbush tree or graph.
   Max_Edges : constant := 256;

   type Bool_Array is array (Natural range <>) of Boolean;
   type Parent_Array is array (Natural range <>) of Interfaces.Unsigned_32;

   type Edge is record
      U : Interfaces.Unsigned_32;
      V : Interfaces.Unsigned_32;
   end record;
   type Edge_Array is array (Natural range <>) of Edge;

   --  Why a call fails. None means that it did not fail.
   type Failure_Kind
     (None, Overflow, Too_Many_Edges, Bad_Parent, Bad_Edges)
   is null record;

   type Reason is (None, Overflow, Too_Many_Edges, Bad_Parent, Bad_Edges);

   --  The library error of a reason (Rust texts); Pre: Why /= None.
   function To_Error (Why : Reason) return Error
   with Pre => Why /= None, Post => To_Error'Result.Name_Len <= Max_Text;

   type Dyadic_Result (Why : Reason := None) is record
      case Why is
         when None =>
            Value : Dyadic;
         when others =>
            null;
      end case;
   end record;

   type Nimber_Result (Why : Reason := None) is record
      case Why is
         when None =>
            Value : Interfaces.Unsigned_64;
         when others =>
            null;
      end case;
   end record;

   --  Value of a Blue-Red string, by Berlekamp's rule.
   --  Formula: s*r + sum_{i >= r} s_i / 2**(i + 1 - r), with r the length of
   --  the first colour run, s and s_i = +1 (blue) or -1 (red), i from 0.
   --  Units: a dyadic game value. Blue (I) is True for blue; index
   --  Blue'First is the edge at the ground. Empty string: 0.
   --  Errors: Overflow (No_Value) if a term or sum does not fit Dyadic.
   function Blue_Red_String_Value (Blue : Bool_Array) return Dyadic_Result;

   --  Nimber of a rooted Green tree, by the colon principle.
   --  Formula: v(vertex) = XOR over children c of (v(c) + 1), evaluated from
   --  the last vertex down. Parent (Parent'First + k - 1) is below vertex k;
   --  vertex 0 is the ground. Units: a nimber. Empty tree: 0.
   --  Errors: Too_Many_Edges (InvalidInput parent) for more than 256 edges;
   --  Bad_Parent (InvalidInput parent) for a parent at or above its vertex,
   --  checked in that order; Overflow (No_Value).
   function Green_Tree_Value (Parent : Parent_Array) return Nimber_Result
   with Pre => Parent'Length <= Max_Edges + 1;

   --  Nimber of a Green graph: cycles reduce to one edge for each class,
   --  bridges follow the colon principle. Edges of the vertices 0 (ground)
   --  to 256. Formula: value of the ground class, each bridge child
   --  contributing (value + 1) XOR to its parent class.
   --  Units: a nimber. Errors: Bad_Edges (InvalidInput edges) for more than
   --  256 edges or a label above 256; Overflow (No_Value).
   function Green_Graph_Value (Edges : Edge_Array) return Nimber_Result
   with Pre => Edges'Length <= Max_Edges + 1;

   --  The first vertex data of the bridge walk, exposed for the tests.
   --  Ground low link and time start at one.
   function Ground_Low_Link
     (Edges : Edge_Array; Bridges : out Natural) return Natural
   with Pre => Edges'Length <= Max_Edges and then Edges'First = 0;
end Ricemath_Cgt.Hackenbush;
