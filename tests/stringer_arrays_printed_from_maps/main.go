package main

import "fmt"

// m[k] of a defined array type with a String method prints through the
// method, as the Go tour's IPAddr does: the read is a copy of the array.

type IPAddr [4]byte

func (ip IPAddr) String() string { return fmt.Sprintf("%v.%v.%v.%v", ip[0], ip[1], ip[2], ip[3]) }

type Vec [2]int

func main() {
	hosts := map[string]IPAddr{"loopback": {127, 0, 0, 1}, "googleDNS": {8, 8, 8, 8}}
	for _, name := range []string{"googleDNS", "loopback", "missing"} {
		fmt.Printf("%v: %v\n", name, hosts[name])
	}
	fmt.Println(hosts["loopback"])
	fmt.Printf("%s|%v\n", hosts["googleDNS"], hosts)
	vs := map[int]Vec{1: {3, 4}}
	fmt.Println(vs[1], vs[2])
}
