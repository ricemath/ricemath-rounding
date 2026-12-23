package Fixture_Checks is

   --  Checks of the fixture reader, the float helpers and the replay helper.
   --  Each procedure fails an AUnit assertion on a bad result.

   procedure Check_Row_Counts;
   --  Row counts equal those of the Go reader (and of MANIFEST).

   procedure Check_Bad_Rows;
   --  A bad row gives an error that names the line.

   procedure Check_Helpers;
   --  Each float helper, for Float and Long_Float.

   procedure Check_Replay;
   --  The fixture values replay through Parse and Compare.

end Fixture_Checks;
