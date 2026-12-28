use crate::gc::RunsGo;
use crate::go::{GoUnder, Variadic};
use crate::iface::{Iface, Kind, Ops, Type};
use crate::mem::{Gc, Ptr};
use crate::platform::callbacks as entries;
use crate::regabi::{type_align, INT_ARG_REGS};
use crate::string::GoString;
use crate::types::Uintptr;
use windows_sys::Win32::Foundation::{GetLastError, SetLastError};

#[repr(C)]
struct Call {
    function: usize,
    count: usize,
    arguments: *const usize,
    result: usize,
    second: usize,
}

impl Call {
    unsafe fn invoke(&mut self) -> u32 {
        assert_ne!(self.function, 0, "go2rust: nil Windows procedure");
        let mut words = [0usize; 8];
        let n = words.len().min(self.count);
        if n > 0 {
            std::ptr::copy_nonoverlapping(self.arguments, words.as_mut_ptr(), n);
        }
        SetLastError(0);
        gort_system_call(self, &words);
        GetLastError()
    }
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "system-unwind" fn gort_system_call(call: *mut Call, words: *const [usize; 8]) {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "push rbp",
        ".seh_pushreg rbp",
        "push rbx",
        ".seh_pushreg rbx",
        "sub rsp, 8",
        ".seh_stackalloc 8",
        "mov rbp, rsp",
        ".seh_setframe rbp, 0",
        ".seh_endprologue",
        "mov rbx, rcx",
        "mov r10, [rbx + {count}]",
        "mov r11, [rbx + {arguments}]",
        "mov eax, 4",
        "cmp r10, rax",
        "cmovb r10, rax",
        "test r10, 1",
        "jz 2f",
        "push 0",
        "2:",
        "cmp r10, 4",
        "jbe 3f",
        "dec r10",
        "push qword ptr [r11 + 8*r10]",
        "jmp 2b",
        "3:",
        "sub rsp, 32",
        "mov rcx, [rdx]",
        "mov r8, [rdx + 16]",
        "mov r9, [rdx + 24]",
        "mov rdx, [rdx + 8]",
        "movq xmm0, rcx",
        "movq xmm1, rdx",
        "movq xmm2, r8",
        "movq xmm3, r9",
        "call [rbx + {function}]",
        "mov [rbx + {result}], rax",
        "movq [rbx + {second}], xmm0",
        "lea rsp, [rbp + 8]",
        "pop rbx",
        "pop rbp",
        "ret",
        ".seh_endproc",
        this = sym gort_system_call,
        function = const std::mem::offset_of!(Call, function),
        count = const std::mem::offset_of!(Call, count),
        arguments = const std::mem::offset_of!(Call, arguments),
        result = const std::mem::offset_of!(Call, result),
        second = const std::mem::offset_of!(Call, second),
    )
}

#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "system-unwind" fn gort_system_call(call: *mut Call, words: *const [usize; 8]) {
    std::arch::naked_asm!(
        ".seh_proc {this}",
        "stp x29, x30, [sp, #-32]!",
        ".seh_save_fplr_x 32",
        "str x19, [sp, #16]",
        ".seh_save_reg x19, 16",
        "mov x29, sp",
        ".seh_set_fp",
        ".seh_endprologue",
        "mov x19, x0",
        "mov x8, x1",
        "ldr x9, [x19, {count}]",
        "ldr x10, [x19, {arguments}]",
        "subs x9, x9, #8",
        "b.ls 3f",
        "add x11, x9, #1",
        "and x11, x11, #0xfffffffffffffffe",
        "sub sp, sp, x11, lsl #3",
        "add x10, x10, #64",
        "2:",
        "sub x9, x9, #1",
        "ldr x11, [x10, x9, lsl #3]",
        "str x11, [sp, x9, lsl #3]",
        "cbnz x9, 2b",
        "3:",
        "ldp x0, x1, [x8]",
        "ldp x2, x3, [x8, #16]",
        "ldp x4, x5, [x8, #32]",
        "ldp x6, x7, [x8, #48]",
        "ldr x12, [x19, {function}]",
        "blr x12",
        "str x0, [x19, {result}]",
        ".seh_startepilogue",
        "mov sp, x29",
        ".seh_set_fp",
        "ldr x19, [sp, #16]",
        ".seh_save_reg x19, 16",
        "ldp x29, x30, [sp], #32",
        ".seh_save_fplr_x 32",
        ".seh_endepilogue",
        "ret",
        ".seh_endproc",
        this = sym gort_system_call,
        function = const std::mem::offset_of!(Call, function),
        count = const std::mem::offset_of!(Call, count),
        arguments = const std::mem::offset_of!(Call, arguments),
        result = const std::mem::offset_of!(Call, result),
    )
}

