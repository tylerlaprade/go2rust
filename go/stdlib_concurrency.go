package main

import (
	"go/build"
	"os"
	importpath "path"
	"path/filepath"
	"strings"
)

// asyncStdlibFunctions contains stdlib functions that spawn goroutines
// or pass user data to goroutines. When these are called, we must use
// Arc<GoCell<>> instead of Rc<RefCell<>> for thread safety.
var asyncStdlibFunctions = map[string]bool{
	// net/http - HTTP server functions spawn goroutines for handlers
	"net/http.HandleFunc":        true,
	"net/http.Handle":            true,
	"net/http.ListenAndServe":    true,
	"net/http.Serve":             true,
	"net/http.ServeTLS":          true,
	"net/http.ListenAndServeTLS": true,

	// iter - Pull runs the sequence as a coroutine, a thread of its own
	"iter.Pull":  true,
	"iter.Pull2": true,

	// time - Timer/Ticker callbacks run in goroutines
	"time.AfterFunc": true,
	"time.NewTicker": true,
	"time.NewTimer":  true,
	"time.Tick":      true,

	// context - Often used with goroutines
	"context.WithCancel":      true,
	"context.WithCancelCause": true,
	"context.WithTimeout":     true,
	"context.WithDeadline":    true,

	// sync - Concurrent primitives
	"sync.Once.Do": true, // Callback might be called from multiple goroutines

	// signal - Signal handlers run in goroutines
	"os/signal.Notify": true,
	"signal.Notify":    true,
}

var stdlibPackageCache = map[string]bool{}

// syncStdlibFunctions contains stdlib functions known to be synchronous.
// These functions don't spawn goroutines and don't pass user data to
// goroutines, so they're safe to use with Rc<RefCell<>>.
var syncStdlibFunctions = map[string]bool{
	// fmt - All formatting functions are synchronous
	"fmt.Print":    true,
	"fmt.Printf":   true,
	"fmt.Println":  true,
	"fmt.Sprint":   true,
	"fmt.Sprintf":  true,
	"fmt.Sprintln": true,
	"fmt.Fprint":   true,
	"fmt.Fprintf":  true,
	"fmt.Fprintln": true,
	"fmt.Errorf":   true,
	"fmt.Scan":     true,
	"fmt.Scanf":    true,
	"fmt.Scanln":   true,
	"fmt.Sscan":    true,
	"fmt.Sscanf":   true,
	"fmt.Sscanln":  true,
	"fmt.Fscan":    true,
	"fmt.Fscanf":   true,
	"fmt.Fscanln":  true,

	// strings - All string functions are synchronous
	"strings.Contains":   true,
	"strings.Compare":    true,
	"strings.Cut":        true,
	"strings.HasPrefix":  true,
	"strings.HasSuffix":  true,
	"strings.Index":      true,
	"strings.IndexAny":   true,
	"strings.Join":       true,
	"strings.Split":      true,
	"strings.Replace":    true,
	"strings.ReplaceAll": true,
	"strings.ToLower":    true,
	"strings.ToUpper":    true,
	"strings.Trim":       true,
	"strings.TrimSpace":  true,
	"strings.Fields":     true,
	"strings.Repeat":     true,
	"strings.Builder":    true,

	// strconv - All conversion functions are synchronous
	"strconv.Atoi":        true,
	"strconv.Itoa":        true,
	"strconv.ParseInt":    true,
	"strconv.ParseUint":   true,
	"strconv.ParseFloat":  true,
	"strconv.ParseBool":   true,
	"strconv.FormatInt":   true,
	"strconv.FormatUint":  true,
	"strconv.FormatFloat": true,
	"strconv.FormatBool":  true,
	"strconv.Quote":       true,
	"strconv.Unquote":     true,

	// math - All math functions are synchronous
	"math.Abs":          true,
	"math.Ceil":         true,
	"math.Floor":        true,
	"math.Round":        true,
	"math.Max":          true,
	"math.Min":          true,
	"math.Pow":          true,
	"math.Sqrt":         true,
	"math.Sin":          true,
	"math.Cos":          true,
	"math.Tan":          true,
	"math.Log":          true,
	"math.Exp":          true,
	"math/rand.Seed":    true,
	"math/rand.Intn":    true,
	"math/rand.Float64": true,

	// unsafe - compile-time layout queries are synchronous
	"unsafe.Sizeof":     true,
	"unsafe.Alignof":    true,
	"unsafe.Offsetof":   true,
	"unsafe.Add":        true,
	"unsafe.Slice":      true,
	"unsafe.String":     true,
	"unsafe.SliceData":  true,
	"unsafe.StringData": true,

	// io - Basic I/O is synchronous
	"io.Copy":        true,
	"io.CopyN":       true,
	"io.ReadAll":     true,
	"io.ReadFull":    true,
	"io.WriteString": true,
	"io.ReadAtLeast": true,

	// os - File operations are synchronous
	"os.Open":      true,
	"os.Create":    true,
	"os.Remove":    true,
	"os.RemoveAll": true,
	"os.Rename":    true,
	"os.Stat":      true,
	"os.Mkdir":     true,
	"os.MkdirAll":  true,
	"os.Getenv":    true,
	"os.Setenv":    true,
	"os.Exit":      true,
	"os.Getwd":     true,
	"os.Chdir":     true,

	// bytes - All bytes functions are synchronous
	"bytes.Equal":    true,
	"bytes.Compare":  true,
	"bytes.Contains": true,
	"bytes.Index":    true,
	"bytes.Join":     true,
	"bytes.Split":    true,
	"bytes.Replace":  true,
	"bytes.Buffer":   true,

	// sort - Sorting is synchronous
	"sort.Ints":           true,
	"sort.Strings":        true,
	"sort.Float64s":       true,
	"sort.Sort":           true,
	"sort.Stable":         true,
	"sort.IsSorted":       true,
	"sort.Reverse":        true,
	"sort.Slice":          true,
	"sort.SliceStable":    true,
	"sort.Search":         true,
	"sort.SearchInts":     true,
	"sort.SearchFloat64s": true,
	"sort.SearchStrings":  true,

	// slices - Generic slice helpers are synchronous
	"slices.Contains":       true,
	"slices.Sort":           true,
	"slices.SortFunc":       true,
	"slices.SortStableFunc": true,
	"slices.IsSorted":       true,
	"slices.IsSortedFunc":   true,
	"slices.Clone":          true,
	"slices.Clip":           true,

	// json - JSON operations are synchronous
	"encoding/json.Marshal":       true,
	"encoding/json.MarshalIndent": true,
	"encoding/json.Unmarshal":     true,
	"json.Marshal":                true,
	"json.MarshalIndent":          true,
	"json.Unmarshal":              true,

	// time - Most time functions are synchronous
	"time.Now":           true,
	"time.Since":         true,
	"time.Until":         true,
	"time.Parse":         true,
	"time.ParseDuration": true,
	"time.Sleep":         true, // Blocks but doesn't spawn goroutines
	"time.Date":          true,
	"time.Unix":          true,

	// errors - Error creation is synchronous
	"errors.New":    true,
	"errors.Unwrap": true,
	"errors.Is":     true,
	"errors.As":     true,

	// flag - Parsing command-line flags is synchronous
	"flag.String": true,
	"flag.Parse":  true,

	// reflect - Reflection is synchronous
	"reflect.TypeOf":  true,
	"reflect.ValueOf": true,

	// regexp - Regex operations are synchronous
	"regexp.Compile":          true,
	"regexp.CompilePOSIX":     true,
	"regexp.MustCompile":      true,
	"regexp.MustCompilePOSIX": true,
	"regexp.MatchString":      true,
	"regexp.Match":            true,
}

