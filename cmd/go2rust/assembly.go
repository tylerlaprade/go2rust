package main

import (
	"go/ast"
	"go/build/constraint"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"

	"golang.org/x/tools/go/packages"

	"go2rust/rules"
)

type assembly struct {
	functions map[string]bool
	jumps     map[string]string
	addresses map[string]string
	callsOfC  map[string][]string
}

var (
	assemblyComment  = regexp.MustCompile(`(?s)/\*.*?\*/|//[^\n]*`)
	functionStart    = regexp.MustCompile(`^TEXT\s+([^\s(]+)\(SB\)`)
	jumpAway         = regexp.MustCompile(`^(?:JMP|B)\s+([^\s(]+)\(SB\)$`)
	addressOf        = regexp.MustCompile(`^DATA\s+·([^\s(<]+)\(SB\)/8,\s*\$([^\s(]+)\(SB\)$`)
	callOfC          = regexp.MustCompile(`^MOVD (\w+)\+0\(FP\), R2\nMOVD (\w+)\+8\(FP\), R0\nMOVD (\w+)\+16\(FP\), R1\nCALL R2\nFMOVD F0, (\w+)\+24\(FP\)\nRET$`)
	notAnInstruction = regexp.MustCompile(`^(?:DATA|GLOBL|#include)\b`)
)

func readAssembly(text string) assembly {
	bodies := map[string][]string{}
	a := assembly{functions: map[string]bool{}, jumps: map[string]string{}, addresses: map[string]string{}, callsOfC: map[string][]string{}}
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
			bodies[function] = append(bodies[function], strings.Join(strings.Fields(line), " "))
		}
	}
	for function, body := range bodies {
		text := strings.Join(body, "\n")
		if to := jumpAway.FindStringSubmatch(text); to != nil {
			a.jumps[function] = to[1]
		} else if operands := callOfC.FindStringSubmatch(text); operands != nil {
			a.callsOfC[function] = operands[1:]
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

func (a assembly) onlyCallsC(fd *ast.FuncDecl) bool {
	operands, calls := a.callsOfC["·"+fd.Name.Name]
	if !calls || fd.Type.TypeParams != nil || fd.Type.Results == nil {
		return false
	}
	var declared []string
	for _, field := range fd.Type.Params.List {
		if !isNamed(field.Type, "uintptr") {
			return false
		}
		for _, name := range field.Names {
			declared = append(declared, name.Name)
		}
	}
	for _, field := range fd.Type.Results.List {
		if !isNamed(field.Type, "float64") {
			return false
		}
		if len(field.Names) == 0 {
			declared = append(declared, "ret")
		}
		for _, name := range field.Names {
			declared = append(declared, name.Name)
		}
	}
	return slices.Equal(declared, operands)
}

func isNamed(e ast.Expr, name string) bool {
	id, ok := e.(*ast.Ident)
	return ok && id.Name == name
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
	a := readAssembly(text.String())
	if len(a.functions) == 0 {
		return a, nil
	}
	return a, a.readForwarders(p)
}

func (a assembly) readForwarders(p *packages.Package) error {
	if p.Module != nil {
		return nil
	}
	for _, path := range p.IgnoredFiles {
		if filepath.Ext(path) != ".go" {
			continue
		}
		text, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if !replacesAssembly(string(text)) {
			continue
		}
		f, err := parser.ParseFile(token.NewFileSet(), path, text, parser.SkipObjectResolution)
		if err != nil {
			return err
		}
		for _, d := range f.Decls {
			if fd, ok := d.(*ast.FuncDecl); ok && a.functions["·"+fd.Name.Name] {
				if to := forwardsTo(fd); to != "" {
					a.jumps["·"+fd.Name.Name] = "·" + to
				}
			}
		}
	}
	return nil
}

func replacesAssembly(text string) bool {
	for line := range strings.Lines(text) {
		if strings.HasPrefix(line, "package ") {
			return false
		}
		if constraint.IsGoBuild(line) {
			built, err := constraint.Parse(strings.TrimSpace(line))
			tag, single := built.(*constraint.TagExpr)
			return err == nil && single && strings.HasSuffix(tag.Tag, "_pure_go")
		}
	}
	return false
}

func forwardsTo(fd *ast.FuncDecl) string {
	if fd.Recv != nil || fd.Body == nil || len(fd.Body.List) != 1 {
		return ""
	}
	returned, ok := fd.Body.List[0].(*ast.ReturnStmt)
	if !ok || len(returned.Results) != 1 {
		return ""
	}
	call, ok := returned.Results[0].(*ast.CallExpr)
	if !ok || call.Ellipsis.IsValid() {
		return ""
	}
	to, ok := call.Fun.(*ast.Ident)
	if !ok {
		return ""
	}
	var parameters, arguments []string
	for _, field := range fd.Type.Params.List {
		for _, name := range field.Names {
			parameters = append(parameters, name.Name)
		}
	}
	for _, argument := range call.Args {
		name, ok := argument.(*ast.Ident)
		if !ok {
			return ""
		}
		arguments = append(arguments, name.Name)
	}
	if !slices.Equal(parameters, arguments) {
		return ""
	}
	return to.Name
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
