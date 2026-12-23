with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Replay;
with Ricemath_Rounding.Float_Helpers;

package body Fixture_Checks is

   use Fixture_Reader;

   Path : constant String := "tests/fixtures/values.tsv";

   package Float_Ops is
     new Ricemath_Rounding.Float_Helpers (Float);
   package Long_Ops is
     new Ricemath_Rounding.Float_Helpers (Long_Float);
   package Float_Replay is new Replay (Float, Float_Ops);
   package Long_Replay is new Replay (Long_Float, Long_Ops);

   procedure Check (Condition : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Condition, Message);
   end Check;

   procedure Load (Item : out Table) is
      Status : Result;
   begin
      Read_File (Path, Item, Status);
      Check
        (Status.Ok,
         "read: "
         & (if Status.Ok then ""
            else Ada.Strings.Unbounded.To_String (Status.Message)));
   end Load;

   function Count (Item : Table; Name : String) return Natural is
      Total : Natural := 0;
   begin
      for Row in 1 .. Row_Count (Item) loop
         if Field (Item, Row, 1) = Name then
            Total := Total + 1;
         end if;
      end loop;
      return Total;
   end Count;

   procedure Check_Row_Counts is
      Item : Table;
   begin
      Load (Item);
      Check (Row_Count (Item) = 12_831, "total rows");
      Check (Column_Count (Item) = 5, "columns");
      Check (Column (Item, "value") = 4, "value column");
      Check (Column (Item, "nothing") = 0, "absent column");
      Check (Count (Item, "round_decimals") = 6650, "round_decimals");
      Check (Count (Item, "round_significant") = 2940, "round_significant");
      Check (Count (Item, "round_to_multiple") = 980, "round_to_multiple");
      Check (Count (Item, "divide_rounded") = 945, "divide_rounded");
      Check (Count (Item, "format_fixed") = 672, "format_fixed");
      Check (Count (Item, "format_scientific") = 644, "format_scientific");
      Check (Field (Item, 1, 3) = "", "empty error field");
      Check (Field (Item, 1, 4) = "0.0", "value field");
   end Check_Row_Counts;

   procedure Check_Bad_Rows is
      Tab    : constant Character := ASCII.HT;
      Item   : Table;
      Status : Result;
   begin
      Read_Text
        ("# note" & ASCII.LF & "a" & Tab & "b" & ASCII.LF
         & "1" & Tab & "2" & ASCII.LF & "3" & ASCII.LF,
         Item, Status);
      Check (not Status.Ok, "short row is an error");
      Check
        (Ada.Strings.Unbounded.To_String (Status.Message)
         = "fixture line 4: 1 fields, expected 2",
         "the message names the line");
      Read_Text ("", Item, Status);
      Check (not Status.Ok, "empty text has no header");
      Read_Text
        ("a" & Tab & "b" & ASCII.CR & ASCII.LF & "1" & Tab & Tab,
         Item, Status);
      Check (not Status.Ok, "long row without final newline");
      Read_File ("tests/fixtures/none.tsv", Item, Status);
      Check (not Status.Ok, "missing file");
   end Check_Bad_Rows;

   generic
      type Real is digits <>;
      with package Ops is new Ricemath_Rounding.Float_Helpers (Real);
   procedure Check_Ops (Name : String);

   procedure Check_Ops (Name : String) is
      Inf  : constant Real := Ops.Parse ("inf").Value;
      Nan  : constant Real := Ops.Parse ("-NaN").Value;
      Zero : constant Real := 0.0;
      Neg0 : constant Real := Ops.Negate (Zero);
   begin
      Check (Ops.Parse ("1.5").Valid and then Ops.Parse ("1.5").Value = 1.5,
             Name & " parse");
      Check (Ops.Parse ("1e3").Valid and then Ops.Parse ("1e3").Value = 1000.0,
             Name & " parse exponent");
      Check (not Ops.Parse ("").Valid, Name & " empty text");
      Check (not Ops.Parse ("abc").Valid, Name & " bad text");
      Check (not Ops.Parse (" 1").Valid, Name & " blank");
      Check (Ops.Parse ("1e999").Valid
             and then not Ops.Is_Finite (Ops.Parse ("1e999").Value),
             Name & " too large");
      Check (Ops.Parse ("-1e999").Value < 0.0, Name & " too large, negative");
      Check (not Ops.Is_Finite (Inf) and then Inf > 0.0, Name & " inf");
      Check (not Ops.Is_Finite (Nan) and then Nan /= Nan, Name & " nan");
      Check (Ops.Is_Finite (1.0) and then Ops.Is_Finite (Zero),
             Name & " finite");
      Check (Ops.Is_Negative (Neg0) and then not Ops.Is_Negative (Zero),
             Name & " sign of zero");
      Check (Ops.Is_Negative (-2.0) and then not Ops.Is_Negative (2.0),
             Name & " sign");
      Check (Ops.Absolute (-2.5) = 2.5 and then Ops.Absolute (2.5) = 2.5,
             Name & " abs");
      Check (not Ops.Is_Negative (Ops.Absolute (Neg0)), Name & " abs -0");
      Check (Ops.Absolute (Ops.Negate (Inf)) = Inf, Name & " abs -inf");
      Check (Ops.Negate (3.0) = -3.0, Name & " negate");
      Check (1.0 + Ops.Epsilon > 1.0 and then 1.0 + Ops.Epsilon / 2.0 = 1.0,
             Name & " epsilon is the step at 1");
   end Check_Ops;

   procedure Check_Float is new Check_Ops (Float, Float_Ops);
   procedure Check_Long is new Check_Ops (Long_Float, Long_Ops);

   procedure Check_Helpers is
   begin
      Check_Float ("Float");
      Check_Long ("Long_Float");
   end Check_Helpers;

   procedure Check_Replay is
      Item   : Table;
      Parsed : Long_Ops.Parsed;
      Count  : Natural := 0;
   begin
      Load (Item);
      for Row in 1 .. Row_Count (Item) loop
         declare
            Text : constant String := Field (Item, Row, 4);
         begin
            if Text'Length > 0 then
               Parsed := Long_Ops.Parse (Text);
               Check (Parsed.Valid, "value parses: " & Text);
               Check
                 (Long_Replay.Compare (Parsed.Value, Text).Same,
                  "long replay: " & Text);
               Check
                 (Float_Replay.Compare
                    (Float_Ops.Parse (Text).Value, Text).Same,
                  "float replay: " & Text);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Check (Count > 0, "some value rows");
      Check (not Long_Replay.Compare (1.0, "2.0").Same, "different");
      Check (Long_Replay.Compare (1.0, "1.0000001", 1.0e-6).Same,
             "inside tolerance");
      Check (not Long_Replay.Compare (0.0, "-0.0").Same, "zero sign");
      Check (not Long_Replay.Compare (1.0, "x").Same, "bad fixture text");
   end Check_Replay;

end Fixture_Checks;
