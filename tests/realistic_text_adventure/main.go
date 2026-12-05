// A text adventure read from stdin: rooms in a map of pointers, commands in
// a map of handler functions, a bag counted in a map, errors told apart with
// errors.Is and errors.As. Taking an item removes it from the room's slice
// while ranging over it.
package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"sort"
	"strconv"
	"strings"
)

type Room struct {
	Name  string
	Desc  string
	Exits map[string]string
	Items []string
	Dark  bool
}

type Player struct {
	Room   string
	Bag    map[string]int
	Moves  int
	Health int
}

type World struct {
	Rooms  map[string]*Room
	Player *Player
	Log    []string
}

var ErrNoExit = errors.New("you can't go that way")

type CommandError struct {
	Cmd    string
	Reason string
}

func (e CommandError) Error() string { return e.Cmd + ": " + e.Reason }

type Handler func(w *World, args []string) (string, error)

func (w *World) here() *Room { return w.Rooms[w.Player.Room] }

func move(w *World, args []string) (string, error) {
	if len(args) == 0 {
		return "", CommandError{"go", "where?"}
	}
	dest, ok := w.here().Exits[args[0]]
	if !ok {
		return "", fmt.Errorf("go %s: %w", args[0], ErrNoExit)
	}
	w.Player.Room = dest
	w.Player.Moves++
	r := w.here()
	if r.Dark {
		w.Player.Health -= 10
		return fmt.Sprintf("%s. It is dark. (health %d)", r.Name, w.Player.Health), nil
	}
	return fmt.Sprintf("%s. %s", r.Name, r.Desc), nil
}

func take(w *World, args []string) (string, error) {
	if len(args) == 0 {
		return "", CommandError{"take", "what?"}
	}
	r := w.here()
	for i, it := range r.Items {
		if it == args[0] {
			r.Items = append(r.Items[:i], r.Items[i+1:]...)
			w.Player.Bag[it]++
			return "taken " + it, nil
		}
	}
	return "", CommandError{"take", fmt.Sprintf("no %q here", args[0])}
}

func look(w *World, _ []string) (string, error) {
	r := w.here()
	exits := make([]string, 0, len(r.Exits))
	for d := range r.Exits {
		exits = append(exits, d)
	}
	sort.Strings(exits)
	items := "nothing"
	if len(r.Items) > 0 {
		items = strings.Join(r.Items, ", ")
	}
	return fmt.Sprintf("%s: exits %v, you see %s", r.Name, exits, items), nil
}

func inventory(w *World, _ []string) (string, error) {
	if len(w.Player.Bag) == 0 {
		return "empty-handed", nil
	}
	names := make([]string, 0, len(w.Player.Bag))
	for k := range w.Player.Bag {
		names = append(names, k)
	}
	sort.Strings(names)
	var b strings.Builder
	for i, n := range names {
		if i > 0 {
			b.WriteString(", ")
		}
		b.WriteString(n)
		if c := w.Player.Bag[n]; c > 1 {
			b.WriteString(" x" + strconv.Itoa(c))
		}
	}
	return b.String(), nil
}

func main() {
	w := &World{
		Rooms: map[string]*Room{
			"hall":    {Name: "Hall", Desc: "A long hall.", Exits: map[string]string{"north": "library", "east": "cellar"}, Items: []string{"lamp", "coin"}},
			"library": {Name: "Library", Desc: "Dusty books.", Exits: map[string]string{"south": "hall"}, Items: []string{"book", "coin"}},
			"cellar":  {Name: "Cellar", Exits: map[string]string{"west": "hall"}, Dark: true, Items: []string{"coin"}},
		},
		Player: &Player{Room: "hall", Bag: map[string]int{}, Health: 100},
	}
	cmds := map[string]Handler{"go": move, "take": take, "look": look, "inv": inventory, "i": inventory}
	sc := bufio.NewScanner(os.Stdin)
	line := 0
	for sc.Scan() {
		line++
		fields := strings.Fields(strings.ToLower(sc.Text()))
		if len(fields) == 0 {
			continue
		}
		h, ok := cmds[fields[0]]
		if !ok {
			fmt.Printf("%d> unknown command %q\n", line, fields[0])
			continue
		}
		out, err := h(w, fields[1:])
		var ce CommandError
		switch {
		case errors.Is(err, ErrNoExit):
			fmt.Printf("%d> blocked: %v\n", line, err)
		case errors.As(err, &ce):
			fmt.Printf("%d> %s needs more: %s\n", line, ce.Cmd, ce.Reason)
		case err != nil:
			fmt.Printf("%d> error: %v\n", line, err)
		default:
			fmt.Printf("%d> %s\n", line, out)
		}
		w.Log = append(w.Log, fields[0])
	}
	fmt.Printf("moves=%d health=%d log=%d last=%s\n", w.Player.Moves, w.Player.Health, len(w.Log), w.Log[len(w.Log)-1])
}
