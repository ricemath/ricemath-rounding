with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with Decimals_Checks;
with Doc_Checks;
with Fixture_Checks;
with Format_Checks;
with Ricemath_Rounding;

package body Rounding_Suite is

   use Ricemath_Rounding;

   package For_Float is new Ricemath_Rounding.Generic_Float (Float);
   package For_Long_Float is
     new Ricemath_Rounding.Generic_Float (Long_Float);

   type Case_Kind is
     (Version_Case, Text_Case, Constants_Case, Cut_Case, Rows_Case,
      Bad_Row_Case, Helper_Case, Replay_Case, Decimals_Case, Figures_Case,
      Ports_Case, Format_Case, Multiple_Case, Format_Ports_Case, Example_Case,
      Functions_Case, Alire_Case);

   type Rounding_Case (Kind : Case_Kind) is
     new AUnit.Simple_Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Rounding_Case) return AUnit.Message_String;

   overriding
   procedure Run_Test (T : in out Rounding_Case);

   procedure Check (Condition : Boolean; Message : String) is
   begin
      AUnit.Assertions.Assert (Condition, Message);
   end Check;

   --  A value the compiler cannot fold, so that a check is a real check.
   function Same (Left, Right : Integer) return Boolean
   is (Left = Right);

   --  Reads the version line of Cargo.toml: the gate runs at the root.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Prefix : constant String := "version = """;
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Ada.Text_IO.Close (File);
               return
                 Line (Line'First + Prefix'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Check_Text is
      Bad    : constant Error :=
        (Kind       => Invalid_Input,
         Input_Name => To_Text ("decimals"),
         Reason     => To_Text ("out of range"));
      Short  : constant Error :=
        (Kind        => Length,
         Length_Name => To_Text ("out"),
         Expected    => 4,
         Found       => 3);
      Big    : constant Error :=
        (Kind => Overflow, Function_Name => To_Text ("round_to"));
      Failed : constant Error := (Kind => Write);
   begin
      Check (Message (Bad) = "decimals: out of range", "invalid input text");
      Check
        (Message (Short) = "out: length 3, expected 4", "length text");
      Check
        (Message (Big) = "round_to: the value does not fit", "overflow text");
      Check
        (Message (Failed) = "the writer reported an error", "write text");
      Check (Message ((Kind => Length,
                       Length_Name => To_Text (""),
                       Expected => 0,
                       Found => 12345)) = ": length 12345, expected 0",
             "zero length and long number");
   end Check_Text;

   procedure Check_Constants is
   begin
      Check (Same (Max_Decimals, 1100), "Max_Decimals");
      Check (Same (For_Float.Max_Decimals, 1100), "Max_Decimals for Float");
      Check
        (Same (For_Long_Float.Max_Decimals, 1100),
         "Max_Decimals for Long_Float");
      Check (Same (For_Float.Digits_Of_Real, 6), "Float digits");
      Check (Same (For_Long_Float.Digits_Of_Real, 15), "Long_Float digits");
      Check (Same (Mode'Pos (Mode'Last), 6), "seven modes");
      Check (Same (Reading'Pos (Reading'Last), 1), "two readings");
   end Check_Constants;

   procedure Check_Cut is
      Long : constant String (1 .. 100) := [others => 'x'];
   begin
      Check (To_Text (Long).Size = Max_Text, "long text is cut");
      Check (To_Text ("").Size = 0, "empty text");
   end Check_Cut;

   overriding
   function Name (T : Rounding_Case) return AUnit.Message_String is
   begin
      return AUnit.Format (Case_Kind'Image (T.Kind));
   end Name;

   overriding
   procedure Run_Test (T : in out Rounding_Case) is
   begin
      case T.Kind is
         when Version_Case   =>
            Check (Version = Cargo_Version, "Version equals Cargo.toml");

         when Text_Case      =>
            Check_Text;

         when Constants_Case =>
            Check_Constants;

         when Cut_Case       =>
            Check_Cut;

         when Rows_Case      =>
            Fixture_Checks.Check_Row_Counts;

         when Bad_Row_Case   =>
            Fixture_Checks.Check_Bad_Rows;

         when Helper_Case    =>
            Fixture_Checks.Check_Helpers;

         when Replay_Case    =>
            Fixture_Checks.Check_Replay;

         when Decimals_Case  =>
            Decimals_Checks.Check_Decimals_Replay;

         when Figures_Case   =>
            Decimals_Checks.Check_Figures_Replay;

         when Ports_Case     =>
            Decimals_Checks.Check_Rust_Ports;

         when Format_Case =>
            Format_Checks.Check_Format_Replay;

         when Multiple_Case =>
            Format_Checks.Check_Multiple_Replay;

         when Format_Ports_Case =>
            Format_Checks.Check_Rust_Ports;

         when Example_Case =>
            Doc_Checks.Check_Example;

         when Functions_Case =>
            Doc_Checks.Check_Functions;

         when Alire_Case =>
            Doc_Checks.Check_Alire;
      end case;
   end Run_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      for Kind in Case_Kind loop
         declare
            Item : constant AUnit.Simple_Test_Cases.Test_Case_Access :=
              new Rounding_Case (Kind);
         begin
            Result.Add_Test (Item);
         end;
      end loop;
      return Result;
   end Suite;

end Rounding_Suite;
