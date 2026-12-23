with Ada.Characters.Handling;

package body Ricemath_Rounding.Float_Helpers with
    SPARK_Mode => Off
is

   Zero : constant Real := 0.0;
   One  : constant Real := 1.0;

   function Infinity (Negative : Boolean) return Real;

   function Infinity (Negative : Boolean) return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      --  Computed at run time: the product of the largest value is infinite.
      return (if Negative then -Big else Big);
   end Infinity;

   function Is_Negative (Item : Real) return Boolean
   is (Item < Zero or else (Item = Zero and then One / Item < Zero));

   function Is_Finite (Item : Real) return Boolean
   is (Item = Item and then Item - Item = Zero);

   function Absolute (Item : Real) return Real is
   begin
      if Item /= Item then
         return Item;
      elsif Is_Negative (Item) then
         return -Item;
      else
         return Item;
      end if;
   end Absolute;

   function Negate (Item : Real) return Real
   is (-Item);

   function Epsilon return Real is
      Step : Real := One;
   begin
      while One + Step / 2.0 > One loop
         Step := Step / 2.0;
      end loop;
      return Step;
   end Epsilon;

   function Special (Text : String) return Parsed;

   function Special (Text : String) return Parsed is
      Lower    : constant String := Ada.Characters.Handling.To_Lower (Text);
      Start    : Positive := Lower'First;
      Negative : Boolean := False;
   begin
      if Lower (Start) in '+' | '-' then
         Negative := Lower (Start) = '-';
         Start := Start + 1;
      end if;
      declare
         Word : constant String := Lower (Start .. Lower'Last);
      begin
         if Word = "inf" or else Word = "infinity" then
            return (Valid => True, Value => Infinity (Negative));
         elsif Word = "nan" then
            return
              (Valid => True,
               Value  => Infinity (False) - Infinity (False));
         end if;
      end;
      return (Valid => False);
   end Special;

   function Parse (Text : String) return Parsed is
   begin
      if Text'Length = 0 or else Text (Text'First) = ' '
        or else Text (Text'Last) = ' '
      then
         return (Valid => False);
      end if;
      declare
         Words : constant Parsed := Special (Text);
      begin
         if Words.Valid then
            return Words;
         end if;
      end;
      return (Valid => True, Value => Real'Value (Text));
   exception
      when Constraint_Error =>
         --  Real'Value fails for a text that is too large and for bad text.
         --  A well formed large number gives an infinity, as in Rust.
         declare
            Digits_Only : Boolean := True;
         begin
            for C of Text loop
               if C not in '0' .. '9' | '.' | 'e' | 'E' | '+' | '-' | '_' then
                  Digits_Only := False;
               end if;
            end loop;
            if Digits_Only and then Text'Length > 1 then
               for I in Text'Range loop
                  if Text (I) in 'e' | 'E' then
                     if I < Text'Last and then Text (I + 1) = '-' then
                        return (Valid => True, Value => Zero);
                     end if;
                  end if;
               end loop;
               return
                 (Valid => True,
                  Value  => Infinity (Text (Text'First) = '-'));
            end if;
         end;
         return (Valid => False);
   end Parse;

end Ricemath_Rounding.Float_Helpers;
