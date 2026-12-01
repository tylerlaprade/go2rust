// A map keyed by a defined bool type builds, and orders its keys false
// before true, as fmt prints them (#449), here with a goroutine writing
// one too.
package main

import "fmt"

type Flag bool

type Done bool

func main() {
	m := map[Flag]int{}
	m[true] = 1
	m[Flag(false)] = 2
	fmt.Println(m[true], len(m), m)

	names := map[Flag]string{true: "yes", false: "no"}
	var f Flag = 1 > 2
	fmt.Println(names[f], names[!f])
	if v, ok := names[f]; ok {
		fmt.Println(v, ok)
	}
	delete(names, true)
	fmt.Println(len(names), names)

	count := 0
	for k, v := range m {
		if k {
			count += v
		}
	}
	fmt.Println(count)

	byDone := map[Done][]string{}
	byDone[true] = append(byDone[true], "a")
	byDone[false] = append(byDone[false], "b", "c")
	fmt.Println(byDone)
	fmt.Println(Flag(true) != Flag(false), f == !f)

	done := make(chan bool)
	go func() {
		m[f] += 10
		done <- true
	}()
	<-done
	fmt.Println(m)
}
