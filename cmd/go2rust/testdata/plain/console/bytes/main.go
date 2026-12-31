package main

import "os"

func main() {
	var typed [16]byte
	for i := 0; i < len(typed); i++ {
		typed[i] = 238
	}
	for i := 0; i < len(os.Args); i++ {
		os.Stdin.Read(typed[i : i+1])
	}
	for i := 0; i < len(os.Args); i++ {
		print(typed[i], " ")
	}
	println()
}
