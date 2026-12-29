/* The Windows data types the Direct3D and DXGI headers are written in, as Microsoft documents them
 * (https://learn.microsoft.com/windows/win32/winprog/windows-data-types), for a C compiler of any system: the headers are
 * read without windows.h, whose own parts are Windows's alone. */
#ifndef BETWEEN_WINDOWS_TYPES_H
#define BETWEEN_WINDOWS_TYPES_H

#include <stddef.h>
#include <stdint.h>

/* The headers include these where they are not already read, and need no more of them than what stands below. */
#define COM_NO_WINDOWS_H
#define __oaidl_h__
#define __ocidl_h__
#define __objidl_h__
#define __unknwn_h__
#define __unknwnbase_h__
#define __rpc_h__

typedef int BOOL, WINBOOL;
typedef unsigned char BYTE, UCHAR, UINT8, boolean, byte;
typedef signed char INT8;
typedef char CHAR;
typedef uint16_t WCHAR, WORD, USHORT, UINT16;
typedef int16_t SHORT, INT16;
typedef int32_t INT, LONG, INT32, HRESULT;
typedef uint32_t UINT, ULONG, UINT32, DWORD;
typedef int64_t LONGLONG, INT64, LONG64;
typedef uint64_t ULONGLONG, UINT64, DWORD64, ULONG64;
typedef uintptr_t UINT_PTR, ULONG_PTR, SIZE_T, WPARAM;
typedef intptr_t INT_PTR, LONG_PTR, LPARAM, LRESULT;
typedef float FLOAT;
typedef double DOUBLE;
typedef void VOID, *PVOID, *LPVOID, *HANDLE;
/* (Each handle of a window's, a pointer to a structure of its own, as windows.h has it for a program that asks for strict types.) */
#define HANDLE_OF(name) typedef struct name##__ { int unused; } *name
HANDLE_OF(HWND);
HANDLE_OF(HDC);
HANDLE_OF(HINSTANCE);
HANDLE_OF(HMONITOR);
HANDLE_OF(HBITMAP);
HANDLE_OF(HPALETTE);
typedef HINSTANCE HMODULE;
typedef const void *LPCVOID;
typedef CHAR *LPSTR, *PSTR;
typedef const CHAR *LPCSTR, *PCSTR;
typedef WCHAR *LPWSTR, *PWSTR;
typedef const WCHAR *LPCWSTR, *PCWSTR;
typedef struct tagRECT { LONG left, top, right, bottom; } RECT;
typedef struct tagPOINT { LONG x, y; } POINT;
typedef struct tagSIZE { LONG cx, cy; } SIZE;
typedef struct _LUID { DWORD LowPart; LONG HighPart; } LUID;
/* (Documented as unions of a 64-bit integer and its halves; the integer alone is read here.) */
typedef LONGLONG LARGE_INTEGER;
typedef ULONGLONG ULARGE_INTEGER;
typedef struct _SECURITY_ATTRIBUTES { DWORD nLength; LPVOID lpSecurityDescriptor; BOOL bInheritHandle; } SECURITY_ATTRIBUTES;
typedef struct _GUID { uint32_t Data1; uint16_t Data2, Data3; uint8_t Data4[8]; } GUID, IID, UUID, CLSID;
#define REFCLSID const CLSID *
#define REFGUID const GUID *
#define REFIID const IID *
#define DEFINE_GUID(name, one, two, three, a, b, c, d, e, f, g, h) static const GUID name __attribute__((unused)) = {one, two, three, {a, b, c, d, e, f, g, h}}
#define DEFINE_ENUM_FLAG_OPERATORS(type)

/* A COM interface in C: a structure whose first member is the pointer to its table, whose entries have the system's calling convention.
 *
 * On the machine the C runs on that is C's own; where types alone are compared (signatures.h) it is one no function else has. */
#define interface struct
#ifndef SYSTEM_CONVENTION
#define SYSTEM_CONVENTION
#endif
#define STDMETHODCALLTYPE SYSTEM_CONVENTION
#define WINAPI SYSTEM_CONVENTION
#define CONST_VTBL const
#define DECLSPEC_NOVTABLE
#define __C89_NAMELESS
#define __C89_NAMELESSUNIONNAME
#define __C89_NAMELESSUNIONNAME1
#define __C89_NAMELESSUNIONNAME2
#define __C89_NAMELESSUNIONNAME3
#define __C89_NAMELESSUNIONNAME4
#define __C89_NAMELESSUNIONNAME5
#define __C89_NAMELESSUNIONNAME6
#define __C89_NAMELESSUNIONNAME7
#define __C89_NAMELESSUNIONNAME8
#define DECLSPEC_IMPORT
#define __stdcall SYSTEM_CONVENTION
#define __cdecl
/* (As objbase.h has them for C: how d3d11shader.h and d3d12shader.h declare an interface and its entries, `INTERFACE` its name.) */
#define DECLARE_INTERFACE(name) typedef struct name { const struct name##Vtbl *lpVtbl; } name; struct name##Vtbl
#define DECLARE_INTERFACE_(name, base) DECLARE_INTERFACE(name)
#define STDMETHOD(method) HRESULT (STDMETHODCALLTYPE *method)
#define STDMETHOD_(type, method) type (STDMETHODCALLTYPE *method)
#define THIS_ INTERFACE *This,
#define THIS INTERFACE *This
#define PURE
#define BEGIN_INTERFACE
#define END_INTERFACE
#define EXTERN_C extern
/* (A constant of Windows's `long`, which has 32 bits whatever the machine's has.) */
#define __MSABI_LONG(number) number
#define __RPC__in
#define __RPC__out
#define FORCEINLINE static inline
typedef interface IUnknown IUnknown;
typedef struct IUnknownVtbl {
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(IUnknown *This, REFIID riid, void **ppvObject);
    ULONG (STDMETHODCALLTYPE *AddRef)(IUnknown *This);
    ULONG (STDMETHODCALLTYPE *Release)(IUnknown *This);
} IUnknownVtbl;
interface IUnknown { CONST_VTBL IUnknownVtbl *lpVtbl; };
DEFINE_GUID(IID_IUnknown, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46);

#endif
