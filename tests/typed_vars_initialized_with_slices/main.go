// A variable declared with a type and initialized with a slice expression,
// var t []int = nums[1:] or var s string = str[1:], holds that slice, as
// t := nums[1:] does: t shares nums's array.
package main

import "fmt"

type Ints []int

func main() {
	str := "abcdef"
	var s string = str[1:]
	var s2 = str[:2]
	nums := []int{1, 2, 3}
	var t []int = nums[1:]
	var t2 = nums[:1]
	var u Ints = nums[:2]
	arr := [4]int{4, 5, 6, 7}
	var v []int = arr[1:3]
	t[0] = 9
	v[1] = 0
	fmt.Println(s, s2, t, t2, u, v, nums, arr)
	var b []byte = []byte(str)[2:4]
	b[0] = 'C'
	fmt.Println(string(b), len(b), cap(t), cap(v))
}
