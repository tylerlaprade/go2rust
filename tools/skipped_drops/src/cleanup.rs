use crate::names::{is_destructor, is_drop_glue, is_rust_library, never_returns, only_frees_memory};
use crate::program::Program;
use std::collections::BTreeSet;

type Error = Box<dyn std::error::Error>;

struct Bytes<'a>(&'a [u8]);

impl Bytes<'_> {
    fn byte(&mut self) -> Result<u8, Error> {
        let (&first, rest) = self.0.split_first().ok_or("a cut cleanup table")?;
        self.0 = rest;
        Ok(first)
    }

    fn uleb(&mut self) -> Result<u64, Error> {
        let (mut value, mut shift) = (0, 0);
        loop {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
    }

    fn encoded(&mut self, encoding: u8) -> Result<u64, Error> {
        match encoding {
            0x01 => self.uleb(),
            0x03 => (0..4).try_fold(0, |value, i| Ok(value | u64::from(self.byte()?) << (8 * i))),
            other => Err(format!("a cleanup table encoded as {other:#x}").into()),
        }
    }
}

const OMITTED: u8 = 0xff;

pub fn landing_pad(program: &Program, table: u64, function: u64, calls_from: u64) -> Result<Option<u64>, Error> {
    let mut bytes = Bytes(program.bytes_at(table)?);
    if bytes.byte()? != OMITTED {
        return Err("a cleanup table with a base of its own".into());
    }
    if bytes.byte()? != OMITTED {
        bytes.uleb()?;
    }
    let encoding = bytes.byte()?;
    let length = bytes.uleb()? as usize;
    let mut sites = Bytes(bytes.0.get(..length).ok_or("a cut cleanup table")?);
    while !sites.0.is_empty() {
        let (start, size, pad) = (sites.encoded(encoding)?, sites.encoded(encoding)?, sites.encoded(encoding)?);
        sites.uleb()?;
        if (function + start..function + start + size).contains(&calls_from) {
            return Ok((pad != 0).then_some(function + pad));
        }
    }
    Err(format!("no entry for {calls_from:#x} in its cleanup table").into())
}

enum Flow {
    Next,
    Call(u64),
    IndirectCall,
    Jump(u64),
    Branch(u64),
    IndirectJump,
    Stop,
}

fn target(at: u64, instruction: u32, low: u32, bits: u32) -> u64 {
    let field = (instruction >> low) << (32 - bits);
    at.wrapping_add_signed(i64::from((field as i32) >> (32 - bits)) * 4)
}

fn flow(at: u64, instruction: u32) -> Flow {
    match instruction {
        i if i & 0xfc00_0000 == 0x9400_0000 => Flow::Call(target(at, i, 0, 26)),
        i if i & 0xfc00_0000 == 0x1400_0000 => Flow::Jump(target(at, i, 0, 26)),
        i if i & 0xff00_0000 == 0x5400_0000 || i & 0x7e00_0000 == 0x3400_0000 => Flow::Branch(target(at, i, 5, 19)),
        i if i & 0x7e00_0000 == 0x3600_0000 => Flow::Branch(target(at, i, 5, 14)),
        i if i & 0xffff_fc1f == 0xd63f_0000 => Flow::IndirectCall,
        i if i & 0xffff_fc1f == 0xd61f_0000 => Flow::IndirectJump,
        i if i & 0xffff_fc1f == 0xd65f_0000 || i & 0xffe0_001f == 0xd420_0000 => Flow::Stop,
        _ => Flow::Next,
    }
}

const INDIRECT: &str = "a call through a pointer";
const INSIDE: &str = " inside ";

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Within {
    Cleanup,
    ADestructor(u64),
}

