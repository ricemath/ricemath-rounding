package body Ricemath_Rounding
  with SPARK_Mode => Off
  --  Off: the message builder uses unbounded string concatenation.
is

   function To_Text (Item : String) return Text is
      Last : constant Natural :=
        (if Item'Length > Max_Text then Item'First + Max_Text - 1
         else Item'Last);
      Cut  : constant String := Item (Item'First .. Last);
   begin
      return (Size => Cut'Length, Data => Cut);
   end To_Text;

   function Image (Value : Natural) return String is
      Raw : constant String := Natural'Image (Value);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Image;

   function Message (Item : Error) return String is
   begin
      case Item.Kind is
         when Invalid_Input =>
            return Item.Input_Name.Data & ": " & Item.Reason.Data;

         when Length =>
            return
              Item.Length_Name.Data
              & ": length " & Image (Item.Found)
              & ", expected " & Image (Item.Expected);

         when Overflow =>
            return Item.Function_Name.Data & ": the value does not fit";

         when Write =>
            return "the writer reported an error";
      end case;
   end Message;

end Ricemath_Rounding;
