package main

import (
	"fmt"
	"strconv"
)

func main() {
	n, m := 5, -7
	s := "s"
	fmt.Println("a" + strconv.Itoa(n))
	fmt.Println(strconv.Itoa(n) + "a")
	fmt.Println(strconv.Itoa(n) + strconv.Itoa(m))
	fmt.Println(strconv.Itoa(n)+s+strconv.Itoa(m), s+strconv.Itoa(n+m), strconv.Itoa(n), strconv.Itoa(-n))
	fmt.Println("a" + ("b" + strconv.Itoa(n)))
	fmt.Println("5" == strconv.Itoa(n), strconv.Itoa(n) == strconv.Itoa(m), s < strconv.Itoa(n))
	fmt.Printf("%s %v %5s\n", "a"+strconv.Itoa(n), strconv.Itoa(n)+"a", s+strconv.Itoa(m))
	fmt.Printf("%s %v %5s\n", strconv.Itoa(n)+strconv.Itoa(m), strconv.Itoa(n), strconv.Itoa(m))
	last := fmt.Sprintf("%s", "a"+strconv.Itoa(n))
	first := fmt.Sprintf("%v", strconv.Itoa(n)+"a")
	both := fmt.Sprintf("%s|%s", strconv.Itoa(n)+strconv.Itoa(m), strconv.Itoa(n))
	fmt.Println(last, first, both)
	fmt.Println(fmt.Sprintf("%d", n)+strconv.Itoa(m), "a"+fmt.Sprintf("%s", s+strconv.Itoa(n)))
}
