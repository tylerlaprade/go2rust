package main

import (
	"fmt"
	"sync/atomic"
	"unsafe"
)

type node struct{ next *node }

func try(name string, operation func()) {
	defer func() { fmt.Println(name+":", recover()) }()
	operation()
	fmt.Println(name, "returned")
}

func functions() {
	var int32Pointer *int32
	try("AddInt32", func() { atomic.AddInt32(int32Pointer, 1) })
	try("AndInt32", func() { atomic.AndInt32(int32Pointer, 1) })
	try("CompareAndSwapInt32", func() { atomic.CompareAndSwapInt32(int32Pointer, 0, 1) })
	try("LoadInt32", func() { atomic.LoadInt32(int32Pointer) })
	try("OrInt32", func() { atomic.OrInt32(int32Pointer, 1) })
	try("StoreInt32", func() { atomic.StoreInt32(int32Pointer, 1) })
	try("SwapInt32", func() { atomic.SwapInt32(int32Pointer, 1) })
	var int64Pointer *int64
	try("AddInt64", func() { atomic.AddInt64(int64Pointer, 1) })
	try("AndInt64", func() { atomic.AndInt64(int64Pointer, 1) })
	try("CompareAndSwapInt64", func() { atomic.CompareAndSwapInt64(int64Pointer, 0, 1) })
	try("LoadInt64", func() { atomic.LoadInt64(int64Pointer) })
	try("OrInt64", func() { atomic.OrInt64(int64Pointer, 1) })
	try("StoreInt64", func() { atomic.StoreInt64(int64Pointer, 1) })
	try("SwapInt64", func() { atomic.SwapInt64(int64Pointer, 1) })
	var uint32Pointer *uint32
	try("AddUint32", func() { atomic.AddUint32(uint32Pointer, 1) })
	try("AndUint32", func() { atomic.AndUint32(uint32Pointer, 1) })
	try("CompareAndSwapUint32", func() { atomic.CompareAndSwapUint32(uint32Pointer, 0, 1) })
	try("LoadUint32", func() { atomic.LoadUint32(uint32Pointer) })
	try("OrUint32", func() { atomic.OrUint32(uint32Pointer, 1) })
	try("StoreUint32", func() { atomic.StoreUint32(uint32Pointer, 1) })
	try("SwapUint32", func() { atomic.SwapUint32(uint32Pointer, 1) })
	var uint64Pointer *uint64
	try("AddUint64", func() { atomic.AddUint64(uint64Pointer, 1) })
	try("AndUint64", func() { atomic.AndUint64(uint64Pointer, 1) })
	try("CompareAndSwapUint64", func() { atomic.CompareAndSwapUint64(uint64Pointer, 0, 1) })
	try("LoadUint64", func() { atomic.LoadUint64(uint64Pointer) })
	try("OrUint64", func() { atomic.OrUint64(uint64Pointer, 1) })
	try("StoreUint64", func() { atomic.StoreUint64(uint64Pointer, 1) })
	try("SwapUint64", func() { atomic.SwapUint64(uint64Pointer, 1) })
	var uintptrPointer *uintptr
	try("AddUintptr", func() { atomic.AddUintptr(uintptrPointer, 1) })
	try("AndUintptr", func() { atomic.AndUintptr(uintptrPointer, 1) })
	try("CompareAndSwapUintptr", func() { atomic.CompareAndSwapUintptr(uintptrPointer, 0, 1) })
	try("LoadUintptr", func() { atomic.LoadUintptr(uintptrPointer) })
	try("OrUintptr", func() { atomic.OrUintptr(uintptrPointer, 1) })
	try("StoreUintptr", func() { atomic.StoreUintptr(uintptrPointer, 1) })
	try("SwapUintptr", func() { atomic.SwapUintptr(uintptrPointer, 1) })
	var pointer *unsafe.Pointer
	try("CompareAndSwapPointer", func() { atomic.CompareAndSwapPointer(pointer, nil, nil) })
	try("LoadPointer", func() { atomic.LoadPointer(pointer) })
	try("StorePointer", func() { atomic.StorePointer(pointer, nil) })
	try("SwapPointer", func() { atomic.SwapPointer(pointer, nil) })
}

