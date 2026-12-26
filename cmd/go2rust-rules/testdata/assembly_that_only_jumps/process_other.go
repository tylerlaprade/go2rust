//go:build !unix

package main

import "os"

func processID() int {
	return os.Getpid()
}
