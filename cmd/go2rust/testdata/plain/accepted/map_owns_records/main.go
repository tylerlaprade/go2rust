package main

import "fmt"

type account struct {
	owner   string
	balance int
	notes   []string
}

func (a *account) deposit(amount int) { a.balance += amount }

func (a *account) show() string { return fmt.Sprintf("%s has %d", a.owner, a.balance) }

type bank struct {
	accounts map[string]*account
	changes  int
}

func open(owner string, amount int) *account {
	return &account{owner: owner, balance: amount}
}

func (b *bank) pay(owner string, amount int) {
	if a, ok := b.accounts[owner]; ok {
		a.balance += amount
		b.changes++
	} else {
		b.accounts[owner] = &account{owner: owner, balance: amount}
	}
}

func (b *bank) balance(owner string) int {
	a := b.accounts[owner]
	if a == nil {
		return -1
	}
	return a.balance
}

func (b *bank) move(from, to string, amount int) bool {
	a, ok := b.accounts[from]
	if !ok {
		return false
	}
	if a.balance < amount {
		return false
	}
	a.balance -= amount
	b.pay(to, amount)
	return true
}

func (b *bank) note(owner, text string) {
	a, ok := b.accounts[owner]
	if !ok {
		a = &account{owner: owner}
		b.accounts[owner] = a
	}
	a.notes = append(a.notes, text)
}

func (b *bank) close(owner string) {
	if b.accounts[owner] != nil {
		delete(b.accounts, owner)
	}
}

func add(a *account, amount int) { a.balance += amount }

func worth(accounts map[string]*account) int {
	total := 0
	for _, a := range accounts {
		total += a.balance
	}
	return total
}

func main() {
	b := &bank{accounts: make(map[string]*account)}
	b.pay("Ada", 5)
	b.pay("Bo", 7)
	b.pay("Ada", 10)
	fmt.Println(b.balance("Ada"), b.balance("Bo"), b.balance("Cy"), len(b.accounts), b.changes)
	fmt.Println(b.move("Ada", "Bo", 4), b.move("Ada", "Bo", 400), b.move("Cy", "Bo", 1))
	b.note("Cy", "new")
	b.note("Cy", "again")
	b.accounts["Dee"] = open("Dee", 2)
	b.accounts["Dee"].deposit(3)
	b.accounts["Dee"].owner += "dee"
	b.accounts["Dee"].balance *= 2
	fmt.Println(b.accounts["Dee"].show(), b.accounts["Cy"].notes[1], len(b.accounts["Cy"].notes))
	for _, a := range b.accounts {
		a.balance++
		add(a, 1)
		a.deposit(1)
	}
	fmt.Println(worth(b.accounts), b.balance("Ada"), b.balance("Cy"))
	if a := b.accounts["Bo"]; a != nil && a.balance > 10 {
		fmt.Println(a.show())
	}
	b.close("Bo")
	b.close("Bo")
	_, there := b.accounts["Bo"]
	fmt.Println(there, b.accounts["Ada"] == nil, len(b.accounts))
	byNumber := map[int]*account{1: {owner: "one"}, 2: {owner: "two", balance: 2}}
	first := byNumber[1]
	first.balance = 9
	for number, a := range byNumber {
		if number == 1 {
			fmt.Println(number, a.show())
		}
	}
	last := open("last", 1)
	last.deposit(1)
	byNumber[3] = last
	fmt.Println(byNumber[3].balance, worth(map[string]*account{"x": open("x", 8)}))
}
