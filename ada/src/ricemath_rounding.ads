package Ricemath_Rounding
  with SPARK_Mode => On
is

   Version : constant String := "0.0.0";
   --  Same text as the version of Cargo.toml.

   Max_Decimals : constant := 1100;
   --  The largest number of decimal places, to the right or to the left of
   --  the point (MAX_DECIMALS in src/decimals.rs).

   type Mode is (Half_Even, Half_Up, Half_Down, Up, Down, Ceiling, Floor);

   type Reading is (Exact, Shortest);

   type Status_Kind is (Invalid_Input, Length, Overflow, Write);
   --  One kind for each variant of the Rust Error enum.

   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text (Size : Text_Length := 0) is record
      Data : String (1 .. Size);
   end record;
   --  A name or a reason. Longer text is cut at Max_Text characters.

   function To_Text (Item : String) return Text
   is (Size => Natural'Min (Item'Length, Max_Text),
       Data =>
         Item
           (Item'First
            .. Item'First + Natural'Min (Item'Length, Max_Text) - 1))
   with Pre => Item'Last <= Positive'Last - Max_Text;

   type Error (Kind : Status_Kind := Write) is record
      case Kind is
         when Invalid_Input =>
            Input_Name : Text;
            Reason     : Text;

         when Length =>
            Length_Name : Text;
            Expected    : Natural;
            Found       : Natural;

         when Overflow =>
            Function_Name : Text;

         when Write =>
            null;
      end case;
   end record;

   function Image (Value : Natural) return String
   is (Natural'Image (Value) (2 .. Natural'Image (Value)'Last));
   --  Decimal digits of Value, with no leading space.

   function Message (Item : Error) return String
   is (case Item.Kind is
         when Invalid_Input => Item.Input_Name.Data & ": " & Item.Reason.Data,
         when Length        =>
           Item.Length_Name.Data
           & ": length "
           & Image (Item.Found)
           & ", expected "
           & Image (Item.Expected),
         when Overflow      =>
           Item.Function_Name.Data & ": the value does not fit",
         when Write         => "the writer reported an error");
   --  The Rust Display text of the error.

   generic
      type Real is digits <>;
   package Generic_Float with
       SPARK_Mode => Off
       --  Off: units with float arithmetic are not proved.
   is
      Max_Decimals : constant Integer := Ricemath_Rounding.Max_Decimals;
      --  The same bound for every float type.

      Digits_Of_Real : constant Positive := Real'Digits;
   end Generic_Float;

end Ricemath_Rounding;
