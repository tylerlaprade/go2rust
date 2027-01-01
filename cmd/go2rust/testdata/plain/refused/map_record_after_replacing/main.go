package main

import "fmt"

type account struct{ balance int }

func main() {
	accounts := map[string]*account{"Ada": {5}}
	old := accounts["Ada"]
	accounts["Ada"] = &account{1}
	old.balance += 10
	fmt.Println(old.balance, accounts["Ada"].balance)
}
