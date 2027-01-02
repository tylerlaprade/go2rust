//go:debug containermaxprocs=0
package main

import "syscall"

func main() {
	syscall.Close(0)
	fd, err := syscall.Open("/dev/null", 0, 0)
	println(fd, err == nil)
	var p [2]int
	println(syscall.Pipe(p[:]) == nil, p[0], p[1])
	s, _ := syscall.Socket(syscall.AF_INET, syscall.SOCK_STREAM, 0)
	println(s)
	var st syscall.Stat_t
	println(syscall.Fstat(1, &st) == nil)
	fl, _, _ := syscall.Syscall(syscall.SYS_FCNTL, 1, syscall.F_GETFL, 0)
	println(fl & syscall.O_NONBLOCK)
}
