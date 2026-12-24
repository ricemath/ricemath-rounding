with Ada.Text_IO;
with Ricemath_Rounding;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Figures;
with Ricemath_Rounding.Float_Helpers;
with Ricemath_Rounding.Format;
with Ricemath_Rounding.Multiple;

procedure Rounding_Example is
   use Ricemath_Rounding;

   package Helpers is new Float_Helpers (Long_Float);
   package Places is new Decimals (Long_Float, Helpers);
   package Digits_Of is new Figures (Long_Float, Helpers, Places);
   package Text is new Format (Long_Float, Helpers, Places);
   package Steps is new Multiple (Long_Float, Helpers, Places);

   Buffer : String (1 .. 64);
   Status : Text.Status;

   --  Prints a float result with 4 decimal places, or its error.
   procedure Show (Label : String; Item : Places.Result) is
   begin
      if Item.Ok then
         Text.Write_Fixed
           (Item.Value, 4, Half_Even, Shortest, Buffer, Status);
         Ada.Text_IO.Put_Line
           (Label & ": " & Buffer (1 .. Status.Length));
      else
         Ada.Text_IO.Put_Line (Label & ": " & Message (Item.Failure));
      end if;
   end Show;
begin
   Show ("round_decimals", Places.Round_Decimals (2.675, 2, Half_Up, Shortest));
   Show
     ("round_significant",
      Digits_Of.Round_Significant (0.012345, 3, Half_Even, Shortest));
   Show
     ("round_to_multiple",
      Steps.Round_To_Multiple (2.37, 0.25, Half_Even, Shortest));
   Text.Write_Fixed (2.675, 2, Half_Up, Exact, Buffer, Status);
   Ada.Text_IO.Put_Line ("write_fixed: " & Buffer (1 .. Status.Length));
   Text.Write_Scientific (12345.0, 2, Half_Even, Shortest, Buffer, Status);
   Ada.Text_IO.Put_Line ("write_scientific: " & Buffer (1 .. Status.Length));
   declare
      Quotient : constant Steps.Whole_Result :=
        Steps.Divide_Rounded (7, 2, Half_Even);
   begin
      Ada.Text_IO.Put_Line
        ("divide_rounded: " & Image (Natural (Quotient.Value)));
   end;
   Show ("error", Places.Round_Decimals (1.0, 2000, Half_Even, Exact));
end Rounding_Example;
