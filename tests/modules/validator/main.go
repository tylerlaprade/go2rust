package main

import (
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"github.com/go-playground/validator/v10"
)

type address struct {
	Street string `validate:"required"`
	Zip    string `validate:"len=5,numeric"`
}

type user struct {
	Name     string            `json:"name" validate:"required,min=2,max=10,alphaunicode"`
	Email    string            `json:"email" validate:"required,email"`
	Age      uint8             `json:"age" validate:"gte=18,lte=130"`
	Color    string            `json:"color" validate:"omitempty,hexcolor|rgb"`
	Password string            `json:"password" validate:"required"`
	Again    string            `json:"again" validate:"eqfield=Password"`
	Homes    []*address        `json:"homes" validate:"required,min=1,dive,required"`
	Meta     map[string]string `json:"meta" validate:"dive,keys,lowercase,endkeys,required"`
	Kind     string            `json:"kind" validate:"oneof=a b 'c d'"`
	Start    time.Time         `json:"start"`
	End      time.Time         `json:"end" validate:"gtfield=Start"`
	Nick     string            `json:"nick" validate:"required_if=Kind a,even"`
}

func main() {
	v := validator.New(validator.WithRequiredStructEnabled())
	v.RegisterTagNameFunc(func(f reflect.StructField) string { return strings.Split(f.Tag.Get("json"), ",")[0] })
	if err := v.RegisterValidation("even", func(l validator.FieldLevel) bool { return len(l.Field().String())%2 == 0 }); err != nil {
		panic(err)
	}
	v.RegisterStructValidation(func(l validator.StructLevel) {
		if a := l.Current().Interface().(address); a.Street == "nowhere" {
			l.ReportError(a.Street, "street", "Street", "somewhere", "")
		}
	}, address{})
	at := time.Date(2026, 1, 2, 0, 0, 0, 0, time.UTC)
	good := user{"Zoë", "z@example.com", 20, "#fff", "pw", "pw", []*address{{"Main", "12345"}}, map[string]string{"a": "b"}, "c d", at, at.Add(1), ""}
	fmt.Println(v.Struct(good))
	bad := user{"x1", "nope", 3, "red", "pw", "other", []*address{{"nowhere", "12a"}, nil}, map[string]string{"A": ""}, "z", at, at, "odd"}
	err := v.Struct(bad)
	var all validator.ValidationErrors
	fmt.Println(errors.As(err, &all), len(all))
	for _, e := range all {
		fmt.Println(e.Namespace(), e.StructField(), e.Tag(), e.ActualTag(), e.Param(), e.Kind(), e.Value())
	}
	fmt.Println(v.StructPartial(bad, "Kind"))
	fmt.Println(v.Struct(3))
	for _, c := range []struct {
		value any
		tag   string
	}{
		{"192.168.0.1", "ipv4"}, {"::1", "ipv4"}, {"fe80::1/64", "cidr"}, {"https://a.example/x?y=1", "url"}, {"not a url", "url"}, {"550e8400-e29b-41d4-a716-446655440000", "uuid4"},
		{"4111111111111111", "credit_card"}, {"4111111111111112", "luhn_checksum"}, {"2026-13-01", "datetime=2006-01-02"}, {[]int{1, 2, 2}, "unique"}, {"eyJ.a.b", "jwt"},
		{"+15551234567", "e164"}, {"US", "iso3166_1_alpha2"}, {"XX", "iso3166_1_alpha2"}, {"{\"a\":1}", "json"}, {"a.example.com", "fqdn"}, {90.5, "latitude"}, {3, "gt=2,lt=3"}, {"héllo", "ascii"}, {"é", "len=1"},
	} {
		fmt.Println(c.tag, v.Var(c.value, c.tag))
	}
	fmt.Println(v.VarWithValue("a", "b", "eqfield"))
	defer func() { fmt.Println("recovered", recover()) }()
	v.Var(1, "nonsense")
}
