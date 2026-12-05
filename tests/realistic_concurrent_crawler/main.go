package main

import (
	"context"
	"errors"
	"fmt"
	"sort"
	"strings"
	"sync"
	"sync/atomic"
)

// A crawler over a fake web: pages link to pages, fetches run on a bounded
// pool of goroutines, a visited set is shared under a mutex, and a
// context stops the crawl once it has seen enough pages.

type page struct {
	body  string
	links []string
}

var web = map[string]page{
	"/":       {"home", []string{"/about", "/blog", "/missing"}},
	"/about":  {"about us", []string{"/", "/team"}},
	"/blog":   {"blog index", []string{"/blog/1", "/blog/2", "/about"}},
	"/blog/1": {"first post", []string{"/blog", "/blog/2"}},
	"/blog/2": {"second post", []string{"/blog/1", "/secret"}},
	"/team":   {"the team", nil},
	"/secret": {"secret", []string{"/"}},
}

var errNotFound = errors.New("not found")

type result struct {
	url   string
	words int
	err   error
	depth int
}

type crawler struct {
	mu      sync.Mutex
	seen    map[string]bool
	fetches atomic.Int64
	limit   int
	sem     chan struct{}
	wg      sync.WaitGroup
	results chan result
}

func (c *crawler) fetch(ctx context.Context, url string) (page, error) {
	c.fetches.Add(1)
	select {
	case <-ctx.Done():
		return page{}, ctx.Err()
	default:
	}
	p, ok := web[url]
	if !ok {
		return page{}, fmt.Errorf("fetch %s: %w", url, errNotFound)
	}
	return p, nil
}

func (c *crawler) visit(ctx context.Context, url string, depth int) {
	defer c.wg.Done()
	c.mu.Lock()
	if c.seen[url] || len(c.seen) >= c.limit {
		c.mu.Unlock()
		return
	}
	c.seen[url] = true
	c.mu.Unlock()

	c.sem <- struct{}{}
	p, err := c.fetch(ctx, url)
	<-c.sem
	c.results <- result{url: url, words: len(strings.Fields(p.body)), err: err, depth: depth}
	if err != nil {
		return
	}
	for _, l := range p.links {
		c.wg.Add(1)
		go c.visit(ctx, l, depth+1)
	}
}

func crawl(limit int) {
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	c := &crawler{seen: map[string]bool{}, limit: limit, sem: make(chan struct{}, 2), results: make(chan result)}
	c.wg.Add(1)
	go c.visit(ctx, "/", 0)
	go func() {
		c.wg.Wait()
		close(c.results)
	}()
	var got []result
	for r := range c.results {
		got = append(got, r)
	}
	sort.Slice(got, func(i, j int) bool { return got[i].url < got[j].url })
	words, failed := 0, 0
	for _, r := range got {
		if errors.Is(r.err, errNotFound) {
			failed++
			fmt.Printf("  %-9s error: %v\n", r.url, r.err)
			continue
		}
		words += r.words
		fmt.Printf("  %-9s %d words\n", r.url, r.words)
	}
	fmt.Printf("limit %d: %d pages, %d failed, %d words, %d fetches\n", limit, len(got), failed, words, c.fetches.Load())
}

func main() {
	crawl(100)
	var once sync.Once
	for i := 0; i < 3; i++ {
		once.Do(func() { fmt.Println("init once") })
	}
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	c := &crawler{}
	_, err := c.fetch(ctx, "/")
	fmt.Println(err, errors.Is(err, context.Canceled))
}
