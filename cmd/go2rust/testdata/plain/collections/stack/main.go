package main

import "fmt"

type job struct {
	name string
	left int
}

type queue struct {
	jobs  []job
	marks [][]int
}

func (q *queue) take() job {
	last := q.jobs[len(q.jobs)-1]
	q.jobs = q.jobs[:len(q.jobs)-1]
	return last
}

func main() {
	numbers := []int{1, 2, 3}
	for len(numbers) > 1 {
		fmt.Println(numbers[len(numbers)-1])
		numbers = numbers[:len(numbers)-1]
	}
	numbers = append(numbers, 9)
	fmt.Println(len(numbers), numbers[0], numbers[1])

	q := queue{jobs: []job{{"one", 1}, {"two", 2}}, marks: [][]int{{4, 5}, {6}}}
	for len(q.jobs) > 0 {
		next := q.take()
		fmt.Println(next.name, next.left)
		if next.left > 1 {
			q.jobs = append(q.jobs, job{next.name, next.left - 1})
		}
	}
	q.marks[0] = q.marks[0][:len(q.marks[0])-1]
	fmt.Println(len(q.marks[0]), q.marks[0][0])
	q.take()
}
