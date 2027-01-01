package main

import (
	"fmt"

	"example.org/p_lock_record_made_in_another_package/jar"
)

func main() {
	j := &jar.Jar{Coins: 3}
	fmt.Println(j.Add(2))
	fmt.Println(j.Add(4))
}
