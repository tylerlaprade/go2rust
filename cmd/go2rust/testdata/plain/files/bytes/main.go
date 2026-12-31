package main

import "os"

func walk(data []byte) {
	var seen [30000]byte
	at := 0
	for i := range data {
		at = (at*7 + int(data[i])) % 30000
		seen[at] += 200
		print(string(seen[at]), i%2 == 0)
	}
	println("walked", at, len(data))
}

func main() {
	key := [4]byte{'-', '-', '-', '-'}
	at := 1
	os.Stdin.Read(key[:1])
	os.Stdin.Read(key[2:3])
	os.Stdin.Read(key[at:-^at])
	println(key[0], key[1], key[2], key[3])
	if data, err := os.ReadFile(os.Args[1]); err == nil {
		walk(data)
	} else {
		println("nothing to read")
	}
}
