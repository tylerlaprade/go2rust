//! Go's internal calling convention, as reflect lays a call's arguments
//! and results out in registers and a stack frame (reflect/abi.go): the
//! register assignment, written once over the runtime's descriptors, for
//! reflect's call hook to read arguments and write results where reflect
//! put and expects them.

use crate::iface::{Kind, Type};

/// internal/abi's register counts for the target, which the translated
/// internal/abi has too.
#[cfg(target_arch = "x86_64")]
pub const INT_ARG_REGS: usize = 9;
#[cfg(target_arch = "x86_64")]
pub const FLOAT_ARG_REGS: usize = 15;
#[cfg(target_arch = "aarch64")]
pub const INT_ARG_REGS: usize = 16;
#[cfg(target_arch = "aarch64")]
pub const FLOAT_ARG_REGS: usize = 16;
const FLOAT_REG_SIZE: usize = 8;
const PTR_SIZE: usize = 8;

/// abi.RegArgs.
#[repr(C)]
pub struct RegArgs {
    pub ints: [usize; INT_ARG_REGS],
    pub floats: [u64; FLOAT_ARG_REGS],
    pub ptrs: [usize; INT_ARG_REGS],
    pub return_is_ptr: [u8; INT_ARG_REGS.div_ceil(8)],
}

/// Where one part of a value goes: a register, or the stack.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    /// The whole value, at an offset in the stack frame.
    Stack { off: usize, size: usize },
    /// `size` bytes at `offset` in the value, in an integer register; a
    /// pointer goes in the pointer registers too.
    Int { reg: usize, offset: usize, size: usize, ptr: bool },
    Float { reg: usize, offset: usize, size: usize },
}

/// The steps of a sequence of values, as reflect's abiSeq.
#[derive(Clone, Default)]
pub struct Seq {
    pub steps: Vec<Step>,
    pub value_start: Vec<usize>,
    pub stack_bytes: usize,
    iregs: usize,
    fregs: usize,
}

fn align(x: usize, a: usize) -> usize {
    (x + a - 1) & !(a - 1)
}

pub(crate) fn type_align(t: &'static Type) -> usize {
    (t.abi().align_ as usize).max(1)
}

impl Seq {
    /// The steps of the i'th value.
    pub fn steps_for(&self, i: usize) -> &[Step] {
        let s = self.value_start[i];
        let e = self.value_start.get(i + 1).copied().unwrap_or(self.steps.len());
        &self.steps[s..e]
    }

    pub fn add_arg(&mut self, t: &'static Type) {
        self.value_start.push(self.steps.len());
        if t.size() == 0 {
            // Stack-assigned, as gc degrades into ABI0: it aligns the next
            // argument, and there is nothing to copy.
            self.stack_bytes = align(self.stack_bytes, type_align(t));
            return;
        }
        let old = self.clone();
        if !self.reg_assign(t, 0) {
            *self = old;
            self.stack_assign(t.size(), type_align(t));
        }
    }

    /// A method's receiver: one word, by the interface convention.
    pub fn add_rcvr(&mut self) {
        self.value_start.push(self.steps.len());
        if !self.assign_int_n(0, PTR_SIZE, 1, 0b1) {
            self.stack_assign(PTR_SIZE, PTR_SIZE);
        }
    }

    fn reg_assign(&mut self, t: &'static Type, offset: usize) -> bool {
        match t.kind {
            Kind::UnsafePointer | Kind::Pointer | Kind::Chan | Kind::Map | Kind::Func => self.assign_int_n(offset, t.size(), 1, 0b1),
            Kind::Bool | Kind::Int | Kind::Uint | Kind::Int8 | Kind::Uint8 | Kind::Int16 | Kind::Uint16 | Kind::Int32 | Kind::Uint32 | Kind::Uintptr => self.assign_int_n(offset, t.size(), 1, 0),
            Kind::Int64 | Kind::Uint64 => self.assign_int_n(offset, 8, 1, 0),
            Kind::Float32 | Kind::Float64 => self.assign_float_n(offset, t.size(), 1),
            Kind::Complex64 => self.assign_float_n(offset, 4, 2),
            Kind::Complex128 => self.assign_float_n(offset, 8, 2),
            Kind::String => self.assign_int_n(offset, PTR_SIZE, 2, 0b01),
            Kind::Interface => self.assign_int_n(offset, PTR_SIZE, 2, 0b10),
            Kind::Slice => self.assign_int_n(offset, PTR_SIZE, 3, 0b001),
            Kind::Array => match t.len {
                0 => true,
                1 => self.reg_assign((t.elem.expect("go2rust: an array type without its element"))(), offset),
                _ => false,
            },
            Kind::Struct => t.fields.iter().all(|f| self.reg_assign((f.typ)(), offset + f.offset)),
            Kind::Invalid => panic!("go2rust: register assignment of an invalid type"),
        }
    }

