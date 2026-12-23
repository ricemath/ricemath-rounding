with Ricemath_Rounding.Float_Helpers;

generic
   type Real is digits <>;
   with package Helpers is new Ricemath_Rounding.Float_Helpers (Real);
package Replay is

   --  The comparison of one replayed value with its fixture text, as in the
   --  Rust and Go replays: the fixture value is read once with the helper
   --  Parse, and the result must have the same sign and the same relative
   --  error bound (Tolerance; 0.0 means the same value).

   type Outcome is record
      Same     : Boolean;
      Relative : Long_Float;
   end record;

   function Compare
     (Got : Real; Want : String; Tolerance : Long_Float := 0.0)
      return Outcome;
   --  Same is False when Want is not a number, or the sign differs, or the
   --  relative error is above Tolerance.

end Replay;
