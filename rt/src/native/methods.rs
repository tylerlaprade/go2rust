#![allow(unused_imports)]
use super::{CheckMethods, RuntimeMethods};
use crate as gort;

mod internal_sync {
    use super::*;
    use crate::native::internal_sync::{HashTrieMap, Mutex};
    use crate::prelude::*;

    crate::go_metadata!(methods HashTrieMap<K: [crate::go::GoType + crate::mem::Zero], V: [crate::go::GoType + crate::mem::Zero]> ("internal/sync")
        pointer All() -> gort::Func<dyn Fn(gort::Func<dyn Fn(K, V) -> bool + Send + Sync>) + Send + Sync> = "All";
        pointer Clear() -> () = "Clear()";
        pointer CompareAndDelete(a0_: K, a1_: V) -> bool = "CompareAndDelete";
        pointer CompareAndSwap(a0_: K, a1_: V, a2_: V) -> bool = "CompareAndSwap";
        pointer Delete(a0_: K) -> () = "Delete";
        pointer Load(a0_: K) -> (V, bool) = "Load";
        pointer LoadAndDelete(a0_: K) -> (V, bool) = "LoadAndDelete";
        pointer LoadOrStore(a0_: K, a1_: V) -> (V, bool) = "LoadOrStore";
        pointer Range(a0_: gort::Func<dyn Fn(K, V) -> bool + Send + Sync>) -> () = "Range";
        pointer Store(a0_: K, a1_: V) -> () = "Store";
        pointer Swap(a0_: K, a1_: V) -> (V, bool) = "Swap";
    );

    crate::go_metadata!(methods Mutex ("internal/sync")
        pointer Lock() -> () = "Lock()";
        pointer TryLock() -> bool = "TryLock() bool";
        pointer Unlock() -> () = "Unlock()";
    );

    #[inline]
    pub fn check(check: &mut impl CheckMethods) {
        check.check::<HashTrieMap<isize, isize>>();
        check.check::<Mutex>();
    }
}

mod runtime {
    use super::*;
    use crate::native::runtime::{
        BlockProfileRecord, Cleanup, Error, Frame, Frames, Func, MemProfileRecord, MemStats,
        PanicNilError, Pinner, StackRecord, TypeAssertionError, boundsError, errorAddressString,
        errorString, plainError, synctestDeadlockError,
    };
    use crate::prelude::*;

    crate::go_metadata!(methods BlockProfileRecord ("runtime")
        pointer Stack() -> gort::Slice<gort::Uintptr> = "Stack() []uintptr" => { |p_| StackRecord::Stack(addr!(p_.StackRecord)) };
    );

    crate::go_metadata!(methods Cleanup ("runtime")
        value Stop() -> () = "Stop()";
    );

    crate::go_metadata!(methods Frame ("runtime")
    );

    crate::go_metadata!(methods Frames ("runtime")
        pointer Next() -> (Frame, bool) = "Next() (runtime.Frame, bool)";
    );

    crate::go_metadata!(methods Func ("runtime")
        pointer Entry() -> gort::Uintptr = "Entry() uintptr";
        pointer FileLine(a0_: gort::Uintptr) -> (GoString, isize) = "FileLine(uintptr) (string, int)";
        pointer Name() -> GoString = "Name() string";
    );

    crate::go_metadata!(methods MemProfileRecord ("runtime")
        pointer InUseBytes() -> i64 = "InUseBytes() int64";
        pointer InUseObjects() -> i64 = "InUseObjects() int64";
        pointer Stack() -> gort::Slice<gort::Uintptr> = "Stack() []uintptr";
    );

    crate::go_metadata!(methods MemStats ("runtime")
    );

    crate::go_metadata!(methods PanicNilError ("runtime")
        pointer Error() -> GoString = "Error() string";
        pointer RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods Pinner ("runtime")
        pointer Pin(a0_: Iface) -> () = "Pin(interface{})";
        pointer Unpin() -> () = "Unpin()";
    );

