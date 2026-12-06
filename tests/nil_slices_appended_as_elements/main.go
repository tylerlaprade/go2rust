// append(all, v) to a [][]T with v a nil slice, from a variable, a field
// or a parameter, appends a nil element; a non-nil one shares its array.
package main

import "fmt"

type Doc struct {
	Tags []string
}

func collect(all [][]string, parts ...[]string) [][]string {
	for _, p := range parts {
		all = append(all, p)
	}
	return all
}

func addOne(all [][]string, p []string) [][]string {
	return append(all, p)
}

func main() {
	var v []string
	var all [][]string
	all = append(all, v)
	all = append(all, v, []string{"x"})
	w := []string{"y"}
	all = append(all, w)
	w[0] = "z"
	d := Doc{}
	all = append(all, d.Tags)
	all = addOne(all, nil)
	all = addOne(all, v)
	all = collect(all, v, w)
	fmt.Println(all, len(all), all[0] == nil, all[3] == nil, all[4] == nil, all[6] == nil)
	nums := [][]int{}
	var none []int
	for i := 0; i < 3; i++ {
		if i == 1 {
			nums = append(nums, none)
			continue
		}
		nums = append(nums, []int{i})
	}
	fmt.Println(nums, nums[1] == nil, len(nums[1]))
}
