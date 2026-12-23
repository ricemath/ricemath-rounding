with AUnit.Assertions;
with Ada.Unchecked_Conversion;
with Fixture_Reader;
with Ada.Text_IO;
with Interfaces;
with Replay;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Figures;
with Ricemath_Rounding.Float_Helpers;

package body Decimals_Checks is

   use Ricemath_Rounding;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;

   Path : constant String := "tests/fixtures/values.tsv";

   Max_Figures : constant Interfaces.Unsigned_32 :=
     Interfaces.Unsigned_32'Last;

   type Figure_List is array (Positive range <>) of Interfaces.Unsigned_32;

   Modes : constant array (Positive range <>) of Mode :=
     [Half_Even, Half_Up, Half_Down, Up, Down, Ceiling, Floor];

   package Float_Ops is new Float_Helpers (Float);
   package Long_Ops is new Float_Helpers (Long_Float);
   package Float_Places is new Decimals (Float, Float_Ops);
   package Long_Places is new Decimals (Long_Float, Long_Ops);
   package Float_Figs is new Figures (Float, Float_Ops, Float_Places);
   package Long_Figs is new Figures (Long_Float, Long_Ops, Long_Places);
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

   procedure Load (Item : out Fixture_Reader.Table) is
      Status : Fixture_Reader.Result;
   begin
      Fixture_Reader.Read_File (Path, Item, Status);
      Check (Status.Ok, "the fixture file is read");
   end Load;

   --  The arguments, the error and the value of the row, with a function.
   generic
      type Real is digits <>;
      with package Ops is new Float_Helpers (Real);
      with package Places is new Decimals (Real, Ops);
      with package Figs is new Figures (Real, Ops, Places);
      with package Same is new Replay (Real, Ops);
   package Checks is
      procedure Row_Decimals (Args, Error, Value : String; Tolerance : Long_Float);
      procedure Row_Figures (Args, Error, Value : String; Tolerance : Long_Float);
      procedure Ports (Tag : String);
   end Checks;

   package body Checks is

      subtype Result is Places.Result;

      type Real_List is array (Positive range <>) of Real;

      procedure Judge
        (Got : Result; Name, Args, Error, Value : String; Tolerance : Long_Float)
      is
      begin
         if Error = "overflow" then
            Check
              (not Got.Ok
               and then Got.Failure.Kind = Overflow
               and then Got.Failure.Function_Name.Data = Name,
               "overflow row " & Args);
         else
            Check (Got.Ok, "value row " & Args);
            Check (Same.Compare (Got.Value, Value, Tolerance).Same,
                   "value of " & Args);
         end if;
      end Judge;

      procedure Row_Decimals
        (Args, Error, Value : String; Tolerance : Long_Float) is
      begin
         Judge
           (Places.Round_Decimals
              (Ops.Parse (Part (Args, 2)).Value,
               Integer'Value (Part (Args, 3)),
               To_Mode (Part (Args, 4)),
               To_Reading (Part (Args, 5))),
            "round_decimals", Args, Error, Value, Tolerance);
      end Row_Decimals;

      procedure Row_Figures
        (Args, Error, Value : String; Tolerance : Long_Float) is
      begin
         Judge
           (Figs.Round_Significant
              (Ops.Parse (Part (Args, 2)).Value,
               Interfaces.Unsigned_32'Value (Part (Args, 3)),
               To_Mode (Part (Args, 4)),
               To_Reading (Part (Args, 5))),
            "round_significant", Args, Error, Value, Tolerance);
      end Row_Figures;

      function Is_Invalid (Got : Result; Name : String) return Boolean
      is (not Got.Ok
          and then Got.Failure.Kind = Invalid_Input
          and then Got.Failure.Input_Name.Data = Name);

      function Is_Value (Got : Result; Want : Real) return Boolean
      is (Got.Ok and then Got.Value = Want
          and then Ops.Is_Negative (Got.Value) = Ops.Is_Negative (Want));

      procedure Ports (Tag : String) is
         Inf  : constant Real := Ops.Parse ("inf").Value;
         Nan  : constant Real := Ops.Parse ("nan").Value;
         Zero : constant Real := 0.0;
         Neg0 : constant Real := Ops.Negate (Zero);
         Tiny : constant Real := Ops.Parse ("1e-45").Value;
      begin
         Ada.Text_IO.Put_Line ("input_rules (decimals).");
         for X of Real_List'[Nan, Inf, -Inf] loop
            Check (Is_Invalid (Places.Round_Decimals (X, 0, Half_Even, Exact), "x"),
                   Tag & " decimals x");
            Check (Is_Invalid (Figs.Round_Significant (X, 1, Half_Even, Exact), "x"),
                   Tag & " figures x");
         end loop;
         Check (Is_Invalid (Places.Round_Decimals (1.0, 1101, Half_Even, Exact), "decimals"),
                Tag & " decimals 1101");
         Check (Is_Invalid (Places.Round_Decimals (1.0, Integer'First, Half_Even, Exact), "decimals"),
                Tag & " decimals first");
         Check (Is_Invalid (Places.Round_Decimals (1.0, -1101, Half_Even, Exact), "decimals"),
                Tag & " decimals -1101");
         Ada.Text_IO.Put_Line ("input_rules_name_the_argument (figures).");
         for X of Real_List'[Zero, Neg0, 1.0, Real'Last] loop
            Check (Is_Invalid (Figs.Round_Significant (X, 0, Half_Even, Shortest), "figures"),
                   Tag & " figures 0");
         end loop;
         Ada.Text_IO.Put_Line ("doc examples.");
         Check (Is_Value (Places.Round_Decimals (1250.0, -2, Half_Even, Exact), 1200.0),
                Tag & " 1250 to hundreds");
         Check (Is_Value (Figs.Round_Significant (9.99, 2, Half_Even, Shortest), 10.0),
                Tag & " 9.99");
         Check (Is_Value (Figs.Round_Significant (1250.0, 2, Half_Up, Exact), 1300.0),
                Tag & " 1250 to two figures");
         Ada.Text_IO.Put_Line ("zero_carry_and_large_precisions.");
         for How in Reading loop
            for X of Real_List'[Zero, Neg0] loop
               Check (Is_Value (Figs.Round_Significant (X, 1, Up, How), X),
                      Tag & " zero keeps its sign");
               Check (Is_Value (Places.Round_Decimals (X, 3, Up, How), X),
                      Tag & " decimals zero keeps its sign");
            end loop;
            Check (Is_Value (Figs.Round_Significant (-9.99, 2, Half_Even, How), -10.0),
                   Tag & " carry");
            for Figures of Figure_List'[309, 1000, 1074, 1400, Max_Figures] loop
               Ada.Text_IO.Put_Line (How'Image & Figures'Image);
               Check (Is_Value (Figs.Round_Significant (Real'Last, Figures, Down, How), Real'Last),
                      Tag & " large precision");
               Ada.Text_IO.Put_Line ("tiny");
               Check (Is_Value (Figs.Round_Significant (Tiny, Figures, Half_Even, How), Tiny),
                      Tag & " tiny");
            end loop;
         end loop;
         --  The result may be too large for the type.
         Check (not Places.Round_Decimals (Real'Last, -1, Up, Exact).Ok,
                Tag & " overflow");
         Check (Places.Round_Decimals (Real'Last, -1, Up, Exact).Failure.Kind = Overflow,
                Tag & " overflow kind");
         Ada.Text_IO.Put_Line ("integer_rounding_is_idempotent_for_both_float_sizes.");
         for Rule of Modes loop
            for How in Reading loop
               for N in -16 .. 16 loop
                  declare
                     X : constant Real := Real (N * 7) * 137.0;
                  begin
                     for Figures of Figure_List'[1, 2, 3, 4, 5, 8, 16, 100, Max_Figures] loop
                        declare
                           First : constant Result := Figs.Round_Significant (X, Figures, Rule, How);
                        begin
                           Check (First.Ok, Tag & " idempotent first");
                           Check (Is_Value (Figs.Round_Significant (First.Value, Figures, Rule, How), First.Value),
                                  Tag & " idempotent");
                        end;
                     end loop;
                  end;
               end loop;
            end loop;
         end loop;
      end Ports;

   end Checks;

   package Float_Checks is
     new Checks (Float, Float_Ops, Float_Places, Float_Figs, Float_Replay);
   package Long_Checks is
     new Checks (Long_Float, Long_Ops, Long_Places, Long_Figs, Long_Replay);

   procedure Check_Decimals_Replay is
      Item  : Fixture_Reader.Table;
      Float_Rows : Natural := 0;
      Long_Rows  : Natural := 0;
   begin
      Load (Item);
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         if Fixture_Reader.Field (Item, Row, 1) = "round_decimals" then
            declare
               Args  : constant String := Fixture_Reader.Field (Item, Row, 2);
               Error : constant String := Fixture_Reader.Field (Item, Row, 3);
               Value : constant String := Fixture_Reader.Field (Item, Row, 4);
            begin
               if Part (Args, 1) = "f32" then
                  Float_Checks.Row_Decimals (Args, Error, Value, 0.0);
                  Float_Rows := Float_Rows + 1;
               else
                  Long_Checks.Row_Decimals (Args, Error, Value, 0.0);
                  Long_Rows := Long_Rows + 1;
               end if;
            end;
         end if;
      end loop;
      Check (Float_Rows = 490, "f32 rows of round_decimals");
      Check (Long_Rows = 6160, "f64 rows of round_decimals");
   end Check_Decimals_Replay;

   --  True when the f64 text is held exactly by f32 and its result is a
   --  value that f32 can show with a relative bound.
   function Fits_Float (Text : String) return Boolean is
      Wide : constant Long_Float := Long_Ops.Parse (Text).Value;
   begin
      return Long_Float (Float (Wide)) = Wide
        and then (abs Wide = 0.0
                  or else (abs Wide > 1.0e-30 and then abs Wide < 1.0e30));
   end Fits_Float;

   procedure Check_Figures_Replay is
      Item   : Fixture_Reader.Table;
      Long_Rows  : Natural := 0;
      Float_Rows : Natural := 0;
   begin
      Load (Item);
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         if Fixture_Reader.Field (Item, Row, 1) = "round_significant" then
            declare
               Args  : constant String := Fixture_Reader.Field (Item, Row, 2);
               Error : constant String := Fixture_Reader.Field (Item, Row, 3);
               Value : constant String := Fixture_Reader.Field (Item, Row, 4);
            begin
               Check (Part (Args, 1) = "f64", "figures rows are f64");
               Long_Checks.Row_Figures (Args, Error, Value, 0.0);
               Long_Rows := Long_Rows + 1;
               --  Float: a result in range and an input that f32 holds
               --  exactly; the bound is 1.0e-6 (f32 epsilon is 1.2e-7).
               if Error = "" and then Fits_Float (Part (Args, 2))
                 and then Fits_Float (Value)
                 and then Part (Args, 5) = "exact"
               then
                  Float_Checks.Row_Figures (Args, Error, Value, 1.0e-6);
                  Float_Rows := Float_Rows + 1;
               end if;
            end;
         end if;
      end loop;
      Check (Long_Rows = 2940, "rows of round_significant");
      Check (Float_Rows > 100, "f32 rows of round_significant");
   end Check_Figures_Replay;

   function Long_From is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);
   function Float_From is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_32, Float);

   --  Rust: finite_bit_patterns_and_extreme_precisions_do_not_panic and
   --  shortest_nearest_rounding_is_idempotent_across_bit_patterns.
   procedure Check_Patterns is
      Bits : Interfaces.Unsigned_64 := 16#1234_5678_9ABC_DEF0#;
   begin
      for Step in 1 .. 64 loop
         Bits := Bits * 6_364_136_223_846_793_005 + 1;
         declare
            Wide   : constant Long_Float := Long_From (Bits);
            Narrow : constant Float :=
              Float_From (Interfaces.Unsigned_32 (Bits / 2 ** 32));
         begin
            for How in Reading loop
               for Rule of Modes loop
                  for Figures of Figure_List'[1, 7, 17, 1100, Max_Figures] loop
                     declare
                        A : constant Long_Places.Result :=
                          Long_Figs.Round_Significant (Wide, Figures, Rule, How);
                        B : constant Float_Places.Result :=
                          Float_Figs.Round_Significant (Narrow, Figures, Rule, How);
                     begin
                        if A.Ok then
                           Check (Long_Ops.Is_Finite (Wide) and then Long_Ops.Is_Finite (A.Value), "wide ok");
                        elsif A.Failure.Kind = Invalid_Input then
                           Check (not Long_Ops.Is_Finite (Wide) and then A.Failure.Input_Name.Data = "x", "wide x");
                        else
                           Check (A.Failure.Kind = Overflow
                                  and then A.Failure.Function_Name.Data = "round_significant", "wide overflow");
                        end if;
                        if B.Ok then
                           Check (Float_Ops.Is_Finite (Narrow) and then Float_Ops.Is_Finite (B.Value), "narrow ok");
                        elsif B.Failure.Kind = Invalid_Input then
                           Check (not Float_Ops.Is_Finite (Narrow) and then B.Failure.Input_Name.Data = "x", "narrow x");
                        else
                           Check (B.Failure.Kind = Overflow, "narrow overflow");
                        end if;
                     end;
                  end loop;
               end loop;
            end loop;
            if Long_Ops.Is_Finite (Wide) then
               for Figures of Figure_List'[1, 2, 4, 5, 7, 8, 16, 17, 100] loop
                  declare
                     First : constant Long_Places.Result :=
                       Long_Figs.Round_Significant (Wide, Figures, Half_Even, Shortest);
                  begin
                     if First.Ok then
                        Check (Long_Figs.Round_Significant (First.Value, Figures, Half_Even, Shortest).Value
                               = First.Value, "shortest idempotent");
                     end if;
                  end;
               end loop;
            end if;
         end;
      end loop;
   end Check_Patterns;

   procedure Check_Rust_Ports is
   begin
      Float_Checks.Ports ("Float");
      Long_Checks.Ports ("Long_Float");
      Check_Patterns;
      --  Rust doc examples that only f64 can show.
      Check (Long_Places.Round_Decimals (2.675, 2, Half_Up, Exact).Value = 2.67, "2.675 exact");
      Check (Long_Places.Round_Decimals (2.675, 2, Half_Up, Shortest).Value = 2.68, "2.675 shortest");
      Check (Long_Figs.Round_Significant (0.0125, 2, Half_Even, Shortest).Value = 0.012, "0.0125");
      Check (Long_Figs.Round_Significant (1.25, 2, Down, Exact).Value = 1.2, "1.25 down");
      Check (Long_Figs.Round_Significant (1.2, 2, Down, Exact).Value = 1.1, "1.2 down");
   end Check_Rust_Ports;

end Decimals_Checks;
