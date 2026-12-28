package main

import (
	"fmt"
	"go/ast"
	"go/token"
	"go/types"
	"os"
	"path"
	"path/filepath"
	"sort"
	"strconv"
	"strings"

	"golang.org/x/tools/go/packages"
)

// writeEmbeds does gc's part of //go:embed: it copies the files a
// package variable's patterns name into the crate, under embed/, and
// writes on the variable the directive the rules read, //go2rust:embed
// followed by the embedded names, each quoted, slash-separated and
// relative to the package's directory. For an embed.FS the names are its entries, each
// directory too with a trailing slash, in the order embed.FS keeps them
// (translation_rules.md 3.1).
func writeEmbeds(p *packages.Package, crateDir string) error {
	if len(p.GoFiles) == 0 {
		return nil
	}
	pkgDir := filepath.Dir(p.GoFiles[0])
	embedded := map[string]bool{}
	for _, file := range p.EmbedFiles {
		embedded[file] = true
	}
	for _, f := range p.Syntax {
		for _, d := range f.Decls {
			g, ok := d.(*ast.GenDecl)
			if !ok || g.Tok != token.VAR {
				continue
			}
			for _, spec := range g.Specs {
				s := spec.(*ast.ValueSpec)
				var patterns []string
				for _, doc := range []*ast.CommentGroup{s.Doc, singleSpecDoc(g)} {
					patterns = append(patterns, embedPatterns(doc)...)
				}
				if len(patterns) == 0 || len(s.Names) != 1 {
					continue
				}
				files, err := embedFiles(pkgDir, patterns, embedded)
				if err != nil {
					return fmt.Errorf("%s: //go:embed: %v", p.Fset.Position(s.Pos()), err)
				}
				for _, name := range files {
					b, err := os.ReadFile(filepath.Join(pkgDir, filepath.FromSlash(name)))
					if err != nil {
						return err
					}
					dst := filepath.Join(crateDir, "embed", filepath.FromSlash(name))
					if err := os.MkdirAll(filepath.Dir(dst), 0o755); err != nil {
						return err
					}
					if err := writeIfChanged(dst, string(b)); err != nil {
						return err
					}
				}
				names := files
				if obj := p.TypesInfo.Defs[s.Names[0]]; obj != nil && types.Unalias(obj.Type()).String() == "embed.FS" {
					names = fsEntries(files)
				}
				if s.Doc == nil {
					s.Doc = &ast.CommentGroup{}
				}
				s.Doc.List = append(s.Doc.List, &ast.Comment{Slash: s.Pos(), Text: fmt.Sprintf("//go2rust:embed %q", names)})
			}
		}
	}
	return nil
}

// singleSpecDoc is a declaration's doc comment when it declares one
// variable: var x string's directive sits on the declaration.
func singleSpecDoc(g *ast.GenDecl) *ast.CommentGroup {
	if len(g.Specs) == 1 && !g.Lparen.IsValid() {
		return g.Doc
	}
	return nil
}

// embedPatterns are the patterns of the //go:embed lines of a comment;
// a quoted pattern may have spaces.
func embedPatterns(doc *ast.CommentGroup) []string {
	if doc == nil {
		return nil
	}
	var out []string
	for _, c := range doc.List {
		rest, ok := strings.CutPrefix(c.Text, "//go:embed ")
		if !ok {
			continue
		}
		for rest = strings.TrimSpace(rest); rest != ""; rest = strings.TrimSpace(rest) {
			if rest[0] == '"' || rest[0] == '`' {
				q, err := strconv.QuotedPrefix(rest)
				if err != nil {
					break
				}
				s, _ := strconv.Unquote(q)
				out = append(out, s)
				rest = rest[len(q):]
				continue
			}
			field, tail, _ := strings.Cut(rest, " ")
			out = append(out, field)
			rest = tail
		}
	}
	return out
}

// embedFiles are the files the patterns name, as gc reads them: a
// pattern is a path or a glob relative to the package's directory, and
// a directory stands for the files under it but those whose names start
// with . or _, which an all: prefix keeps.
func embedFiles(pkgDir string, patterns []string, embedded map[string]bool) ([]string, error) {
	seen := map[string]bool{}
	for _, pat := range patterns {
		pat, all := strings.CutPrefix(pat, "all:")
		matches, err := filepath.Glob(filepath.Join(pkgDir, filepath.FromSlash(pat)))
		if err != nil {
			return nil, err
		}
		if len(matches) == 0 {
			return nil, fmt.Errorf("pattern %s: no matching files found", pat)
		}
		for _, m := range matches {
			err := filepath.WalkDir(m, func(file string, d os.DirEntry, err error) error {
				if err != nil {
					return err
				}
				if file != m && !all && (strings.HasPrefix(d.Name(), ".") || strings.HasPrefix(d.Name(), "_")) {
					if d.IsDir() {
						return filepath.SkipDir
					}
					return nil
				}
				if embedded[file] {
					rel, err := filepath.Rel(pkgDir, file)
					if err != nil {
						return err
					}
					seen[filepath.ToSlash(rel)] = true
				}
				return nil
			})
			if err != nil {
				return nil, err
			}
		}
	}
	var files []string
	for f := range seen {
		files = append(files, f)
	}
	sort.Strings(files)
	return files, nil
}

// fsEntries are an embed.FS's entries for these files: each file and
// each directory above one, a directory's name with a trailing slash,
// sorted as embed.FS searches them, by directory and then by name.
func fsEntries(files []string) []string {
	seen := map[string]bool{}
	var out []string
	for _, f := range files {
		out = append(out, f)
		for dir := path.Dir(f); dir != "."; dir = path.Dir(dir) {
			if !seen[dir] {
				seen[dir] = true
				out = append(out, dir+"/")
			}
		}
	}
	split := func(name string) (string, string) {
		name = strings.TrimSuffix(name, "/")
		i := strings.LastIndexByte(name, '/')
		if i < 0 {
			return ".", name
		}
		return name[:i], name[i+1:]
	}
	sort.Slice(out, func(i, j int) bool {
		di, ei := split(out[i])
		dj, ej := split(out[j])
		if di != dj {
			return di < dj
		}
		return ei < ej
	})
	return out
}
