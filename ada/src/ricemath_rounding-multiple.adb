package body Ricemath_Rounding.Multiple
  with SPARK_Mode => Off
is

   subtype Limb is Interfaces.Unsigned_32;
   subtype Wide is Interfaces.Unsigned_64;

   Limb_Count : constant := 192;
   --  Number of 32-bit limbs of the fixed integer.

   Digit_Room : constant := 1900;
   --  Room for the decimal digits of the fixed integer.

   type Limb_Array is array (0 .. Limb_Count - 1) of Limb;

   --  An unsigned integer of 6144 bits. An operation that needs more bits
   --  sets Ok to False.
   type Big is record
      Limbs : Limb_Array := [others => 0];
   end record;

   --  A float size as Mantissa * Base ** Exponent, with Base 2 (Exact) or
   --  10 (Shortest).
   type Parts is record
      Mantissa : Wide := 0;
      Exponent : Integer := 0;
   end record;

   function Image_Int (Item : Integer) return String;
   function From_U64 (Value : Wide) return Big;
   function Is_Zero (Item : Big) return Boolean;
   function Top (Item : Big) return Natural;
   function Bit_Length (Item : Big) return Natural;
   function Bit (Item : Big; Index : Natural) return Boolean;
   procedure Set_Bit (Item : in out Big; Index : Natural);
   procedure Shift_Left
     (Item : in out Big; Count : Natural; Ok : in out Boolean);
   procedure Mul_Small (Item : in out Big; Factor : Limb; Carry : out Wide);
   procedure Mul_U64 (Item : in out Big; Factor : Wide; Ok : in out Boolean);
   procedure Mul_Pow
     (Item : in out Big; Base : Wide; Count : Natural; Ok : in out Boolean);
   procedure Add_One (Item : in out Big; Ok : in out Boolean);
   function Compare (Left, Right : Big; K : Natural) return Integer;
   procedure Subtract (Item : in out Big; Other : Big; K : Natural);
   procedure Double_In (Item : in out Big; Low_Bit : Boolean; K : Natural);
   procedure Divide_Small
     (Item : in out Big; Divisor : Limb; Remainder : out Limb);
   procedure Divide
     (Item : Big; Divisor : Big; K : Natural; Quotient, Rest : out Big);
   procedure Split
     (X : Real; How : Reading; Item : out Parts; Ok : out Boolean);
   function Decimal (Item : Big) return String;
   function Magnitude (Item : Whole) return Wide;
   procedure Align
     (Top_Part, Bottom_Part : in out Big;
      Gap                   : Integer;
      How                   : Reading;
      Ok                    : in out Boolean);
   procedure Binary_Size
     (Item : Big; Shift : Integer; Size : out Real; Ok : in out Boolean);
   procedure Scale_Back
     (Quotient : in out Big;
      Step     : Parts;
      How      : Reading;
      Size     : out Real;
      Ok       : in out Boolean);
   procedure Multiple_Of
     (X, Step : Real;
      Rule    : Mode;
      How     : Reading;
      Size    : out Real;
      Ok      : out Boolean);

   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_64;

   function Image_Int (Item : Integer) return String is
      Text : constant String := Integer'Image (Item);
   begin
      return (if Item < 0 then Text else Text (Text'First + 1 .. Text'Last));
   end Image_Int;

   function From_U64 (Value : Wide) return Big is
      Item : Big;
   begin
      Item.Limbs (0) := Limb (Value and 16#FFFF_FFFF#);
      Item.Limbs (1) := Limb (Value / 2**32);
      return Item;
   end From_U64;

   function Is_Zero (Item : Big) return Boolean
   is (for all L of Item.Limbs => L = 0);

   --  The number of limbs up to the highest nonzero one.
   function Top (Item : Big) return Natural is
   begin
      for I in reverse Item.Limbs'Range loop
         if Item.Limbs (I) /= 0 then
            return I + 1;
         end if;
      end loop;
      return 0;
   end Top;

   function Bit_Length (Item : Big) return Natural is
      Count : constant Natural := Top (Item);
      High  : Natural := 0;
   begin
      if Count = 0 then
         return 0;
      end if;
      while High < 32 and then Item.Limbs (Count - 1) / 2**High /= 0 loop
         High := High + 1;
      end loop;
      return (Count - 1) * 32 + High;
   end Bit_Length;

   function Bit (Item : Big; Index : Natural) return Boolean
   is (Index / 32 < Limb_Count
       and then (Item.Limbs (Index / 32) / 2**(Index mod 32)) mod 2 = 1);

   procedure Set_Bit (Item : in out Big; Index : Natural) is
   begin
      Item.Limbs (Index / 32) :=
        Item.Limbs (Index / 32) or Limb (2**(Index mod 32));
   end Set_Bit;

   procedure Shift_Left
     (Item : in out Big; Count : Natural; Ok : in out Boolean)
   is
      Old   : constant Big := Item;
      Words : constant Natural := Count / 32;
      Bits  : constant Natural := Count mod 32;

      function Back (I, Skip : Integer) return Limb
      is (if I - Skip >= 0 then Old.Limbs (I - Skip) else 0);
   begin
      if Is_Zero (Item) then
         return;
      end if;
      if Bit_Length (Item) + Count > Limb_Count * 32 then
         Ok := False;
         return;
      end if;
      for I in Item.Limbs'Range loop
         Item.Limbs (I) :=
           (if Bits = 0
            then Back (I, Words)
            else
              Interfaces.Shift_Left (Back (I, Words), Bits)
              or Interfaces.Shift_Right (Back (I, Words + 1), 32 - Bits));
      end loop;
   end Shift_Left;

   --  Multiplies by a factor of less than 2**32.
   procedure Mul_Small (Item : in out Big; Factor : Limb; Carry : out Wide) is
      Cur : Wide;
   begin
      Carry := 0;
      for L of Item.Limbs loop
         Cur := Wide (L) * Wide (Factor) + Carry;
         L := Limb (Cur and 16#FFFF_FFFF#);
         Carry := Cur / 2**32;
      end loop;
   end Mul_Small;

   procedure Mul_U64 (Item : in out Big; Factor : Wide; Ok : in out Boolean) is
      High  : Big := Item;
      Carry : Wide;
      Extra : Wide;
      Sum   : Wide;
   begin
      Mul_Small (Item, Limb (Factor and 16#FFFF_FFFF#), Carry);
      Ok := Ok and then Carry = 0;
      if Factor >= 2**32 then
         Mul_Small (High, Limb (Factor / 2**32), Extra);
         Ok := Ok and then Extra = 0 and then High.Limbs (Limb_Count - 1) = 0;
         Carry := 0;
         for I in 1 .. Limb_Count - 1 loop
            Sum := Wide (Item.Limbs (I)) + Wide (High.Limbs (I - 1)) + Carry;
            Item.Limbs (I) := Limb (Sum and 16#FFFF_FFFF#);
            Carry := Sum / 2**32;
         end loop;
         Ok := Ok and then Carry = 0;
      end if;
   end Mul_U64;

   --  Multiplies by Base to the power Count; Base is 5 or 10.
   procedure Mul_Pow
     (Item : in out Big; Base : Wide; Count : Natural; Ok : in out Boolean)
   is
      Step  : constant Natural := (if Base = 5 then 13 else 9);
      Chunk : constant Wide := Base**Step;
      Left  : Natural := Count;
   begin
      while Left >= Step and then Ok loop
         Mul_U64 (Item, Chunk, Ok);
         Left := Left - Step;
      end loop;
      if Ok then
         Mul_U64 (Item, Base**Left, Ok);
      end if;
   end Mul_Pow;

   procedure Add_One (Item : in out Big; Ok : in out Boolean) is
   begin
      for L of Item.Limbs loop
         L := L + 1;
         if L /= 0 then
            return;
         end if;
      end loop;
      Ok := False;
   end Add_One;

   --  Compares the first K limbs: -1, 0 or 1.
   function Compare (Left, Right : Big; K : Natural) return Integer is
   begin
      for I in reverse 0 .. K - 1 loop
         if Left.Limbs (I) < Right.Limbs (I) then
            return -1;
         elsif Left.Limbs (I) > Right.Limbs (I) then
            return 1;
         end if;
      end loop;
      return 0;
   end Compare;

   --  Subtracts Other from the first K limbs; Other is not greater.
   procedure Subtract (Item : in out Big; Other : Big; K : Natural) is
      Borrow : Wide := 0;
      Diff   : Wide;
   begin
      for I in 0 .. K - 1 loop
         Diff :=
           Wide (Item.Limbs (I)) + 2**32 - Wide (Other.Limbs (I)) - Borrow;
         Item.Limbs (I) := Limb (Diff and 16#FFFF_FFFF#);
         Borrow := 1 - Diff / 2**32;
      end loop;
   end Subtract;

   --  Doubles the first K limbs and adds Low_Bit.
   procedure Double_In (Item : in out Big; Low_Bit : Boolean; K : Natural) is
      Carry : Limb := (if Low_Bit then 1 else 0);
      Next  : Limb;
   begin
      for I in 0 .. K - 1 loop
         Next := Item.Limbs (I) / 2**31;
         Item.Limbs (I) := Interfaces.Shift_Left (Item.Limbs (I), 1) or Carry;
         Carry := Next;
      end loop;
   end Double_In;

   procedure Divide_Small
     (Item : in out Big; Divisor : Limb; Remainder : out Limb)
   is
      Rest : Wide := 0;
      Cur  : Wide;
   begin
      for I in reverse Item.Limbs'Range loop
         Cur := Rest * 2**32 + Wide (Item.Limbs (I));
         Item.Limbs (I) := Limb (Cur / Wide (Divisor));
         Rest := Cur mod Wide (Divisor);
      end loop;
      Remainder := Limb (Rest);
   end Divide_Small;

   --  Quotient and remainder; Divisor is not zero and K limbs hold twice
   --  the divisor.
   procedure Divide
     (Item : Big; Divisor : Big; K : Natural; Quotient, Rest : out Big) is
   begin
      Quotient := (Limbs => [others => 0]);
      Rest := (Limbs => [others => 0]);
      for I in reverse 0 .. Bit_Length (Item) - 1 loop
         Double_In (Rest, Bit (Item, I), K);
         if Compare (Rest, Divisor, K) >= 0 then
            Subtract (Rest, Divisor, K);
            Set_Bit (Quotient, I);
         end if;
      end loop;
   end Divide;

   --  Splits a positive finite float. Ok is False when the text does not
   --  give a mantissa that fits in 64 bits.
   procedure Split
     (X : Real; How : Reading; Item : out Parts; Ok : out Boolean)
   is
      Value  : constant Long_Float := Long_Float (X);
      Number : Places.Digits_Text;
      First  : Natural := 0;
      Last   : Natural := 0;
      Fits   : Boolean;
   begin
      Item := (Mantissa => 0, Exponent => 0);
      Ok := True;
      if How = Exact then
         --  Every Float widens to Long_Float with no rounding.
         Item.Mantissa :=
           Wide (Long_Float'Scaling (Long_Float'Fraction (Value), 53));
         Item.Exponent := Long_Float'Exponent (Value) - 53;
         while Item.Exponent < -1074 loop
            Item.Mantissa := Item.Mantissa / 2;
            Item.Exponent := Item.Exponent + 1;
         end loop;
         return;
      end if;
      Places.Load (Number, X, How, Fits);
      for I in 1 .. Number.Len loop
         if Number.Text (I) in '1' .. '9' then
            Last := I;
            if First = 0 then
               First := I;
            end if;
         end if;
      end loop;
      Ok := Fits and then First > 0 and then Last - First < 19;
      if Ok then
         for I in First .. Last loop
            Item.Mantissa :=
              Item.Mantissa * 10 + Wide (Character'Pos (Number.Text (I)) - 48);
         end loop;
         Item.Exponent := Places.Point_At (Number) - Last;
      end if;
   end Split;

   --  The decimal digits of Item without leading zeros ("0" for zero).
   function Decimal (Item : Big) return String is
      Work  : Big := Item;
      Text  : String (1 .. Digit_Room) := [others => '0'];
      Where : Natural := Digit_Room;
      Chunk : Limb;
   begin
      while not Is_Zero (Work) loop
         Divide_Small (Work, 1_000_000_000, Chunk);
         for Unused in 1 .. 9 loop
            Text (Where) := Character'Val (48 + Chunk mod 10);
            Where := Where - 1;
            Chunk := Chunk / 10;
         end loop;
      end loop;
      for I in Where + 1 .. Digit_Room loop
         if Text (I) /= '0' then
            return Text (I .. Digit_Room);
         end if;
      end loop;
      return "0";
   end Decimal;

   --  Scales the dividend or the divisor so that both have the same unit.
   procedure Align
     (Top_Part, Bottom_Part : in out Big;
      Gap                   : Integer;
      How                   : Reading;
      Ok                    : in out Boolean) is
   begin
      if How = Exact then
         if Gap >= 0 then
            Shift_Left (Top_Part, Gap, Ok);
         else
            Shift_Left (Bottom_Part, -Gap, Ok);
         end if;
      elsif Gap >= 0 then
         Mul_Pow (Top_Part, 10, Gap, Ok);
      else
         Mul_Pow (Bottom_Part, 10, -Gap, Ok);
      end if;
   end Align;

   --  The quotient scaled back by the step, as a decimal text with an
   --  exponent, and read as a float.
   --  Size := Item * 2 ** Shift rounded to the nearest float, ties to even.
   --  Ok is False when the result is not finite.
   procedure Binary_Size
     (Item : Big; Shift : Integer; Size : out Real; Ok : in out Boolean)
   is
      Length    : constant Natural := Bit_Length (Item);
      Floor_Exp : constant Integer :=
        Real'Machine_Emin - Real'Machine_Mantissa;
      Wanted    : constant Integer :=
        Integer'Max (Shift + Length - Real'Machine_Mantissa, Floor_Exp);
      Drop      : constant Integer := Integer'Max (Wanted - Shift, 0);
      Mant      : Wide := 0;
      Sticky    : Boolean := False;
   begin
      Size := 0.0;
      if Length = 0 then
         return;
      end if;
      for I in reverse Drop .. Length - 1 loop
         Mant := Mant * 2 + (if Bit (Item, I) then 1 else 0);
      end loop;
      if Drop > 0 then
         for I in 0 .. Drop - 2 loop
            Sticky := Sticky or else Bit (Item, I);
         end loop;
         if Bit (Item, Drop - 1) and then (Sticky or else Mant mod 2 = 1) then
            Mant := Mant + 1;
         end if;
      end if;
      declare
         Place : constant Integer := Shift + Drop;
         Width : Natural := 0;
      begin
         while Width < 64 and then Mant / 2**Width /= 0 loop
            Width := Width + 1;
         end loop;
         if Width + Place > Real'Machine_Emax then
            Ok := False;
         elsif Mant /= 0 then
            Size := Real'Scaling (Real (Mant), Place);
         end if;
      end;
   end Binary_Size;

   procedure Scale_Back
     (Quotient : in out Big;
      Step     : Parts;
      How      : Reading;
      Size     : out Real;
      Ok       : in out Boolean)
   is
      Shift : constant Integer := Step.Exponent;
   begin
      Size := 0.0;
      Mul_U64 (Quotient, Step.Mantissa, Ok);
      if not Ok then
         return;
      end if;
      if How = Exact then
         --  The value is Quotient * 2 ** Shift. It is rounded to the nearest
         --  float here with ties to even: a decimal text of it would go
         --  through the text reader of the Ada runtime, which can be one
         --  bit off for a long text.
         Binary_Size (Quotient, Shift, Size, Ok);
         return;
      end if;
      declare
         Parsed : constant Helpers.Parsed :=
           Helpers.Parse (Decimal (Quotient) & "e" & Image_Int (Shift));
      begin
         Ok := Parsed.Valid and then Helpers.Is_Finite (Parsed.Value);
         if Ok then
            Size := Parsed.Value;
         end if;
      end;
   end Scale_Back;

   --  The nearest float to the rounded multiple of the sizes. Ok is False
   --  when a buffer is too small or the result is not finite.
   procedure Multiple_Of
     (X, Step : Real;
      Rule    : Mode;
      How     : Reading;
      Size    : out Real;
      Ok      : out Boolean)
   is
      A, S              : Parts;
      Dividend, Divisor : Big;
      Quotient, Rest    : Big;
      Zero, Good        : Boolean;
      Half              : Places.Half_Kind;
      K                 : Natural;
   begin
      Size := 0.0;
      Split (Helpers.Absolute (X), How, A, Ok);
      Split (Step, How, S, Good);
      Ok := Ok and then Good;
      if not Ok then
         return;
      end if;
      Dividend := From_U64 (A.Mantissa);
      Divisor := From_U64 (S.Mantissa);
      Align (Dividend, Divisor, A.Exponent - S.Exponent, How, Ok);
      if not Ok then
         return;
      end if;
      K := Top (Divisor) + 1;
      Divide (Dividend, Divisor, K, Quotient, Rest);
      Zero := Is_Zero (Rest);
      Double_In (Rest, False, K);
      Half :=
        (case Compare (Rest, Divisor, K) is
           when -1     => Places.Less,
           when 0      => Places.Equal,
           when others => Places.Greater);
      if Places.Increments
           (Rule, Helpers.Is_Negative (X), Bit (Quotient, 0), Half, Zero)
      then
         Add_One (Quotient, Ok);
      end if;
      Scale_Back (Quotient, S, How, Size, Ok);
   end Multiple_Of;

   function Round_To_Multiple
     (X : Real; Step : Real; Rule : Mode; How : Reading) return Places.Result
   is
      Name : constant String := "round_to_multiple";
      Size : Real;
      Ok   : Boolean;
   begin
      if not Helpers.Is_Finite (X) then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("x"),
               Reason     => To_Text ("must be finite")));
      end if;
      if not Helpers.Is_Finite (Step) or else Step <= 0.0 then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("step"),
               Reason     =>
                 To_Text ("must be finite and greater than zero")));
      end if;
      if Helpers.Absolute (X) <= 0.0 then
         return (Ok => True, Value => X);
      end if;
      Multiple_Of (X, Step, Rule, How, Size, Ok);
      if not Ok then
         return
           (Ok      => False,
            Failure => (Kind => Overflow, Function_Name => To_Text (Name)));
      end if;
      return
        (Ok    => True,
         Value =>
           (if Helpers.Is_Negative (X) then Helpers.Negate (Size) else Size));
   end Round_To_Multiple;

   --  The size of a whole number as an unsigned value (also for 'First).
   function Magnitude (Item : Whole) return Wide
   is (if Item < 0 then Wide (-(Item + 1)) + 1 else Wide (Item));

   function Divide_Rounded
     (A : Whole; B : Whole; Rule : Mode) return Whole_Result
   is
      Negative : constant Boolean := (A < 0) /= (B < 0);
      Size_A   : constant Wide := Magnitude (A);
      Size_B   : constant Wide := Magnitude (B);
      Quotient : Wide;
      Rest     : Wide;
      Half     : Places.Half_Kind;
   begin
      if B = 0 then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("b"),
               Reason     => To_Text ("must not be zero")));
      end if;
      Quotient := Size_A / Size_B;
      Rest := Size_A mod Size_B;
      --  The rest is less than Size_B, at most 2**63: doubling fits.
      Half :=
        (if Rest * 2 < Size_B
         then Places.Less
         elsif Rest * 2 = Size_B
         then Places.Equal
         else Places.Greater);
      if Places.Increments (Rule, Negative, Quotient mod 2 = 1, Half, Rest = 0)
      then
         Quotient := Quotient + 1;
      end if;
      if Negative and then Quotient <= 2**63 then
         return
           (Ok    => True,
            Value =>
              (if Quotient = 2**63 then Whole'First else -Whole (Quotient)));
      elsif not Negative and then Quotient < 2**63 then
         return (Ok => True, Value => Whole (Quotient));
      end if;
      return
        (Ok      => False,
         Failure =>
           (Kind => Overflow, Function_Name => To_Text ("divide_rounded")));
   end Divide_Rounded;

end Ricemath_Rounding.Multiple;
