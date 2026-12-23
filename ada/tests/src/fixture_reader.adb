with Ada.Direct_IO;
with Ada.IO_Exceptions;
with Ricemath_Rounding;

package body Fixture_Reader is

   use Ada.Strings.Unbounded;

   Tab : constant Character := Character'Val (9);

   function Count_Fields (Line : String) return Positive is
      Total : Positive := 1;
   begin
      for C of Line loop
         if C = Tab then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count_Fields;

   function Failure (Number : Positive; Text : String) return Result
   is (Ok      => False,
       Message =>
         To_Unbounded_String
           ("fixture line "
            & Ricemath_Rounding.Image (Number)
            & ": "
            & Text));

   procedure Add_Line
     (Item   : in out Table;
      Line   : String;
      Number : Positive;
      Status : in out Result) is
   begin
      if Line'Length > 0 and then Line (Line'First) = '#' then
         return;
      elsif Item.Columns = 0 then
         Item.Header := To_Unbounded_String (Line);
         Item.Columns := Count_Fields (Line);
      elsif Count_Fields (Line) /= Item.Columns then
         Status :=
           Failure
             (Number,
              Ricemath_Rounding.Image (Count_Fields (Line))
              & " fields, expected "
              & Ricemath_Rounding.Image (Item.Columns));
      else
         Item.Lines.Append (To_Unbounded_String (Line));
      end if;
   end Add_Line;

   procedure Read_Text
     (Content : String; Item : out Table; Status : out Result)
   is
      Start  : Positive := Content'First;
      Number : Positive := 1;
   begin
      Item := (others => <>);
      Status := (Ok => True);
      for Index in Content'Range loop
         if Content (Index) = ASCII.LF then
            declare
               Stop : Natural := Index - 1;
            begin
               if Stop >= Start and then Content (Stop) = ASCII.CR then
                  Stop := Stop - 1;
               end if;
               Add_Line (Item, Content (Start .. Stop), Number, Status);
            end;
            exit when not Status.Ok;
            Start := Index + 1;
            Number := Number + 1;
         end if;
      end loop;
      if Status.Ok and then Start <= Content'Last then
         Add_Line (Item, Content (Start .. Content'Last), Number, Status);
      end if;
      if Status.Ok and then Item.Columns = 0 then
         Status := (Ok => False, Message => To_Unbounded_String
                    ("fixture has no header"));
      end if;
   end Read_Text;

   procedure Read_File
     (Path : String; Item : out Table; Status : out Result)
   is
      package Char_IO is new Ada.Direct_IO (Character);
      File : Char_IO.File_Type;
   begin
      Char_IO.Open (File, Char_IO.In_File, Path);
      declare
         Size : constant Natural := Natural (Char_IO.Size (File));
         Data : String (1 .. Size);
      begin
         for I in Data'Range loop
            Char_IO.Read (File, Data (I));
         end loop;
         Char_IO.Close (File);
         Read_Text (Data, Item, Status);
      end;
   exception
      when Ada.IO_Exceptions.Name_Error | Ada.IO_Exceptions.Use_Error =>
         Item := (others => <>);
         Status :=
           (Ok => False,
            Message => To_Unbounded_String ("read fixture: " & Path));
   end Read_File;

   function Row_Count (Item : Table) return Natural
   is (Natural (Item.Lines.Length));

   function Column_Count (Item : Table) return Natural
   is (Item.Columns);

   function Split (Line : String; Col : Positive) return String is
      First : Positive := Line'First;
      Index : Positive := 1;
   begin
      for Pos in Line'Range loop
         if Line (Pos) = Tab then
            if Index = Col then
               return Line (First .. Pos - 1);
            end if;
            Index := Index + 1;
            First := Pos + 1;
         end if;
      end loop;
      return (if Index = Col then Line (First .. Line'Last) else "");
   end Split;

   function Column (Item : Table; Name : String) return Natural is
      Header : constant String := To_String (Item.Header);
   begin
      for Col in 1 .. Item.Columns loop
         if Split (Header, Col) = Name then
            return Col;
         end if;
      end loop;
      return 0;
   end Column;

   function Field
     (Item : Table; Row : Positive; Col : Positive) return String
   is (Split (To_String (Item.Lines (Row)), Col));

end Fixture_Reader;
