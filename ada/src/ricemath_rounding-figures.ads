with Interfaces;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Float_Helpers;

generic
   type Real is digits <>;
   with package Helpers is new Ricemath_Rounding.Float_Helpers (Real);
   with
     package Places is new Ricemath_Rounding.Decimals (Real, Helpers);
package Ricemath_Rounding.Figures with
    SPARK_Mode => Off
    --  Off: the unit has float arithmetic and is not proved.
is
   --  Rounding to a number of significant decimal digits (src/figures.rs).

   function Round_Significant
     (X       : Real;
      Figures : Interfaces.Unsigned_32;
      Rule    : Mode;
      How     : Reading) return Places.Result;
   --  Formula: the float nearest to X rounded by Rule to Figures significant
   --  decimal digits of its exact or shortest reading. Leading zeros do not
   --  count; a carry can add an integer digit; a larger Figures than the
   --  digits leaves X unchanged. Units: those of X. Zero keeps its sign.
   --  Errors: Invalid_Input "x" when X is not finite; Invalid_Input
   --  "figures" when Figures is 0; Overflow when the result is not finite.

end Ricemath_Rounding.Figures;
