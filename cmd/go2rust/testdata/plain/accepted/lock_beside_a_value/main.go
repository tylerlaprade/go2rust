package main

import (
	"fmt"
	"sync"
)

type pile[T any] struct {
	mutex sync.Mutex
	all   []T
}

func newPile[T any]() *pile[T] {
	return &pile[T]{sync.Mutex{}, make([]T, 0)}
}

func (p *pile[T]) put(x T) {
	p.mutex.Lock()
	defer p.mutex.Unlock()
	p.all = append(p.all, x)
}

func (p *pile[T]) pop() (T, bool) {
	var x T
	p.mutex.Lock()
	defer p.mutex.Unlock()
	if len(p.all) == 0 {
		return x, false
	}
	x = p.all[len(p.all)-1]
	p.all = p.all[:len(p.all)-1]
	return x, true
}

func (p *pile[T]) size() int {
	p.mutex.Lock()
	defer p.mutex.Unlock()
	return len(p.all)
}

type visits struct {
	sync.Mutex
	n int
}

func (v *visits) add(n int) int {
	v.Lock()
	defer v.Unlock()
	v.n += n
	v.n++
	return v.n * 2
}

func (v *visits) clear() {
	v.Mutex.Lock()
	defer v.Mutex.Unlock()
	v.n = 0
}

type title struct {
	m    sync.Mutex
	text string
}

func (t *title) add(more string) string {
	t.m.Lock()
	defer t.m.Unlock()
	old := t.text
	t.text += more
	if len(t.text) > 6 {
		t.text = "long"
	}
	return old + "/" + t.text
}

func (t *title) double() int {
	t.m.Lock()
	defer t.m.Unlock()
	t.text += t.text
	t.text = "<" + t.text + ">"
	return len(t.text)
}

type player struct {
	name   string
	points int
}

type table struct {
	m       sync.Mutex
	players []player
}

func (t *table) award(name string, points int) int {
	t.m.Lock()
	defer t.m.Unlock()
	total := 0
	for i := range t.players {
		if t.players[i].name == name {
			t.players[i].points += points
		}
		total += t.players[i].points
	}
	return total
}

func (t *table) best() player {
	t.m.Lock()
	defer t.m.Unlock()
	best := player{}
	for _, p := range t.players {
		if p.points > best.points {
			best = p
		}
	}
	return best
}

func (t *table) reset() {
	t.m.Lock()
	defer t.m.Unlock()
	t.players = []player{{"new", 1}}
}

func main() {
	p := newPile[string]()
	p.put("a")
	p.put("b")
	x, ok := p.pop()
	fmt.Println(x, ok, p.size())
	p.pop()
	x, ok = p.pop()
	fmt.Println("["+x+"]", ok, p.size())
	numbers := newPile[int]()
	for i := range 4 {
		numbers.put(i * i)
	}
	n, _ := numbers.pop()
	fmt.Println(n, numbers.size())

	var v visits
	fmt.Println(v.add(2), v.add(3))
	v.clear()
	fmt.Println(v.add(1))

	t := &title{text: "ab"}
	fmt.Println(t.add("cd"), t.add("ef"), t.add("gh"))

	fmt.Println(t.double(), t.add("!"))

	game := table{players: []player{{"ann", 1}, {"bo", 2}}}
	fmt.Println(game.award("ann", 5), game.award("bo", 1), game.best().name)
	game.reset()
	fmt.Println(game.best().name, game.best().points)

	v.Lock()
	defer v.Unlock()
	fmt.Println(v.n)
}
