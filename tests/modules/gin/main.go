package main

import (
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"strings"

	"github.com/gin-gonic/gin"
)

type login struct {
	User  string   `json:"user" form:"user" binding:"required,min=3"`
	Email string   `json:"email" form:"email" binding:"omitempty,email"`
	Age   int      `json:"age" form:"age" binding:"gte=18"`
	Tags  []string `json:"tags" form:"tags"`
}

func main() {
	gin.SetMode(gin.ReleaseMode)
	gin.DefaultErrorWriter = io.Discard
	r := gin.New()
	r.Use(gin.LoggerWithConfig(gin.LoggerConfig{Output: os.Stdout, Formatter: func(p gin.LogFormatterParams) string {
		return fmt.Sprintf("[%s %s %d %d]\n", p.Method, p.Path, p.StatusCode, p.BodySize)
	}}), gin.Recovery())
	r.GET("/users/:id/*rest", func(c *gin.Context) {
		c.String(200, "%s %s %s", c.Param("id"), c.Param("rest"), c.DefaultQuery("q", "none"))
	})
	r.POST("/login", func(c *gin.Context) {
		var l login
		if err := c.ShouldBind(&l); err != nil {
			c.AbortWithStatusJSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		c.IndentedJSON(http.StatusCreated, l)
	})
	r.GET("/panic", func(c *gin.Context) { panic("oops") })
	r.GET("/xml", func(c *gin.Context) { c.XML(200, gin.H{"b": "<two>"}) })
	r.GET("/yaml", func(c *gin.Context) { c.YAML(200, gin.H{"a": []int{1, 2}}) })
	r.GET("/cookie", func(c *gin.Context) {
		c.SetCookie("k", "v w", 60, "/", "", true, true)
		c.Redirect(http.StatusFound, "/xml")
	})
	admin := r.Group("/admin", gin.BasicAuth(gin.Accounts{"root": "pw"}))
	admin.GET("/who", func(c *gin.Context) { c.JSON(200, gin.H{"user": c.MustGet(gin.AuthUserKey), "html": "<b>"}) })
	r.NoRoute(func(c *gin.Context) { c.JSON(404, gin.H{"path": c.Request.URL.Path}) })
	s := httptest.NewServer(r)
	defer s.Close()
	client := &http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	do := func(method, path, kind, body string, change ...func(*http.Request)) {
		q, _ := http.NewRequest(method, s.URL+path, strings.NewReader(body))
		q.Header.Set("Content-Type", kind)
		for _, f := range change {
			f(q)
		}
		a, err := client.Do(q)
		if err != nil {
			panic(err)
		}
		b, _ := io.ReadAll(a.Body)
		fmt.Println(a.StatusCode, a.Header.Get("Content-Type"), a.Header["Location"], a.Header["Set-Cookie"], a.Header["Www-Authenticate"], string(b))
	}
	do("GET", "/users/42/a/b?q=x%20y", "", "")
	do("POST", "/login", "application/json", `{"user":"ann","email":"a@b.co","age":20,"tags":["x"]}`)
	do("POST", "/login", "application/json", `{"user":"an","email":"nope","age":7}`)
	do("POST", "/login", "application/json", `{"user":`)
	do("POST", "/login", "application/x-www-form-urlencoded", "user=bob&age=30&tags=a&tags=b")
	do("GET", "/panic", "", "")
	do("GET", "/xml", "", "")
	do("GET", "/yaml", "", "")
	do("GET", "/cookie", "", "")
	do("GET", "/admin/who", "", "")
	do("GET", "/admin/who", "", "", func(q *http.Request) { q.SetBasicAuth("root", "pw") })
	do("GET", "/nowhere", "", "")
}
