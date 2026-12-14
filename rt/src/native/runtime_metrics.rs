//! runtime/metrics' runtime hook. The package is translated from its Go
//! source; runtime_readMetrics, which it declares without a body, fills
//! in samples as gc's runtime/metrics.go does: from the collector's and
//! the scheduler's counts where this runtime keeps them, and zero where
//! it keeps none (CPU time by class, the scan sizes, the latency and
//! pause histograms, which have one bucket and no weight).

use crate::mem::UPtr;
use crate::slice::Slice;
use crate::string::GoString;

/// metrics.ValueKind's values.
const BAD: isize = 0;
const UINT64: isize = 1;
const FLOAT64: isize = 2;
const HISTOGRAM: isize = 3;

/// The metrics metrics.All describes in Go 1.24, by name, with their
/// kinds: a name that is not one of them is read as KindBad.
static METRICS: &[(&str, isize)] = &[
    ("/cgo/go-to-c-calls:calls", UINT64),
    ("/cpu/classes/gc/mark/assist:cpu-seconds", FLOAT64),
    ("/cpu/classes/gc/mark/dedicated:cpu-seconds", FLOAT64),
    ("/cpu/classes/gc/mark/idle:cpu-seconds", FLOAT64),
    ("/cpu/classes/gc/pause:cpu-seconds", FLOAT64),
    ("/cpu/classes/gc/total:cpu-seconds", FLOAT64),
    ("/cpu/classes/idle:cpu-seconds", FLOAT64),
    ("/cpu/classes/scavenge/assist:cpu-seconds", FLOAT64),
    ("/cpu/classes/scavenge/background:cpu-seconds", FLOAT64),
    ("/cpu/classes/scavenge/total:cpu-seconds", FLOAT64),
    ("/cpu/classes/total:cpu-seconds", FLOAT64),
    ("/cpu/classes/user:cpu-seconds", FLOAT64),
    ("/gc/cycles/automatic:gc-cycles", UINT64),
    ("/gc/cycles/forced:gc-cycles", UINT64),
    ("/gc/cycles/total:gc-cycles", UINT64),
    ("/gc/gogc:percent", UINT64),
    ("/gc/gomemlimit:bytes", UINT64),
    ("/gc/heap/allocs-by-size:bytes", HISTOGRAM),
    ("/gc/heap/allocs:bytes", UINT64),
    ("/gc/heap/allocs:objects", UINT64),
    ("/gc/heap/frees-by-size:bytes", HISTOGRAM),
    ("/gc/heap/frees:bytes", UINT64),
    ("/gc/heap/frees:objects", UINT64),
    ("/gc/heap/goal:bytes", UINT64),
    ("/gc/heap/live:bytes", UINT64),
    ("/gc/heap/objects:objects", UINT64),
    ("/gc/heap/tiny/allocs:objects", UINT64),
    ("/gc/limiter/last-enabled:gc-cycle", UINT64),
    ("/gc/pauses:seconds", HISTOGRAM),
    ("/gc/scan/globals:bytes", UINT64),
    ("/gc/scan/heap:bytes", UINT64),
    ("/gc/scan/stack:bytes", UINT64),
    ("/gc/scan/total:bytes", UINT64),
    ("/gc/stack/starting-size:bytes", UINT64),
    ("/godebug/non-default-behavior/allowmultiplevcs:events", UINT64),
    ("/godebug/non-default-behavior/asynctimerchan:events", UINT64),
    ("/godebug/non-default-behavior/execerrdot:events", UINT64),
    ("/godebug/non-default-behavior/gocachehash:events", UINT64),
    ("/godebug/non-default-behavior/gocachetest:events", UINT64),
    ("/godebug/non-default-behavior/gocacheverify:events", UINT64),
    ("/godebug/non-default-behavior/gotestjsonbuildtext:events", UINT64),
    ("/godebug/non-default-behavior/gotypesalias:events", UINT64),
    ("/godebug/non-default-behavior/http2client:events", UINT64),
    ("/godebug/non-default-behavior/http2server:events", UINT64),
    ("/godebug/non-default-behavior/httplaxcontentlength:events", UINT64),
    ("/godebug/non-default-behavior/httpmuxgo121:events", UINT64),
    ("/godebug/non-default-behavior/httpservecontentkeepheaders:events", UINT64),
    ("/godebug/non-default-behavior/installgoroot:events", UINT64),
    ("/godebug/non-default-behavior/multipartmaxheaders:events", UINT64),
    ("/godebug/non-default-behavior/multipartmaxparts:events", UINT64),
    ("/godebug/non-default-behavior/multipathtcp:events", UINT64),
    ("/godebug/non-default-behavior/netedns0:events", UINT64),
    ("/godebug/non-default-behavior/panicnil:events", UINT64),
    ("/godebug/non-default-behavior/randautoseed:events", UINT64),
    ("/godebug/non-default-behavior/randseednop:events", UINT64),
    ("/godebug/non-default-behavior/rsa1024min:events", UINT64),
    ("/godebug/non-default-behavior/tarinsecurepath:events", UINT64),
    ("/godebug/non-default-behavior/tls10server:events", UINT64),
    ("/godebug/non-default-behavior/tls3des:events", UINT64),
    ("/godebug/non-default-behavior/tlsmaxrsasize:events", UINT64),
    ("/godebug/non-default-behavior/tlsrsakex:events", UINT64),
    ("/godebug/non-default-behavior/tlsunsafeekm:events", UINT64),
    ("/godebug/non-default-behavior/winreadlinkvolume:events", UINT64),
    ("/godebug/non-default-behavior/winsymlink:events", UINT64),
    ("/godebug/non-default-behavior/x509keypairleaf:events", UINT64),
    ("/godebug/non-default-behavior/x509negativeserial:events", UINT64),
    ("/godebug/non-default-behavior/x509rsacrt:events", UINT64),
    ("/godebug/non-default-behavior/x509usefallbackroots:events", UINT64),
    ("/godebug/non-default-behavior/x509usepolicies:events", UINT64),
    ("/godebug/non-default-behavior/zipinsecurepath:events", UINT64),
    ("/memory/classes/heap/free:bytes", UINT64),
    ("/memory/classes/heap/objects:bytes", UINT64),
    ("/memory/classes/heap/released:bytes", UINT64),
    ("/memory/classes/heap/stacks:bytes", UINT64),
    ("/memory/classes/heap/unused:bytes", UINT64),
    ("/memory/classes/metadata/mcache/free:bytes", UINT64),
    ("/memory/classes/metadata/mcache/inuse:bytes", UINT64),
    ("/memory/classes/metadata/mspan/free:bytes", UINT64),
    ("/memory/classes/metadata/mspan/inuse:bytes", UINT64),
    ("/memory/classes/metadata/other:bytes", UINT64),
    ("/memory/classes/os-stacks:bytes", UINT64),
    ("/memory/classes/other:bytes", UINT64),
    ("/memory/classes/profiling/buckets:bytes", UINT64),
    ("/memory/classes/total:bytes", UINT64),
    ("/sched/gomaxprocs:threads", UINT64),
    ("/sched/goroutines:goroutines", UINT64),
    ("/sched/latencies:seconds", HISTOGRAM),
    ("/sched/pauses/stopping/gc:seconds", HISTOGRAM),
    ("/sched/pauses/stopping/other:seconds", HISTOGRAM),
    ("/sched/pauses/total/gc:seconds", HISTOGRAM),
    ("/sched/pauses/total/other:seconds", HISTOGRAM),
    ("/sync/mutex/wait/total:seconds", FLOAT64),
];

