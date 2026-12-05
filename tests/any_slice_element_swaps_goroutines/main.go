package main

import (
	"container/heap"
	"fmt"
	"sort"
)

// Elements of a []any, a defined []any and an [N]any swapped with
// s[i], s[j] = s[j], s[i], as sort.Interface and heap.Interface
// implementations over them do.

type bag []any

func (b bag) Len() int           { return len(b) }
func (b bag) Less(i, j int) bool { return fmt.Sprint(b[i]) < fmt.Sprint(b[j]) }
func (b bag) Swap(i, j int)      { b[i], b[j] = b[j], b[i] }

type edge struct {
	node string
	dist int
}

type queue []any

func (q queue) Len() int           { return len(q) }
func (q queue) Less(i, j int) bool { return q[i].(edge).dist < q[j].(edge).dist }
func (q queue) Swap(i, j int)      { q[i], q[j] = q[j], q[i] }
func (q *queue) Push(x any)        { *q = append(*q, x) }
func (q *queue) Pop() any {
	old := *q
	x := old[len(old)-1]
	*q = old[:len(old)-1]
	return x
}

func shortest(graph map[string]map[string]int, from string) map[string]int {
	dist := map[string]int{from: 0}
	q := &queue{}
	heap.Push(q, edge{from, 0})
	for q.Len() > 0 {
		cur := heap.Pop(q).(edge)
		if cur.dist > dist[cur.node] {
			continue
		}
		for next, w := range graph[cur.node] {
			d := cur.dist + w
			if old, ok := dist[next]; !ok || d < old {
				dist[next] = d
				heap.Push(q, edge{next, d})
			}
		}
	}
	return dist
}

func main() {
	xs := []any{1, "two", 3.0}
	xs[0], xs[2] = xs[2], xs[0]
	arr := [3]any{true, nil, 'x'}
	arr[0], arr[1] = arr[1], arr[0]
	fmt.Println(xs, arr)

	b := bag{"pear", 10, "apple", 2.5, false}
	sort.Sort(b)
	fmt.Println(b)

	graph := map[string]map[string]int{
		"a": {"b": 4, "c": 1},
		"c": {"b": 2, "d": 7},
		"b": {"d": 1},
	}
	result := make(chan map[string]int)
	go func() { result <- shortest(graph, "a") }()
	d := <-result
	fmt.Println(d["a"], d["b"], d["c"], d["d"])
}
