/* Own, minimal Excel C ABI declarations: 64-bit Windows only; no SDK header. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#if !defined(_WIN64)
#error This XLL requires 64-bit Windows
#endif
typedef wchar_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* The reference-bearing union occupies 24 bytes, aligned to 8; the 4-byte
 * type follows at 24, then 4 tail bytes round the complete object to 32. */
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 code unit");
_Static_assert(sizeof(XLOPER12) == 32, "Excel 12 64-bit operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel 12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
#define TYPE_BLUE L"QQ$"
#define TYPE_TREE L"QQ$"
#define TYPE_GRAPH L"QQ$"
#define TYPE_BINARY L"QBB$"
#endif