func methods() {
	var int32 *atomic.Int32
	try("Int32.Add", func() { int32.Add(1) })
	try("Int32.And", func() { int32.And(1) })
	try("Int32.CompareAndSwap", func() { int32.CompareAndSwap(0, 1) })
	try("Int32.Load", func() { int32.Load() })
	try("Int32.Or", func() { int32.Or(1) })
	try("Int32.Store", func() { int32.Store(1) })
	try("Int32.Swap", func() { int32.Swap(1) })
	var int64 *atomic.Int64
	try("Int64.Add", func() { int64.Add(1) })
	try("Int64.And", func() { int64.And(1) })
	try("Int64.CompareAndSwap", func() { int64.CompareAndSwap(0, 1) })
	try("Int64.Load", func() { int64.Load() })
	try("Int64.Or", func() { int64.Or(1) })
	try("Int64.Store", func() { int64.Store(1) })
	try("Int64.Swap", func() { int64.Swap(1) })
	var uint32 *atomic.Uint32
	try("Uint32.Add", func() { uint32.Add(1) })
	try("Uint32.And", func() { uint32.And(1) })
	try("Uint32.CompareAndSwap", func() { uint32.CompareAndSwap(0, 1) })
	try("Uint32.Load", func() { uint32.Load() })
	try("Uint32.Or", func() { uint32.Or(1) })
	try("Uint32.Store", func() { uint32.Store(1) })
	try("Uint32.Swap", func() { uint32.Swap(1) })
	var uint64 *atomic.Uint64
	try("Uint64.Add", func() { uint64.Add(1) })
	try("Uint64.And", func() { uint64.And(1) })
	try("Uint64.CompareAndSwap", func() { uint64.CompareAndSwap(0, 1) })
	try("Uint64.Load", func() { uint64.Load() })
	try("Uint64.Or", func() { uint64.Or(1) })
	try("Uint64.Store", func() { uint64.Store(1) })
	try("Uint64.Swap", func() { uint64.Swap(1) })
	var uintptr *atomic.Uintptr
	try("Uintptr.Add", func() { uintptr.Add(1) })
	try("Uintptr.And", func() { uintptr.And(1) })
	try("Uintptr.CompareAndSwap", func() { uintptr.CompareAndSwap(0, 1) })
	try("Uintptr.Load", func() { uintptr.Load() })
	try("Uintptr.Or", func() { uintptr.Or(1) })
	try("Uintptr.Store", func() { uintptr.Store(1) })
	try("Uintptr.Swap", func() { uintptr.Swap(1) })
	var boolean *atomic.Bool
	try("Bool.CompareAndSwap", func() { boolean.CompareAndSwap(false, true) })
	try("Bool.Load", func() { boolean.Load() })
	try("Bool.Store", func() { boolean.Store(true) })
	try("Bool.Swap", func() { boolean.Swap(true) })
	var pointer *atomic.Pointer[node]
	try("Pointer[node].CompareAndSwap", func() { pointer.CompareAndSwap(nil, &node{}) })
	try("Pointer[node].Load", func() { pointer.Load() })
	try("Pointer[node].Store", func() { pointer.Store(&node{}) })
	try("Pointer[node].Swap", func() { pointer.Swap(&node{}) })
	var value *atomic.Value
	try("Value.CompareAndSwap", func() { value.CompareAndSwap(nil, 1) })
	try("Value.Load", func() { value.Load() })
	try("Value.Store", func() { value.Store(1) })
	try("Value.Swap", func() { value.Swap(1) })
	try("Value.CompareAndSwap of nil", func() { value.CompareAndSwap(nil, nil) })
	try("Value.CompareAndSwap of two types", func() { value.CompareAndSwap(1, "one") })
	try("Value.Store of nil", func() { value.Store(nil) })
	try("Value.Swap of nil", func() { value.Swap(nil) })
}

func valuesStillWork() {
	var value atomic.Value
	value.Store("stored")
	fmt.Println(value.Load(), value.Swap("swapped"), value.CompareAndSwap("swapped", "compared"), value.Load())
}

func main() {
	functions()
	methods()
	valuesStillWork()
}
