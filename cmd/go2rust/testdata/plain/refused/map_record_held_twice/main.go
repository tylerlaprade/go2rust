package main

import "fmt"

type account struct{ balance int }

func main() {
	byName := make(map[string]*account)
	a := &account{5}
	byName["Ada"] = a
	byName["Countess"] = a
	byName["Ada"].balance += 10
	fmt.Println(byName["Countess"].balance, a.balance)
}
