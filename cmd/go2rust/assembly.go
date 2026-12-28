package main

import (
	"go/ast"
	"os"
	"path/filepath"
	"regexp"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type assembly struct {
	functions map[string]bool
	jumps     map[string]string
	addresses map[string]string
}

var (
	assemblyComment  = regexp.MustCompile(`(?s)/\*.*?\*/|//[^\n]*`)
	functionStart    = regexp.MustCompile(`^TEXT\s+([^\s(]+)\(SB\)`)
	jumpAway         = regexp.MustCompile(`^(?:JMP|B)\s+([^\s(]+)\(SB\)$`)
	addressOf        = regexp.MustCompile(`^DATA\s+·([^\s(<]+)\(SB\)/8,\s*\$([^\s(]+)\(SB\)$`)
	notAnInstruction = regexp.MustCompile(`^(?:DATA|GLOBL|#include)\b`)
)

func readAssembly(text string) assembly {
	bodies := map[string][]string{}
	a := assembly{functions: map[string]bool{}, jumps: map[string]string{}, addresses: map[string]string{}}
	function := ""
	for line := range strings.Lines(assemblyComment.ReplaceAllString(text, "")) {
		line = strings.TrimSpace(line)
		if start := functionStart.FindStringSubmatch(line); start != nil {
			function = strings.TrimSuffix(start[1], "<ABIInternal>")
			a.functions[function] = true
			bodies[function] = nil
		} else if held := addressOf.FindStringSubmatch(line); held != nil {
			a.addresses[held[1]] = held[2]
		} else if line != "" && !notAnInstruction.MatchString(line) {
			bodies[function] = append(bodies[function], line)
		}
	}
	for function, body := range bodies {
		if len(body) != 1 {
			continue
		}
		if to := jumpAway.FindStringSubmatch(body[0]); to != nil {
			a.jumps[function] = to[1]
		}
	}
	return a
}

func (a assembly) goFunctionBehind(function, pkgPath string) string {
	to, jumps := a.jumps["·"+function]
	symbol := strings.NewReplacer("∕", "/", "·", ".").Replace(to)
	if !jumps || a.functions[to] || !strings.Contains(to, "·") || strings.HasSuffix(to, "<>") {
		return ""
	}
	if strings.HasPrefix(symbol, ".") {
		return pkgPath + symbol
	}
	return symbol
}

func assemblyOf(p *packages.Package) (assembly, error) {
	var text strings.Builder
	for _, file := range p.OtherFiles {
		if filepath.Ext(file) != ".s" {
			continue
		}
		source, err := os.ReadFile(file)
		if err != nil {
			return assembly{}, err
		}
		text.Write(source)
		text.WriteString("\n")
	}
	return readAssembly(text.String()), nil
}

func addDirective(doc **ast.CommentGroup, at ast.Node, text string) {
	if *doc == nil {
		*doc = &ast.CommentGroup{}
	}
	(*doc).List = append((*doc).List, &ast.Comment{Slash: at.Pos(), Text: text})
}

func (a assembly) giveAddresses(f *ast.File, imports map[string]string) {
	for _, d := range f.Decls {
		declared, ok := d.(*ast.GenDecl)
		if !ok {
			continue
		}
		for _, s := range declared.Specs {
			v, ok := s.(*ast.ValueSpec)
			if !ok || len(v.Names) != 1 || len(v.Values) != 0 {
				continue
			}
			if text := imports[a.jumps[a.addresses[v.Names[0].Name]]+"_trampoline"]; text != "" {
				addDirective(&v.Doc, v, text)
			}
		}
	}
}

func nativeOfTheRuntime(p *packages.Package, function string) string {
	if (p.Module == nil && p.Name != "main") || !rules.NativePackage(linkedPackage(function)) {
		return ""
	}
	return function
}
