package main

import (
	"encoding/csv"
	"errors"
	"fmt"
	"io"
	"os"
	"strconv"
	"strings"
)

const inventory = `sku,name,qty,price
A1,"Widget, large",4,9.99
B2,"Gadget ""Pro""",10,24.50
# discontinued items follow
C3,"Multi
line",0,1.00
`

func main() {
	r := csv.NewReader(strings.NewReader(inventory))
	r.Comment = '#'
	header, err := r.Read()
	fmt.Println(header, err)
	total := 0.0
	for {
		rec, err := r.Read()
		if err == io.EOF {
			break
		}
		if err != nil {
			fmt.Println("error:", err)
			return
		}
		qty, _ := strconv.Atoi(rec[2])
		price, _ := strconv.ParseFloat(rec[3], 64)
		total += float64(qty) * price
		line, _ := r.FieldPos(1)
		fmt.Printf("%s %q qty=%d line=%d\n", rec[0], rec[1], qty, line)
	}
	fmt.Printf("total %.2f\n", total)

	semi := csv.NewReader(strings.NewReader("a;b;c\n1;2;3\n"))
	semi.Comma = ';'
	rows, err := semi.ReadAll()
	fmt.Println(rows, len(rows), err)

	bad := csv.NewReader(strings.NewReader("x,y\n1,2,3\n"))
	_, err = bad.ReadAll()
	var pe *csv.ParseError
	fmt.Println(err, errors.As(err, &pe), errors.Is(err, csv.ErrFieldCount))
	if pe != nil {
		fmt.Println(pe.StartLine, pe.Line, pe.Column)
	}
	_, err = csv.NewReader(strings.NewReader(`a,"b`)).Read()
	fmt.Println(err)

	w := csv.NewWriter(os.Stdout)
	w.Write([]string{"id", "note"})
	w.Write([]string{"1", `say "hi", then leave`})
	w.Write([]string{"2", " leading space"})
	w.WriteAll([][]string{{"3", "multi\nline"}, {"4", ""}})
	fmt.Println(w.Error())
	var sb strings.Builder
	tw := csv.NewWriter(&sb)
	tw.Comma = '\t'
	tw.UseCRLF = true
	tw.Write([]string{"a b", "c\td"})
	tw.Flush()
	fmt.Printf("%q\n", sb.String())
}
