generic
   type Real is digits <>;
package Ricemath_Rounding.Float_Helpers with
    SPARK_Mode => Off
    --  Off: the unit has float arithmetic and is not proved.
is
   --  The operations of the Rust Float trait (src/float.rs). The crate uses
   --  no math function, so no Elementary_Functions instance is needed.

   type Parsed (Valid : Boolean := False) is record
      case Valid is
         when True =>
            Value : Real := 0.0;

         when False =>
            null;
      end case;
   end record;
   --  A decimal text read once, or no value (Rust: Option).

   function Parse (Text : String) return Parsed;
   --  The value of a decimal text. "nan", "inf" and "infinity" (any case,
   --  with a sign) are read; a text that is too large gives an infinity.

   function Is_Finite (Item : Real) return Boolean;
   --  True when the value is neither infinite nor NaN.

   function Is_Negative (Item : Real) return Boolean;
   --  True when the sign bit is set (also -0.0).

   function Absolute (Item : Real) return Real;
   --  The absolute value.

   function Negate (Item : Real) return Real;
   --  The value with the other sign.

   function Epsilon return Real;
   --  The distance from 1 to the next value.
end Ricemath_Rounding.Float_Helpers;
