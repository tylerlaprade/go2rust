package main

import "golang.org/x/sys/unix"

const ioctl = unix.TIOCGETA

func random(b []byte) (int, error) { return len(b), nil }
