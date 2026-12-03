// A program of the everyday kind: a matrix type with a shape check that
// reports an error, employee records sorted by department and salary,
// totals by department, and raises given through pointers to elements.
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"
)

type Matrix struct {
	rows, cols int
	data       []float64
}

func NewMatrix(r, c int) *Matrix { return &Matrix{r, c, make([]float64, r*c)} }

func (m *Matrix) At(i, j int) float64     { return m.data[i*m.cols+j] }
func (m *Matrix) Set(i, j int, v float64) { m.data[i*m.cols+j] = v }
func (m *Matrix) Mul(o *Matrix) (*Matrix, error) {
	if m.cols != o.rows {
		return nil, fmt.Errorf("shape mismatch: %dx%d * %dx%d", m.rows, m.cols, o.rows, o.cols)
	}
	r := NewMatrix(m.rows, o.cols)
	for i := 0; i < m.rows; i++ {
		for j := 0; j < o.cols; j++ {
			var s float64
			for k := 0; k < m.cols; k++ {
				s += m.At(i, k) * o.At(k, j)
			}
			r.Set(i, j, s)
		}
	}
	return r, nil
}

func (m *Matrix) String() string {
	var b strings.Builder
	for i := 0; i < m.rows; i++ {
		row := make([]string, m.cols)
		for j := range row {
			row[j] = fmt.Sprintf("%6.2f", m.At(i, j))
		}
		b.WriteString(strings.Join(row, " ") + "\n")
	}
	return b.String()
}

type Employee struct {
	Name   string
	Dept   string
	Salary int
}

type byDeptThenSalary []Employee

func (s byDeptThenSalary) Len() int      { return len(s) }
func (s byDeptThenSalary) Swap(i, j int) { s[i], s[j] = s[j], s[i] }
func (s byDeptThenSalary) Less(i, j int) bool {
	if s[i].Dept != s[j].Dept {
		return s[i].Dept < s[j].Dept
	}
	return s[i].Salary > s[j].Salary
}

func main() {
	a := NewMatrix(2, 3)
	b := NewMatrix(3, 2)
	for i := 0; i < 6; i++ {
		a.data[i] = float64(i + 1)
		b.data[i] = float64(6 - i)
	}
	c, err := a.Mul(b)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	fmt.Print(c)
	_, err = a.Mul(a)
	fmt.Println("err:", err)

	emps := []Employee{
		{"ann", "eng", 120}, {"bob", "ops", 90}, {"cat", "eng", 150},
		{"dan", "ops", 95}, {"eve", "eng", 110},
	}
	sort.Sort(byDeptThenSalary(emps))
	totals := map[string]int{}
	counts := map[string]int{}
	for _, e := range emps {
		fmt.Printf("%-4s %-4s %4d\n", e.Dept, e.Name, e.Salary)
		totals[e.Dept] += e.Salary
		counts[e.Dept]++
	}
	depts := make([]string, 0, len(totals))
	for d := range totals {
		depts = append(depts, d)
	}
	sort.Strings(depts)
	for _, d := range depts {
		fmt.Printf("%s avg %.1f\n", d, float64(totals[d])/float64(counts[d]))
	}
	top := emps[:0:0]
	for _, e := range emps {
		if e.Salary >= 110 {
			top = append(top, e)
		}
	}
	fmt.Println(len(top), cap(top) >= len(top), top[0].Name)
	raise := func(e *Employee, pct int) { e.Salary += e.Salary * pct / 100 }
	for i := range emps {
		raise(&emps[i], 10)
	}
	fmt.Println(emps[0], emps[len(emps)-1])
}
