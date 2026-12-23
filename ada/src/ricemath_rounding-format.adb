package body Ricemath_Rounding.Format
  with SPARK_Mode => Off
is

   use type Interfaces.Unsigned_32;

   Room : constant := 4000;
   --  Room for the longest text: 1100 places, 309 digits and an exponent.

   --  The text under construction. Full is set when the room is too small.
   type Output is record
      Data : String (1 .. Room);
      Len  : Natural := 0;
      Full : Boolean := False;
   end record;

   procedure Put (Item : in out Output; Part : String);
   procedure Zeros (Item : in out Output; Count : Natural);
   function Image_Int (Item : Integer) return String;
   procedure Part
     (Item  : in out Output;
      Digit : Places.Digits_Text;
      From  : Natural;
      To    : Natural;
      Width : Natural);
   procedure Round_At
     (Digit    : in out Places.Digits_Text;
      Negative : Boolean;
      Cut      : Natural;
      Rule     : Mode);
   procedure Prepare
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      How      : Reading;
      Digit    : out Places.Digits_Text;
      Result   : out Status);
   procedure Finish
     (Item : Output; Buffer : out String; Result : out Status);

   procedure Put (Item : in out Output; Part : String) is
   begin
      if Item.Len + Part'Length > Room then
         Item.Full := True;
      else
         Item.Data (Item.Len + 1 .. Item.Len + Part'Length) := Part;
         Item.Len := Item.Len + Part'Length;
      end if;
   end Put;

   procedure Zeros (Item : in out Output; Count : Natural) is
   begin
      if Count > 0 then
         Put (Item, [1 .. Count => '0']);
      end if;
   end Zeros;

   --  The digits From .. To - 1 (from 0) that exist, then zeros up to Width
   --  characters (Rust: digits).
   procedure Part
     (Item  : in out Output;
      Digit : Places.Digits_Text;
      From  : Natural;
      To    : Natural;
      Width : Natural)
   is
      Last : constant Natural := Natural'Min (To, Digit.Len);
      Used : constant Natural := (if From < Last then Last - From else 0);
   begin
      if Used > 0 then
         Put (Item, Digit.Text (From + 1 .. Last));
      end if;
      Zeros (Item, (if Width > Used then Width - Used else 0));
   end Part;

   --  Rounds the prefix of Cut digits once; later digits are not used
   --  again (Rust: Digits::round_at).
   procedure Round_At
     (Digit    : in out Places.Digits_Text;
      Negative : Boolean;
      Cut      : Natural;
      Rule     : Mode)
   is
      Half : Places.Half_Kind;
      Zero : Boolean;
      Odd  : Boolean;
   begin
      if Cut >= Digit.Len then
         return;
      end if;
      Places.Dropped (Digit, Cut, Half, Zero);
      Odd := Cut > 0 and then Character'Pos (Digit.Text (Cut)) mod 2 = 1;
      if Places.Increments (Rule, Negative, Odd, Half, Zero) then
         for I in reverse 1 .. Cut loop
            if Digit.Text (I) < '9' then
               Digit.Text (I) := Character'Succ (Digit.Text (I));
               exit;
            end if;
            Digit.Text (I) := '0';
         end loop;
      end if;
   end Round_At;

   function Image_Int (Item : Integer) return String is
      Text : constant String := Integer'Image (Item);
   begin
      return (if Item < 0 then Text else Text (Text'First + 1 .. Text'Last));
   end Image_Int;

   --  The checks of the Rust function prepare, in its order.
   procedure Prepare
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      How      : Reading;
      Digit    : out Places.Digits_Text;
      Result   : out Status) is
      Fits : Boolean;
   begin
      Result := (Ok => True, Length => 0);
      if not Helpers.Is_Finite (X) then
         Result :=
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("x"),
               Reason     => To_Text ("must be finite")));
      elsif Decimals > Interfaces.Unsigned_32 (Max_Decimals) then
         Result :=
           (Ok      => False,
            Failure =>
              (Kind       => Invalid_Input,
               Input_Name => To_Text ("decimals"),
               Reason     => To_Text ("must be at most 1100")));
      else
         Places.Load (Digit, Helpers.Absolute (X), How, Fits);
         if not Fits then
            Result :=
              (Ok      => False,
               Failure =>
                 (Kind => Overflow, Function_Name => To_Text ("format")));
         end if;
      end if;
   end Prepare;

   --  Copies the text to the caller buffer and sets the status.
   procedure Finish
     (Item : Output; Buffer : out String; Result : out Status)
   is
      Count : constant Natural := Natural'Min (Item.Len, Buffer'Length);
   begin
      if Count > 0 then
         Buffer (Buffer'First .. Buffer'First + Count - 1) :=
           Item.Data (1 .. Count);
      end if;
      Result :=
        (if Item.Full or else Item.Len > Buffer'Length
         then (Ok => False, Failure => (Kind => Write))
         else (Ok => True, Length => Item.Len));
   end Finish;

   procedure Write_Fixed
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      Rule     : Mode;
      How      : Reading;
      Buffer   : out String;
      Result   : out Status)
   is
      Digit    : Places.Digits_Text;
      Item     : Output;
      Negative : constant Boolean := Helpers.Is_Negative (X);
      Point    : Natural;
      Cut      : Natural;
      First    : Natural;
      Count    : Natural;
   begin
      Prepare (X, Decimals, How, Digit, Result);
      if not Result.Ok then
         return;
      end if;
      Count := Natural (Decimals);
      Point := Places.Point_At (Digit);
      Cut := Point + Count;
      Round_At (Digit, Negative, Cut, Rule);
      if Negative then
         Put (Item, "-");
      end if;
      --  Skip the leading zeros, keep one digit.
      First := (if Point > 0 then Point - 1 else 0);
      for I in 1 .. Point loop
         if Digit.Text (I) /= '0' then
            First := I - 1;
            exit;
         end if;
      end loop;
      Part (Item, Digit, First, Point, Point - First);
      if Count > 0 then
         Put (Item, ".");
         Part (Item, Digit, Point, Cut, Count);
      end if;
      Finish (Item, Buffer, Result);
   end Write_Fixed;

   procedure Write_Scientific
     (X        : Real;
      Decimals : Interfaces.Unsigned_32;
      Rule     : Mode;
      How      : Reading;
      Buffer   : out String;
      Result   : out Status)
   is
      Digit    : Places.Digits_Text;
      Item     : Output;
      Negative : constant Boolean := Helpers.Is_Negative (X);
      Count    : Natural;
      Found    : Boolean;
      First    : Natural;
      Exponent : Integer := 0;
      Carried  : Boolean := False;
   begin
      Prepare (X, Decimals, How, Digit, Result);
      if not Result.Ok then
         return;
      end if;
      Count := Natural (Decimals);
      Places.Significant_Start (Digit, Found, First);
      if Found then
         Exponent := Places.Point_At (Digit) - First - 1;
         Round_At (Digit, Negative, First + Count + 1, Rule);
         if First > 0 and then Digit.Text (First) /= '0' then
            First := First - 1;
            Exponent := Exponent + 1;
            Carried := True;
         end if;
      end if;
      if Negative then
         Put (Item, "-");
      end if;
      if not Found or else Carried then
         Put (Item, (if Found then "1" else "0"));
         if Count > 0 then
            Put (Item, ".");
            Zeros (Item, Count);
         end if;
      else
         Part (Item, Digit, First, First + 1, 1);
         if Count > 0 then
            Put (Item, ".");
            Part (Item, Digit, First + 1, First + 1 + Count, Count);
         end if;
      end if;
      Put (Item, "e" & Image_Int (Exponent));
      Finish (Item, Buffer, Result);
   end Write_Scientific;

end Ricemath_Rounding.Format;
