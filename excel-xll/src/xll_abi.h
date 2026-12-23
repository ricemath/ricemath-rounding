/* Own declarations of the Excel C API that this add-in uses.
 * Source: the public Excel C API reference (interface facts only). No SDK file is used.
 * 64-bit Windows only: the layout below is the 64-bit layout of XLOPER12. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>

/* One character of an Excel string: 16 bits. */
typedef uint16_t XCHAR;

typedef struct xloper12 XLOPER12;

/* The array member: a pointer to rows * columns cells, row by row. */
typedef struct xll_array12 {
    XLOPER12 *lparray;
    int32_t rows;
    int32_t columns;
} xll_array12;

/* Layout on 64-bit Windows:
 * the value is a union. Its largest members need 20 bytes (a single-sheet reference) and the
 * pointers need 8-byte alignment, so the union is 24 bytes: padding makes it so here.
 * The type word follows at offset 24, and the whole struct is 32 bytes (alignment 8). */
struct xloper12 {
    union {
        double num;          /* xltypeNum */
        XCHAR *str;          /* xltypeStr: first XCHAR is the length */
        int32_t xbool;       /* xltypeBool */
        int32_t err;         /* xltypeErr */
        int32_t w;           /* xltypeInt */
        xll_array12 array;   /* xltypeMulti */
        uint64_t pad[3];     /* padding to the documented size */
    } val;
    uint32_t xltype;
};

_Static_assert(sizeof(XCHAR) == 2, "XCHAR is 16 bits");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype is at offset 24 (union of 24 bytes)");
_Static_assert(offsetof(XLOPER12, val) == 0, "the value starts the struct");

/* Type codes. */
enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000
};

/* Error codes of xltypeErr. */
enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

/* Return codes of Excel12v. */
enum {
    xlretSuccess = 0,
    xlretAbort = 1,
    xlretInvXlfn = 2,
    xlretInvCount = 4,
    xlretInvXloper = 8,
    xlretStackOvfl = 16,
    xlretFailed = 32,
    xlretUncalced = 64
};

/* Function numbers. The special numbers have the bit xlSpecial set. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = xlSpecial, /* number 0 with the special bit */
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

/* The call-back that the Excel process exports. */
typedef int (*xll_callback12)(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

#endif
