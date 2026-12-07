// Arguments packed into a method's variadic parameter that read fields of
// defined string types: each is read before the call, which can then write
// the fields it read.
package main

import (
	"fmt"
	"strings"
)

type Name string

type Unit string

type Account struct {
	Owner Name
	Unit  Unit
	Total int
	log   []string
}

func (a *Account) Logf(format string, args ...any) {
	a.log = append(a.log, fmt.Sprintf(format, args...))
}

func (a *Account) Rename(format string, args ...any) {
	a.Owner = Name(strings.ToUpper(fmt.Sprintf(format, args...)))
	a.Unit += "!"
}

func (a *Account) Tag(tags ...Name) {
	for _, t := range tags {
		a.Owner += "+" + t
	}
}

type Ledger struct {
	accounts []*Account
	lines    []string
}

func (l *Ledger) Record(parts ...any) {
	l.lines = append(l.lines, fmt.Sprint(parts...))
}

func main() {
	a := &Account{Owner: "ann", Unit: "usd", Total: 5}
	a.Logf("%s has %d %s", a.Owner, a.Total, a.Unit)
	a.Rename("%s-%s", a.Owner, a.Unit)
	fmt.Println(a.Owner, a.Unit)
	a.Tag(a.Owner, Name(a.Unit))
	fmt.Println(a.Owner)
	l := &Ledger{accounts: []*Account{a, {Owner: "bob", Unit: "eur", Total: 2}}}
	for _, acct := range l.accounts {
		l.Record(acct.Owner, " ", acct.Total, " ", acct.Unit)
		acct.Rename("%s/%d", acct.Owner, acct.Total)
	}
	v := *a
	v.Logf("copy %s %s", v.Owner, v.Unit)
	fmt.Println(a.log, v.log)
	fmt.Println(strings.Join(l.lines, "; "))
	for _, acct := range l.accounts {
		fmt.Println(acct.Owner, acct.Unit)
	}
}
