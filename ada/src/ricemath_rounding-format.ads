with Interfaces;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Float_Helpers;

generic
   type Real is digits <>;
   with package Helpers is new Ricemath_Rounding.Float_Helpers (Real);
   with package Places is new Ricemath_Rounding.Decimals (Real, Helpers);
package Ricemath_Rounding.Format with
    SPARK_Mode => Off
    --  Off: the unit has float arithmetic and is not proved.
is
   --  Decimal text of a rounded float, fixed or scientific (src/format.rs).

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Length : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The number of characters written, or an error (Rust: Result).

   procedure Write_Fixed
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      Rule     : Mode;
      How      : Reading;
      Buffer   : out String;
      Result   : out Status);
   --  Formula: X rounded once by Rule to Decimals places after the point,
   --  as fixed decimal text with trailing zeros: 1.5 with two places is
   --  "1.50". The sign stays, also for "-0.00"; with 0 places there is no
   --  point. Units: those of X. The text starts at Buffer'First.
   --  Errors: Invalid_Input "x" when X is not finite; Invalid_Input
   --  "decimals" when Decimals is more than 1100 (Buffer is not changed in
   --  both cases); Overflow when the digits do not fit; Write when Buffer
   --  is too short (the part that fits is written).

   procedure Write_Scientific
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      Rule     : Mode;
      How      : Reading;
      Buffer   : out String;
      Result   : out Status);
   --  Formula: X rounded once by Rule to Decimals places after the first
   --  digit, as scientific text with trailing zeros, no plus sign and no
   --  leading zeros in the exponent: 1.5 with two places is "1.50e0", 0.05
   --  with no place is "5e-2". Zero is "0e0", "0.00e0" and so on. Units:
   --  those of X. Errors: the same as Write_Fixed.

end Ricemath_Rounding.Format;
