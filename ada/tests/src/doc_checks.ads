package Doc_Checks is

   --  Checks of docs/ada.md and ada/alire.toml. Each procedure fails an
   --  AUnit assertion on a bad result and names the line of the document.

   procedure Check_Example;
   --  The code block of "## Quick start" equals ada/examples/
   --  rounding_example.adb, and the program prints the text block under it.

   procedure Check_Functions;
   --  Each public function has its own section with all the labels.

   procedure Check_Alire;
   --  ada/alire.toml has every field of the index, a description of at most
   --  72 characters and tags of at most 15 characters.

end Doc_Checks;
