#include <windows.h>
#include <intrin.h>

#if defined(_M_ARM64)
#define ILLEGAL() __emit(0x00000000)
#define STEP(c) ((c)->Pc += 4)
#else
#define ILLEGAL() __ud2()
#define STEP(c) ((c)->Rip += 2)
#endif

__declspec(noinline) static void illegal(void) { ILLEGAL(); }

static int step_past(EXCEPTION_POINTERS *p) {
    if (p->ExceptionRecord->ExceptionCode != EXCEPTION_ILLEGAL_INSTRUCTION) return EXCEPTION_CONTINUE_SEARCH;
    STEP(p->ContextRecord);
    return EXCEPTION_CONTINUE_EXECUTION;
}

static int make_writable(EXCEPTION_POINTERS *p, void *page) {
    DWORD before;
    if (p->ExceptionRecord->ExceptionCode != EXCEPTION_ACCESS_VIOLATION) return EXCEPTION_CONTINUE_SEARCH;
    return VirtualProtect(page, 1, PAGE_READWRITE, &before) ? EXCEPTION_CONTINUE_EXECUTION : EXCEPTION_CONTINUE_SEARCH;
}

__declspec(dllexport) uintptr_t illegal_handled(void) {
    __try { illegal(); } __except (EXCEPTION_EXECUTE_HANDLER) { return GetExceptionCode(); }
    return 1;
}

__declspec(dllexport) uintptr_t illegal_stepped_past(void) {
    __try { illegal(); } __except (step_past(GetExceptionInformation())) { return 2; }
    return 1;
}

__declspec(dllexport) uintptr_t illegal_unhandled(void) { illegal(); return 1; }

__declspec(dllexport) uintptr_t write_handled(void) {
    __try { *(volatile int *)16 = 1; } __except (EXCEPTION_EXECUTE_HANDLER) { return GetExceptionCode(); }
    return 1;
}

__declspec(dllexport) uintptr_t write_continued(void) {
    volatile int *page = VirtualAlloc(NULL, 4096, MEM_COMMIT | MEM_RESERVE, PAGE_READONLY);
    __try { *page = 7; } __except (make_writable(GetExceptionInformation(), (void *)page)) { return 2; }
    return *page;
}

__declspec(dllexport) uintptr_t write_unhandled(void) { *(volatile int *)16 = 1; return 1; }
