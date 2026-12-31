package main

import "fmt"

const (
	Limit = 4
	limit = 7
	Size  = 1
)

type Point struct{ X, x int }

type point struct{ Y int }

func (p Point) Sum() int { return p.X + p.x }

func (p Point) sum() int { return p.X * p.x }

func Main() int { return 11 }

func Next(n int) int { return n + 1 }

func NEXT(n int) int { return n + 10 }

func match(n int) int { return n * 2 }

func Match(n int) int { return n * 3 }

func Self() int { return 5 }

func self() int { return 6 }

func classify(n int) string {
	switch n {
	case limit:
		return "the private limit"
	case Limit:
		return "the public limit"
	}
	return "neither"
}

func sizes(n int) string {
	switch n {
	case Size:
		return "the package's"
	}
	const Size = 2
	switch n {
	case Size:
		return "the function's"
	}
	return "neither"
}

func total(userID int) int {
	sum := 0
	for userId := 0; userId < 3; userId++ {
		sum += userID * userId
	}
	{
		UserID := 100
		sum += UserID + userID
		if user_id := sum; user_id > userID {
			sum += user_id + UserID
		}
	}
	return sum
}

func main() {
	a, b := Point{2, 3}, point{4}
	fmt.Println(a.X, a.x, b.Y, a.Sum(), a.sum())
	next := Next(1)
	fmt.Println(next, Next(next), NEXT(next), Main())
	fmt.Println(match(5), Match(5), Self(), self())
	fmt.Println(classify(4), classify(7), classify(1))
	fmt.Println(sizes(1), sizes(2), sizes(3))
	fmt.Println(total(2))
}
