package body Ricemath_Rounding.Figures with
    SPARK_Mode => Off
is

   use type Interfaces.Unsigned_32;

   function Round_Significant
     (X       : Real;
      Figures : Interfaces.Unsigned_32;
      Rule    : Mode;
      How     : Reading) return Places.Result
   is
      Name   : constant String := "round_significant";
      Number : Places.Digits_Text;
      Fits   : Boolean;
      Found  : Boolean;
      First  : Natural;
   begin
      if not Helpers.Is_Finite (X) then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("x"),
               Reason     => To_Text ("must be finite")));
      end if;
      if Figures = 0 then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("figures"),
               Reason     => To_Text ("must be positive")));
      end if;
      Places.Load (Number, Helpers.Absolute (X), How, Fits);
      if not Fits then
         return
           (Ok      => False,
            Failure => (Kind => Overflow, Function_Name => To_Text (Name)));
      end if;
      Places.Significant_Start (Number, Found, First);
      if not Found or else Figures > Interfaces.Unsigned_32 (Number.Len) then
         --  Zero, or more figures than digits: nothing is dropped.
         return (Ok => True, Value => X);
      end if;
      declare
         Cut : constant Natural := First + Natural (Figures);
      begin
         return
           Places.Round
             (Number, X, Cut, Places.Point_At (Number) - Cut, Rule, Name);
      end;
   end Round_Significant;

end Ricemath_Rounding.Figures;
