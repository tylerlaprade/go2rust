package main

import (
	"fmt"

	"example.org/p_list_record_made_in_another_package/shelf"
)

func main() {
	s := shelf.Shelf{Books: []string{"a"}}
	fmt.Println(s.Add("b"))
	fmt.Println(s.Books[1])
}
