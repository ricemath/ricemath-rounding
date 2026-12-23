generic
   type Real is digits <>;
package Ricemath_Rounding.Generic_Float
  with SPARK_Mode => Off
  --  Off: units with float arithmetic are not proved.
is

   Max_Decimals : constant Integer := Ricemath_Rounding.Max_Decimals;
   --  The same bound for every float type.

   Digits_Of_Real : constant Positive := Real'Digits;

end Ricemath_Rounding.Generic_Float;