    fn assign_int_n(&mut self, offset: usize, size: usize, n: usize, ptr_map: u8) -> bool {
        if self.iregs + n > INT_ARG_REGS {
            return false;
        }
        for i in 0..n {
            self.steps.push(Step::Int { reg: self.iregs, offset: offset + i * size, size, ptr: ptr_map & (1 << i) != 0 });
            self.iregs += 1;
        }
        true
    }

    fn assign_float_n(&mut self, offset: usize, size: usize, n: usize) -> bool {
        if self.fregs + n > FLOAT_ARG_REGS || FLOAT_REG_SIZE < size {
            return false;
        }
        for i in 0..n {
            self.steps.push(Step::Float { reg: self.fregs, offset: offset + i * size, size });
            self.fregs += 1;
        }
        true
    }

    fn stack_assign(&mut self, size: usize, alignment: usize) {
        self.stack_bytes = align(self.stack_bytes, alignment);
        self.steps.push(Step::Stack { off: self.stack_bytes, size });
        self.stack_bytes += size;
    }
}

/// A function's or method's argument and result sequences, and where
/// its results begin in the stack frame, as reflect's newAbiDesc.
pub struct Desc {
    pub call: Seq,
    pub ret: Seq,
    pub ret_offset: usize,
}

pub fn desc(rcvr: bool, params: &[&'static Type], results: &[&'static Type]) -> Desc {
    let mut call = Seq::default();
    if rcvr {
        call.add_rcvr();
    }
    for &p in params {
        call.add_arg(p);
    }
    let ret_offset = align(call.stack_bytes, PTR_SIZE);
    // Stack-assigned results come after the arguments: reflect fakes it
    // by starting the results' stack where the arguments' ends.
    let mut ret = Seq { stack_bytes: ret_offset, ..Seq::default() };
    for &r in results {
        ret.add_arg(r);
    }
    ret.stack_bytes -= ret_offset;
    Desc { call, ret, ret_offset }
}

/// Copies the parts of a value, in `steps`, from the registers and the
/// stack frame into the value at `to`.
///
/// # Safety
///
/// `to` holds a value the steps describe; `frame` holds the stack part.
pub unsafe fn read_value(steps: &[Step], regs: &RegArgs, frame: *const u8, to: *mut u8) {
    for s in steps {
        match *s {
            Step::Stack { off, size } => std::ptr::copy_nonoverlapping(frame.add(off), to, size),
            Step::Int { reg, offset, size, .. } => std::ptr::copy_nonoverlapping(&regs.ints[reg] as *const usize as *const u8, to.add(offset), size),
            Step::Float { reg, offset, size } => match size {
                4 => *(to.add(offset) as *mut f32) = f32::from_bits(regs.floats[reg] as u32),
                _ => std::ptr::copy_nonoverlapping(&regs.floats[reg] as *const u64 as *const u8, to.add(offset), size),
            },
        }
    }
}

/// Copies the value at `from` into the registers and the stack frame, by
/// its steps.
///
/// # Safety
///
/// As read_value.
pub unsafe fn write_value(steps: &[Step], regs: &mut RegArgs, frame: *mut u8, from: *const u8) {
    for s in steps {
        match *s {
            Step::Stack { off, size } => std::ptr::copy_nonoverlapping(from, frame.add(off), size),
            Step::Int { reg, offset, size, ptr } => {
                regs.ints[reg] = 0;
                std::ptr::copy_nonoverlapping(from.add(offset), &mut regs.ints[reg] as *mut usize as *mut u8, size);
                if ptr {
                    regs.ptrs[reg] = regs.ints[reg];
                    regs.return_is_ptr[reg / 8] |= 1 << (reg % 8);
                }
            }
            Step::Float { reg, offset, size } => match size {
                4 => regs.floats[reg] = (*(from.add(offset) as *const f32)).to_bits() as u64,
                _ => std::ptr::copy_nonoverlapping(from.add(offset), &mut regs.floats[reg] as *mut u64 as *mut u8, size),
            },
        }
    }
}