pub fn StdCall<T>(call: Ptr<T>) -> u32 {
    assert_eq!(std::mem::size_of::<T>(), std::mem::size_of::<Call>());
    unsafe { (*call.raw().cast::<Call>()).invoke() }
}

pub fn asmstdcall<T>(call: Ptr<T>) {
    StdCall(call);
}

pub fn syscalln<E: GoUnder<Under = usize>>(Uintptr(function): Uintptr, Uintptr(count): Uintptr, args: Variadic<Uintptr>) -> (Uintptr, Uintptr, E) {
    if count > args.0.len() as usize {
        crate::panic::go_panic(Iface::new(GoString::lit("syscall: n > len(args)")));
    }
    let mut call = Call { function, count, arguments: args.0.data().raw().cast(), result: 0, second: 0 };
    super::runtime::CGO_CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let error = unsafe { call.invoke() };
    (Uintptr(call.result), Uintptr(call.second), E::wrap(error as usize))
}

const MOST_BYTES_OF_ARGUMENTS: usize = 64 * 8;

#[derive(Clone, Copy)]
struct Callback {
    function: usize,
    signature: &'static Type,
}

static CALLBACKS: std::sync::Mutex<Vec<Callback>> = std::sync::Mutex::new(Vec::new());

fn callbacks() -> std::sync::MutexGuard<'static, Vec<Callback>> {
    CALLBACKS.lock().unwrap_or_else(|e| e.into_inner())
}

fn refuse(why: &str) -> ! {
    crate::panic::go_panic(Iface::new(GoString::from_bytes(format!("compileCallback: {why}").as_bytes())))
}

fn fits_in_registers(t: &'static Type, taken: &mut usize) -> bool {
    match t.kind {
        Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::Pointer | Kind::UnsafePointer => {
            let fits = *taken < INT_ARG_REGS;
            *taken += usize::from(fits);
            fits
        }
        Kind::Array if t.len == 1 => fits_in_registers((t.elem.expect("go2rust: an array type without its element"))(), taken),
        Kind::Struct => t.fields.iter().all(|f| fits_in_registers((f.typ)(), taken)),
        Kind::Invalid | Kind::Array | Kind::Chan | Kind::Func | Kind::Interface | Kind::Map | Kind::Slice | Kind::String | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 => {
            refuse(&format!("type {} is currently not supported for use in system callbacks", t.name))
        }
    }
}

fn first_in_an_integer_register(t: &'static Type) -> Option<(usize, usize)> {
    match t.kind {
        Kind::Bool | Kind::Int | Kind::Int8 | Kind::Int16 | Kind::Int32 | Kind::Int64 | Kind::Uint | Kind::Uint8 | Kind::Uint16 | Kind::Uint32 | Kind::Uint64 | Kind::Uintptr | Kind::Pointer | Kind::UnsafePointer | Kind::Chan | Kind::Func | Kind::Map => Some((0, t.size())),
        Kind::Array if t.len == 1 => first_in_an_integer_register((t.elem.expect("go2rust: an array type without its element"))()),
        Kind::Struct => t.fields.iter().find_map(|f| first_in_an_integer_register((f.typ)()).map(|(offset, size)| (f.offset + offset, size))),
        Kind::Array | Kind::Float32 | Kind::Float64 | Kind::Complex64 | Kind::Complex128 => None,
        Kind::Invalid | Kind::Interface | Kind::Slice | Kind::String => unreachable!("go2rust: a callback's result of type {}", t.name),
    }
}