/// metrics.Value, laid out as the translated struct is.
#[repr(C)]
struct Value {
    kind: isize,
    scalar: u64,
    pointer: UPtr,
}

/// metrics.Sample, laid out as the translated struct is.
#[repr(C)]
struct Sample {
    name: GoString,
    value: Value,
}

/// metrics.Float64Histogram, laid out as the translated struct is.
#[repr(C)]
struct Histogram {
    counts: Slice<u64>,
    buckets: Slice<f64>,
}

/// Fills in the n samples at p, each by its name.
pub fn runtime_readMetrics(p: UPtr, n: isize, _cap: isize) {
    let s = crate::gc::stats();
    let inuse = (s.heap - s.free - s.unmapped) as u64;
    let collections = crate::gc::collections() as u64;
    let forced = crate::gc::forced_collections() as u64;
    let percent = crate::gc::gc_percent();
    let samples = p.p as *mut Sample;
    for i in 0..n.max(0) as usize {
        // SAFETY: Read passes its slice's first element and length.
        let sample = unsafe { &mut *samples.add(i) };
        let name = String::from_utf8_lossy(sample.name.as_bytes()).into_owned();
        let kind = METRICS.iter().find(|(m, _)| *m == name).map_or(BAD, |&(_, k)| k);
        let scalar = match name.as_str() {
            "/gc/cycles/automatic:gc-cycles" => collections.saturating_sub(forced),
            "/gc/cycles/forced:gc-cycles" => forced,
            "/gc/cycles/total:gc-cycles" => collections,
            "/gc/gogc:percent" => percent.max(0) as u64,
            "/gc/gomemlimit:bytes" => crate::native::runtime_debug::setMemoryLimit(-1) as u64,
            "/gc/heap/allocs:bytes" => s.total as u64,
            "/gc/heap/frees:bytes" => (s.total as u64).saturating_sub(inuse),
            "/gc/heap/goal:bytes" if percent >= 0 => (inuse + inuse * percent as u64 / 100).max((4 << 20) * percent as u64 / 100),
            "/gc/heap/live:bytes" | "/memory/classes/heap/objects:bytes" => inuse,
            "/memory/classes/heap/free:bytes" => s.free as u64,
            "/memory/classes/heap/released:bytes" => s.unmapped as u64,
            "/memory/classes/total:bytes" => s.heap as u64,
            "/sched/gomaxprocs:threads" => crate::native::runtime::GOMAXPROCS(0) as u64,
            "/sched/goroutines:goroutines" => crate::native::runtime::NumGoroutine() as u64,
            _ => 0,
        };
        sample.value = match kind {
            UINT64 => Value { kind, scalar, pointer: UPtr { p: std::ptr::null_mut() } },
            FLOAT64 => Value { kind, scalar: 0f64.to_bits(), pointer: UPtr { p: std::ptr::null_mut() } },
            HISTOGRAM => Value { kind, scalar: 0, pointer: UPtr { p: empty_histogram() } },
            _ => Value { kind: BAD, scalar: 0, pointer: UPtr { p: std::ptr::null_mut() } },
        };
    }
}

/// A histogram of one bucket, from -Inf to +Inf, with no weight: a new
/// one each time, as Read gives each sample its own counts.
fn empty_histogram() -> *mut u8 {
    // On the collector's heap, as every Rust allocation is: the sample's
    // pointer keeps it.
    Box::into_raw(Box::new(Histogram { counts: Slice::from(vec![0u64]), buckets: Slice::from(vec![f64::NEG_INFINITY, f64::INFINITY]) })) as *mut u8
}
