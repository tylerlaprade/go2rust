package main

import (
	"encoding/json"
	"flag"
	"fmt"
	"maps"
	"math"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"slices"
	"strings"
	"time"
)

type measurement struct {
	Case string
	Go   time.Duration
	Rust time.Duration
}

func (m measurement) ratio() float64 { return float64(m.Rust) / float64(m.Go) }

type size struct {
	Go   int64
	Rust int64
}

func (s size) ratio() float64 { return float64(s.Rust) / float64(s.Go) }

type record struct {
	Commit       string
	When         time.Time
	Processor    string
	Size         size
	Measurements []measurement
}

func main() {
	rounds := flag.Int("rounds", 9, "how many times each case runs, in Go and in Rust by turns")
	save := flag.String("save", "", "the file to write this run's record to")
	earlier := flag.String("earlier", "", "a folder with the records of earlier runs, to show beside this one")
	work := flag.String("work", filepath.Join(os.TempDir(), "go2rust-speed"), "where the program is built")
	flag.Parse()

	problems, err := check(*rounds, *save, *earlier, *work)
	if err != nil {
		fmt.Fprintln(os.Stderr, "speed:", err)
		os.Exit(1)
	}
	for _, problem := range problems {
		fmt.Println(problem)
	}
	if len(problems) > 0 {
		os.Exit(1)
	}
}

func check(rounds int, save, earlier, work string) ([]string, error) {
	module, err := output("", "go", "env", "GOMOD")
	if err != nil {
		return nil, err
	}
	work, err = filepath.Abs(work)
	if err != nil {
		return nil, err
	}
	goProgram, rustProgram, err := build(filepath.Dir(module), work)
	if err != nil {
		return nil, err
	}
	now := record{Commit: os.Getenv("GITHUB_SHA"), When: time.Now().UTC(), Processor: processor()}
	now.Size, err = sizes(goProgram, rustProgram)
	if err != nil {
		return nil, err
	}
	now.Measurements, err = measure(goProgram, rustProgram, rounds)
	if err != nil {
		return nil, err
	}
	if save != "" {
		text, err := json.MarshalIndent(now, "", "\t")
		if err != nil {
			return nil, err
		}
		if err := os.WriteFile(save, text, 0o644); err != nil {
			return nil, err
		}
	}
	before, err := readRecords(earlier)
	if err != nil {
		return nil, err
	}
	fmt.Print(report(now, before))
	return append(overLimits(now.Measurements, mostTimesAsLongAsGo), overSize(now.Size, stopgapTimesTheSizeOfGo)...), nil
}

func build(repository, work string) (goProgram, rustProgram string, err error) {
	source := filepath.Join(repository, "tools", "speed", "program")
	translator := filepath.Join(work, "go2rust-rules")
	goProgram = filepath.Join(work, "go-program")
	translated := filepath.Join(work, "program")
	target := filepath.Join(work, "target")
	if _, err := output(repository, "go", "build", "-o", translator, "./cmd/go2rust-rules"); err != nil {
		return "", "", err
	}
	if _, err := output(source, "go", "build", "-o", goProgram, "."); err != nil {
		return "", "", err
	}
	if _, err := output(repository, translator, "-runtime", filepath.Join(repository, "rt"), "-targets", runtime.GOOS+"/"+runtime.GOARCH, "-cache", filepath.Join(work, "cache"), source, translated); err != nil {
		return "", "", err
	}
	if _, err := output(translated, "cargo", "build", "--release", "--target-dir", target); err != nil {
		return "", "", err
	}
	return goProgram, filepath.Join(target, "release", "program"), nil
}

func output(dir, name string, args ...string) (string, error) {
	cmd := exec.Command(name, args...)
	cmd.Dir = dir
	var complaint strings.Builder
	cmd.Stderr = &complaint
	out, err := cmd.Output()
	if err != nil {
		return "", fmt.Errorf("%s: %w\n%s", cmd, err, complaint.String())
	}
	return strings.TrimSpace(string(out)), nil
}

func sizes(goProgram, rustProgram string) (size, error) {
	inGo, err := os.Stat(goProgram)
	if err != nil {
		return size{}, err
	}
	inRust, err := os.Stat(rustProgram)
	if err != nil {
		return size{}, err
	}
	return size{Go: inGo.Size(), Rust: inRust.Size()}, nil
}

