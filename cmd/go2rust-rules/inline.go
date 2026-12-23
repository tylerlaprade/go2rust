package main

import (
	"go/ast"
	"go/token"
	"regexp"
	"strconv"
	"strings"
)

const inlineBudget = 80

var (
	docMarkAt    = regexp.MustCompile("/\\*\x01D(\\d+)\\*/\n")
	fnAfterMarks = regexp.MustCompile("^(?:/\\*\x01[^*]*\\*/\n?|\\s)*(?:pub(?:\\([a-z]+\\))? )?fn ")
)

func smallFuncs(file *ast.File, budget int) map[token.Pos]bool {
	small := map[token.Pos]bool{}
	for _, d := range file.Decls {
		fd, ok := d.(*ast.FuncDecl)
		if !ok || fd.Body == nil {
			continue
		}
		nodes := 0
		ast.Inspect(fd.Body, func(n ast.Node) bool {
			if n != nil {
				nodes++
			}
			return true
		})
		small[fd.Pos()] = nodes <= budget
	}
	return small
}

func withInlineMarks(rust string, file *ast.File, budget int) string {
	small := smallFuncs(file, budget)
	var out strings.Builder
	last := 0
	for _, m := range docMarkAt.FindAllStringSubmatchIndex(rust, -1) {
		pos, _ := strconv.Atoi(rust[m[2]:m[3]])
		if !small[token.Pos(pos)] || !fnAfterMarks.MatchString(rust[m[1]:]) {
			continue
		}
		out.WriteString(rust[last:m[1]])
		out.WriteString("#[inline]\n")
		last = m[1]
	}
	out.WriteString(rust[last:])
	return out.String()
}
