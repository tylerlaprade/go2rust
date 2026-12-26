package main

import (
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"

	"github.com/labstack/echo/v4"
	"github.com/labstack/echo/v4/middleware"
)

type item struct {
	ID   int    `param:"id" json:"id"`
	Name string `json:"name" form:"name" query:"name"`
}

type validator struct{}

func (validator) Validate(v any) error {
	if v.(*item).Name == "" {
		return echo.NewHTTPError(http.StatusUnprocessableEntity, "no name")
	}
	return nil
}

func main() {
	e := echo.New()
	e.HideBanner = true
	e.Validator = validator{}
	e.Logger.SetOutput(io.Discard)
	e.Use(middleware.LoggerWithConfig(middleware.LoggerConfig{Format: "${method} ${uri} ${status} ${bytes_out}\n", Output: os.Stdout}), middleware.Recover(), middleware.CORSWithConfig(middleware.CORSConfig{AllowOrigins: []string{"https://ok.example"}}))
	e.PUT("/items/:id", func(c echo.Context) error {
		var i item
		if err := c.Bind(&i); err != nil {
			return err
		}
		if err := c.Validate(&i); err != nil {
			return err
		}
		return c.JSON(http.StatusOK, i)
	}).Name = "put-item"
	e.GET("/fail", func(c echo.Context) error { return errors.New("broken") })
	e.GET("/panic", func(c echo.Context) error { panic("oops") })
	e.GET("/files/*", func(c echo.Context) error { return c.String(200, c.Param("*")) })
	e.GET("/zip", func(c echo.Context) error { return c.HTML(200, strings.Repeat("<p>zip</p>", 300)) }, middleware.Gzip())
	g := e.Group("/admin", middleware.KeyAuth(func(key string, c echo.Context) (bool, error) { return key == "secret", nil }))
	g.GET("", func(c echo.Context) error { return c.XML(200, item{1, "x"}) })
	fmt.Println(e.Reverse("put-item", 7))
	s := httptest.NewServer(e)
	defer s.Close()
	do := func(method, path, kind, body string, header ...string) {
		q, _ := http.NewRequest(method, s.URL+path, strings.NewReader(body))
		q.Header.Set("Content-Type", kind)
		for i := 0; i < len(header); i += 2 {
			q.Header.Set(header[i], header[i+1])
		}
		a, err := http.DefaultClient.Do(q)
		if err != nil {
			panic(err)
		}
		b, _ := io.ReadAll(a.Body)
		if len(b) > 200 {
			b = fmt.Appendf(nil, "%d bytes, unzipped %v", len(b), a.Uncompressed)
		}
		fmt.Println(a.StatusCode, a.Header.Get("Content-Type"), a.Header["Access-Control-Allow-Origin"], a.Header["Allow"], strings.TrimSpace(string(b)))
	}
	do("PUT", "/items/7", "application/json", `{"name":"pen"}`, "Origin", "https://ok.example")
	do("PUT", "/items/7", "application/json", `{}`)
	do("PUT", "/items/x", "application/json", `{"name":"pen"}`)
	do("PUT", "/items/7", "application/json", `{"name":3}`)
	do("PUT", "/items/7", "text/plain", `pen`)
	do("PUT", "/items/8", "application/x-www-form-urlencoded", "name=a+b")
	do("GET", "/fail", "", "")
	do("GET", "/panic", "", "")
	do("GET", "/files/a/b.txt", "", "")
	do("GET", "/zip", "", "")
	do("GET", "/admin", "", "")
	do("GET", "/admin", "", "", "Authorization", "Bearer secret")
	do("DELETE", "/items/7", "", "")
	do("GET", "/none", "", "")
}
