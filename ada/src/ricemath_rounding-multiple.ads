with Interfaces;
with Ricemath_Rounding.Decimals;
with Ricemath_Rounding.Float_Helpers;

generic
   type Real is digits <>;
   with package Helpers is new Ricemath_Rounding.Float_Helpers (Real);
   with package Places is new Ricemath_Rounding.Decimals (Real, Helpers);
package Ricemath_Rounding.Multiple with
    SPARK_Mode => Off
    --  Off: the unit has float arithmetic and is not proved.
is
   --  Rounding to a multiple of a step, and integer division with a
   --  rounding mode (src/multiple.rs).

   subtype Whole is Interfaces.Integer_64;

   type Whole_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Whole := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A whole number or an error (Rust: Result<i64, Error>).

   function Round_To_Multiple
     (X : Real; Step : Real; Rule : Mode; How : Reading)
      return Places.Result;
   --  Formula: the float nearest to q * Step, where q is the exact ratio
   --  X / Step rounded to a whole number by Rule. The ratio is that of two
   --  decimal numbers (the exact binary values with Exact, the shortest
   --  texts with Shortest) and the decision uses big integers, never a
   --  float division. Units: those of X and Step. Zero keeps the sign of X,
   --  and so does a result that rounds to zero. Errors: Invalid_Input "x"
   --  when X is not finite; Invalid_Input "step" when Step is not finite or
   --  not greater than zero; Overflow when the result is too large for the
   --  type or a buffer of 6144 bits is too small.

   function Divide_Rounded
     (A : Whole; B : Whole; Rule : Mode) return Whole_Result;
   --  Formula: A / B rounded to a whole number by Rule, from the exact
   --  remainder. A tie is a remainder of exactly half of B. Up goes away
   --  from zero, Down toward zero, Ceiling toward positive and Floor toward
   --  negative infinity. Units: none (whole numbers). Errors:
   --  Invalid_Input "b" when B is zero; Overflow when the result does not
   --  fit in 64 bits (only Whole'First / -1).

end Ricemath_Rounding.Multiple;
