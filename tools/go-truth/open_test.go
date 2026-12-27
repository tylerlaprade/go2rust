package main

import (
	"fmt"
	"strings"
	"testing"
)

func TestAnOpenFixtureMustPrintSomethingElseThanGo(t *testing.T) {
	open, problems := parseOpen(map[string]string{
		"overflow": "windows | #1 #2 | no report yet",
		"nan":      "amd64 release | #3 | rustc works it out",
	})
	if len(problems) > 0 {
		t.Fatal(problems)
	}
	wrong := &wrongOutput{"line 1"}
	stopped := fmt.Errorf("still running after 30s")
	unbuilt := &buildFailure{fmt.Errorf("exit status 1"), ""}
	windows := build{"windows", "arm64", "dev"}
	intel := build{"linux", "amd64", "release"}
	for _, test := range []struct {
		name    string
		on      build
		failure error
		want    string
	}{
		{"overflow", windows, wrong, ""},
		{"overflow", windows, nil, "remove it"},
		{"overflow", windows, stopped, stopped.Error()},
		{"overflow", windows, unbuilt, unbuilt.Error()},
		{"another", windows, wrong, wrong.Error()},
		{"overflow", intel, wrong, wrong.Error()},
		{"overflow", intel, nil, ""},
		{"nan", intel, wrong, ""},
		{"nan", intel, nil, "remove it"},
		{"nan", build{"darwin", "amd64", "release"}, wrong, ""},
		{"nan", build{"linux", "amd64", "dev"}, wrong, wrong.Error()},
		{"nan", build{"linux", "amd64", "dev"}, nil, ""},
		{"nan", build{"linux", "arm64", "release"}, wrong, wrong.Error()},
	} {
		err := open.verify(test.name, test.on, test.failure)
		if (err == nil) != (test.want == "") || err != nil && !strings.Contains(err.Error(), test.want) {
			t.Errorf("%s on %v after %v: %v, want %q", test.name, test.on, test.failure, err, test.want)
		}
	}
}

func TestAnOpenFixtureSaysWhereAndWhy(t *testing.T) {
	for _, entry := range []string{
		"#1 | no report yet",
		"windows | no report yet",
		"windows #1 no report yet",
		"window | #1 | no report yet",
		" | #1 | no report yet",
	} {
		if _, problems := parseOpen(map[string]string{"overflow": entry}); len(problems) == 0 {
			t.Errorf("accepted %q", entry)
		}
	}
	open, _ := parseOpen(map[string]string{"overflow": "windows | #1 | no report yet"})
	if problems := open.checkNames(map[string]bool{"overflow": true}, nil); len(problems) > 0 {
		t.Error(problems)
	}
	if problems := open.checkNames(nil, map[string]string{"overflow": "x"}); len(problems) != 2 {
		t.Errorf("a missing and skipped fixture gives %v", problems)
	}
}
