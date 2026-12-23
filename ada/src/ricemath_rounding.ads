package Ricemath_Rounding
  with SPARK_Mode => On
is

   Version : constant String := "0.0.0";
   --  Same text as the version of Cargo.toml.

   Max_Decimals : constant := 1100;
   --  The largest number of decimal places, to the right or to the left of
   --  the point (MAX_DECIMALS in src/decimals.rs).

   type Mode is
     (Half_Even, Half_Up, Half_Down, Up, Down, Ceiling, Floor);

   type Reading is (Exact, Shortest);

   type Status_Kind is (Invalid_Input, Length, Overflow, Write);
   --  One kind for each variant of the Rust Error enum.

   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text (Size : Text_Length := 0) is record
      Data : String (1 .. Size);
   end record;
   --  A name or a reason. Longer text is cut at Max_Text characters.

   function To_Text (Item : String) return Text;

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

   function Message (Item : Error) return String;
   --  The Rust Display text of the error.

end Ricemath_Rounding;
