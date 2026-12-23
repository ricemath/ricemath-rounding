package Decimals_Checks is

   --  Checks of round_decimals and round_significant (src/decimals.rs and
   --  src/figures.rs). Each procedure fails an AUnit assertion on a bad
   --  result.

   procedure Check_Decimals_Replay;
   --  Every fixture row of round_decimals, in f64 and f32.

   procedure Check_Figures_Replay;
   --  Every fixture row of round_significant, in f64, and the rows with
   --  inputs that f32 holds exactly, in f32 with a relative bound.

   procedure Check_Rust_Ports;
   --  Ports of the Rust tests of the two modules, for Float and Long_Float.

end Decimals_Checks;
