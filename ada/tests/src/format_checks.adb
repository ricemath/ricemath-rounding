with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Float_Helpers;
with Ricemath_Rounding.Format;
with Ricemath_Rounding.Multiple;

package body Format_Checks is

   use Ricemath_Rounding;
   use type Interfaces.Integer_64;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   Path : constant String := "tests/fixtures/values.tsv";

   subtype Whole is Interfaces.Integer_64;
   subtype Count32 is Interfaces.Unsigned_32;

   type Count_List is array (Positive range <>) of Count32;

   Modes : constant array (Positive range <>) of Mode :=
     [Half_Even, Half_Up, Half_Down, Up, Down, Ceiling, Floor];

   package Float_Ops is new Float_Helpers (Float);
   package Long_Ops is new Float_Helpers (Long_Float);
   package Float_Places is new Decimals (Float, Float_Ops);
   package Long_Places is new Decimals (Long_Float, Long_Ops);
   package Float_Text is new Format (Float, Float_Ops, Float_Places);
   package Long_Text is new Format (Long_Float, Long_Ops, Long_Places);
   package Float_Mult is new Multiple (Float, Float_Ops, Float_Places);
   package Long_Mult is new Multiple (Long_Float, Long_Ops, Long_Places);
   package Float_Replay is new Replay (Float, Float_Ops);
   package Long_Replay is new Replay (Long_Float, Long_Ops);

   procedure Check (Condition : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Condition, Message);
   end Check;

   --  The Nth part of a text with ';' between the parts.
   function Part (Text : String; Number : Positive) return String is
      Start : Positive := Text'First;
      Count : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = ';' then
            if Count = Number then
               return Text (Start .. I - 1);
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Count = Number then Text (Start .. Text'Last) else "");
   end Part;

   function To_Mode (Name : String) return Mode
   is (if Name = "half_even" then Half_Even
       elsif Name = "half_up" then Half_Up
       elsif Name = "half_down" then Half_Down
       elsif Name = "up" then Up
       elsif Name = "down" then Down
       elsif Name = "ceiling" then Ceiling
       elsif Name = "floor" then Floor
       else raise Program_Error with "mode " & Name);

   function To_Reading (Name : String) return Reading
   is (if Name = "exact" then Exact
       elsif Name = "shortest" then Shortest
       else raise Program_Error with "reading " & Name);

   function Ends_With (Text, Tail : String) return Boolean
   is (Text'Length >= Tail'Length
       and then Text (Text'Last - Tail'Length + 1 .. Text'Last) = Tail);

   procedure Load (Item : out Fixture_Reader.Table) is
      Status : Fixture_Reader.Result;
   begin
      Fixture_Reader.Read_File (Path, Item, Status);
      Check (Status.Ok, "the fixture file is read");
   end Load;

   --  True when an f64 text is held exactly by f32 and is in a range where
   --  a relative bound shows (zero too).
   function Fits_Float (Text : String) return Boolean is
      Wide : constant Long_Float := Long_Ops.Parse (Text).Value;
   begin
      return Long_Float (Float (Wide)) = Wide
        and then (abs Wide = 0.0
                  or else (abs Wide > 1.0e-30 and then abs Wide < 1.0e30));
   end Fits_Float;

   generic
      type Real is digits <>;
      with package Ops is new Float_Helpers (Real);
      with package Places is new Decimals (Real, Ops);
      with package Text is new Format (Real, Ops, Places);
      with package Mult is new Multiple (Real, Ops, Places);
      with package Same is new Replay (Real, Ops);
   package Checks is
      Failed : constant String := "<error>";

      function Fixed
        (X : Real; D : Count32; Rule : Mode; How : Reading) return String;
      function Scientific
        (X : Real; D : Count32; Rule : Mode; How : Reading) return String;
      procedure Row_Text (Name, Args, Value : String);
      procedure Row_Multiple (Args, Value : String; Tolerance : Long_Float);
      procedure Ports (Tag : String);
   end Checks;

   package body Checks is

      type Real_List is array (Positive range <>) of Real;

      function Written (Status : Text.Status; Buffer : String) return String
      is (if Status.Ok
          then Buffer (Buffer'First .. Buffer'First + Status.Length - 1)
          else Failed);

      function Fixed
        (X : Real; D : Count32; Rule : Mode; How : Reading) return String
      is
         Buffer : String (1 .. 3000);
         Status : Text.Status;
      begin
         Text.Write_Fixed (X, D, Rule, How, Buffer, Status);
         return Written (Status, Buffer);
      end Fixed;

      function Scientific
        (X : Real; D : Count32; Rule : Mode; How : Reading) return String
      is
         Buffer : String (1 .. 3000);
         Status : Text.Status;
      begin
         Text.Write_Scientific (X, D, Rule, How, Buffer, Status);
         return Written (Status, Buffer);
      end Scientific;

      procedure Row_Text (Name, Args, Value : String) is
         X   : constant Real := Ops.Parse (Part (Args, 2)).Value;
         D   : constant Count32 := Count32'Value (Part (Args, 3));
         R   : constant Mode := To_Mode (Part (Args, 4));
         H   : constant Reading := To_Reading (Part (Args, 5));
         Got : constant String :=
           (if Name = "format_fixed" then Fixed (X, D, R, H)
            else Scientific (X, D, R, H));
      begin
         Check
           (Got = Value,
            Name & " " & Args & ": want " & Value & " got " & Got);
      end Row_Text;

      procedure Row_Multiple (Args, Value : String; Tolerance : Long_Float)
      is
         Got : constant Places.Result :=
           Mult.Round_To_Multiple
             (Ops.Parse (Part (Args, 2)).Value,
              Ops.Parse (Part (Args, 3)).Value,
              To_Mode (Part (Args, 4)),
              To_Reading (Part (Args, 5)));
      begin
         Check (Got.Ok, "multiple row " & Args);
         Check
           (Same.Compare (Got.Value, Value, Tolerance).Same,
            "multiple value of " & Args);
      end Row_Multiple;

      function Is_Invalid (Got : Places.Result; Name : String) return Boolean
      is (not Got.Ok
          and then Got.Failure.Kind = Invalid_Input
          and then Got.Failure.Input_Name.Data = Name);

      function Is_Value (Got : Places.Result; Want : Real) return Boolean
      is (Got.Ok
          and then Got.Value = Want
          and then Ops.Is_Negative (Got.Value) = Ops.Is_Negative (Want));

      function Bad_Name (Status : Text.Status; Name : String) return Boolean
      is (not Status.Ok
          and then Status.Failure.Kind = Invalid_Input
          and then Status.Failure.Input_Name.Data = Name);

      procedure Check_Input_Rules (Tag : String) is
         Inf    : constant Real := Ops.Parse ("inf").Value;
         Nan    : constant Real := Ops.Parse ("nan").Value;
         Buffer : String (1 .. 3000) := [others => 'z'];
         Status : Text.Status;
      begin
         for X of Real_List'[Nan, Inf, -Inf] loop
            Text.Write_Fixed (X, 1, Up, Exact, Buffer, Status);
            Check (Bad_Name (Status, "x"), Tag & " fixed x");
            Text.Write_Scientific (X, 1, Up, Exact, Buffer, Status);
            Check (Bad_Name (Status, "x"), Tag & " scientific x");
            Check
              (Is_Invalid (Mult.Round_To_Multiple (X, 1.0, Half_Even, Exact), "x"),
               Tag & " multiple x");
         end loop;
         for D of Count_List'[1101, Count32'Last] loop
            Text.Write_Fixed (1.0, D, Up, Exact, Buffer, Status);
            Check (Bad_Name (Status, "decimals"), Tag & " fixed decimals");
            Text.Write_Scientific (1.0, D, Up, Exact, Buffer, Status);
            Check (Bad_Name (Status, "decimals"), Tag & " sci decimals");
         end loop;
         Check (Buffer (1 .. 3) = "zzz", Tag & " buffer unchanged");
         Text.Write_Fixed (1.0, 2, Up, Exact, Buffer (1 .. 2), Status);
         Check (not Status.Ok and then Status.Failure.Kind = Write, Tag & " write");
         Text.Write_Scientific (1.0, 2, Up, Exact, Buffer (1 .. 3), Status);
         Check (not Status.Ok and then Status.Failure.Kind = Write, Tag & " write sci");
         for Step of Real_List'[0.0, Ops.Negate (0.0), -1.0, Nan, Inf] loop
            for How in Reading loop
               Check
                 (Is_Invalid (Mult.Round_To_Multiple (1.0, Step, Half_Even, How), "step"),
                  Tag & " step");
            end loop;
         end loop;
      end Check_Input_Rules;

      procedure Check_Edges (Tag : String) is
         Zero : constant Real := 0.0;
         Neg0 : constant Real := Ops.Negate (Zero);
      begin
         Check (Fixed (Zero, 2, Half_Even, Exact) = "0.00", Tag & " 0.00");
         Check (Fixed (Neg0, 1, Half_Even, Exact) = "-0.0", Tag & " -0.0");
         Check (Fixed (9.99, 1, Half_Up, Exact) = "10.0", Tag & " 10.0");
         Check (Fixed (0.5, 0, Half_Up, Exact) = "1", Tag & " 0.5 to 1");
         Check (Fixed (1.5, 2, Half_Even, Exact) = "1.50", Tag & " 1.50");
         Check (Fixed (-0.004, 2, Half_Even, Exact) = "-0.00", Tag & " -0.00");
         Check (Scientific (Zero, 2, Up, Exact) = "0.00e0", Tag & " sci zero");
         Check (Scientific (Neg0, 0, Up, Exact) = "-0e0", Tag & " sci -0");
         Check (Scientific (9.99, 1, Half_Up, Exact) = "1.0e1", Tag & " carry");
         Check (Scientific (0.0999, 1, Half_Up, Exact) = "1.0e-1", Tag & " carry small");
         Check (Scientific (1.5, 2, Half_Even, Exact) = "1.50e0", Tag & " 1.50e0");
         Check (Scientific (0.05, 0, Half_Even, Exact) = "5e-2", Tag & " 5e-2");
         Check (Scientific (1234.5, 2, Half_Even, Exact) = "1.23e3", Tag & " 1.23e3");
         for X of Real_List'[Real'Last, -Real'Last, Real'Succ (Zero), 1.0e-5] loop
            for D of Count_List'[0, 1, 17, 1100] loop
               Check (Fixed (X, D, Half_Even, Exact) /= Failed, Tag & " fixed ok");
               Check (Scientific (X, D, Half_Even, Shortest) /= Failed, Tag & " sci ok");
            end loop;
         end loop;
      end Check_Edges;

      procedure Check_Multiple (Tag : String) is
         Zero : constant Real := 0.0;
         Neg0 : constant Real := Ops.Negate (Zero);
         Tiny : constant Real := Real'Succ (Zero);
         Big  : constant Places.Result :=
           Mult.Round_To_Multiple (Real'Last, 0.75 * Real'Last, Up, Exact);
      begin
         for How in Reading loop
            for X of Real_List'[Zero, Neg0] loop
               Check (Is_Value (Mult.Round_To_Multiple (X, 0.5, Up, How), X), Tag & " zero sign");
            end loop;
            Check (Is_Value (Mult.Round_To_Multiple (-0.3, 5.0, Down, How), Neg0), Tag & " -0");
            Check (Is_Value (Mult.Round_To_Multiple (Real'Last, Real'Last, Up, How), Real'Last),
                   Tag & " max by max");
            Check (Is_Value (Mult.Round_To_Multiple (Tiny, Tiny, Up, How), Tiny), Tag & " tiny");
            Check (Is_Value (Mult.Round_To_Multiple (Real'Last, Tiny, Down, How), Real'Last),
                   Tag & " max by tiny");
            Check (Is_Value (Mult.Round_To_Multiple (Tiny, Real'Last, Down, How), Zero),
                   Tag & " tiny by max");
            Check (Is_Value (Mult.Round_To_Multiple (1.5, 0.5, Down, How), 1.5), Tag & " 1.5");
         end loop;
         Check (not Big.Ok and then Big.Failure.Kind = Overflow
                and then Big.Failure.Function_Name.Data = "round_to_multiple",
                Tag & " overflow");
         Check (Is_Value (Mult.Round_To_Multiple (7.5, 0.5, Floor, Exact), 7.5), Tag & " 7.5");
         Check (Is_Value (Mult.Round_To_Multiple (0.7, 0.25, Up, Exact), 0.75), Tag & " 0.75");
         Check (Is_Value (Mult.Round_To_Multiple (-2.5, 0.05, Ceiling, Exact), -2.45),
                Tag & " -2.45");
      end Check_Multiple;

      procedure Ports (Tag : String) is
      begin
         Check_Input_Rules (Tag);
         Check_Edges (Tag);
         Check_Multiple (Tag);
      end Ports;

   end Checks;

   package Float_Checks is new Checks
     (Float, Float_Ops, Float_Places, Float_Text, Float_Mult, Float_Replay);
   package Long_Checks is new Checks
     (Long_Float, Long_Ops, Long_Places, Long_Text, Long_Mult, Long_Replay);

   procedure Check_Format_Replay is
      Item       : Fixture_Reader.Table;
      Long_Rows  : Natural := 0;
      Float_Rows : Natural := 0;
   begin
      Load (Item);
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         declare
            Name  : constant String := Fixture_Reader.Field (Item, Row, 1);
            Args  : constant String := "f64;" & Fixture_Reader.Field (Item, Row, 2);
            Value : constant String := Fixture_Reader.Field (Item, Row, 4);
         begin
            if Name = "format_fixed" or else Name = "format_scientific" then
               Long_Checks.Row_Text (Name, Args, Value);
               Long_Rows := Long_Rows + 1;
               --  The exact text of an f32 value is the text of the same f64
               --  value.
               if Part (Args, 5) = "exact" and then Fits_Float (Part (Args, 2)) then
                  Float_Checks.Row_Text (Name, Args, Value);
                  Float_Rows := Float_Rows + 1;
               end if;
            end if;
         end;
      end loop;
      Check (Long_Rows = 672 + 644, "rows of format");
      Check (Float_Rows > 100, "f32 rows of format");
   end Check_Format_Replay;

   procedure Check_Divide_Row (Args, Value : String) is
      Got : constant Long_Mult.Whole_Result :=
        Long_Mult.Divide_Rounded
          (Whole'Value (Part (Args, 1)),
           Whole'Value (Part (Args, 2)),
           To_Mode (Part (Args, 3)));
   begin
      Check (Got.Ok and then Got.Value = Whole'Value (Value), "divide row " & Args);
   end Check_Divide_Row;

   procedure Check_Multiple_Replay is
      Item       : Fixture_Reader.Table;
      Long_Rows  : Natural := 0;
      Float_Rows : Natural := 0;
      Divides    : Natural := 0;
   begin
      Load (Item);
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         declare
            Name  : constant String := Fixture_Reader.Field (Item, Row, 1);
            Args  : constant String := Fixture_Reader.Field (Item, Row, 2);
            Value : constant String := Fixture_Reader.Field (Item, Row, 4);
         begin
            if Name = "round_to_multiple" then
               Check (Part (Args, 1) = "f64", "multiple rows are f64");
               Long_Checks.Row_Multiple (Args, Value, 0.0);
               Long_Rows := Long_Rows + 1;
               if Part (Args, 5) = "exact"
                 and then Fits_Float (Part (Args, 2))
                 and then Fits_Float (Part (Args, 3))
                 and then Fits_Float (Value)
               then
                  Float_Checks.Row_Multiple (Args, Value, 1.0e-6);
                  Float_Rows := Float_Rows + 1;
               end if;
            elsif Name = "divide_rounded" then
               Check_Divide_Row (Args, Value);
               Divides := Divides + 1;
            end if;
         end;
      end loop;
      Check (Long_Rows = 980, "rows of round_to_multiple");
      Check (Divides = 945, "rows of divide_rounded");
      Check (Float_Rows > 50, "f32 rows of round_to_multiple");
   end Check_Multiple_Replay;

   --  Rust: integer_division_matches_the_exact_rule and the i64 limits.
   procedure Check_Division is
      State : Interfaces.Unsigned_64 := 7;

      function Next return Whole is
         Shift : constant Natural := Natural (State mod 60);
         Value : Whole;
      begin
         State := State * 6_364_136_223_846_793_005 + 1;
         Value := Whole (State / 2);
         return Value / 2 ** Shift * (if State mod 2 = 0 then 1 else -1);
      end Next;

      Min : constant Whole := Whole'First;
   begin
      for Rule of Modes loop
         Check (Long_Mult.Divide_Rounded (Min, 1, Rule).Value = Min, "min by 1");
         Check (Long_Mult.Divide_Rounded (Min, -1, Rule).Failure.Function_Name.Data
                = "divide_rounded", "min by -1 overflows");
         Check (Long_Mult.Divide_Rounded (Min, Min, Rule).Ok, "min by min");
         Check (Long_Mult.Divide_Rounded (Whole'Last, Min, Rule).Ok, "max by min");
      end loop;
      Check (Long_Mult.Divide_Rounded (5, 0, Up).Failure.Input_Name.Data = "b", "b is zero");
      for Unused in 1 .. 2000 loop
         declare
            A    : constant Whole := Next;
            B    : constant Whole := Next;
            Low  : Whole;
            High : Whole;
         begin
            if B /= 0 then
               Low := Long_Mult.Divide_Rounded (A, B, Floor).Value;
               High := Long_Mult.Divide_Rounded (A, B, Ceiling).Value;
               Check (Long_Mult.Divide_Rounded (A, B, Down).Value = A / B, "down");
               Check (Low <= High and then High - Low <= 1, "floor and ceiling");
               for Rule of Modes loop
                  Check (Long_Mult.Divide_Rounded (A, B, Rule).Value in Low .. High,
                         "between floor and ceiling");
               end loop;
            end if;
         end;
      end loop;
      Check (Long_Mult.Divide_Rounded (7, 2, Half_Even).Value = 4, "7/2");
      Check (Long_Mult.Divide_Rounded (-25, 10, Half_Even).Value = -2, "-25/10");
      Check (Long_Mult.Divide_Rounded (-25, 3, Floor).Value = -9, "-25/3");
      Check (Long_Mult.Divide_Rounded (15, -2, Ceiling).Value = -7, "15/-2");
   end Check_Division;

   --  Rust: fixed_text_reads_back_as_round_decimals.
   procedure Check_Read_Back is
      State : Interfaces.Unsigned_64 := 16#9E37_79B9_7F4A_7C15#;
   begin
      for I in 0 .. 399 loop
         State := State * 6_364_136_223_846_793_005 + 1_442_695_040_888_963_407;
         declare
            Scale    : constant Integer := Integer (State / 2 ** 59) - 8;
            Mantissa : constant Long_Float :=
              Long_Float (Integer ((State / 2 ** 16) mod 2 ** 20) - 524_288);
            X        : constant Long_Float := Mantissa * 10.0 ** Scale / 1000.0;
            D        : constant Count32 := Count32 (I mod 9);
            Rule     : constant Mode := Modes (1 + I mod 7);
            How      : constant Reading := (if I mod 2 = 0 then Exact else Shortest);
            Text     : constant String := Long_Checks.Fixed (X, D, Rule, How);
            Want     : constant Long_Places.Result :=
              Long_Places.Round_Decimals (X, Integer (D), Rule, How);
            Back     : constant Long_Ops.Parsed := Long_Ops.Parse (Text);
            Point    : Natural := 0;
         begin
            Check (Want.Ok and then Back.Valid and then Back.Value = Want.Value,
                   "reads back: " & Text);
            for J in Text'Range loop
               if Text (J) = '.' then
                  Point := J;
               end if;
            end loop;
            Check ((if Point = 0 then 0 else Text'Last - Point) = Natural (D),
                   "places of " & Text);
         end;
      end loop;
   end Check_Read_Back;

   procedure Check_Rust_Ports is
   begin
      Float_Checks.Ports ("Float");
      Long_Checks.Ports ("Long_Float");
      Check_Division;
      Check_Read_Back;
      --  Rust cases that only f64 can show.
      Check (Long_Checks.Fixed (2.675, 2, Half_Up, Exact) = "2.67", "2.67");
      Check (Long_Checks.Fixed (2.675, 2, Half_Up, Shortest) = "2.68", "2.68");
      Check (Long_Checks.Fixed (1.0e21, 0, Down, Shortest) = "1000000000000000000000", "1e21");
      Check (Long_Checks.Scientific (Long_Float'Last, 3, Down, Shortest) = "1.797e308", "max");
      Check (Ends_With (Long_Checks.Scientific (Long_Float'Succ (0.0), 2, Down, Exact), "e-324"),
             "smallest");
      Check (Long_Mult.Round_To_Multiple (0.3, 0.1, Down, Exact).Value = 0.2, "0.3 exact");
      Check (Long_Mult.Round_To_Multiple (0.3, 0.1, Down, Shortest).Value = 0.3, "0.3 shortest");
      Check (Float_Mult.Round_To_Multiple (0.7, 0.1, Down, Exact).Value = 0.6, "f32 0.7 exact");
      Check (Float_Mult.Round_To_Multiple (0.7, 0.1, Down, Shortest).Value = 0.7, "f32 0.7 shortest");
   end Check_Rust_Ports;

end Format_Checks;
