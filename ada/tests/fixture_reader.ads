--  Fixture_Reader: reads the .tsv files of tests/fixtures/ and replays one function.
--  Rules as in tests/common/mod.rs: lines with # are comments, the first other line holds
--  the column names, every row has as many fields as the columns, empty fields are kept
--  and every comparison is exact text equality.

with Ricemath_Cgt;
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;

package Fixture_Reader is
   --  Raised for a bad file. The message names the line.
   Fixture_Error : exception;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   type Row is record
      Fields : Field_Vectors.Vector;
   end record;

   package Row_Vectors is new Ada.Containers.Vectors (Positive, Row);

   type Table is record
      Name    : Unbounded_String;
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Parse the text of a fixture file. Name is used in error messages.
   function Parse (Name : String; Text : String) return Table;

   --  Read a file.
   function Read (Path : String) return Table;

   --  The index of a column (1 .. n); raises Fixture_Error when absent.
   function Col (T : Table; Column : String) return Positive;

   --  The text of a field of a row.
   function Field (R : Row; Index : Positive) return String;

   --  The fields of an argument or output field: "-" is none, else split at ';'.
   function Split (Value : String) return Field_Vectors.Vector;

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   --  A function under test: gets the argument fields, gives the output fields.
   --  Error is set to the error kind text (as in column "error") when it fails.
   type Result is record
      Values : String_Vectors.Vector;
      Error  : Unbounded_String;
   end record;

   --  Adapt a library error without copying its identifier into each test.
   function Failure (E : Ricemath_Cgt.Error) return Result;

   type Function_Under_Test is
     access function (Args : Field_Vectors.Vector) return Result;

   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      X_Rows     : Natural := 0;
      Failures   : Natural := 0;
   end record;

   --  Run F on the rows of Function_Name. All outputs use exact text equality.
   --  Failure texts are written to Standard_Error.
   function Replay
     (T : Table; Function_Name : String; F : Function_Under_Test) return Report;
end Fixture_Reader;
