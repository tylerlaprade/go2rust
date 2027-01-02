package plain

import (
	"go/types"
	"slices"
	"strings"
	"unicode"
)

const nameMark = "\u2068"

func unmarked(name string) string { return strings.ReplaceAll(name, nameMark, "") }

var libraryPaths = map[string]string{
	"Box":        "std::boxed::Box",
	"Cell":       "std::cell::Cell",
	"Clone":      "std::clone::Clone",
	"Copy":       "std::marker::Copy",
	"Default":    "std::default::Default",
	"Duration":   "std::time::Duration",
	"Error":      "std::error::Error",
	"HashMap":    "std::collections::HashMap",
	"HashSet":    "std::collections::HashSet",
	"LazyLock":   "std::sync::LazyLock",
	"OsString":   "std::ffi::OsString",
	"Option":     "std::option::Option",
	"PartialEq":  "std::cmp::PartialEq",
	"PartialOrd": "std::cmp::PartialOrd",
	"PathBuf":    "std::path::PathBuf",
	"Rc":         "std::rc::Rc",
	"RefCell":    "std::cell::RefCell",
	"Result":     "std::result::Result",
	"String":     "std::string::String",
	"UNIX_EPOCH": "std::time::UNIX_EPOCH",
	"Vec":        "std::vec::Vec",
	"sleep":      "std::thread::sleep",
}

var valuesOfTypes = strings.Fields("Some None Ok Err Self")

func spelling(name string) string {
	return strings.TrimPrefix(strings.TrimSuffix(name, nameMark), "r#")
}

func (f *File) collectNames(list []*node) {
	for _, n := range list {
		if strings.HasSuffix(n.text, nameMark) && word.MatchString(n.text) {
			f.taken[spelling(n.text)] = true
		}
		f.collectNames(n.kids)
	}
}

func (f *File) path(name string) string {
	if !f.taken[name] {
		return ""
	}
	for _, item := range f.helperItems {
		if item == name {
			return f.helperModule + "::" + name
		}
	}
	return libraryPaths[name]
}

func namesAModule(list []*node, i int) bool {
	if unicode.IsUpper(firstLetter(list[i].text)) {
		return false
	}
	declared := i > 0 && list[i-1].text == "mod"
	return declared || i+2 < len(list) && list[i+1].text == "::" && list[i+2].text != "<"
}

func (f *File) writePaths(list []*node) {
	for i, n := range list {
		if isGroup(n) {
			if n.text != "[" || i == 0 || list[i-1].text != "#" && list[i-1].text != "!" || i > 1 && list[i-1].text == "!" && list[i-2].text != "#" {
				f.writePaths(n.kids)
			}
			continue
		}
		if i > 0 && (list[i-1].text == "." || list[i-1].text == "::") || namesAModule(list, i) {
			continue
		}
		switch path := f.path(n.text); {
		case path != "":
			n.text = path
		case f.taken[n.text] && unicode.IsUpper(firstLetter(n.text)) && !slices.Contains(valuesOfTypes, n.text):
			f.confused = append(f.confused, n.text)
		}
	}
}

func (f *File) importOf(use string) string {
	open := strings.Index(use, "{")
	if open < 0 {
		name := strings.TrimSuffix(use[strings.LastIndex(use, "::")+2:], ";")
		switch {
		case !f.taken[name] || name != "Write" && f.path(name) == "":
			return use
		case name == "Write":
			return strings.TrimSuffix(use, ";") + " as _;"
		}
		return ""
	}
	var items []string
	for _, item := range strings.Split(strings.TrimSuffix(use[open+1:], "};"), ", ") {
		name := item[strings.LastIndex(item, ":")+1:]
		switch {
		case !f.taken[name]:
			items = append(items, item)
		case name == "Write":
			items = append(items, item+" as _")
		}
	}
	if len(items) == 0 {
		return ""
	}
	return use[:open+1] + strings.Join(items, ", ") + "};"
}

func (j *judge) hasMethod(t types.Type, name string) bool {
	named, ok := types.Unalias(t).(*types.Named)
	if !ok {
		return false
	}
	for m := range named.Methods() {
		if unmarked(j.rustName(m)) == name {
			return true
		}
	}
	return false
}
