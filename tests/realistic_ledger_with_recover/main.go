package main

import (
	"errors"
	"fmt"
	"sort"
	"strings"
)

type Money int64

func (m Money) String() string {
	sign := ""
	if m < 0 {
		sign = "-"
		m = -m
	}
	return fmt.Sprintf("%s$%d.%02d", sign, m/100, m%100)
}

type Entry struct {
	Account string
	Amount  Money
	Memo    string
}

type Base struct {
	ID   int
	Tags []string
}

func (b *Base) Tag(t string) { b.Tags = append(b.Tags, t) }
func (b Base) HasTag(t string) bool {
	for _, x := range b.Tags {
		if x == t {
			return true
		}
	}
	return false
}

type Transaction struct {
	Base
	Entries []Entry
	Posted  bool
}

type Ledger struct {
	balances map[string]Money
	history  []*Transaction
	hooks    []func(*Transaction)
	nextID   int
}

var ErrUnbalanced = errors.New("unbalanced transaction")

type AccountError struct {
	Account string
	Reason  string
}

func (e AccountError) Error() string { return e.Account + ": " + e.Reason }

func NewLedger(accounts ...string) *Ledger {
	l := &Ledger{balances: map[string]Money{}}
	for _, a := range accounts {
		l.balances[a] = 0
	}
	return l
}

func (l *Ledger) OnPost(f func(*Transaction)) { l.hooks = append(l.hooks, f) }

func (l *Ledger) Post(entries ...Entry) (tx *Transaction, err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("post failed: %v", r)
			tx = nil
		}
	}()
	var sum Money
	for _, e := range entries {
		if _, ok := l.balances[e.Account]; !ok {
			return nil, AccountError{e.Account, "no such account"}
		}
		if e.Amount == 0 {
			panic(fmt.Sprintf("zero amount on %q", e.Account))
		}
		sum += e.Amount
	}
	if sum != 0 {
		return nil, fmt.Errorf("%w: off by %v", ErrUnbalanced, sum)
	}
	l.nextID++
	tx = &Transaction{Base: Base{ID: l.nextID}, Entries: entries}
	for _, e := range entries {
		l.balances[e.Account] += e.Amount
	}
	tx.Posted = true
	l.history = append(l.history, tx)
	for _, h := range l.hooks {
		h(tx)
	}
	return tx, nil
}

func (l *Ledger) Report() string {
	var b strings.Builder
	names := make([]string, 0, len(l.balances))
	for n := range l.balances {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		fmt.Fprintf(&b, "%-10s %10v\n", n, l.balances[n])
	}
	return b.String()
}

func main() {
	l := NewLedger("cash", "revenue", "expenses", "bank")
	big := 0
	l.OnPost(func(t *Transaction) {
		for _, e := range t.Entries {
			if e.Amount >= 10000 || e.Amount <= -10000 {
				t.Tag("large")
				big++
				return
			}
		}
	})
	audit := []string{}
	l.OnPost(func(t *Transaction) { audit = append(audit, fmt.Sprintf("tx%d/%d", t.ID, len(t.Entries))) })

	attempts := [][]Entry{
		{{"cash", 2500, "sale"}, {"revenue", -2500, "sale"}},
		{{"bank", 15000, "loan"}, {"cash", -15000, "loan"}},
		{{"expenses", 1999, "lunch"}, {"cash", -1000, "lunch"}},
		{{"savings", 100, "x"}, {"cash", -100, "x"}},
		{{"cash", 0, "nothing"}, {"revenue", 0, "nothing"}},
		{{"expenses", 450, "coffee"}, {"cash", -450, "coffee"}},
	}
	for i, entries := range attempts {
		tx, err := l.Post(entries...)
		var ae AccountError
		switch {
		case err == nil:
			fmt.Printf("%d: posted tx%d large=%t tags=%v\n", i, tx.ID, tx.HasTag("large"), tx.Tags)
		case errors.Is(err, ErrUnbalanced):
			fmt.Printf("%d: rejected (%v)\n", i, err)
		case errors.As(err, &ae):
			fmt.Printf("%d: bad account %q: %v\n", i, ae.Account, ae)
		default:
			fmt.Printf("%d: error %v (tx nil: %t)\n", i, err, tx == nil)
		}
	}
	fmt.Print(l.Report())
	fmt.Println("audit:", strings.Join(audit, " "), "big:", big)
	last := l.history[len(l.history)-1]
	fmt.Printf("%+v\n", last.Entries[0])
	fmt.Printf("%v %d\n", last.Base, len(l.history))
	total := Money(0)
	for _, tx := range l.history {
		for _, e := range tx.Entries {
			if e.Amount > 0 {
				total += e.Amount
			}
		}
	}
	fmt.Println("volume", total, Money(-7))
}
