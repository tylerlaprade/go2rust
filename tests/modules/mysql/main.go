package main

import (
	"context"
	"database/sql"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"time"

	"github.com/go-sql-driver/mysql"
)

type wire struct {
	net.Conn
	seq byte
}

func (w *wire) read() ([]byte, error) {
	var h [4]byte
	if _, err := io.ReadFull(w.Conn, h[:]); err != nil {
		return nil, err
	}
	w.seq = h[3] + 1
	b := make([]byte, int(h[0])|int(h[1])<<8|int(h[2])<<16)
	_, err := io.ReadFull(w.Conn, b)
	return b, err
}

func (w *wire) send(b ...byte) {
	w.Write(append([]byte{byte(len(b)), byte(len(b) >> 8), byte(len(b) >> 16), w.seq}, b...))
	w.seq++
}

func text(s string) []byte { return append([]byte{byte(len(s))}, s...) }

func column(name string, kind byte) []byte {
	b := append(text("def"), 0, 0, 0)
	b = append(append(b, text(name)...), 0, 12, 45, 0, 255, 0, 0, 0, kind, 0, 0, 0)
	return append(b, 0, 0)
}

func serve(c net.Conn) {
	defer c.Close()
	w := &wire{Conn: c}
	hello := append([]byte{10}, "8.0.0\x00"...)
	hello = append(hello, 1, 0, 0, 0)
	hello = append(hello, "12345678\x00"...)
	hello = append(hello, 0x01|0x08, 0xa2, 45, 2, 0, 0x08, 0, 21)
	hello = append(hello, make([]byte, 10)...)
	hello = append(hello, "123456789012\x00mysql_native_password\x00"...)
	w.send(hello...)
	if _, err := w.read(); err != nil {
		return
	}
	ok := []byte{0, 0, 0, 2, 0, 0, 0}
	w.send(ok...)
	for {
		b, err := w.read()
		if err != nil || b[0] == 1 {
			return
		}
		if b[0] != 3 {
			w.send(ok...)
			continue
		}
		q := string(b[1:])
		fmt.Println("server:", q)
		switch {
		case q == "select broken":
			w.send(append([]byte{255, 0x1e, 0x04, '#'}, "42S22no column"...)...)
		case q[:6] == "select":
			w.send(3)
			w.send(column("id", 3)...)
			w.send(column("name", 253)...)
			w.send(column("at", 12)...)
			w.send(254, 0, 0, 2, 0)
			w.send(append(append(text("1"), text("ann")...), text("2026-01-02 03:04:05")...)...)
			w.send(append(append(text("2"), 251), text("0000-00-00 00:00:00")...)...)
			w.send(254, 0, 0, 2, 0)
		default:
			w.send(0, 3, 9, 2, 0, 0, 0)
		}
	}
}

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	go func() {
		for {
			c, err := l.Accept()
			if err != nil {
				return
			}
			go serve(c)
		}
	}()
	config, err := mysql.ParseDSN("ann:p@ss:word@tcp(" + l.Addr().String() + ")/shop?parseTime=true&interpolateParams=true&loc=UTC&timeout=5s")
	if err != nil {
		panic(err)
	}
	fmt.Println(config.User, config.Passwd, config.DBName, config.ParseTime, config.Timeout, config.Net)
	connector, err := mysql.NewConnector(config)
	if err != nil {
		panic(err)
	}
	db := sql.OpenDB(connector)
	db.SetMaxOpenConns(1)
	fmt.Println(db.Ping())
	rows, err := db.Query("select * from users where name = ? and at > ? and n in (?, ?)", "o'b\\r\n", time.Date(2026, 1, 2, 3, 4, 5, 6000, time.UTC), 1.5, []byte{0, 1})
	if err != nil {
		panic(err)
	}
	names, _ := rows.Columns()
	kinds, _ := rows.ColumnTypes()
	fmt.Println(names, kinds[0].DatabaseTypeName(), kinds[1].DatabaseTypeName(), kinds[2].ScanType())
	for rows.Next() {
		var id int
		var name sql.NullString
		var at time.Time
		err := rows.Scan(&id, &name, &at)
		fmt.Println(id, name, at, err)
	}
	fmt.Println(rows.Err())
	_, err = db.Exec("select broken")
	var my *mysql.MySQLError
	fmt.Println(err, errors.As(err, &my), my.Number, string(my.SQLState[:]))
	tx, err := db.BeginTx(context.Background(), nil)
	if err != nil {
		panic(err)
	}
	r, err := tx.Exec("insert into users values (?)", nil)
	fmt.Println(err)
	n, _ := r.RowsAffected()
	id, _ := r.LastInsertId()
	fmt.Println(n, id, tx.Commit(), db.Close())
	for _, dsn := range []string{"user@unix(/tmp/s)/db", "nonsense", "u:p@tcp(a:1)/d?tls=nope", "/"} {
		c, err := mysql.ParseDSN(dsn)
		if err != nil {
			fmt.Println(err)
			continue
		}
		fmt.Println(c.FormatDSN())
	}
	fmt.Println(binary.LittleEndian.Uint16([]byte{0x1e, 0x04}))
}
