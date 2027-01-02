package main

import (
	"fmt"
	"os"
	"runtime"
	"syscall"
	"unsafe"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func mapped(size uintptr) {
	at, _, err := syscall.Syscall6(syscall.SYS_MMAP, 0, size, syscall.PROT_READ|syscall.PROT_WRITE, syscall.MAP_ANON|syscall.MAP_PRIVATE, ^uintptr(0), 0)
	if err != 0 {
		panic(err)
	}
	bytes := unsafe.Slice((*byte)(*(*unsafe.Pointer)(unsafe.Pointer(&at))), size)
	bytes[0], bytes[size-1] = 1, 2
	fmt.Println(at>>32 != 0, bytes[0]+bytes[size-1])
	_, _, err = syscall.Syscall(syscall.SYS_MUNMAP, at, size, 0)
	fmt.Println(err)
}

func pipe() (from, to int) {
	if runtime.GOOS == "darwin" {
		const pipeOnMacs = 42
		first, second, err := syscall.Syscall(pipeOnMacs, 0, 0, 0)
		if err != 0 {
			panic(err)
		}
		return int(first), int(second)
	}
	var ends [2]int
	check(syscall.Pipe(ends[:]))
	return ends[0], ends[1]
}

func main() {
	mapped(1 << 16)
	mapped(1 << 24)

	f, err := os.CreateTemp("", "offsets")
	check(err)
	defer os.Remove(f.Name())
	for _, offset := range []uintptr{7, 0x80000000, 0xffffffff, 0x1ffffffff, 0x500000007} {
		at, _, err := syscall.Syscall(syscall.SYS_LSEEK, f.Fd(), offset, 0)
		fmt.Println(at, at == offset, err)
		_, _, err = syscall.Syscall(syscall.SYS_CLOSE, 1<<20, 0, 0)
		fmt.Println(err)
		at, _, err = syscall.RawSyscall(syscall.SYS_LSEEK, f.Fd(), 0, 1)
		fmt.Println(at, at == offset, err)
	}
	check(f.Close())

	at, second, failed := syscall.Syscall6(syscall.SYS_LSEEK, ^uintptr(0), 0, 0, 0, 0, 0)
	fmt.Println(int(at), second, failed == syscall.EBADF, failed)
	at, second, failed = syscall.RawSyscall6(syscall.SYS_CLOSE, 1<<20, 0, 0, 0, 0, 0)
	fmt.Println(int(at), second, failed == syscall.EBADF, failed)

	from, to := pipe()
	n, err := syscall.Write(to, []byte("through"))
	fmt.Println(n, err, from != to)
	got := make([]byte, 16)
	n, err = syscall.Read(from, got)
	fmt.Println(string(got[:n]), err)
}
