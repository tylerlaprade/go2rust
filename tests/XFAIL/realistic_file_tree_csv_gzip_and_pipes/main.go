package main

import (
	"bufio"
	"bytes"
	"compress/gzip"
	"crypto/sha256"
	"encoding/csv"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

type FileInfo struct {
	Rel  string
	Size int64
	Sum  string
}

func writeTree(root string) error {
	files := map[string]string{
		"a.txt":          "alpha\nbeta\ngamma\n",
		"sub/b.csv":      "name,qty,price\nwidget,3,2.50\n\"gadget, deluxe\",1,10.00\nbolt,100,0.05\n",
		"sub/deep/c.log": strings.Repeat("line\n", 50),
		"sub/deep/empty": "",
		"z/.hidden":      "secret",
		"z/notes.md":     "# Notes\n\n- one\n- two\n",
	}
	names := make([]string, 0, len(files))
	for n := range files {
		names = append(names, n)
	}
	sort.Strings(names)
	for _, n := range names {
		p := filepath.Join(root, filepath.FromSlash(n))
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(p, []byte(files[n]), 0o644); err != nil {
			return fmt.Errorf("write %s: %w", n, err)
		}
	}
	return nil
}

func scan(root string) ([]FileInfo, error) {
	var out []FileInfo
	err := filepath.WalkDir(root, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if d.IsDir() {
			if d.Name() == "z" {
				return filepath.SkipDir
			}
			return nil
		}
		f, err := os.Open(path)
		if err != nil {
			return err
		}
		defer f.Close()
		h := sha256.New()
		n, err := io.Copy(h, f)
		if err != nil {
			return err
		}
		rel, _ := filepath.Rel(root, path)
		out = append(out, FileInfo{filepath.ToSlash(rel), n, hex.EncodeToString(h.Sum(nil))[:12]})
		return nil
	})
	return out, err
}

func readCSV(path string) error {
	f, err := os.Open(path)
	if err != nil {
		return err
	}
	defer f.Close()
	r := csv.NewReader(f)
	header, err := r.Read()
	if err != nil {
		return err
	}
	fmt.Println("columns:", strings.Join(header, "|"))
	total := 0.0
	for {
		rec, err := r.Read()
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			return err
		}
		var qty int
		var price float64
		fmt.Sscanf(rec[1], "%d", &qty)
		fmt.Sscanf(rec[2], "%f", &price)
		total += float64(qty) * price
		fmt.Printf("  %-16q qty=%3d price=%6.2f\n", rec[0], qty, price)
	}
	fmt.Printf("  total %.2f\n", total)
	var buf bytes.Buffer
	w := csv.NewWriter(&buf)
	w.Write([]string{"x", "has \"quotes\"", "a,b"})
	w.Flush()
	fmt.Print(buf.String())
	return nil
}

func main() {
	root, err := os.MkdirTemp("", "filetools")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(root)
	if err := writeTree(root); err != nil {
		panic(err)
	}
	infos, err := scan(root)
	if err != nil {
		panic(err)
	}
	for _, fi := range infos {
		fmt.Printf("%-16s %4d %s\n", fi.Rel, fi.Size, fi.Sum)
	}
	if err := readCSV(filepath.Join(root, "sub", "b.csv")); err != nil {
		fmt.Println("csv:", err)
	}

	entries, _ := os.ReadDir(filepath.Join(root, "sub"))
	for _, e := range entries {
		info, _ := e.Info()
		fmt.Println(e.Name(), e.IsDir(), info.Mode().IsRegular(), info.Mode().Perm())
	}

	_, err = os.ReadFile(filepath.Join(root, "missing.txt"))
	var pe *fs.PathError
	fmt.Println(errors.Is(err, fs.ErrNotExist), errors.As(err, &pe), pe.Op, filepath.Base(pe.Path))

	f, _ := os.Open(filepath.Join(root, "sub", "deep", "c.log"))
	sc := bufio.NewScanner(f)
	lines := 0
	for sc.Scan() {
		lines++
	}
	f.Close()
	fmt.Println("lines:", lines)

	var gz bytes.Buffer
	zw := gzip.NewWriter(&gz)
	zw.Name = "c.log"
	io.WriteString(zw, strings.Repeat("compress me ", 100))
	zw.Close()
	zr, err := gzip.NewReader(&gz)
	if err != nil {
		panic(err)
	}
	data, _ := io.ReadAll(zr)
	fmt.Println(zr.Name, len(data), gz.Len() < 200, string(data[:12]))

	pr, pw := io.Pipe()
	go func() {
		bw := bufio.NewWriter(pw)
		for i := 0; i < 3; i++ {
			fmt.Fprintf(bw, "msg %d\n", i)
		}
		bw.Flush()
		pw.CloseWithError(errors.New("done writing"))
	}()
	all, err := io.ReadAll(pr)
	fmt.Printf("%q %v\n", all, err)

	tmp := filepath.Join(root, "append.txt")
	for i := 0; i < 3; i++ {
		af, _ := os.OpenFile(tmp, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
		fmt.Fprintf(af, "%d;", i)
		af.Close()
	}
	b, _ := os.ReadFile(tmp)
	st, _ := os.Stat(tmp)
	fmt.Println(string(b), st.Size(), st.Mode().Perm())
	if err := os.Rename(tmp, tmp+".bak"); err == nil {
		_, err := os.Stat(tmp)
		fmt.Println("renamed:", os.IsNotExist(err))
	}
	matches, _ := filepath.Glob(filepath.Join(root, "sub", "*.csv"))
	fmt.Println(len(matches), filepath.Ext(matches[0]), strings.TrimSuffix(filepath.Base(matches[0]), ".csv"))
	fmt.Println(filepath.Clean("/a/b/../c/./d/"), filepath.Join("x", "", "y/", "../z"), filepath.IsAbs("rel/p"))
	dir, file := filepath.Split("/usr/local/bin/go")
	fmt.Println(dir, file)
}
