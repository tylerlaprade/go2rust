package main

import (
	"encoding/xml"
	"fmt"
)

type Book struct {
	XMLName xml.Name `xml:"book"`
	ID      string   `xml:"id,attr"`
	Title   string   `xml:"title"`
	Authors []string `xml:"authors>author"`
	Note    string   `xml:",comment"`
}

func main() {
	b := Book{ID: "b1", Title: "Go & Rust", Authors: []string{"A", "B"}, Note: " hi "}
	out, err := xml.MarshalIndent(b, "", "  ")
	fmt.Println(string(out), err)
	var back Book
	err = xml.Unmarshal(out, &back)
	fmt.Printf("%+v %v\n", back, err)
}
