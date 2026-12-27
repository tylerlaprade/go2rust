package main

import (
	"context"
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"net"
	"net/netip"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgconn"
	"github.com/jackc/pgx/v5/pgproto3"
	"github.com/jackc/pgx/v5/pgtype"
)

func serve(c net.Conn) {
	defer c.Close()
	b := pgproto3.NewBackend(c, c)
	if _, err := b.ReceiveStartupMessage(); err != nil {
		return
	}
	b.Send(&pgproto3.AuthenticationOk{})
	b.Send(&pgproto3.ParameterStatus{Name: "server_version", Value: "17.0"})
	b.Send(&pgproto3.ParameterStatus{Name: "standard_conforming_strings", Value: "on"})
	b.Send(&pgproto3.ParameterStatus{Name: "client_encoding", Value: "UTF8"})
	b.Send(&pgproto3.ReadyForQuery{TxStatus: 'I'})
	b.Flush()
	tx := byte('I')
	for {
		m, err := b.Receive()
		if err != nil {
			return
		}
		q, ok := m.(*pgproto3.Query)
		if !ok {
			return
		}
		fmt.Println("server:", q.String)
		switch q.String {
		case "begin":
			tx = 'T'
			b.Send(&pgproto3.CommandComplete{CommandTag: []byte("BEGIN")})
		case "commit":
			tx = 'I'
			b.Send(&pgproto3.CommandComplete{CommandTag: []byte("COMMIT")})
		case "select broken":
			b.Send(&pgproto3.ErrorResponse{Severity: "ERROR", Code: "42703", Message: "no column \"broken\"", Position: 8})
		default:
			b.Send(&pgproto3.RowDescription{Fields: []pgproto3.FieldDescription{{Name: []byte("id"), DataTypeOID: pgtype.Int4OID}, {Name: []byte("name"), DataTypeOID: pgtype.TextOID}, {Name: []byte("tags"), DataTypeOID: pgtype.TextArrayOID}}})
			b.Send(&pgproto3.DataRow{Values: [][]byte{[]byte("1"), []byte("ann"), []byte(`{a,"b c",NULL}`)}})
			b.Send(&pgproto3.DataRow{Values: [][]byte{[]byte("2"), nil, []byte("{}")}})
			b.Send(&pgproto3.CommandComplete{CommandTag: []byte("SELECT 2")})
		}
		b.Send(&pgproto3.ReadyForQuery{TxStatus: tx})
		b.Flush()
	}
}

type row struct {
	ID   int32
	Name *string
	Tags []*string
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
	ctx := context.Background()
	config, err := pgx.ParseConfig("postgres://ann:p%40ss@" + l.Addr().String() + "/shop?sslmode=disable&application_name=test&default_query_exec_mode=simple_protocol")
	if err != nil {
		panic(err)
	}
	fmt.Println(config.User, config.Password, config.Database, config.RuntimeParams, config.DefaultQueryExecMode)
	c, err := pgx.ConnectConfig(ctx, config)
	if err != nil {
		panic(err)
	}
	rows, err := c.Query(ctx, "select * from users where name = $1 and at > $2 and ok = $3", "o'brien", time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC), true)
	if err != nil {
		panic(err)
	}
	got, err := pgx.CollectRows(rows, pgx.RowToStructByName[row])
	for _, r := range got {
		fmt.Println(r.ID, r.Name != nil, len(r.Tags))
	}
	fmt.Println(err, rows.CommandTag().RowsAffected())
	_, err = c.Exec(ctx, "select broken")
	var pg *pgconn.PgError
	fmt.Println(err, errors.As(err, &pg), pg.Code, pg.Position)
	fmt.Println(pgx.BeginFunc(ctx, c, func(tx pgx.Tx) error {
		var id int
		return tx.QueryRow(ctx, "select one").Scan(&id, nil, nil)
	}))
	fmt.Println(c.Close(ctx), c.IsClosed())
	fmt.Println(pgx.Identifier{"my schema", `a"b`}.Sanitize())

	m := pgtype.NewMap()
	show := func(oid uint32, format int16, v any) {
		b, err := m.Encode(oid, format, v, nil)
		fmt.Printf("%d %q %v\n", oid, b, err)
	}
	for _, format := range []int16{pgtype.TextFormatCode, pgtype.BinaryFormatCode} {
		show(pgtype.Int8OID, format, int64(-5))
		show(pgtype.TimestamptzOID, format, time.Date(2026, 1, 2, 3, 4, 5, 6000, time.UTC))
		show(pgtype.NumericOID, format, "-123.4500")
		show(pgtype.UUIDOID, format, "00112233-4455-6677-8899-aabbccddeeff")
		show(pgtype.Int4ArrayOID, format, []int32{1, 2, 3})
		show(pgtype.JSONBOID, format, map[string]int{"a": 1})
		show(pgtype.InetOID, format, netip.MustParsePrefix("10.0.0.0/8"))
		show(pgtype.IntervalOID, format, 90*time.Minute)
		show(pgtype.Int4OID, format, "word")
	}
	var numbers []int32
	b, _ := m.Encode(pgtype.Int4ArrayOID, pgtype.BinaryFormatCode, []int32{7, 8}, nil)
	fmt.Println(m.Scan(pgtype.Int4ArrayOID, pgtype.BinaryFormatCode, b, &numbers), numbers, binary.BigEndian.Uint32(b))
	var small int8
	fmt.Println(m.Scan(pgtype.Int4OID, pgtype.TextFormatCode, []byte("300"), &small))
	l.Close()
	_, err = pgx.ConnectConfig(ctx, config)
	fmt.Println(err != nil, errors.Is(err, io.EOF))
	_, err = pgx.ParseConfig("postgres://%zz")
	fmt.Println(err != nil)
}