// syncStdlibPackages are packages none of whose functions start a goroutine
// or hand user data to one. A call into them does not make the program
// concurrent, whether or not syncStdlibFunctions lists the function.
// strings.TrimPrefix or unicode.IsLetter made every value of a program
// with no goroutine an Arc<GoCell<>>.
var syncStdlibPackages = map[string]bool{
	"cmp":                   true,
	"container/heap":        true,
	"container/list":        true,
	"container/ring":        true,
	"errors":                true,
	"fmt":                   true,
	"internal/bytealg":      true,
	"internal/filepathlite": true,
	"internal/stringslite":  true,
	"io/fs":                 true,
	"maps":                  true,
	"math":                  true,
	"math/bits":             true,
	"math/cmplx":            true,
	"os":                    true,
	"path":                  true,
	"path/filepath":         true,
	"slices":                true,
	"sort":                  true,
	"strconv":               true,
	"strings":               true,
	"unicode":               true,
	"unicode/utf16":         true,
	"unicode/utf8":          true,
}

// isAsyncStdlibFunction checks if a function call might spawn goroutines
func isAsyncStdlibFunction(pkgName, funcName string) bool {
	// Check the fully qualified name
	fullName := pkgName + "." + funcName

	// If it's explicitly marked as async, it's async
	if asyncStdlibFunctions[fullName] {
		return true
	}

	// If it's explicitly marked as sync, it's safe
	if syncStdlibFunctions[fullName] || syncStdlibPackages[pkgName] {
		return false
	}

	// Unknown stdlib functions remain conservative. The async list is not
	// exhaustive: runtime.SetFinalizer and context.AfterFunc, for example, run
	// user callbacks in their own goroutines. Pure packages belong in
	// syncStdlibPackages above so every synchronous function is covered without
	// maintaining a per-function list.
	return isStdlibPackage(pkgName)
}

// isStdlibPackage checks if a package is part of the Go standard library
func isStdlibPackage(pkgName string) bool {
	if pkgName == "" || pkgName == "main" {
		return false
	}
	if strings.HasPrefix(pkgName, "/") {
		return false
	}

	// Check if it starts with a domain (has a dot in first component)
	parts := strings.Split(pkgName, "/")
	if len(parts) > 0 && strings.Contains(parts[0], ".") {
		return false // External package (e.g., github.com/...)
	}

	clean := importpath.Clean(pkgName)
	if clean != pkgName || clean == "." || clean == ".." || strings.HasPrefix(clean, "../") {
		return false
	}

	goroot := build.Default.GOROOT
	if goroot == "" {
		return false
	}
	cacheKey := goroot + "\x00" + pkgName
	if cached, ok := stdlibPackageCache[cacheKey]; ok {
		return cached
	}

	ok := gorootPackageDirHasGoFiles(goroot, pkgName)
	stdlibPackageCache[cacheKey] = ok
	return ok
}

func gorootPackageDirHasGoFiles(goroot string, pkgName string) bool {
	dir := filepath.Join(goroot, "src", filepath.FromSlash(pkgName))
	entries, err := os.ReadDir(dir)
	if err != nil {
		return false
	}
	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}
		name := entry.Name()
		if strings.HasSuffix(name, ".go") && !strings.HasSuffix(name, "_test.go") {
			return true
		}
	}
	return false
}
