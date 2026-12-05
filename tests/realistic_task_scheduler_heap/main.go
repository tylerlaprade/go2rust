package main

import (
	"container/heap"
	"errors"
	"fmt"
	"sort"
	"strconv"
	"strings"
	"unicode"
)

type Priority int

const (
	Low Priority = iota
	Normal
	High
	Urgent
)

func (p Priority) String() string {
	switch p {
	case Low:
		return "low"
	case Normal:
		return "normal"
	case High:
		return "high"
	case Urgent:
		return "urgent"
	}
	return "Priority(" + strconv.Itoa(int(p)) + ")"
}

type Task struct {
	ID       int
	Name     string
	Priority Priority
	Deps     []int
	Cost     float64
	index    int
}

type taskQueue []*Task

func (q taskQueue) Len() int { return len(q) }
func (q taskQueue) Less(i, j int) bool {
	if q[i].Priority != q[j].Priority {
		return q[i].Priority > q[j].Priority
	}
	return q[i].ID < q[j].ID
}
func (q taskQueue) Swap(i, j int) {
	q[i], q[j] = q[j], q[i]
	q[i].index = i
	q[j].index = j
}
func (q *taskQueue) Push(x any) {
	t := x.(*Task)
	t.index = len(*q)
	*q = append(*q, t)
}
func (q *taskQueue) Pop() any {
	old := *q
	n := len(old)
	t := old[n-1]
	old[n-1] = nil
	t.index = -1
	*q = old[:n-1]
	return t
}

var ErrCycle = errors.New("dependency cycle")

type ParseError struct {
	Line int
	Msg  string
}

func (e *ParseError) Error() string {
	return fmt.Sprintf("line %d: %s", e.Line, e.Msg)
}

func parseTasks(src string) (map[int]*Task, error) {
	tasks := make(map[int]*Task)
	for i, line := range strings.Split(strings.TrimSpace(src), "\n") {
		line = strings.TrimFunc(line, unicode.IsSpace)
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Fields(line)
		if len(fields) < 4 {
			return nil, &ParseError{Line: i + 1, Msg: fmt.Sprintf("want 4+ fields, got %d", len(fields))}
		}
		id, err := strconv.Atoi(fields[0])
		if err != nil {
			return nil, &ParseError{Line: i + 1, Msg: err.Error()}
		}
		var prio Priority
		switch strings.ToLower(fields[2]) {
		case "low":
			prio = Low
		case "normal":
			prio = Normal
		case "high":
			prio = High
		case "urgent":
			prio = Urgent
		default:
			return nil, &ParseError{Line: i + 1, Msg: "bad priority " + strconv.Quote(fields[2])}
		}
		cost, err := strconv.ParseFloat(fields[3], 64)
		if err != nil {
			return nil, &ParseError{Line: i + 1, Msg: err.Error()}
		}
		t := &Task{ID: id, Name: fields[1], Priority: prio, Cost: cost}
		for _, d := range fields[4:] {
			dep, err := strconv.Atoi(strings.TrimPrefix(d, "after:"))
			if err != nil {
				return nil, &ParseError{Line: i + 1, Msg: err.Error()}
			}
			t.Deps = append(t.Deps, dep)
		}
		tasks[id] = t
	}
	return tasks, nil
}

func schedule(tasks map[int]*Task) ([]*Task, error) {
	waiting := make(map[int]int)
	dependents := make(map[int][]int)
	for id, t := range tasks {
		waiting[id] = len(t.Deps)
		for _, d := range t.Deps {
			if _, ok := tasks[d]; !ok {
				return nil, fmt.Errorf("task %d (%s) depends on unknown task %d", id, t.Name, d)
			}
			dependents[d] = append(dependents[d], id)
		}
	}
	q := &taskQueue{}
	heap.Init(q)
	ids := make([]int, 0, len(tasks))
	for id := range tasks {
		ids = append(ids, id)
	}
	sort.Ints(ids)
	for _, id := range ids {
		if waiting[id] == 0 {
			heap.Push(q, tasks[id])
		}
	}
	var order []*Task
	for q.Len() > 0 {
		t := heap.Pop(q).(*Task)
		order = append(order, t)
		next := dependents[t.ID]
		sort.Ints(next)
		for _, d := range next {
			waiting[d]--
			if waiting[d] == 0 {
				heap.Push(q, tasks[d])
			}
		}
	}
	if len(order) != len(tasks) {
		return order, fmt.Errorf("scheduled %d of %d: %w", len(order), len(tasks), ErrCycle)
	}
	return order, nil
}

func report(name, src string) {
	fmt.Printf("== %s ==\n", name)
	tasks, err := parseTasks(src)
	var pe *ParseError
	if errors.As(err, &pe) {
		fmt.Printf("parse error at line %d: %v\n", pe.Line, err)
		return
	}
	order, err := schedule(tasks)
	total := 0.0
	byPrio := map[Priority][]string{}
	for i, t := range order {
		total += t.Cost
		byPrio[t.Priority] = append(byPrio[t.Priority], t.Name)
		fmt.Printf("%2d. %-10s %-7v %6.2f %v\n", i+1, t.Name, t.Priority, t.Cost, t.Deps)
	}
	if errors.Is(err, ErrCycle) {
		fmt.Println("cycle:", err)
	} else if err != nil {
		fmt.Println("error:", err)
	}
	prios := make([]Priority, 0, len(byPrio))
	for p := range byPrio {
		prios = append(prios, p)
	}
	sort.Slice(prios, func(i, j int) bool { return prios[i] > prios[j] })
	for _, p := range prios {
		fmt.Printf("  %s: %s\n", p, strings.Join(byPrio[p], ", "))
	}
	fmt.Printf("total cost %.1f over %d tasks\n", total, len(order))
}

func main() {
	report("build", `
# id name prio cost deps
1 fetch    normal 1.5
2 compile  high   4.25 after:1
3 test     high   3    after:2
4 docs     low    0.75 after:1
5 lint     urgent 0.5
6 package  normal 2    after:3 after:4 after:5
`)
	report("cycle", `
1 a normal 1 after:3
2 b normal 1 after:1
3 c normal 1 after:2
4 d high 2
`)
	report("bad", `
1 a normal 1
2 b sometimes 1
`)
	report("unknown", `
1 a normal 1 after:9
`)
	report("short", "1 a normal")
}
