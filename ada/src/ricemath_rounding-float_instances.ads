with Ricemath_Rounding.Generic_Float;

package Ricemath_Rounding.Float_Instances
  with SPARK_Mode => Off
  --  Off: the instances hold float types.
is

   package For_Float is new Ricemath_Rounding.Generic_Float (Float);

   package For_Long_Float is
     new Ricemath_Rounding.Generic_Float (Long_Float);

end Ricemath_Rounding.Float_Instances;
