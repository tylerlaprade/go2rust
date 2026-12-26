package main

import (
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"

	"github.com/gofiber/fiber/v2"
	"github.com/gofiber/fiber/v2/middleware/logger"
	"github.com/gofiber/fiber/v2/middleware/recover"
)

type item struct {
	Name string  `json:"name" form:"name" query:"name"`
	Cost float64 `json:"cost" form:"cost" query:"cost"`
}

func main() {
	app := fiber.New(fiber.Config{DisableStartupMessage: true, ErrorHandler: func(c *fiber.Ctx, err error) error {
		code := 500
		var e *fiber.Error
		if errors.As(err, &e) {
			code = e.Code
		}
		return c.Status(code).JSON(fiber.Map{"error": err.Error()})
	}})
	app.Use(logger.New(logger.Config{Format: "${method} ${path} ${status} ${bytesSent}\n", Output: os.Stdout}), recover.New())
	app.Get("/hello/:name?", func(c *fiber.Ctx) error { return c.SendString("hello " + c.Params("name", "nobody")) })
	app.Get("/range/:from<int>-:to", func(c *fiber.Ctx) error {
		n, err := c.ParamsInt("from")
		return c.JSON(fiber.Map{"from": n, "err": err, "to": c.Params("to")})
	})
	app.Post("/items", func(c *fiber.Ctx) error {
		var i item
		if err := c.BodyParser(&i); err != nil {
			return fiber.NewError(422, err.Error())
		}
		return c.Status(201).JSON(i)
	})
	app.Get("/query", func(c *fiber.Ctx) error {
		var i item
		if err := c.QueryParser(&i); err != nil {
			return err
		}
		c.Cookie(&fiber.Cookie{Name: "seen", Value: i.Name})
		c.Set("X-Cost", fmt.Sprint(i.Cost))
		return c.Redirect("/hello/" + i.Name)
	})
	app.Get("/panic", func(c *fiber.Ctx) error { panic("oops") })
	app.Get("/negotiate", func(c *fiber.Ctx) error { return c.Format("<b>") })
	api := app.Group("/api", func(c *fiber.Ctx) error {
		c.Locals("user", "ann")
		return c.Next()
	})
	api.Get("/who", func(c *fiber.Ctx) error { return c.SendString(c.Locals("user").(string)) })
	do := func(method, path, kind, body string) {
		q := httptest.NewRequest(method, path, strings.NewReader(body))
		q.Header.Set("Content-Type", kind)
		q.Header.Set("Accept", "text/html")
		a, err := app.Test(q, -1)
		if err != nil {
			panic(err)
		}
		b, _ := io.ReadAll(a.Body)
		fmt.Println(a.StatusCode, a.Header.Get("Content-Type"), a.Header["Location"], a.Header["Set-Cookie"], a.Header["X-Cost"], string(b))
	}
	do(http.MethodGet, "/hello/ann", "", "")
	do(http.MethodGet, "/hello", "", "")
	do(http.MethodGet, "/range/3-9", "", "")
	do(http.MethodGet, "/range/x-9", "", "")
	do(http.MethodPost, "/items", "application/json", `{"name":"pen","cost":1.5}`)
	do(http.MethodPost, "/items", "application/x-www-form-urlencoded", "name=cup&cost=2")
	do(http.MethodPost, "/items", "application/json", `{"name":`)
	do(http.MethodPost, "/items", "text/csv", `a,b`)
	do(http.MethodGet, "/query?name=x&cost=3.25", "", "")
	do(http.MethodGet, "/panic", "", "")
	do(http.MethodGet, "/negotiate", "", "")
	do(http.MethodGet, "/api/who", "", "")
	do(http.MethodPut, "/hello", "", "")
	do(http.MethodGet, "/none", "", "")

	started := make(chan string, 1)
	app.Hooks().OnListen(func(d fiber.ListenData) error {
		started <- "http://" + d.Host + ":" + d.Port
		return nil
	})
	done := make(chan error)
	go func() { done <- app.Listen("127.0.0.1:0") }()
	url := <-started
	fmt.Println(strings.HasPrefix(url, "http://127.0.0.1:"))
	fmt.Println(app.Shutdown(), <-done)
}