func measure(goProgram, rustProgram string, rounds int) ([]measurement, error) {
	names, err := output("", goProgram)
	if err != nil {
		return nil, err
	}
	var measurements []measurement
	for name := range strings.Lines(names) {
		m := measurement{Case: strings.TrimSpace(name), Go: math.MaxInt64, Rust: math.MaxInt64}
		for range rounds {
			want, took, err := timed(goProgram, m.Case)
			if err != nil {
				return nil, err
			}
			m.Go = min(m.Go, took)
			got, took, err := timed(rustProgram, m.Case)
			if err != nil {
				return nil, err
			}
			m.Rust = min(m.Rust, took)
			if got != want {
				return nil, fmt.Errorf("%s: the Rust printed %q, and the Go %q", m.Case, got, want)
			}
		}
		measurements = append(measurements, m)
	}
	return measurements, nil
}

func timed(program, name string) (string, time.Duration, error) {
	start := time.Now()
	out, err := output("", program, name)
	return out, time.Since(start), err
}

func processor() string {
	text, _ := os.ReadFile("/proc/cpuinfo")
	for line := range strings.Lines(string(text)) {
		if name, value, _ := strings.Cut(line, ":"); strings.TrimSpace(name) == "model name" {
			return strings.TrimSpace(value)
		}
	}
	return runtime.GOARCH
}

func readRecords(dir string) ([]record, error) {
	if dir == "" {
		return nil, nil
	}
	files, err := filepath.Glob(filepath.Join(dir, "*", "*.json"))
	if err != nil {
		return nil, err
	}
	var records []record
	for _, file := range files {
		text, err := os.ReadFile(file)
		if err != nil {
			return nil, err
		}
		var r record
		if err := json.Unmarshal(text, &r); err != nil {
			return nil, fmt.Errorf("%s: %w", file, err)
		}
		records = append(records, r)
	}
	slices.SortFunc(records, func(a, b record) int { return b.When.Compare(a.When) })
	return records, nil
}

func report(now record, before []record) string {
	var b strings.Builder
	fmt.Fprintf(&b, "The translated Rust for each second and each byte of the Go, on %s\n\n", now.Processor)
	b.WriteString("| | Go | Rust | Limit | Now |")
	for _, r := range before {
		fmt.Fprintf(&b, " %s %.7s |", r.When.Format("Jan 2"), r.Commit)
	}
	b.WriteString("\n|---" + strings.Repeat("|---:", 4+len(before)) + "|\n")
	for _, m := range now.Measurements {
		fmt.Fprintf(&b, "| %s | %d ms | %d ms | %.2f | %.2f |", m.Case, m.Go.Milliseconds(), m.Rust.Milliseconds(), mostTimesAsLongAsGo[m.Case], m.ratio())
		for _, r := range before {
			at := slices.IndexFunc(r.Measurements, func(old measurement) bool { return old.Case == m.Case })
			if at < 0 {
				b.WriteString(" |")
			} else {
				fmt.Fprintf(&b, " %.2f |", r.Measurements[at].ratio())
			}
		}
		b.WriteString("\n")
	}
	fmt.Fprintf(&b, "| size of the program | %.1f MB | %.1f MB | %.2f | %.2f |", megabytes(now.Size.Go), megabytes(now.Size.Rust), float64(stopgapTimesTheSizeOfGo), now.Size.ratio())
	for _, r := range before {
		fmt.Fprintf(&b, " %.2f |", r.Size.ratio())
	}
	b.WriteString("\n\n")
	return b.String()
}

func megabytes(bytes int64) float64 { return float64(bytes) / 1e6 }

func overSize(s size, most float64) []string {
	if s.ratio() <= most {
		return nil
	}
	return []string{fmt.Sprintf("the program is %.2f times the size of the Go, over the limit of %.2f", s.ratio(), most)}
}

func overLimits(measurements []measurement, limits map[string]float64) []string {
	var problems []string
	missing := maps.Clone(limits)
	for _, m := range measurements {
		limit, ok := limits[m.Case]
		delete(missing, m.Case)
		switch {
		case !ok:
			problems = append(problems, fmt.Sprintf("%s: has no limit", m.Case))
		case m.ratio() > limit:
			problems = append(problems, fmt.Sprintf("%s: takes %.2f times as long as the Go, over the limit of %.2f", m.Case, m.ratio(), limit))
		}
	}
	for _, name := range slices.Sorted(maps.Keys(missing)) {
		problems = append(problems, fmt.Sprintf("%s: has a limit, and the program doesn't run it", name))
	}
	return problems
}
