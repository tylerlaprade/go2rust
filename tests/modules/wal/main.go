package main

import (
	"database/sql"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"sync"

	_ "modernc.org/sqlite"
)

func round(dir string, n int) (failed []error) {
	db, err := sql.Open("sqlite", filepath.Join(dir, fmt.Sprintf("shared%d.db", n))+"?_pragma=journal_mode(WAL)&_pragma=busy_timeout(10000)")
	if err != nil {
		return []error{err}
	}
	defer db.Close()
	if _, err = db.Exec("create table n (v integer)"); err != nil {
		return []error{err}
	}
	var mu sync.Mutex
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Go(func() {
			for range 10 {
				if _, err := db.Exec("insert into n values (?)", i); err != nil {
					mu.Lock()
					failed = append(failed, err)
					mu.Unlock()
				}
			}
		})
	}
	wg.Wait()
	var count int
	if err := db.QueryRow("select count(*) from n").Scan(&count); err != nil || count != 80 {
		failed = append(failed, fmt.Errorf("%d rows, %v", count, err))
	}
	return failed
}

func main() {
	rounds, _ := strconv.Atoi(os.Args[1])
	dir, err := os.MkdirTemp("", "wal")
	if err != nil {
		panic(err)
	}
	defer os.RemoveAll(dir)
	bad := 0
	for n := range rounds {
		if failed := round(dir, n); len(failed) > 0 {
			bad++
			if bad < 4 {
				fmt.Println("round", n, failed)
			}
		}
	}
	fmt.Println(bad, "of", rounds, "rounds failed")
}
