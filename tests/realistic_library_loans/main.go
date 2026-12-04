// A library: books embedding an item, loans with limits, custom error
// types matched with errors.As and errors.Is through %w, a deferred log
// write on a named result, books grouped by genre and sorted, and method
// values that copy the book they are taken from.
package main

import (
	"errors"
	"fmt"
	"sort"
	"strings"
	"time"
)

type Genre int

const (
	Fiction Genre = iota
	Science
	History
	Poetry
)

func (g Genre) String() string {
	switch g {
	case Fiction:
		return "fiction"
	case Science:
		return "science"
	case History:
		return "history"
	}
	return fmt.Sprintf("Genre(%d)", int(g))
}

type Item struct {
	ID    int
	Title string
	Added time.Duration
}

func (i Item) Label() string { return fmt.Sprintf("#%03d %s", i.ID, i.Title) }

type Book struct {
	Item
	Author string
	Genre  Genre
	Pages  int
	tags   []string
}

type Loan struct {
	Book   *Book
	Member string
	Days   int
}

type NotFoundError struct{ ID int }

func (e *NotFoundError) Error() string { return fmt.Sprintf("book %d not found", e.ID) }

type LimitError struct {
	Member string
	Limit  int
}

func (e LimitError) Error() string {
	return fmt.Sprintf("%s already has %d loans", e.Member, e.Limit)
}

var ErrAlreadyLoaned = errors.New("already loaned")

type Library struct {
	books   map[int]*Book
	loans   []Loan
	limit   int
	history []string
}

func NewLibrary(limit int) *Library {
	return &Library{books: map[int]*Book{}, limit: limit}
}

func (l *Library) Add(b Book) {
	copyB := b
	l.books[b.ID] = &copyB
	l.log("add", b.Label())
}

func (l *Library) log(kind, what string) {
	l.history = append(l.history, kind+":"+what)
}

func (l *Library) loansOf(member string) []Loan {
	var out []Loan
	for _, ln := range l.loans {
		if ln.Member == member {
			out = append(out, ln)
		}
	}
	return out
}

func (l *Library) Lend(id int, member string, days int) error {
	b, ok := l.books[id]
	if !ok {
		return fmt.Errorf("lend to %s: %w", member, &NotFoundError{ID: id})
	}
	for _, ln := range l.loans {
		if ln.Book == b {
			return fmt.Errorf("lend %q: %w", b.Title, ErrAlreadyLoaned)
		}
	}
	if n := len(l.loansOf(member)); n >= l.limit {
		return fmt.Errorf("lend %q: %w", b.Title, LimitError{member, n})
	}
	l.loans = append(l.loans, Loan{b, member, days})
	l.log("lend", fmt.Sprintf("%s->%s", b.Label(), member))
	return nil
}

func (l *Library) Return(id int) (late int, err error) {
	defer func() {
		if err == nil {
			l.log("return", fmt.Sprint(id))
		}
	}()
	for i, ln := range l.loans {
		if ln.Book.ID == id {
			l.loans = append(l.loans[:i], l.loans[i+1:]...)
			if ln.Days > 14 {
				late = ln.Days - 14
			}
			return late, nil
		}
	}
	return 0, &NotFoundError{id}
}

func describe(err error) string {
	var nf *NotFoundError
	var le LimitError
	switch {
	case err == nil:
		return "ok"
	case errors.As(err, &nf):
		return fmt.Sprintf("missing(%d)", nf.ID)
	case errors.As(err, &le):
		return fmt.Sprintf("limit(%s,%d)", le.Member, le.Limit)
	case errors.Is(err, ErrAlreadyLoaned):
		return "busy"
	default:
		return "other: " + err.Error()
	}
}

func main() {
	lib := NewLibrary(2)
	seed := []Book{
		{Item{1, "Dune", 3 * time.Hour}, "Herbert", Fiction, 412, []string{"desert", "classic"}},
		{Item{2, "Cosmos", 90 * time.Minute}, "Sagan", Science, 365, nil},
		{Item{3, "SPQR", 45 * time.Second}, "Beard", History, 608, []string{"rome"}},
		{Item{4, "Odes", 1500 * time.Millisecond}, "Keats", Poetry, 80, []string{}},
	}
	for _, b := range seed {
		lib.Add(b)
	}
	seed[0].Title = "changed"
	fmt.Println(lib.books[1].Title, seed[0].Title)

	attempts := []struct {
		id     int
		member string
		days   int
	}{{1, "ann", 10}, {2, "ann", 20}, {3, "ann", 5}, {1, "bob", 3}, {9, "bob", 1}, {3, "bob", 30}}
	for _, a := range attempts {
		err := lib.Lend(a.id, a.member, a.days)
		fmt.Printf("%-4s %d -> %-12s | %v\n", a.member, a.id, describe(err), err)
	}

	for _, id := range []int{2, 3, 7} {
		late, err := lib.Return(id)
		fmt.Println("return", id, late, err)
	}

	byGenre := map[Genre][]string{}
	for _, b := range lib.books {
		byGenre[b.Genre] = append(byGenre[b.Genre], b.Title)
	}
	genres := make([]Genre, 0, len(byGenre))
	for g := range byGenre {
		genres = append(genres, g)
	}
	sort.Slice(genres, func(i, j int) bool { return genres[i] < genres[j] })
	for _, g := range genres {
		fmt.Printf("%-10v %v\n", g, byGenre[g])
	}

	books := make([]*Book, 0, len(lib.books))
	for _, b := range lib.books {
		books = append(books, b)
	}
	sort.SliceStable(books, func(i, j int) bool {
		if len(books[i].tags) != len(books[j].tags) {
			return len(books[i].tags) > len(books[j].tags)
		}
		return books[i].ID < books[j].ID
	})
	for _, b := range books {
		fmt.Printf("%s by %-8s %5d pages %8v tags=%q nil=%t\n", b.Label(), b.Author, b.Pages, b.Added, b.tags, b.tags == nil)
	}

	labelers := []func() string{}
	for _, b := range books {
		labelers = append(labelers, b.Label)
	}
	books[0].Title = "renamed"
	for _, f := range labelers {
		fmt.Print(f(), "; ")
	}
	fmt.Println()

	total := 0
	for _, ln := range lib.loans {
		total += ln.Days
	}
	fmt.Printf("loans=%d total days=%d avg=%.2f\n", len(lib.loans), total, float64(total)/float64(len(lib.loans)))
	fmt.Println(strings.Join(lib.history, ", "))
	fmt.Printf("%v|%+v|%d|%x|%08b\n", Genre(7), lib.loans[0].Book.Item, Poetry, 255, 5)
}
