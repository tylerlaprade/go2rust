// unique.Make gives equal values one handle, which compares by pointer,
// as net/netip uses for an address's zone.
package main

import (
	"fmt"
	"net/netip"
	"unique"
)

type key struct {
	zone string
	n    int
}

func main() {
	a := unique.Make("eth0")
	b := unique.Make("eth" + fmt.Sprint(0))
	c := unique.Make("eth1")
	fmt.Println(a == b, a == c, a.Value(), c.Value())
	k1, k2 := unique.Make(key{"x", 1}), unique.Make(key{"x", 1})
	fmt.Println(k1 == k2, k1.Value().n)
	var zero unique.Handle[string]
	fmt.Println(zero == a)
	addr := netip.MustParseAddr("fe80::1%eth0")
	same := netip.MustParseAddr("fe80::1%eth0")
	fmt.Println(addr.Zone(), addr == same, addr.WithZone("eth1") == same)
}
