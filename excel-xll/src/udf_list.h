/* Type text of each shape: result Q, four B arguments, thread safe ($). */
#ifndef XLL_TYPES_DEFINED
#define XLL_TYPES_DEFINED
#define XLL_TYPES_I32 "QBBBB$"
#define XLL_TYPES_U32 "QBBBB$"
#define XLL_TYPES_STR "QBBBB$"
#define XLL_TYPES_MUL "QBBBB$"
#define XLL_TYPES_DIV "QBBB$"
#define XLL_CATEGORY "ricemath rounding"
#endif
/* The user functions of the XLL, one X-macro line each.
 * XLL_UDF(c_function, id, Excel name, shape, argument names, help, help x, help n, help mode, help reading)
 * shape STR: a text result, the second argument is a checked uint32. Shape MUL: the second argument is a double step.
 * shape DIV: three arguments, two integers up to 2^53 and a mode, no reading (the fourth help is NULL).
 * shape I32: the second argument is a checked int32. Shape U32: it is a checked uint32.
 * Help texts equal the JSDoc of the Office.js add-in. */
XLL_UDF(rm_rounding_round_decimals, decimals, "ROUNDING.DECIMALS", I32, "x,decimals,mode,reading",
        "Round to a number of decimal places.",
        "The number to round (any finite double).",
        "Decimal places, a whole number from -2147483648 to 2147483647.",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        "Reading code: 0 exact binary value, 1 shortest decimal text.")
XLL_UDF(rm_rounding_round_significant, figures, "ROUNDING.FIGURES", U32, "x,figures,mode,reading",
        "Round to a number of significant figures.",
        "The number to round (any finite double).",
        "Significant figures, a whole number from 0 to 4294967295.",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        "Reading code: 0 exact binary value, 1 shortest decimal text.")
XLL_UDF(rm_rounding_write_fixed, fixed, "ROUNDING.FIXED", STR, "x,decimals,mode,reading",
        "Write a number as fixed point text with a number of decimal places.",
        "The number to write (any finite double).",
        "Decimal places, a whole number from 0 to 4294967295.",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        "Reading code: 0 exact binary value, 1 shortest decimal text.")
XLL_UDF(rm_rounding_write_scientific, scientific, "ROUNDING.SCIENTIFIC", STR, "x,decimals,mode,reading",
        "Write a number in scientific form with a number of decimal places.",
        "The number to write (any finite double).",
        "Decimal places of the mantissa, a whole number from 0 to 4294967295.",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        "Reading code: 0 exact binary value, 1 shortest decimal text.")
XLL_UDF(rm_rounding_round_to_multiple, multiple, "ROUNDING.MULTIPLE", MUL, "x,step,mode,reading",
        "Round to a multiple of a step.",
        "The number to round (any finite double).",
        "The step (a finite double, not zero).",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        "Reading code: 0 exact binary value, 1 shortest decimal text.")
XLL_UDF(rm_rounding_divide_rounded, divide, "ROUNDING.DIVIDE", DIV, "a,b,mode",
        "Divide two whole numbers and round the quotient to a whole number.",
        "The dividend, a whole number with an absolute value up to 2^53.",
        "The divisor, a whole number with an absolute value up to 2^53 (not zero).",
        "Mode code: 0 halfEven, 1 halfUp, 2 halfDown, 3 up, 4 down, 5 ceiling, 6 floor.",
        NULL)
