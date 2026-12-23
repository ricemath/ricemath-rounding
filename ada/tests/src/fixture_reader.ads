with Ada.Strings.Unbounded;

package Fixture_Reader is

   --  Reader of the tab separated tables of tests/fixtures/. Lines that
   --  start with '#' are comments. The first other line is the header. Each
   --  later line must have as many fields as the header. An error is a value.

   type Table is private;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Data : Ada.Strings.Unbounded.Unbounded_String;

         when False =>
            Message : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;

   function Read_Text (Content : String; Item : out Table) return Result;
   --  Reads a whole text. On error the message names the line number, as
   --  "fixture line 7: 3 fields, expected 5".

   function Read_File (Path : String; Item : out Table) return Result;
   --  The same for a file.

   function Row_Count (Item : Table) return Natural;
   function Column_Count (Item : Table) return Natural;

   function Column (Item : Table; Name : String) return Natural;
   --  The index (from 1) of a header name, or 0.

   function Field
     (Item : Table; Row : Positive; Col : Positive) return String;
   --  The field of a data row (an empty field gives an empty string).

private

   type Table is record
      Rows    : Ada.Strings.Unbounded.Unbounded_String;
      --  The data lines, each ended by LF.
      Header  : Ada.Strings.Unbounded.Unbounded_String;
      Count   : Natural := 0;
      Columns : Natural := 0;
      Starts  : Ada.Strings.Unbounded.Unbounded_String;
   end record;

end Fixture_Reader;
