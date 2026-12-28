package main

import (
	"fmt"
	"os"
	"slices"
	"strings"

	"go2rust/rules"

	"golang.org/x/tools/go/packages"
)

type notCompiled struct {
	target string
	errs   []string
}

func (e *notCompiled) Error() string {
	return fmt.Sprintf("the Go program does not compile for %s, which -targets names", e.target)
}

func compileErrors(pkgs []*packages.Package, target string) error {
	failed := &notCompiled{target: target}
	packages.Visit(pkgs, nil, func(p *packages.Package) {
		for _, err := range p.Errors {
			failed.errs = append(failed.errs, strings.TrimPrefix(err.Error(), "-: "))
		}
	})
	if len(failed.errs) == 0 {
		return nil
	}
	return failed
}

func targetsNotCompiled(err error) []*notCompiled {
	switch err := err.(type) {
	case *notCompiled:
		return []*notCompiled{err}
	case interface{ Unwrap() []error }:
		var failed []*notCompiled
		for _, e := range err.Unwrap() {
			failed = append(failed, targetsNotCompiled(e)...)
		}
		return failed
	default:
		return nil
	}
}

func printCompileErrors(failed []*notCompiled) {
	printed := map[string]bool{}
	for _, f := range failed {
		for _, err := range f.errs {
			if !printed[err] {
				fmt.Fprintln(os.Stderr, err)
			}
			printed[err] = true
		}
	}
}

func reportLeftOut(leftOut []*notCompiled) {
	if len(leftOut) == 0 {
		return
	}
	reasons := map[string]string{}
	var targets []string
	for _, target := range everyTarget {
		i := slices.IndexFunc(leftOut, func(f *notCompiled) bool { return f.target == target })
		if i >= 0 {
			reasons[target] = leftOut[i].errs[0]
			targets = append(targets, target)
		}
	}
	fmt.Fprintln(os.Stderr, "go2rust: the Rust leaves out each system the Go program does not compile for:")
	named := map[string]bool{}
	for _, target := range targets {
		name, _, _ := strings.Cut(target, "/")
		whole := !slices.ContainsFunc(everyTarget, func(other string) bool {
			return strings.HasPrefix(other, name+"/") && reasons[other] != reasons[target]
		})
		if !whole {
			name = target
		}
		if !named[name] {
			fmt.Fprintf(os.Stderr, "  %s: %s\n", name, reasons[target])
		}
		named[name] = true
	}
	fmt.Fprintf(os.Stderr, "To ask for them and see all of Go's errors, pass -targets %s\n", strings.Join(targets, ","))
}

func onlyFor(targets []string, crate, text string) string {
	built := cfgFor(targets, everyTarget)
	if built == "" {
		return text
	}
	if crate == rules.CrateName("internal/runtime/sys") {
		reason := "this Rust was translated only for " + strings.Join(targets, ", ") + ", so it does not build for this system"
		return fmt.Sprintf("%s\n#[cfg(not(%s))]\ncompile_error!(%q);\n", text, built, reason)
	}
	attributes := lengthOfAttributes(text)
	return fmt.Sprintf("%s#![cfg(%s)]\n%s", text[:attributes], built, text[attributes:])
}

// lengthOfAttributes is where a crate's own attributes end. Rust drops the
// ones after a cfg that leaves the crate out, and then warns about the
// crate's name.
func lengthOfAttributes(crate string) int {
	at, end := 0, 0
	for line := range strings.Lines(crate) {
		at += len(line)
		switch {
		case strings.HasPrefix(line, "#!["):
			end = at
		case strings.TrimSpace(line) != "" && !strings.HasPrefix(line, "//"):
			return end
		}
	}
	return end
}
