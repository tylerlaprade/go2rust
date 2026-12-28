p='rt/src/sched.rs'; t=open(p).read()
a='''    let before = crate::gc::collecting();
    collect();
    if running_workers() > 1 {
        sleep(crate::gc::collecting() - before);
    } else {
'''
b='''    let before = crate::gc::collecting();
    let (count, at) = (crate::gc::collections(), Instant::now());
    collect();
    let took = at.elapsed();
    let collecting = crate::gc::collecting() - before;
    let count = crate::gc::collections() - count;
    if running_workers() > 1 {
        let at = Instant::now();
        sleep(collecting);
        if took > Duration::from_secs(1) || at.elapsed() > Duration::from_secs(1) {
            eprintln!("LONG: runtime.GC took {took:?}, {count} collections of {collecting:?} in all, then slept {:?}", at.elapsed());
        }
    } else {
'''
assert t.count(a)==1; open(p,'w').write(t.replace(a,b))
