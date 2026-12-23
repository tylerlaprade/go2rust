package main

import "syscall"

func system() string {
	var u syscall.Utsname
	if err := syscall.Uname(&u); err != nil {
		return err.Error()
	}
	var name []byte
	for _, c := range u.Sysname {
		if c == 0 {
			break
		}
		name = append(name, byte(c))
	}
	return string(name)
}
