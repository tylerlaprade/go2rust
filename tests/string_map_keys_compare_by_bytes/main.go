package main

import "fmt"

func main() {
	bytes := "\xff\x00abcdefghijklmnopqrstuvwxyz"
	names := map[string]int{}
	for n := 0; n <= len(bytes); n++ {
		names[bytes[:n]] = n
	}
	ok := len(names) == len(bytes)+1
	for n := 0; n <= len(bytes); n++ {
		key := bytes[:n]
		v, found := names[key]
		ok = ok && found && v == n
		v, found = names[string([]byte(key))]
		ok = ok && found && v == n
		if n > 0 {
			changed := []byte(key)
			changed[n-1] ^= 1
			_, found = names[string(changed)]
			ok = ok && !found
		}
	}
	fmt.Println(len(names), ok)
}