    crate::go_metadata!(methods StackRecord ("runtime")
        pointer Stack() -> gort::Slice<gort::Uintptr> = "Stack() []uintptr";
    );

    crate::go_metadata!(methods TypeAssertionError ("runtime")
        pointer Error() -> GoString = "Error() string";
        pointer RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods boundsError ("runtime")
        value Error() -> GoString = "Error() string";
        value RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods errorAddressString ("runtime")
        value Addr() -> gort::Uintptr = "Addr() uintptr";
        value Error() -> GoString = "Error() string";
        value RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods errorString ("runtime")
        value Error() -> GoString = "Error() string";
        value RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods plainError ("runtime")
        value Error() -> GoString = "Error() string";
        value RuntimeError() -> () = "RuntimeError()";
    );

    crate::go_metadata!(methods synctestDeadlockError ("runtime")
        value Error() -> GoString = "Error() string";
    );

    #[inline]
    pub fn check(check: &mut impl CheckMethods) {
        check.check::<BlockProfileRecord>();
        check.check::<Cleanup>();
        check.check_interface::<Error>(&["Error() string", "RuntimeError()"]);
        check.check::<Frame>();
        check.check::<Frames>();
        check.check::<Func>();
        check.check::<MemProfileRecord>();
        check.check::<MemStats>();
        check.check::<PanicNilError>();
        check.check::<Pinner>();
        check.check::<StackRecord>();
        check.check::<TypeAssertionError>();
        check.check::<boundsError>();
        check.check::<errorAddressString>();
        check.check::<errorString>();
        check.check::<plainError>();
        check.check::<synctestDeadlockError>();
    }
}

mod sync {
    use super::*;
    use crate::native::sync::{
        Cond, Locker, Map, Mutex, Once, Pool, RWMutex, WaitGroup, noCopy, rlocker,
    };
    use crate::prelude::*;

    crate::go_metadata!(methods Cond ("sync")
        pointer Broadcast() -> () = "Broadcast()";
        pointer Signal() -> () = "Signal()";
        pointer Wait() -> () = "Wait()";
    );

    crate::go_metadata!(methods Map ("sync")
        pointer Clear() -> () = "Clear()";
        pointer CompareAndDelete(a0_: Iface, a1_: Iface) -> bool = "CompareAndDelete(interface{}, interface{}) bool";
        pointer CompareAndSwap(a0_: Iface, a1_: Iface, a2_: Iface) -> bool = "CompareAndSwap(interface{}, interface{}, interface{}) bool";
        pointer Delete(a0_: Iface) -> () = "Delete(interface{})";
        pointer Load(a0_: Iface) -> (Iface, bool) = "Load(interface{}) (interface{}, bool)";
        pointer LoadAndDelete(a0_: Iface) -> (Iface, bool) = "LoadAndDelete(interface{}) (interface{}, bool)";
        pointer LoadOrStore(a0_: Iface, a1_: Iface) -> (Iface, bool) = "LoadOrStore(interface{}, interface{}) (interface{}, bool)";
        pointer Range(a0_: gort::Func<dyn Fn(Iface, Iface) -> bool + Send + Sync>) -> () = "Range(func(interface{}, interface{}) bool)";
        pointer Store(a0_: Iface, a1_: Iface) -> () = "Store(interface{}, interface{})";
        pointer Swap(a0_: Iface, a1_: Iface) -> (Iface, bool) = "Swap(interface{}, interface{}) (interface{}, bool)";
    );

    crate::go_metadata!(methods Mutex ("sync")
        pointer Lock() -> () = "Lock()";
        pointer TryLock() -> bool = "TryLock() bool";
        pointer Unlock() -> () = "Unlock()";
    );

    crate::go_metadata!(methods Once ("sync")
        pointer Do(a0_: gort::Func<dyn Fn() + Send + Sync>) -> () = "Do(func())";
    );

