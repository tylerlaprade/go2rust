package main

import (
	"fmt"

	"example.com/importerifaces/api"
	"example.com/importerifaces/store"
)

func main() {
	db := store.Open("main")
	db.Put("greeting", "hi there")
	db.Put("color", "blue")

	// main converts *store.DB to api's interfaces; api imports store, so
	// store cannot implement them, and api does.
	svc := api.NewService(db)
	fmt.Println(svc.Lookup("greeting"), svc.Lookup("color"), svc.Lookup("size"))
	fmt.Println(api.Describe(db))
	fmt.Println(api.Default().Lookup("greeting"))

	var g api.Getter = db
	v, ok := g.Get("color")
	fmt.Println(v, ok, db.Hits())
	if same, ok := g.(*store.DB); ok {
		fmt.Println("same pointer:", same == db)
	}
}
