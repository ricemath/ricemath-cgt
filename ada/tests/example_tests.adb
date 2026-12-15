with Ada.Characters.Latin_1;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Cgt_Example;

package body Example_Tests is
   Page_Path    : constant String := "docs/ada.md";
   Example_Path : constant String := "ada/examples/cgt_example.adb";
   Alire_Path   : constant String := "ada/alire.toml";

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   --  The public functions of the Rust crate that the Ada port has,
   --  and the labels that each function section must have.
   Names : constant String :=
     " Nim_Product Nim_Square Nim_Power Nim_Inverse Nim_Sqrt Nim_Trace"
     & " Nim_Order Nim_Discrete_Log Nim_Is_Primitive Nim_Product_128"
     & " Nim_Square_128 Nim_Power_128 Nim_Inverse_128 Nim_Winning_Move"
     & " Misere_Nim_Is_P_Position Moore_Nim_Is_P_Position"
     & " Subtraction_Grundy Subtraction_Period Octal_Grundy Octal_Period"
     & " Birthday Simplest_Between Sign_Expansion From_Sign_Expansion"
     & " Canonical_Options Blue_Red_String_Value Green_Tree_Value"
     & " Green_Graph_Value Wythoff_Pair Is_Wythoff_P_Position"
     & " Wythoff_Winning_Move ";

   Labels : constant String :=
     "|**In plain words:**|**Ada call:**|**Inputs and units:**"
     & "|**It fails when:**|**Example:**|";

   function Read_Lines (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Split (Text : String) return Lines is
      Result : Lines;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (N'Image, Ada.Strings.Both));

   --  The fenced block after the line Marker; Start is its first line.
   procedure Block
     (Page : Lines; Marker : String; Result : out Lines; Start : out Positive)
   is
      I : Natural := 0;
   begin
      Start := 1;
      for K in Page.First_Index .. Page.Last_Index loop
         if Page (K) = Marker then
            I := K;
            exit;
         end if;
      end loop;
      Assert (I > 0, Page_Path & ": the marker " & Marker & " is missing");
      Assert
        (I < Page.Last_Index and then Page (I + 1)'Length >= 3
         and then Page (I + 1) (1 .. 3) = "```",
         Page_Path & " line " & Image (I) & ": no code block after marker");
      Start := I + 2;
      for K in Start .. Page.Last_Index loop
         exit when Page (K) = "```";
         Result.Append (Page (K));
      end loop;
   end Block;

   --  Fail with the page line of the first difference.
   procedure Compare
     (Label : String; Page_Block, Real : Lines; Start : Positive) is
   begin
      for K in 1 .. Natural'Max (Natural (Page_Block.Length), Natural (Real.Length))
      loop
         declare
            Want : constant String :=
              (if K <= Natural (Real.Length) then Real (K) else "<no line>");
            Have : constant String :=
              (if K <= Natural (Page_Block.Length)
               then Page_Block (K)
               else "<no line>");
         begin
            Assert
              (Want = Have,
               Page_Path & " line " & Image (Start + K - 1) & " (" & Label
               & "): the page has '" & Have & "', the example has '" & Want
               & "'");
         end;
      end loop;
   end Compare;

   procedure Test_Example_Matches_Page is
      Page   : constant Lines := Read_Lines (Page_Path);
      Code   : Lines;
      Output : Lines;
      Start  : Positive;
   begin
      Block (Page, "<!-- example-code -->", Code, Start);
      Compare ("code", Code, Read_Lines (Example_Path), Start);
      Block (Page, "<!-- example-output -->", Output, Start);
      Compare ("output", Output, Split (Cgt_Example.Report), Start);
   end Test_Example_Matches_Page;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   --  The section of Name has a heading, then each label of Labels.
   procedure Check_Section (Page : Lines; Name : String) is
      Head : Natural := 0;
      Last : Natural := Page.Last_Index;
      From : Positive := Labels'First + 1;
   begin
      for K in Page.First_Index .. Page.Last_Index loop
         if Starts (Page (K), "### " & Name & " (") then
            Head := K;
            exit;
         end if;
      end loop;
      Assert (Head > 0, Page_Path & ": no section for " & Name);
      for K in Head + 1 .. Page.Last_Index loop
         if Starts (Page (K), "#") then
            Last := K - 1;
            exit;
         end if;
      end loop;
      for I in Labels'First + 1 .. Labels'Last loop
         if Labels (I) = '|' then
            declare
               Label : constant String := Labels (From .. I - 1);
               Found : Boolean := False;
            begin
               for K in Head + 1 .. Last loop
                  Found := Found or else Starts (Page (K), Label);
               end loop;
               Assert
                 (Found,
                  Page_Path & " line " & Image (Head) & ": section " & Name
                  & " has no " & Label);
               From := I + 1;
            end;
         end if;
      end loop;
   end Check_Section;

   procedure Test_Every_Function_Documented is
      Page  : constant Lines := Read_Lines (Page_Path);
      First : Positive := Names'First + 1;
   begin
      for I in Names'First + 1 .. Names'Last loop
         if Names (I) = ' ' then
            Check_Section (Page, Names (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
   end Test_Every_Function_Documented;

   procedure Test_Alire_Fields is
      Toml : constant Lines := Read_Lines (Alire_Path);

      function Has (Prefix : String) return Boolean is
      begin
         for L of Toml loop
            if Starts (L, Prefix) then
               return True;
            end if;
         end loop;
         return False;
      end Has;

      function Value_Of (Key : String) return String is
      begin
         for L of Toml loop
            if Starts (L, Key & " = """) then
               return L (L'First + Key'Length + 4 .. L'Last - 1);
            end if;
         end loop;
         return "";
      end Value_Of;

      Link : constant String := "https://ricemath.com/cgt";
      Long : Boolean := False;
   begin
      Assert (Has ("description = """), Alire_Path & ": no description");
      Assert
        (Value_Of ("description")'Length in 1 .. 72,
         Alire_Path & ": the description is empty or above 72 characters");
      Assert (Has ("long-description = "), Alire_Path & ": no long-description");
      for L of Toml loop
         Long := Long or else Ada.Strings.Fixed.Index (L, Link) > 0;
      end loop;
      Assert (Long, Alire_Path & ": the long-description has no link");
      Assert (Has ("website = """ & Link), Alire_Path & ": website");
      Assert (Has ("authors = [""Kevin J. Rice""]"), Alire_Path & ": authors");
      Assert
        (Has ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         Alire_Path & ": maintainers");
      Assert
        (Has ("maintainers-logins = [""justanyone""]"),
         Alire_Path & ": maintainers-logins");
      Assert (Has ("licenses = "), Alire_Path & ": licenses");
      Assert (Has ("tags = ["), Alire_Path & ": tags");
   end Test_Alire_Fields;
end Example_Tests;
