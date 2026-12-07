// A pointer method that replaces its struct with a call's result,
// *a = a.WithDeposit(m) or *c = normalize(*c): the struct takes the
// value the call returns.
package main

import (
	"fmt"
	"strings"
)

type Money int64

type Account struct {
	ID      string
	Balance Money
	History [3]Money
}

func (a Account) WithDeposit(m Money) Account {
	a.Balance += m
	a.History[0], a.History[1], a.History[2] = a.History[1], a.History[2], m
	return a
}

func (a *Account) Deposit(m Money) {
	*a = a.WithDeposit(m)
}

type Config struct {
	Name  string
	Ports []int
}

func normalize(c Config) Config {
	c.Name = strings.ToLower(strings.TrimSpace(c.Name))
	if len(c.Ports) == 0 {
		c.Ports = []int{80}
	}
	return c
}

func (c *Config) Normalize() *Config {
	*c = normalize(*c)
	return c
}

func (c *Config) Reset() {
	*c = Config{Name: "default"}
}

func main() {
	a := &Account{ID: "ann"}
	a.Deposit(1050)
	a.Deposit(299)
	fmt.Println(a.ID, a.Balance, a.History)
	accounts := []Account{{ID: "x"}, {ID: "y"}}
	for i := range accounts {
		accounts[i].Deposit(Money(i + 1))
	}
	fmt.Println(accounts)
	c := &Config{Name: "  Web  "}
	fmt.Println(*c.Normalize())
	other := *c
	c.Reset()
	fmt.Println(*c, other)
}
