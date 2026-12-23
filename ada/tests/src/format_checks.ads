package Format_Checks is

   --  Checks of src/format.rs and src/multiple.rs in Ada. Each procedure
   --  fails an AUnit assertion on a bad result.

   procedure Check_Format_Replay;
   --  Every fixture row of format_fixed and format_scientific, in f64, and
   --  the rows that f32 holds exactly, in f32.

   procedure Check_Multiple_Replay;
   --  Every fixture row of round_to_multiple and divide_rounded; the rows
   --  that f32 holds exactly with the f32 bound.

   procedure Check_Rust_Ports;
   --  Ports of the Rust tests of tests/format.rs and tests/multiple.rs.

end Format_Checks;
