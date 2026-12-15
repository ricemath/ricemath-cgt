--  Example_Tests: docs/ada.md against the example code and the library.
--  Paths are relative to the root of the clone, like the fixture paths.

package Example_Tests is
   --  The code block and the output block of the page equal the example.
   --  A difference names the line of the page.
   procedure Test_Example_Matches_Page;

   --  Each public Ada function has a section with call, units, errors and
   --  an example.
   procedure Test_Every_Function_Documented;

   --  The text of ada/alire.toml has each field of the Alire index.
   procedure Test_Alire_Fields;
end Example_Tests;