fn bytes_of_arguments(params: &[&'static Type]) -> usize {
    let (mut taken, mut on_the_stack, mut spilled) = (0, 0usize, 0usize);
    for &t in params {
        if t.size() > size_of::<usize>() {
            refuse("argument size is larger than uintptr");
        }
        if matches!(t.kind, Kind::Float32 | Kind::Float64) {
            refuse("float arguments not supported");
        }
        let alignment = type_align(t);
        if t.size() == 0 {
            on_the_stack = on_the_stack.next_multiple_of(alignment);
        } else if fits_in_registers(t, &mut taken) {
            spilled = spilled.next_multiple_of(alignment) + t.size();
        } else {
            on_the_stack = on_the_stack.next_multiple_of(alignment) + t.size();
        }
    }
    on_the_stack.next_multiple_of(size_of::<usize>()) + spilled
}

pub fn compileCallback(function: Iface, _clean_stack: bool) -> Uintptr {
    const EXPECTED: &str = "expected function with one uintptr-sized result";
    let Some(signature) = function.t.map(|t| t.runtime()).filter(|t| t.kind == Kind::Func).map(Type::sig) else { refuse(EXPECTED) };
    let bytes = bytes_of_arguments(signature.params);
    let &[result] = signature.results else { refuse(EXPECTED) };
    if result.size() != size_of::<usize>() {
        refuse(EXPECTED);
    }
    if result.kind == Kind::Float64 {
        refuse("float results not supported");
    }
    if bytes > MOST_BYTES_OF_ARGUMENTS {
        refuse("function argument frame too large");
    }
    crate::gc::register_threads();
    let function = unsafe { *function.value_addr().cast::<usize>() };
    let mut callbacks = callbacks();
    let i = callbacks.iter().position(|c| c.function == function).unwrap_or(callbacks.len());
    if i == entries::MOST {
        super::fatal(&GoString::lit("too many callback functions"));
    }
    if i == callbacks.len() {
        callbacks.push(Callback { function, signature });
    }
    Uintptr(entries::entry(i))
}

impl Callback {
    unsafe fn call(self, mut words: *const usize) -> usize {
        let args = (self.signature.params.iter())
            .map(|&t| {
                let v = (t.zero)();
                if t.size() > 0 {
                    let word = unsafe { *words };
                    let word = if t.kind == Kind::Bool { usize::from(word as u8 != 0) } else { word };
                    unsafe { std::ptr::copy_nonoverlapping((&raw const word).cast(), Gc::as_ptr(&v) as *const u8 as *mut u8, t.size()) };
                    words = unsafe { words.add(1) };
                }
                Iface::with_type_arc(t, v)
            })
            .collect();
        let Ops::Func { call, .. } = self.signature.ops else { panic!("go2rust: {} is not a function type", self.signature.name) };
        let results = unsafe { call((&raw const self.function).cast(), args) };
        let Some((offset, size)) = first_in_an_integer_register(self.signature.results[0]) else { return 0 };
        let mut word = 0usize;
        unsafe { std::ptr::copy_nonoverlapping(results[0].value_addr().cast::<u8>().add(offset), (&raw mut word).cast(), size) };
        word
    }
}

pub(crate) unsafe fn called_back(entry: usize, words: *const usize) -> usize {
    let started_elsewhere = crate::gc::runs_go_on_this_thread() == RunsGo::WhenCalledBack;
    let callback = callbacks()[entry];
    let mut result = None;
    if started_elsewhere && !crate::sched::runs_a_goroutine() {
        let (words, to) = (words as usize, (&raw mut result) as usize);
        crate::sched::run_on_a_thread_of_the_system(move || unsafe { *(to as *mut Option<usize>) = Some(callback.call(words as *const usize)) });
        return result.unwrap_or_else(|| super::fatal(&GoString::lit("runtime.Goexit called in a thread that was not created by the Go runtime")));
    }
    crate::sched::lock_for_a_callback();
    crate::panic::defer_scope(|d| {
        d.push_any(crate::sched::unlock_after_a_callback);
        result = Some(unsafe { callback.call(words) });
    });
    result.expect("go2rust: a callback that returned nothing")
}
