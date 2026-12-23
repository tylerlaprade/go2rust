use crate::sched::local;

pub fn setBypass() {
    local().fips_bypass.set(true)
}

pub fn unsetBypass() {
    local().fips_bypass.set(false)
}

pub fn isBypassed() -> bool {
    local().fips_bypass.get()
}
