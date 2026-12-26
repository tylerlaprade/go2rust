package main

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"

	"golang.org/x/sys/unix"
)

func main() {
	dir, err := os.MkdirTemp("", "sys")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir)
	path := filepath.Join(dir, "file")
	fd, err := unix.Open(path, unix.O_CREAT|unix.O_RDWR, 0o640)
	fmt.Println(fd > 2, err)
	n, err := unix.Write(fd, []byte("hello, unix"))
	fmt.Println(n, err)
	buf := make([]byte, 5)
	n, err = unix.Pread(fd, buf, 7)
	fmt.Println(n, string(buf[:n]), err)
	var st unix.Stat_t
	fmt.Println(unix.Fstat(fd, &st), st.Size, st.Mode&0o777 == 0o640, st.Mode&unix.S_IFMT == unix.S_IFREG)
	fmt.Println(unix.Ftruncate(fd, 3), unix.Fstat(fd, &st), st.Size)
	mem, err := unix.Mmap(fd, 0, 3, unix.PROT_READ|unix.PROT_WRITE, unix.MAP_SHARED)
	fmt.Println(string(mem), err)
	mem[0] = 'J'
	fmt.Println(unix.Msync(mem, unix.MS_SYNC), unix.Munmap(mem))
	text, err := os.ReadFile(path)
	fmt.Println(string(text), err)
	fmt.Println(unix.Flock(fd, unix.LOCK_EX|unix.LOCK_NB), unix.Close(fd), unix.Close(fd))

	_, err = unix.Open(filepath.Join(dir, "none"), unix.O_RDONLY, 0)
	fmt.Println(err, errors.Is(err, os.ErrNotExist), err == unix.ENOENT, unix.ErrnoName(unix.ENOENT), unix.SignalName(unix.SIGTERM))
	var p [2]int
	fmt.Println(unix.Pipe(p[:]))
	unix.Write(p[1], []byte("x"))
	fds := []unix.PollFd{{Fd: int32(p[0]), Events: unix.POLLIN}}
	n, err = unix.Poll(fds, 1000)
	fmt.Println(n, err, fds[0].Revents&unix.POLLIN != 0)
	_, err = unix.IoctlGetWinsize(p[0], unix.TIOCGWINSZ)
	fmt.Println(err != nil, unix.Getpid() == os.Getpid(), unix.Getuid() == os.Getuid())
	var u unix.Utsname
	fmt.Println(unix.Uname(&u), unix.ByteSliceToString(u.Sysname[:]) != "")
	s, err := unix.Socketpair(unix.AF_UNIX, unix.SOCK_STREAM, 0)
	fmt.Println(err, unix.Sendto(s[0], []byte("pair"), 0, nil))
	n, _, err = unix.Recvfrom(s[1], buf, 0)
	fmt.Println(string(buf[:n]), err)
	size, err := unix.GetsockoptInt(s[0], unix.SOL_SOCKET, unix.SO_TYPE)
	fmt.Println(size == unix.SOCK_STREAM, err)
	var lim unix.Rlimit
	fmt.Println(unix.Getrlimit(unix.RLIMIT_NOFILE, &lim), lim.Cur > 0)
}
