package main

import (
	"database/sql"
	"database/sql/driver"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"sync"

	"modernc.org/sqlite"
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func table(db *sql.DB, query string, args ...any) {
	rows, err := db.Query(query, args...)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	defer rows.Close()
	names, err := rows.Columns()
	check(err)
	fmt.Println(names)
	for rows.Next() {
		values, places := make([]any, len(names)), make([]any, len(names))
		for i := range values {
			places[i] = &values[i]
		}
		check(rows.Scan(places...))
		fmt.Printf("  %#v\n", values)
	}
	fmt.Println(rows.Err())
}

func main() {
	check(sqlite.RegisterDeterministicScalarFunction("twice", 1, func(_ *sqlite.FunctionContext, args []driver.Value) (driver.Value, error) {
		if n, ok := args[0].(int64); ok {
			return n * 2, nil
		}
		return nil, errors.New("twice wants a number")
	}))
	dir, err := os.MkdirTemp("", "sqlite")
	check(err)
	defer os.RemoveAll(dir)
	for _, name := range []string{":memory:", "file:" + filepath.ToSlash(filepath.Join(dir, "a.db")) + "?_pragma=foreign_keys(1)&_pragma=busy_timeout(5000)"} {
		db, err := sql.Open("sqlite", name)
		check(err)
		db.SetMaxOpenConns(1)
		_, err = db.Exec(`create table users (id integer primary key, name text not null unique, score real, raw blob);
			create table orders (id integer primary key, user_id integer references users(id), cost integer);
			create index by_user on orders(user_id);`)
		check(err)
		tx, err := db.Begin()
		check(err)
		insert, err := tx.Prepare("insert into users (name, score, raw) values (?, ?, ?)")
		check(err)
		for i := range 500 {
			r, err := insert.Exec(fmt.Sprintf("user%03d", i), float64(i)/3, []byte{byte(i), 0, 255})
			check(err)
			id, _ := r.LastInsertId()
			_, err = tx.Exec("insert into orders (user_id, cost) values (?, ?), (?, ?)", id, i, id, i*i)
			check(err)
		}
		check(tx.Commit())
		table(db, "select count(*), sum(cost), avg(score), max(name) from users join orders on users.id = user_id where cost % 7 = ?", 3)
		table(db, "select id, name, score, raw, null from users order by score desc limit 2 offset 3")
		table(db, "with recursive f(n, a, b) as (select 1, 0, 1 union all select n + 1, b, a + b from f where n < 60) select n, a from f where n % 20 = 0")
		table(db, "select name, rank() over (order by cost desc) r, sum(cost) over (rows 2 preceding) s from users join orders on users.id = user_id order by r, name limit 3")
		table(db, "select json_extract('{\"a\":[1,{\"b\":2}]}', '$.a[1].b'), json_group_array(id) from (select id from users limit 4)")
		table(db, "select printf('%08.3f|%s|%x', 3.14159, 'é', 255), upper('abc'), substr('hello', -3), hex(zeroblob(3)), round(2.5), 7/2, 7/2.0, 1e300*1e300, strftime('%Y-%j', '2026-03-01')")
		table(db, "select twice(21)")
		table(db, "select twice('x')")
		table(db, "select nope from users")
		table(db, "explain query plan select * from orders where user_id = 5")
		_, err = db.Exec("insert into users (name) values ('user001')")
		var e *sqlite.Error
		fmt.Println(err, errors.As(err, &e), e.Code())
		_, err = db.Exec("insert into orders (user_id) values (99999)")
		fmt.Println(err)
		tx, err = db.Begin()
		check(err)
		_, err = tx.Exec("delete from users")
		fmt.Println(err, tx.Rollback())
		_, err = db.Exec("pragma foreign_keys = 0; delete from users where id % 2 = 0; vacuum")
		fmt.Println(err)
		table(db, "pragma integrity_check")
		table(db, "select count(*), group_concat(name, '|') from users where id < 9")
		check(db.Close())
	}
	path := filepath.Join(dir, "shared.db")
	db, err := sql.Open("sqlite", path+"?_pragma=journal_mode(WAL)&_pragma=busy_timeout(10000)")
	check(err)
	_, err = db.Exec("create table n (v integer)")
	check(err)
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Go(func() {
			for range 10 {
				_, err := db.Exec("insert into n values (?)", i)
				check(err)
			}
		})
	}
	wg.Wait()
	table(db, "select v, count(*) from n group by v order by v")
	check(db.Close())
}
