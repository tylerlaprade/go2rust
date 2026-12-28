package main

import "syscall"

func system() string {
	name, err := syscall.Sysctl("kern.ostype")
	if err != nil {
		return err.Error()
	}
	return name
}
