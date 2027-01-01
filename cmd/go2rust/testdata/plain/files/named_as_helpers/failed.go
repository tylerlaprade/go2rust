package main

import "fmt"

func failed(err error) bool {
	if err != nil {
		fmt.Println("failed:", err)
		return true
	}
	return false
}