    crate::go_metadata!(methods Pool ("sync")
        pointer Get() -> Iface = "Get() interface{}";
        pointer Put(a0_: Iface) -> () = "Put(interface{})";
    );

    crate::go_metadata!(methods RWMutex ("sync")
        pointer Lock() -> () = "Lock()";
        pointer RLock() -> () = "RLock()";
        pointer RLocker() -> Locker = "RLocker() sync.Locker";
        pointer RUnlock() -> () = "RUnlock()";
        pointer TryLock() -> bool = "TryLock() bool";
        pointer TryRLock() -> bool = "TryRLock() bool";
        pointer Unlock() -> () = "Unlock()";
    );

    crate::go_metadata!(methods WaitGroup ("sync")
        pointer Add(a0_: isize) -> () = "Add(int)";
        pointer Done() -> () = "Done()";
        pointer Go(a0_: gort::Func<dyn Fn() + Send + Sync>) -> () = "Go(func())";
        pointer Wait() -> () = "Wait()";
    );

    crate::go_metadata!(methods noCopy ("sync")
        pointer Lock() -> () = "Lock()";
        pointer Unlock() -> () = "Unlock()";
    );

    crate::go_metadata!(methods rlocker ("sync")
        pointer Lock() -> () = "Lock()";
        pointer Unlock() -> () = "Unlock()";
    );

    #[inline]
    pub fn check(check: &mut impl CheckMethods) {
        check.check::<Cond>();
        check.check_interface::<Locker>(&["Lock()", "Unlock()"]);
        check.check::<Map>();
        check.check::<Mutex>();
        check.check::<Once>();
        check.check::<Pool>();
        check.check::<RWMutex>();
        check.check::<WaitGroup>();
        check.check::<noCopy>();
        check.check::<rlocker>();
    }
}

mod sync_atomic {
    use super::*;
    use crate::native::sync_atomic::{
        Bool, Int32, Int64, Pointer, Uint32, Uint64, Uintptr, Value, noCopy,
    };
    use crate::prelude::*;

    crate::go_metadata!(methods Bool ("sync/atomic")
        pointer CompareAndSwap(a0_: bool, a1_: bool) -> bool = "CompareAndSwap(bool, bool) bool";
        pointer Load() -> bool = "Load() bool";
        pointer Store(a0_: bool) -> () = "Store(bool)";
        pointer Swap(a0_: bool) -> bool = "Swap(bool) bool";
    );

    crate::go_metadata!(methods Int32 ("sync/atomic")
        pointer Add(a0_: i32) -> i32 = "Add(int32) int32";
        pointer And(a0_: i32) -> i32 = "And(int32) int32";
        pointer CompareAndSwap(a0_: i32, a1_: i32) -> bool = "CompareAndSwap(int32, int32) bool";
        pointer Load() -> i32 = "Load() int32";
        pointer Or(a0_: i32) -> i32 = "Or(int32) int32";
        pointer Store(a0_: i32) -> () = "Store(int32)";
        pointer Swap(a0_: i32) -> i32 = "Swap(int32) int32";
    );

    crate::go_metadata!(methods Int64 ("sync/atomic")
        pointer Add(a0_: i64) -> i64 = "Add(int64) int64";
        pointer And(a0_: i64) -> i64 = "And(int64) int64";
        pointer CompareAndSwap(a0_: i64, a1_: i64) -> bool = "CompareAndSwap(int64, int64) bool";
        pointer Load() -> i64 = "Load() int64";
        pointer Or(a0_: i64) -> i64 = "Or(int64) int64";
        pointer Store(a0_: i64) -> () = "Store(int64)";
        pointer Swap(a0_: i64) -> i64 = "Swap(int64) int64";
    );

    crate::go_metadata!(methods Pointer<T: [crate::go::GoType + crate::mem::Zero]> ("sync/atomic")
        pointer CompareAndSwap(a0_: Ptr<T>, a1_: Ptr<T>) -> bool = "CompareAndSwap";
        pointer Load() -> Ptr<T> = "Load";
        pointer Store(a0_: Ptr<T>) -> () = "Store";
        pointer Swap(a0_: Ptr<T>) -> Ptr<T> = "Swap";
    );

