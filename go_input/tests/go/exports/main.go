package main

import (
	"encoding/json"
	"fmt"
	"os"
	"slices"
)

type item struct {
	Name       string
	CrateID    int `json:"crate_id"`
	Visibility any
	Inner      map[string]json.RawMessage
}

func main() {
	var docs struct {
		Index map[string]item
	}
	if err := json.NewDecoder(os.Stdin).Decode(&docs); err != nil {
		panic(err)
	}
	var exports []string
	for _, item := range docs.Index {
		if item.CrateID != 0 || item.Visibility != "public" {
			continue
		}
		for kind := range item.Inner {
			exports = append(exports, kind+" "+item.Name)
		}
	}
	slices.Sort(exports)
	for _, export := range exports {
		fmt.Println(export)
	}
}