pub fn calls_reached(program: &Program, from: u64) -> Result<BTreeSet<String>, Error> {
    let (mut reached, mut seen, mut todo) = (BTreeSet::new(), BTreeSet::new(), vec![(from, Within::Cleanup)]);
    while let Some((at, within)) = todo.pop() {
        if !seen.insert((at, within)) {
            continue;
        }
        let (start, end, _) = program.function_holding(at)?;
        let mut call = |to: u64, todo: &mut Vec<(u64, Within)>| -> Result<bool, Error> {
            let name = program.name_of_callee(to)?;
            if never_returns(name) {
                return Ok(false);
            }
            let library = is_rust_library(name);
            match within {
                Within::Cleanup if is_destructor(name) || !library && !only_frees_memory(name) => {
                    reached.insert(name.to_string());
                }
                Within::ADestructor(outer) if is_destructor(name) => {
                    reached.insert(format!("{name}{INSIDE}{}", program.name_of_callee(outer)?));
                }
                Within::Cleanup | Within::ADestructor(_) => {}
            }
            if is_drop_glue(name) || library {
                todo.push((to, within));
            } else if is_destructor(name) {
                todo.push((to, Within::ADestructor(to)));
            }
            Ok(true)
        };
        let returns = match flow(at, program.instruction_at(at)?) {
            Flow::Next => true,
            Flow::Call(to) => call(to, &mut todo)?,
            Flow::Jump(to) => {
                if (start..end).contains(&to) {
                    todo.push((to, within));
                } else {
                    call(to, &mut todo)?;
                }
                false
            }
            Flow::Branch(to) => {
                todo.push((to, within));
                true
            }
            Flow::IndirectCall => {
                reached.insert(INDIRECT.to_string());
                true
            }
            Flow::IndirectJump => {
                reached.insert(INDIRECT.to_string());
                false
            }
            Flow::Stop => false,
        };
        if returns && at + 4 < end {
            todo.push((at + 4, within));
        }
    }
    Ok(reached)
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos"), target_arch = "aarch64"))]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, BinaryHeap, HashMap, LinkedList, VecDeque};
    use std::rc::Rc;
    use std::sync::{Arc, Mutex, MutexGuard};

    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    struct Planted(u8);

    impl Drop for Planted {
        fn drop(&mut self) {
            std::hint::black_box(self.0);
        }
    }

    struct Ours(Cell<*mut Planted>);

    impl Drop for Ours {
        fn drop(&mut self) {
            unsafe { std::ptr::drop_in_place(self.0.get()) }
        }
    }

    #[inline(never)]
    fn lets_go_of<T>(held: T) {
        std::hint::black_box(&held);
    }

    fn reached_by_dropping<T>() -> BTreeSet<String> {
        let program = Program::read(std::env::current_exe().unwrap().to_str().unwrap()).unwrap();
        let moved = program.address_of("GORT_SKIPPED_DROPS_ANCHOR").unwrap().wrapping_sub(&raw const GORT_SKIPPED_DROPS_ANCHOR as u64);
        calls_reached(&program, (lets_go_of::<T> as fn(T) as usize as u64).wrapping_add(moved)).unwrap()
    }

    #[unsafe(no_mangle)]
    static GORT_SKIPPED_DROPS_ANCHOR: u8 = 0;

    fn holds(reached: &BTreeSet<String>, part: &str) -> bool {
        reached.iter().any(|name| {
            let dropped = name.split(INSIDE).next().unwrap_or(name);
            is_destructor(dropped) && dropped.contains(part)
        })
    }

    #[test]
    fn a_guard_is_found_inside_every_container() {
        for (container, reached) in [
            ("nothing", reached_by_dropping::<Planted>()),
            ("a Vec", reached_by_dropping::<Vec<Planted>>()),
            ("a Vec's iterator", reached_by_dropping::<std::vec::IntoIter<Planted>>()),
            ("a Vec's drain", reached_by_dropping::<std::vec::Drain<'static, Planted>>()),
            ("a VecDeque", reached_by_dropping::<VecDeque<Planted>>()),
            ("a BTreeMap's keys", reached_by_dropping::<BTreeMap<Planted, u8>>()),
            ("a BTreeMap's values", reached_by_dropping::<BTreeMap<u8, Planted>>()),
            ("a HashMap", reached_by_dropping::<HashMap<u8, Planted>>()),
            ("a LinkedList", reached_by_dropping::<LinkedList<Planted>>()),
            ("a BinaryHeap", reached_by_dropping::<BinaryHeap<Planted>>()),
            ("a Box", reached_by_dropping::<Box<Planted>>()),
            ("an Rc", reached_by_dropping::<Rc<Planted>>()),
            ("an Arc", reached_by_dropping::<Arc<Planted>>()),
            ("cells", reached_by_dropping::<Mutex<RefCell<Option<Planted>>>>()),
            ("containers of containers", reached_by_dropping::<Vec<HashMap<u8, Arc<VecDeque<Planted>>>>>()),
            ("a destructor of our own", reached_by_dropping::<Ours>()),
        ] {
            assert!(holds(&reached, "Planted as "), "{container}: {reached:?}");
        }
    }

    #[test]
    fn a_lock_and_a_borrow_are_found_inside_a_vec() {
        assert!(holds(&reached_by_dropping::<Vec<MutexGuard<'static, u8>>>(), "MutexGuard<"));
        assert!(holds(&reached_by_dropping::<Vec<std::cell::RefMut<'static, u8>>>(), "BorrowRefMut"));
    }

    #[test]
    fn a_vec_of_plain_memory_holds_no_guard() {
        let reached = reached_by_dropping::<Vec<Vec<u8>>>();
        assert!(reached.iter().all(|name| is_destructor(name) && name.contains("Vec<")), "{reached:?}");
    }

    #[test]
    fn a_function_that_ends_in_a_call_does_not_run_into_the_next_one() {
        let program = Program::made_of(&[("core::ptr::drop_glue::<u8>", 0x9400_0002), ("next", 0xd63f_0000), ("core::option::unwrap_failed", 0xd420_0000)]);
        assert_eq!(calls_reached(&program, 0).unwrap(), BTreeSet::new());
    }

    #[test]
    fn a_call_through_a_pointer_is_named() {
        assert!(reached_by_dropping::<Vec<Box<dyn Fn()>>>().contains(INDIRECT));
    }
}
