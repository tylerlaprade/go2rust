mod cleanup;
mod names;
mod program;
mod stubs;

use names::{crate_of, is_rust_library, without_type_arguments, A_CATCH};
use std::collections::{BTreeMap, BTreeSet};

type Error = Box<dyn std::error::Error>;

fn hex(text: &str) -> Result<u64, Error> {
    Ok(u64::from_str_radix(text, 16)?)
}

fn drops_in(program: &program::Program, addresses: &[u64]) -> Result<BTreeSet<String>, Error> {
    let [anchor, table, function, calls_from, callers @ ..] = addresses else { return Err("too few addresses".into()) };
    let moved = anchor.wrapping_sub(program.address_of("GORT_SKIPPED_DROPS_ANCHOR")?);
    let here = |address: &u64| address.wrapping_sub(moved);
    let name_at = |address: &u64| Ok::<_, Error>(without_type_arguments(program.function_holding(here(address))?.2));
    let Some(pad) = cleanup::landing_pad(program, here(table), here(function), here(calls_from))? else { return Ok(BTreeSet::new()) };
    let mut frame = name_at(function)?;
    let catches = frame == A_CATCH;
    if is_rust_library(&frame) {
        let callers = callers.iter().map(name_at).collect::<Result<Vec<_>, _>>()?;
        let caller = callers.into_iter().find(|caller| !is_rust_library(caller)).ok_or_else(|| format!("no caller of {frame} is outside Rust's library"))?;
        frame = format!("{caller} through {frame}");
    }
    let dropped = if catches { BTreeSet::from(["a caught panic".to_string()]) } else { cleanup::calls_reached(program, pad)? };
    Ok(dropped.iter().map(|dropped| format!("{}\t{frame}\t{}", crate_of(&frame), without_type_arguments(dropped))).collect())
}

fn main() -> Result<(), Error> {
    let mut arguments = std::env::args().skip(1);
    let (Some(report), None) = (arguments.next(), arguments.next()) else {
        return Err("usage: skipped-drops <report>".into());
    };
    let text = std::fs::read_to_string(&report).map_err(|e| format!("{report}: {e}"))?;
    let mut frames: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for line in text.lines() {
        let (addresses, program) = line.split_once('\t').ok_or_else(|| format!("not a frame: {line}"))?;
        frames.entry(program).or_default().insert(addresses);
    }
    let mut drops = BTreeSet::new();
    for (path, frames) in frames {
        let program = program::Program::read(path)?;
        for line in frames {
            let addresses: Vec<u64> = line.split(' ').map(hex).collect::<Result<_, _>>()?;
            drops.extend(drops_in(&program, &addresses).map_err(|e| format!("{path}: {line}: {e}"))?);
        }
    }
    drops.iter().for_each(|drop| println!("{drop}"));
    Ok(())
}
