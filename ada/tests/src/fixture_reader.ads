with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   --  Reader of the tab separated tables of tests/fixtures/. Lines that
   --  start with '#' are comments. The first other line is the header. Each
   --  later line must have as many fields as the header. An error is a value.

   type Table is private;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Message : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;

   procedure Read_Text
     (Content : String; Item : out Table; Status : out Result);
   --  Reads a whole text. On error the message names the line number, as
   --  "fixture line 7: 3 fields, expected 5".

   procedure Read_File
     (Path : String; Item : out Table; Status : out Result);
   --  The same for a file.

   function Row_Count (Item : Table) return Natural;

   function Column_Count (Item : Table) return Natural;

   function Column (Item : Table; Name : String) return Natural;
   --  The index (from 1) of a header name, or 0.

   function Field
     (Item : Table; Row : Positive; Col : Positive) return String;
   --  The field of a data row (an empty field gives an empty string).

private

   package Line_Vectors is new
     Ada.Containers.Vectors
       (Index_Type   => Positive,
        Element_Type => Ada.Strings.Unbounded.Unbounded_String,
        "="          => Ada.Strings.Unbounded."=");

   type Table is record
      Lines   : Line_Vectors.Vector;
      --  The data lines, without the header.
      Header  : Ada.Strings.Unbounded.Unbounded_String;
      Columns : Natural := 0;
   end record;

end Fixture_Reader;
