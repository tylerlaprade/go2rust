package main

import (
	"container/heap"
	"fmt"
)

type Task struct {
	Name     string
	Priority int
}

type TaskHeap []Task

func (h TaskHeap) Len() int           { return len(h) }
func (h TaskHeap) Less(i, j int) bool { return h[i].Priority > h[j].Priority }
func (h TaskHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *TaskHeap) Push(x any)        { *h = append(*h, x.(Task)) }
func (h *TaskHeap) Pop() (v any) {
	*h, v = (*h)[:len(*h)-1], (*h)[len(*h)-1]
	return
}

type IntHeap []int

func (h IntHeap) Len() int           { return len(h) }
func (h IntHeap) Less(i, j int) bool { return h[i] < h[j] }
func (h IntHeap) Swap(i, j int)      { h[i], h[j] = h[j], h[i] }
func (h *IntHeap) Push(x any)        { *h = append(*h, x.(int)) }
func (h *IntHeap) Pop() (v any) {
	*h, v = (*h)[:len(*h)-1], (*h)[len(*h)-1]
	return
}

func main() {
	th := &TaskHeap{{"write", 2}, {"test", 5}}
	heap.Init(th)
	heap.Push(th, Task{"ship", 9})
	for th.Len() > 0 {
		t := heap.Pop(th).(Task)
		fmt.Print(t.Name, ":", t.Priority, " ")
	}
	fmt.Println()

	ih := &IntHeap{5, 2, 8}
	heap.Init(ih)
	heap.Push(ih, 3)
	for ih.Len() > 0 {
		fmt.Print(heap.Pop(ih), " ")
	}
	fmt.Println()

	var a, b any
	var n int
	a, b, n = 1.5, "two", 3
	fmt.Println(a, b, n)
	a, b = b, a
	fmt.Println(a, b)
	xs := []string{"p", "q"}
	a, n = xs[1], len(xs)
	fmt.Println(a, n)
}
