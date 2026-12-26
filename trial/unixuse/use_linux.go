package main

import "golang.org/x/sys/unix"

const ioctl = unix.TCGETS

func random(b []byte) (int, error) { return unix.Getrandom(b, 0) }
