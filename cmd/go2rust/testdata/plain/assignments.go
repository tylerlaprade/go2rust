package main

import "fmt"

func largest(a, b, c int) int {
	most := a
	if b > most {
		most = b
	}
	if c > most {
		most = c
	}
	return most
}

func steps(n int) int {
	count := 0
	for n != 1 {
		if n&1 == 0 {
			n = half(n)
		} else {
			n = 3*n + 1
		}
		count++
	}
	return count
}

func half(n int) int {
	h := 0
	for h+h < n {
		h++
	}
	return h
}

func first_over(limit int) int {
	total := 0
	for i := 1; ; i++ {
		total += i
		if total > limit {
			return total
		}
	}
}

func main() {
	fmt.Println(largest(3, 9, 4))
	fmt.Println(steps(27))
	fmt.Println(first_over(100))
	i := 0
	for i < 3 {
		if i == 1 {
			fmt.Println("one")
		}
		i++
	}
	fmt.Println(i)
}
