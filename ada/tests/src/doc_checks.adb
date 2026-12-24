with Ada.Containers.Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Rounding_Example;

package body Doc_Checks is

   Doc_Path   : constant String := "docs/ada.md";
   Code_Path  : constant String := "ada/examples/rounding_example.adb";
   Alire_Path : constant String := "ada/alire.toml";
   Out_Path   : constant String := "target/ada/doc_example.txt";

   package Line_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   subtype Lines is Line_Vectors.Vector;

   procedure Check (Condition : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Condition, Message);
   end Check;

   function Image (Value : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (Value), Ada.Strings.Left));

   function Read (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Line (Item : Lines; Index : Positive) return String
   is (To_String (Item (Index)));

   function Starts (Text : String; Prefix : String) return Boolean
   is (Text'Length >= Prefix'Length
       and then Text (Text'First .. Text'First + Prefix'Length - 1) = Prefix);

   --  The first line at or after From that starts with Prefix, or 0.
   function Find
     (Item : Lines; Prefix : String; From : Positive := 1) return Natural is
   begin
      for I in From .. Natural (Item.Length) loop
         if Starts (Line (Item, I), Prefix) then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   --  Finds the first fence of Kind after From. Gives the line of the
   --  first and of the last line of its content (Last < First if empty).
   procedure Block
     (Item  : Lines;
      From  : Positive;
      Kind  : String;
      First : out Positive;
      Last  : out Natural)
   is
      Open : constant Natural := Find (Item, "```" & Kind, From);
   begin
      Check (Open > 0, Doc_Path & ": no " & Kind & " block");
      First := Open + 1;
      Last := Find (Item, "```", First) - 1;
      Check (Last >= First - 1, Doc_Path & ": block is not closed");
   end Block;

   procedure Compare
     (Doc    : Lines;
      Doc_At : Positive;
      Want   : Lines;
      Count  : Natural;
      Label  : String) is
   begin
      for I in 1 .. Count loop
         Check
           (I <= Natural (Want.Length)
            and then Line (Doc, Doc_At + I - 1) = Line (Want, I),
            Doc_Path
            & " line "
            & Image (Doc_At + I - 1)
            & ": "
            & Label
            & " differs: "
            & Line (Doc, Doc_At + I - 1));
      end loop;
      Check
        (Count = Natural (Want.Length),
         Doc_Path & ": " & Label & " has a different number of lines");
   end Compare;

   procedure Run_Example is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Directories.Create_Path ("target/ada");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Out_Path);
      Ada.Text_IO.Set_Output (File);
      Rounding_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);
   end Run_Example;

   procedure Check_Example is
      Doc                     : constant Lines := Read (Doc_Path);
      Start                   : constant Natural :=
        Find (Doc, "## Quick start");
      Code_First, Text_First  : Positive;
      Code_Last, Text_Last    : Natural;
   begin
      Check (Start > 0, Doc_Path & ": no Quick start section");
      Block (Doc, Start, "ada", Code_First, Code_Last);
      Block (Doc, Code_Last + 2, "text", Text_First, Text_Last);
      Compare
        (Doc, Code_First, Read (Code_Path),
         Code_Last - Code_First + 1, "code");
      Run_Example;
      Compare
        (Doc, Text_First, Read (Out_Path),
         Text_Last - Text_First + 1, "output");
   end Check_Example;

   type Name_List is array (Positive range <>) of access constant String;

   Round_Decimals_Name    : aliased constant String := "Round_Decimals";
   Round_Significant_Name : aliased constant String := "Round_Significant";
   Round_To_Multiple_Name : aliased constant String := "Round_To_Multiple";
   Divide_Rounded_Name    : aliased constant String := "Divide_Rounded";
   Write_Fixed_Name       : aliased constant String := "Write_Fixed";
   Write_Scientific_Name  : aliased constant String := "Write_Scientific";

   Functions : constant Name_List :=
     [Round_Decimals_Name'Access,
      Round_Significant_Name'Access,
      Round_To_Multiple_Name'Access,
      Divide_Rounded_Name'Access,
      Write_Fixed_Name'Access,
      Write_Scientific_Name'Access];

   Labels : constant Name_List :=
     [new String'("**In plain words:**"),
      new String'("**Call:**"),
      new String'("**Inputs:**"),
      new String'("**Result:**"),
      new String'("**Errors:**"),
      new String'("**Example:**"),
      new String'("**Method:**")];

   procedure Check_Section (Doc : Lines; Name : String) is
      Head : constant Natural := Find (Doc, "### " & Name);
      Stop : Natural;
   begin
      Check (Head > 0, Doc_Path & ": no section for " & Name);
      Stop := Find (Doc, "## ", Head + 1);
      if Find (Doc, "### ", Head + 1) in 1 .. Stop - 1 or else Stop = 0 then
         Stop := Find (Doc, "### ", Head + 1);
      end if;
      if Stop = 0 then
         Stop := Natural (Doc.Length) + 1;
      end if;
      for Label of Labels loop
         declare
            Found : constant Natural := Find (Doc, Label.all, Head);
         begin
            Check
              (Found in Head .. Stop - 1,
               Doc_Path & " line " & Image (Head) & ": " & Name
               & " has no " & Label.all);
         end;
      end loop;
   end Check_Section;

   procedure Check_Functions is
      Doc : constant Lines := Read (Doc_Path);
   begin
      for Name of Functions loop
         Check_Section (Doc, Name.all);
      end loop;
      Check
        (Find (Doc, "https://justanyone.com") > 0
         or else (for some I in 1 .. Natural (Doc.Length) =>
                    Ada.Strings.Fixed.Index
                      (Line (Doc, I), "https://justanyone.com") > 0),
         Doc_Path & ": no footer link");
      Check (Find (Doc, "<!-- user-page -->") > 0, Doc_Path & ": no marker");
   end Check_Functions;

   procedure Check_Alire is
      Item : constant Lines := Read (Alire_Path);
      Keys : constant Name_List :=
        [new String'("description = "),
         new String'("long-description = "),
         new String'("website = "),
         new String'("authors = [""Kevin J. Rice""]"),
         new String'
           ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         new String'("maintainers-logins = [""justanyone""]"),
         new String'("licenses = "),
         new String'("tags = ")];
   begin
      for Key of Keys loop
         Check (Find (Item, Key.all) > 0, Alire_Path & ": no " & Key.all);
      end loop;
      declare
         Text  : constant String := Line (Item, Find (Item, "description = "));
         Quote : constant Natural := Ada.Strings.Fixed.Index (Text, """");
      begin
         Check
           (Text'Last - Quote - 1 <= 72,
            Alire_Path & ": description has more than 72 characters");
      end;
      declare
         Text  : constant String := Line (Item, Find (Item, "tags = "));
         Run   : Natural := 0;
         InTag : Boolean := False;
      begin
         for C of Text loop
            if C = '"' then
               InTag := not InTag;
               Run := 0;
            elsif InTag then
               Run := Run + 1;
               Check (Run <= 15, Alire_Path & ": a tag has more than 15");
            end if;
         end loop;
      end;
   end Check_Alire;

end Doc_Checks;
