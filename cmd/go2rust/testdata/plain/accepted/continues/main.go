package main

import "fmt"

const step = 2

func steps(n int) int {
	total := 0
	for i := 0; i < n; i += 3 {
		if i%2 == 0 {
			continue
		}
		total += i
	}
	for i := n; i > 0; i-- {
		switch {
		case i == 4:
			continue
		case i == 2:
			break
		default:
			total += 100
		}
		total++
	}
	for i := 1; i < 100; i *= 2 {
		if i == 8 {
			continue
		}
		total += i
	}
	for i := 0; i < n; i += step {
		if i == 4 {
			continue
		}
		total += i
	}
	return total
}

func hidden(n int) int {
	total := 0
	for i := 0; i < n; i += 2 {
		i := i * 10
		if i == 20 {
			continue
		}
		i++
		total += i
	}
	for i := 0; i < n; i += 5 {
		if i > 3 {
			i := 7
			if total > i {
				continue
			}
		}
		total += i
	}
	return total
}

func nested(n int) int {
	total := 0
rows:
	for i := 0; i < n; i += 2 {
		for j := 0; j < n; j += 3 {
			if j == i {
				continue rows
			}
			if j > i {
				continue
			}
			if total > 60 {
				break rows
			}
			for total < 5 {
				total++
				if total == 3 {
					continue rows
				}
			}
			total += j + 1
		}
		total += 10
	}
	return total
}

func counted(list []int) int {
	total := 0
	for i := 0; i < len(list); i++ {
		if list[i] < 0 {
			continue
		}
		total += list[i] * i
	}
	for i, n := range list {
		switch n {
		case 3:
			continue
		case 4:
			if i > 1 {
				break
			}
			total += 1000
		case 5:
			total += 2000
		}
		total++
	}
	for i := 0; i < 3; i++ {
		if i == 1 {
			total += 7
			continue
		} else {
			continue
		}
	}
	return total
}

func main() {
	fmt.Println(steps(10), hidden(9), nested(9), nested(4))
	fmt.Println(counted([]int{1, -2, 3, 4, 5, 4}))
}
