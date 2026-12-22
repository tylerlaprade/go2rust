package main

import (
	"errors"
	"fmt"
)

// ErrUnknownAccount is returned when no account has the given owner.
var ErrUnknownAccount = errors.New("unknown account")

type InsufficientFundsError struct {
	Owner   string
	Balance int64
	Wanted  int64
}

func (e *InsufficientFundsError) Error() string {
	return fmt.Sprintf("%s has %d cents, not %d", e.Owner, e.Balance, e.Wanted)
}

// Account holds one customer's money, in cents.
type Account struct {
	Owner   string
	Balance int64 // never negative
	History []Entry
}

type Entry struct {
	Note   string
	Amount int64
}

func (a *Account) Deposit(amount int64, note string) {
	a.Balance += amount
	a.History = append(a.History, Entry{Note: note, Amount: amount})
}

func (a *Account) Withdraw(amount int64, note string) error {
	if amount > a.Balance {
		return &InsufficientFundsError{Owner: a.Owner, Balance: a.Balance, Wanted: amount}
	}
	a.Balance -= amount
	a.History = append(a.History, Entry{note, -amount})
	return nil
}

func (a Account) Summary() string {
	return fmt.Sprintf("%-6s %8.2f in %d entries", a.Owner, float64(a.Balance)/100, len(a.History))
}

type Bank struct {
	accounts map[string]*Account
}

func NewBank() *Bank {
	return &Bank{accounts: make(map[string]*Account)}
}

func (b *Bank) Open(owner string, opening int64) *Account {
	account := &Account{Owner: owner}
	account.Deposit(opening, "opening balance")
	b.accounts[owner] = account
	return account
}

func (b *Bank) Find(owner string) (*Account, error) {
	account, ok := b.accounts[owner]
	if !ok {
		return nil, fmt.Errorf("find %q: %w", owner, ErrUnknownAccount)
	}
	return account, nil
}

// Transfer moves amount from one account to another. It changes neither
// account when it returns an error.
func (b *Bank) Transfer(from, to string, amount int64) error {
	source, err := b.Find(from)
	if err != nil {
		return err
	}
	target, err := b.Find(to)
	if err != nil {
		return err
	}
	// Withdraw first: it is the step that can still fail.
	if err := source.Withdraw(amount, "to "+to); err != nil {
		return fmt.Errorf("transfer to %s: %w", to, err)
	}
	target.Deposit(amount, "from "+from)
	return nil
}

func main() {
	bank := NewBank()
	ada := bank.Open("Ada", 12_500)
	bank.Open("Grace", 300)

	transfers := []struct {
		from, to string
		amount   int64
	}{
		{"Ada", "Grace", 2_550},
		{"Grace", "Ada", 9_999},
		{"Ada", "Linus", 100},
	}
	for i, t := range transfers {
		err := bank.Transfer(t.from, t.to, t.amount)
		var short *InsufficientFundsError
		switch {
		case err == nil:
			fmt.Printf("%d: moved %d\n", i, t.amount)
		case errors.As(err, &short):
			fmt.Printf("%d: %v (short by %d)\n", i, err, short.Wanted-short.Balance)
		case errors.Is(err, ErrUnknownAccount):
			fmt.Printf("%d: %v\n", i, err)
		}
	}

	// A copy of the struct does not see later deposits.
	snapshot := *ada
	ada.Deposit(1, "interest")
	fmt.Println(snapshot.Summary())
	fmt.Println(ada.Summary())
	for _, entry := range ada.History {
		fmt.Printf("  %+d %s\n", entry.Amount, entry.Note)
	}
}
