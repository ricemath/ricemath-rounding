package body Ricemath_Rounding.Decimals
  with SPARK_Mode => Off
is

   Fraction_Places : constant := 1074;
   --  Fraction digits of the exact reading.

   type Half_Kind is (Less, Equal, Greater);

   subtype Buffer is String (1 .. Size);

   --  The exact digits of a value: Int_Len integer digits, then the
   --  fraction digits, with no padding.
   type Expansion is record
      Text    : Buffer := [others => '0'];
      Len     : Natural := 0;
      Int_Len : Natural := 0;
   end record;

   type Limbs is array (1 .. 800) of Natural;

   function Image_Int (Item : Integer) return String;

   procedure Multiply
     (Item : in out Limbs; Count : in out Natural; Factor : Long_Long_Integer);

   procedure Split
     (Item : Real; Mantissa : out Long_Long_Integer; Power : out Integer);

   procedure Expand (Item : Real; Result : out Expansion);

   procedure Exact_Text
     (Item : Expansion; Raw : out Buffer; Last : out Natural);

   procedure Leading
     (Item  : Expansion;
      First : Positive;
      Count : Positive;
      Part  : out String;
      Point : out Integer);

   procedure Plain
     (Part : String; Point : Integer; Raw : out Buffer; Last : out Natural);

   procedure Shortest_Text
     (Item : Expansion; Size_Of : Real; Raw : out Buffer; Last : out Natural);

   procedure Dropped
     (Item : Digits_Text;
      Cut  : Natural;
      Half : out Half_Kind;
      Zero : out Boolean);

   function Fail (Name : String) return Result;

   function Image_Int (Item : Integer) return String is
      Text : constant String := Integer'Image (Item);
   begin
      return (if Item < 0 then Text else Text (Text'First + 1 .. Text'Last));
   end Image_Int;

   --  Multiplies the decimal number (little endian digits) by Factor.
   procedure Multiply
     (Item : in out Limbs; Count : in out Natural; Factor : Long_Long_Integer)
   is
      Carry : Long_Long_Integer := 0;
      Value : Long_Long_Integer;
   begin
      for I in 1 .. Count loop
         Value := Long_Long_Integer (Item (I)) * Factor + Carry;
         Item (I) := Natural (Value mod 10);
         Carry := Value / 10;
      end loop;
      while Carry > 0 loop
         Count := Count + 1;
         Item (Count) := Natural (Carry mod 10);
         Carry := Carry / 10;
      end loop;
   end Multiply;

   --  The value is Mantissa * 2**Power, in lowest terms for a negative
   --  Power.
   procedure Split
     (Item : Real; Mantissa : out Long_Long_Integer; Power : out Integer) is
   begin
      if Item = 0.0 then
         Mantissa := 0;
         Power := 0;
         return;
      end if;
      Mantissa :=
        Long_Long_Integer
          (Real'Scaling (Real'Fraction (Item), Real'Machine_Mantissa));
      Power := Real'Exponent (Item) - Real'Machine_Mantissa;
      while Power < 0 and then Mantissa mod 2 = 0 loop
         Mantissa := Mantissa / 2;
         Power := Power + 1;
      end loop;
   end Split;

   procedure Expand (Item : Real; Result : out Expansion) is
      Number   : Limbs := [others => 0];
      Count    : Natural := 1;
      Mantissa : Long_Long_Integer;
      Power    : Integer;
      Places   : Natural := 0;
      Left     : Natural;
   begin
      Split (Item, Mantissa, Power);
      if Mantissa > 0 then
         Count := 0;
         while Mantissa > 0 loop
            Count := Count + 1;
            Number (Count) := Natural (Mantissa mod 10);
            Mantissa := Mantissa / 10;
         end loop;
      end if;
      if Power >= 0 then
         Left := Power;
         while Left > 0 loop
            Multiply (Number, Count, 2**Natural'Min (Left, 30));
            Left := Left - Natural'Min (Left, 30);
         end loop;
      else
         Places := -Power;
         Left := Places;
         while Left > 0 loop
            Multiply (Number, Count, 5**Natural'Min (Left, 13));
            Left := Left - Natural'Min (Left, 13);
         end loop;
      end if;
      --  Most significant digit first; the fraction has Places digits.
      Result.Int_Len := (if Count > Places then Count - Places else 1);
      Result.Len := Result.Int_Len + Places;
      for I in 1 .. Result.Len loop
         declare
            --  Position from the right, counting from 1.
            From_Right : constant Integer := Result.Len - I + 1;
         begin
            Result.Text (I) :=
              (if From_Right <= Count
               then Character'Val (Character'Pos ('0') + Number (From_Right))
               else '0');
         end;
      end loop;
   end Expand;

   --  Writes the exact reading: all digits, a point and 1074 fraction
   --  digits.
   procedure Exact_Text
     (Item : Expansion; Raw : out Buffer; Last : out Natural) is
   begin
      Last := 0;
      for I in 1 .. Item.Int_Len loop
         Last := Last + 1;
         Raw (Last) := Item.Text (I);
      end loop;
      Last := Last + 1;
      Raw (Last) := '.';
      for I in Item.Int_Len + 1 .. Item.Len loop
         Last := Last + 1;
         Raw (Last) := Item.Text (I);
      end loop;
      for I in 1 .. Fraction_Places - (Item.Len - Item.Int_Len) loop
         Last := Last + 1;
         Raw (Last) := '0';
      end loop;
   end Exact_Text;

   --  The first Count significant digits of the expansion, rounded to
   --  nearest (a tie goes to the even digit). Point is the number of digits
   --  of the result before the decimal point.
   procedure Leading
     (Item  : Expansion;
      First : Positive;
      Count : Positive;
      Part  : out String;
      Point : out Integer)
   is
      Rest : Boolean := False;
      Next : Character := '0';
      Up   : Boolean;
   begin
      for I in 1 .. Count loop
         Part (I) :=
           (if First + I - 1 <= Item.Len
            then Item.Text (First + I - 1)
            else '0');
      end loop;
      Point := Item.Int_Len - (First - 1);
      if First + Count <= Item.Len then
         Next := Item.Text (First + Count);
         for I in First + Count + 1 .. Item.Len loop
            Rest := Rest or else Item.Text (I) /= '0';
         end loop;
      end if;
      Up :=
        Next > '5'
        or else (Next = '5'
                 and then (Rest
                           or else Character'Pos (Part (Count)) mod 2 = 1));
      if Up then
         for I in reverse 1 .. Count loop
            if Part (I) = '9' then
               Part (I) := '0';
            else
               Part (I) := Character'Succ (Part (I));
               return;
            end if;
         end loop;
         Part (Part'First) := '1';
         Point := Point + 1;
      end if;
   end Leading;

   --  Writes the digits in plain notation, as Rust Display does.
   procedure Plain
     (Part : String; Point : Integer; Raw : out Buffer; Last : out Natural)
   is
      Used : Natural := Part'Length;
   begin
      Last := 0;
      while Used > 1 and then Part (Part'First + Used - 1) = '0' loop
         Used := Used - 1;
      end loop;
      if Point <= 0 then
         Raw (1 .. 2) := "0.";
         Last := 2;
         for I in 1 .. -Point loop
            Last := Last + 1;
            Raw (Last) := '0';
         end loop;
      end if;
      for I in 1 .. Used loop
         Last := Last + 1;
         Raw (Last) := Part (Part'First + I - 1);
         if I = Point and then I < Used then
            Last := Last + 1;
            Raw (Last) := '.';
         end if;
      end loop;
      for I in Used + 1 .. Point loop
         Last := Last + 1;
         Raw (Last) := '0';
      end loop;
   end Plain;

   procedure Shortest_Text
     (Item : Expansion; Size_Of : Real; Raw : out Buffer; Last : out Natural)
   is
      First : Natural := 0;
      Part  : String (1 .. 24);
      Point : Integer;
   begin
      for I in 1 .. Item.Len loop
         if First = 0 and then Item.Text (I) /= '0' then
            First := I;
         end if;
      end loop;
      if First = 0 then
         Raw (1) := '0';
         Last := 1;
         return;
      end if;
      for Count in 1 .. Part'Last loop
         Leading (Item, First, Count, Part (1 .. Count), Point);
         declare
            Text   : constant String :=
              Part (1 .. Count) & "e" & Image_Int (Point - Count);
            Parsed : constant Helpers.Parsed := Helpers.Parse (Text);
         begin
            if Parsed.Valid and then Parsed.Value = Size_Of then
               Plain (Part (1 .. Count), Point, Raw, Last);
               return;
            end if;
         end;
      end loop;
      Plain (Part, Point, Raw, Last);
   end Shortest_Text;

   procedure Load
     (Item      : out Digits_Text;
      Item_Size : Real;
      How       : Reading;
      Fits      : out Boolean)
   is
      Parts : Expansion;
      Raw   : Buffer;
      Last  : Natural;
   begin
      Item := (others => <>);
      Expand (Item_Size, Parts);
      case How is
         when Exact    =>
            Exact_Text (Parts, Raw, Last);

         when Shortest =>
            Shortest_Text (Parts, Item_Size, Raw, Last);
      end case;
      Fits := Last + 1 <= Size;
      if not Fits then
         return;
      end if;
      Item.Text (1) := '0';
      Item.Len := 1;
      for I in 1 .. Last loop
         if Raw (I) = '.' then
            Item.Point := Item.Len;
         else
            Item.Len := Item.Len + 1;
            Item.Text (Item.Len) := Raw (I);
         end if;
      end loop;
   end Load;

   function Point_At (Item : Digits_Text) return Natural
   is (if Item.Point < 0 then Item.Len else Item.Point);

   procedure Significant_Start
     (Item : Digits_Text; Found : out Boolean; First : out Natural) is
   begin
      Found := False;
      First := 0;
      for I in 1 .. Item.Len loop
         if Item.Text (I) /= '0' then
            Found := True;
            First := I - 1;
            return;
         end if;
      end loop;
   end Significant_Start;

   --  The dropped part (from the digit Cut) against one half, and whether
   --  it is 0.
   procedure Dropped
     (Item : Digits_Text;
      Cut  : Natural;
      Half : out Half_Kind;
      Zero : out Boolean)
   is
      First : Character := '0';
      Rest  : Boolean := False;
   begin
      if Cut < Item.Len then
         First := Item.Text (Cut + 1);
         for I in Cut + 2 .. Item.Len loop
            Rest := Rest or else Item.Text (I) /= '0';
         end loop;
      end if;
      Half :=
        (if First > '5' or else (First = '5' and then Rest)
         then Greater
         elsif First = '5'
         then Equal
         else Less);
      Zero := First = '0' and then not Rest;
   end Dropped;

   --  True when the kept digits go up by one unit (Rust: increments).
   function Increments
     (Rule     : Mode;
      Negative : Boolean;
      Odd      : Boolean;
      Half     : Half_Kind;
      Zero     : Boolean) return Boolean
   is (case Rule is
         when Half_Even => Half = Greater or else (Half = Equal and Odd),
         when Half_Up   => Half /= Less,
         when Half_Down => Half = Greater,
         when Up        => not Zero,
         when Down      => False,
         when Ceiling   => not Zero and then not Negative,
         when Floor     => not Zero and then Negative);

   function Fail (Name : String) return Result
   is (Ok      => False,
       Failure => (Kind => Overflow, Function_Name => To_Text (Name)));

   function Round
     (Item          : Digits_Text;
      X             : Real;
      Cut           : Integer;
      Exponent      : Integer;
      Rule          : Mode;
      Function_Name : String) return Result
   is
      Work     : Digits_Text := Item;
      Half     : Half_Kind := Less;
      Zero     : Boolean;
      Kept     : Natural := 0;
      Odd      : Boolean;
      Negative : constant Boolean := Helpers.Is_Negative (X);
   begin
      if Cut >= Work.Len then
         return (Ok => True, Value => X);
      end if;
      --  With no digit kept, the dropped part starts with a 0: it is less
      --  than one half.
      if Cut < 0 then
         Dropped (Work, 0, Half, Zero);
         Half := Less;
      else
         Kept := Cut;
         Dropped (Work, Kept, Half, Zero);
      end if;
      Odd := Kept > 0 and then Character'Pos (Work.Text (Kept)) mod 2 = 1;
      if Kept = 0 then
         Work.Text (1 .. Work.Len) := [others => '0'];
      end if;
      Kept := Natural'Max (Kept, 1);
      if Increments (Rule, Negative, Odd, Half, Zero) then
         for I in reverse 1 .. Kept loop
            if Work.Text (I) = '9' then
               Work.Text (I) := '0';
            else
               Work.Text (I) := Character'Succ (Work.Text (I));
               exit;
            end if;
         end loop;
      end if;
      declare
         Tail : constant String := "e" & Image_Int (Exponent);
      begin
         if Kept + Tail'Length > Size then
            return Fail (Function_Name);
         end if;
         declare
            Parsed : constant Helpers.Parsed :=
              Helpers.Parse (Work.Text (1 .. Kept) & Tail);
         begin
            if not Parsed.Valid or else not Helpers.Is_Finite (Parsed.Value)
            then
               return Fail (Function_Name);
            end if;
            return
              (Ok    => True,
               Value =>
                 (if Negative
                  then Helpers.Negate (Parsed.Value)
                  else Parsed.Value));
         end;
      end;
   end Round;

   function Round_Decimals
     (X : Real; Decimals : Integer; Rule : Mode; How : Reading) return Result
   is
      Name   : constant String := "round_decimals";
      Number : Digits_Text;
      Fits   : Boolean;
      Point  : Natural;
      Places : Natural;
   begin
      if not Helpers.Is_Finite (X) then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("x"),
               Reason     => To_Text ("must be finite")));
      end if;
      if Decimals < -Max_Decimals or else Decimals > Max_Decimals then
         return
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("decimals"),
               Reason     => To_Text ("must be from -1100 to 1100")));
      end if;
      Load (Number, Helpers.Absolute (X), How, Fits);
      if not Fits then
         return Fail (Name);
      end if;
      Point := Point_At (Number);
      Places := abs Decimals;
      return
        Round
          (Number,
           X,
           (if Decimals >= 0
            then Point + Places
            elsif Point >= Places
            then Point - Places
            else -1),
           -Decimals,
           Rule,
           Name);
   end Round_Decimals;

end Ricemath_Rounding.Decimals;
