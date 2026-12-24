with Ricemath_Rounding.Float_Helpers;

generic
   type Real is digits <>;
   with package Helpers is new Ricemath_Rounding.Float_Helpers (Real);
package Ricemath_Rounding.Decimals with
    SPARK_Mode => Off
    --  Off: the unit has float arithmetic and is not proved.
is
   --  Rounding to a number of decimal places (src/decimals.rs).

   Size : constant Natural := 1400;
   --  Room for one pad digit, 309 integer digits, 1074 fraction digits and
   --  an exponent.

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A value or an error (Rust: Result<T, Error>).

   type Digits_Text is record
      Text  : String (1 .. Size) := [others => '0'];
      Len   : Natural := 0;
      Point : Integer := -1;
   end record;
   --  The decimal digits of a value (ASCII), with one 0 in front. Point is
   --  the number of digits before the decimal point, or -1 for no point.

   type Half_Kind is (Less, Equal, Greater);
   --  The dropped digits against one half (Rust: Ordering).

   procedure Dropped
     (Item : Digits_Text;
      Cut  : Natural;
      Half : out Half_Kind;
      Zero : out Boolean);
   --  The dropped part (from the digit Cut) against one half, and whether
   --  it is 0.

   function Increments
     (Rule     : Mode;
      Negative : Boolean;
      Odd      : Boolean;
      Half     : Half_Kind;
      Zero     : Boolean) return Boolean;
   --  True when the kept digits go up by one unit (Rust: Mode::increments).

   procedure Load
     (Item      : out Digits_Text;
      Item_Size : Real;
      How       : Reading;
      Fits      : out Boolean);
   --  The digits of Item_Size (not negative) with one 0 in front, for a
   --  carry. Exact reads the binary value with 1074 fraction digits;
   --  Shortest reads the shortest text that gives the same value. Fits is
   --  False when the text is larger than Size.

   function Point_At (Item : Digits_Text) return Natural;
   --  The place of the decimal point, or the length when there is none.

   procedure Significant_Start
     (Item : Digits_Text; Found : out Boolean; First : out Natural);
   --  The first nonzero digit (from 0). Found is False when all are 0.

   function Round
     (Item          : Digits_Text;
      X             : Real;
      Cut           : Integer;
      Exponent      : Integer;
      Rule          : Mode;
      Function_Name : String) return Result;
   --  Rounds the kept prefix (Cut digits; -1 keeps none) and converts it to
   --  a float with the given exponent. Errors: Overflow when the result is
   --  not finite.

   function Round_Decimals
     (X : Real; Decimals : Integer; Rule : Mode; How : Reading) return Result;
   --  Formula: the float nearest to round (X * 10**Decimals) / 10**Decimals
   --  by Rule, on the exact or the shortest decimal digits of X. A negative
   --  Decimals rounds to tens, hundreds and so on. Units: those of X. Zero
   --  keeps its sign. Errors: Invalid_Input "x" when X is not finite;
   --  Invalid_Input "decimals" outside -1100 .. 1100; Overflow when the
   --  result is not finite.

end Ricemath_Rounding.Decimals;