    crate::go_metadata!(methods Uint32 ("sync/atomic")
        pointer Add(a0_: u32) -> u32 = "Add(uint32) uint32";
        pointer And(a0_: u32) -> u32 = "And(uint32) uint32";
        pointer CompareAndSwap(a0_: u32, a1_: u32) -> bool = "CompareAndSwap(uint32, uint32) bool";
        pointer Load() -> u32 = "Load() uint32";
        pointer Or(a0_: u32) -> u32 = "Or(uint32) uint32";
        pointer Store(a0_: u32) -> () = "Store(uint32)";
        pointer Swap(a0_: u32) -> u32 = "Swap(uint32) uint32";
    );

    crate::go_metadata!(methods Uint64 ("sync/atomic")
        pointer Add(a0_: u64) -> u64 = "Add(uint64) uint64";
        pointer And(a0_: u64) -> u64 = "And(uint64) uint64";
        pointer CompareAndSwap(a0_: u64, a1_: u64) -> bool = "CompareAndSwap(uint64, uint64) bool";
        pointer Load() -> u64 = "Load() uint64";
        pointer Or(a0_: u64) -> u64 = "Or(uint64) uint64";
        pointer Store(a0_: u64) -> () = "Store(uint64)";
        pointer Swap(a0_: u64) -> u64 = "Swap(uint64) uint64";
    );

    crate::go_metadata!(methods Uintptr ("sync/atomic")
        pointer Add(a0_: gort::Uintptr) -> gort::Uintptr = "Add(uintptr) uintptr";
        pointer And(a0_: gort::Uintptr) -> gort::Uintptr = "And(uintptr) uintptr";
        pointer CompareAndSwap(a0_: gort::Uintptr, a1_: gort::Uintptr) -> bool = "CompareAndSwap(uintptr, uintptr) bool";
        pointer Load() -> gort::Uintptr = "Load() uintptr";
        pointer Or(a0_: gort::Uintptr) -> gort::Uintptr = "Or(uintptr) uintptr";
        pointer Store(a0_: gort::Uintptr) -> () = "Store(uintptr)";
        pointer Swap(a0_: gort::Uintptr) -> gort::Uintptr = "Swap(uintptr) uintptr";
    );

    crate::go_metadata!(methods Value ("sync/atomic")
        pointer CompareAndSwap(a0_: Iface, a1_: Iface) -> bool = "CompareAndSwap(interface{}, interface{}) bool";
        pointer Load() -> Iface = "Load() interface{}";
        pointer Store(a0_: Iface) -> () = "Store(interface{})";
        pointer Swap(a0_: Iface) -> Iface = "Swap(interface{}) interface{}";
    );

    crate::go_metadata!(methods noCopy ("sync/atomic")
        pointer Lock() -> () = "Lock()";
        pointer Unlock() -> () = "Unlock()";
    );

    #[inline]
    pub fn check(check: &mut impl CheckMethods) {
        check.check::<Bool>();
        check.check::<Int32>();
        check.check::<Int64>();
        check.check::<Pointer<isize>>();
        check.check::<Uint32>();
        check.check::<Uint64>();
        check.check::<Uintptr>();
        check.check::<Value>();
        check.check::<noCopy>();
    }
}

mod unique {
    use super::*;
    use crate::native::unique::Handle;
    use crate::prelude::*;

    crate::go_metadata!(methods Handle<T: [crate::go::GoType + crate::mem::Zero]> ("unique")
        value Value() -> T = "Value";
    );

    #[inline]
    pub fn check(check: &mut impl CheckMethods) {
        check.check::<Handle<isize>>();
    }
}

#[inline]
pub fn check(check: &mut impl CheckMethods) {
    internal_sync::check(check);
    runtime::check(check);
    sync::check(check);
    sync_atomic::check(check);
    unique::check(check);
}
