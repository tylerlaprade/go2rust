package main

import (
	"fmt"
	"os"
	"runtime"

	"golang.org/x/sys/cpu"
	"golang.org/x/sys/unix"
)

func main() {
	fmt.Println(unix.Getpid() == os.Getpid(), unix.Getuid() == os.Getuid(), unix.Getppid() == os.Getppid())
	var tv unix.Timeval
	fmt.Println(unix.Gettimeofday(&tv), tv.Sec > 1700000000)
	f, err := os.CreateTemp("", "x")
	if err != nil {
		panic(err)
	}
	defer os.Remove(f.Name())
	fmt.Println(unix.Flock(int(f.Fd()), unix.LOCK_EX))
	fmt.Println(unix.Pwrite(int(f.Fd()), []byte("hello, world"), 0))
	m, err := unix.Mmap(int(f.Fd()), 0, 12, unix.PROT_READ, unix.MAP_SHARED)
	fmt.Println(string(m), err)
	fmt.Println(unix.Munmap(m))
	var st unix.Stat_t
	fmt.Println(unix.Fstat(int(f.Fd()), &st), st.Size)
	_, err = unix.IoctlGetTermios(int(f.Fd()), ioctl)
	fmt.Println(err)
	_, err = unix.IoctlGetWinsize(int(f.Fd()), unix.TIOCGWINSZ)
	fmt.Println(err)
	var p [2]int
	fmt.Println(unix.Pipe(p[:]))
	unix.Write(p[1], []byte("x"))
	fds := []unix.PollFd{{Fd: int32(p[0]), Events: unix.POLLIN}}
	n, err := unix.Poll(fds, 1000)
	fmt.Println(n, err, fds[0].Revents == unix.POLLIN)
	var u unix.Utsname
	fmt.Println(unix.Uname(&u), unix.ByteSliceToString(u.Sysname[:]))
	var lim unix.Rlimit
	fmt.Println(unix.Getrlimit(unix.RLIMIT_NOFILE, &lim), lim.Cur > 0)
	fmt.Println(unix.Setrlimit(unix.RLIMIT_NOFILE, &lim))
	_, _, errno := unix.Syscall(unix.SYS_CLOSE, 12345, 0, 0)
	fmt.Println(errno, errno == unix.EBADF)
	av, err := unix.Auxv()
	fmt.Println(len(av) > 0, err)
	b := make([]byte, 8)
	fmt.Println(random(b))
	fmt.Println(unix.Access("/nowhere", unix.R_OK))
	fmt.Println(cpu.Initialized, runtime.GOARCH)
	fmt.Printf("%+v\n%+v\n", cpu.X86, cpu.ARM64)
}
