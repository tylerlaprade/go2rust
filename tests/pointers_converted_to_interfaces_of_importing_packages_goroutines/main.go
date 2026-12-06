package main

import (
	"fmt"

	"example.com/importerifacesgo/api"
	"example.com/importerifacesgo/store"
)

func main() {
	db := store.Open("main")
	db.Put("greeting", "hi there")
	db.Put("color", "blue")

	// main converts *store.DB to api's interfaces; api imports store, so
	// store cannot implement them, and api does.
	svc := api.NewService(db)
	results := make(chan string)
	go func() {
		for _, key := range []string{"greeting", "color", "size"} {
			results <- svc.Lookup(key)
		}
		close(results)
	}()
	for r := range results {
		fmt.Println(r)
	}

	described := make(chan string)
	go func() { described <- api.Describe(db) }()
	fmt.Println(<-described)
	go func() { described <- api.Default().Lookup("greeting") }()
	fmt.Println(<-described)

	var g api.Getter = db
	done := make(chan bool)
	go func() {
		v, ok := g.Get("color")
		fmt.Println(v, ok, db.Hits())
		done <- true
	}()
	<-done
	if same, ok := g.(*store.DB); ok {
		fmt.Println("same pointer:", same == db)
	}
}
