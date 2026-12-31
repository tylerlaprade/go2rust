package main

import (
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"strconv"
)

type item struct {
	Name       string
	Visibility any
	Inner      map[string]json.RawMessage
}

type contents struct {
	Items []int
	Impls []int
	Trait any
	ID    *int
	Name  string
	Kind  struct {
		Plain struct{ Fields []int }
		Tuple []int
	}
}

type docs struct {
	Root  int
	Index map[string]item
}

func main() {
	var crate docs
	if err := json.NewDecoder(os.Stdin).Decode(&crate); err != nil {
		panic(err)
	}
	exports := crate.reachable(crate.Root, "")
	slices.Sort(exports)
	for _, export := range exports {
		fmt.Println(export)
	}
}

func (d docs) reachable(id int, parent string) []string {
	item, ours := d.Index[strconv.Itoa(id)]
	if !ours {
		return []string{parent + "an item of another crate"}
	}
	var exports []string
	for kind, inner := range item.Inner {
		var held contents
		_ = json.Unmarshal(inner, &held)
		if kind == "impl" && held.Trait != nil {
			continue
		}
		path := parent
		if kind != "impl" && kind != "use" {
			if item.Visibility != "public" && item.Visibility != "default" {
				continue
			}
			path += item.Name
			exports = append(exports, kind+" "+path)
			path += "::"
		}
		if kind == "use" {
			if item.Visibility != "public" {
				continue
			}
			if held.ID == nil {
				exports = append(exports, "use "+path+held.Name)
				continue
			}
			held.Items = []int{*held.ID}
		}
		for _, child := range slices.Concat(held.Items, held.Impls, held.Kind.Plain.Fields, held.Kind.Tuple) {
			exports = append(exports, d.reachable(child, path)...)
		}
	}
	return exports
}
