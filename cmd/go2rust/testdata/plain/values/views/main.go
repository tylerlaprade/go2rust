package main

import (
	"fmt"
)

func room1() {
	a := make([]int, 1, 1)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room2() {
	a := make([]int, 1, 2)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room3() {
	a := make([]int, 1, 3)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room4() {
	a := make([]int, 1, 4)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room7() {
	a := make([]int, 1, 7)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room8() {
	a := make([]int, 1, 8)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room15() {
	a := make([]int, 1, 15)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room16() {
	a := make([]int, 1, 16)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room31() {
	a := make([]int, 1, 31)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room32() {
	a := make([]int, 1, 32)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room33() {
	a := make([]int, 1, 33)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room63() {
	a := make([]int, 1, 63)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room64() {
	a := make([]int, 1, 64)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room65() {
	a := make([]int, 1, 65)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room127() {
	a := make([]int, 1, 127)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room128() {
	a := make([]int, 1, 128)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room129() {
	a := make([]int, 1, 129)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room255() {
	a := make([]int, 1, 255)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room256() {
	a := make([]int, 1, 256)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room257() {
	a := make([]int, 1, 257)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room511() {
	a := make([]int, 1, 511)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room512() {
	a := make([]int, 1, 512)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room513() {
	a := make([]int, 1, 513)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room1023() {
	a := make([]int, 1, 1023)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room1024() {
	a := make([]int, 1, 1024)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room1025() {
	a := make([]int, 1, 1025)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room2047() {
	a := make([]int, 1, 2047)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room2048() {
	a := make([]int, 1, 2048)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room2049() {
	a := make([]int, 1, 2049)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room4095() {
	a := make([]int, 1, 4095)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room4096() {
	a := make([]int, 1, 4096)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func room4097() {
	a := make([]int, 1, 4097)
	b := a[:cap(a)]
	p := &b[0]
	a = append(a, 1)
	*p = 4
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
	a = append(a, 2, 3, 4)
	b[0] = 6
	fmt.Println(a[0], b[0], p == &a[0], cap(a))
}
func main() {
	room1()
	room2()
	room3()
	room4()
	room7()
	room8()
	room15()
	room16()
	room31()
	room32()
	room33()
	room63()
	room64()
	room65()
	room127()
	room128()
	room129()
	room255()
	room256()
	room257()
	room511()
	room512()
	room513()
	room1023()
	room1024()
	room1025()
	room2047()
	room2048()
	room2049()
	room4095()
	room4096()
	room4097()
}
