// Package store keeps track of what is in stock.
package store

import (
	"errors"
	"fmt"
	"sort"
)

// Kind sorts items into shelves.
type Kind int

const (
	Hardware Kind = iota // screws, nails and hinges
	Tool
	Supply
)

func (k Kind) String() string {
	return [...]string{"hardware", "tool", "supply"}[k]
}

// ErrNotFound means the store never held the item.
var ErrNotFound = errors.New("not in stock")

type Item struct {
	SKU   string
	Price int // in cents
	Kind  Kind
}

type Line struct {
	Item
	Quantity int
}

func (l Line) Value() int { return l.Price * l.Quantity }

type ShortageError struct {
	SKU        string
	Have, Want int
}

func (e *ShortageError) Error() string {
	return fmt.Sprintf("%s: have %d, want %d", e.SKU, e.Have, e.Want)
}

func (e *ShortageError) Missing() int { return e.Want - e.Have }

type Store struct {
	lines map[string]*Line
	lowAt int
}

type Option func(*Store)

func LowAt(n int) Option {
	return func(s *Store) { s.lowAt = n }
}

func New(options ...Option) *Store {
	s := &Store{lines: map[string]*Line{}}
	for _, option := range options {
		option(s)
	}
	return s
}

func (s *Store) Add(item Item, quantity int) {
	if line, ok := s.lines[item.SKU]; ok {
		line.Quantity += quantity
		return
	}
	s.lines[item.SKU] = &Line{Item: item, Quantity: quantity}
}

func (s *Store) Remove(sku string, quantity int) error {
	line, ok := s.lines[sku]
	if !ok {
		return fmt.Errorf("remove %s: %w", sku, ErrNotFound)
	}
	if line.Quantity < quantity {
		return &ShortageError{SKU: sku, Have: line.Quantity, Want: quantity}
	}
	// Nothing changes until the whole quantity is known to be there.
	line.Quantity -= quantity
	return nil
}

// Lines returns a copy of every line, ordered by SKU.
func (s *Store) Lines() []Line {
	lines := make([]Line, 0, len(s.lines))
	for _, line := range s.lines {
		lines = append(lines, *line)
	}
	sort.Slice(lines, func(i, j int) bool { return lines[i].SKU < lines[j].SKU })
	return lines
}

func (s *Store) Low() (skus []string) {
	for _, line := range s.Lines() {
		if line.Quantity < s.lowAt {
			skus = append(skus, line.SKU)
		}
	}
	return skus
}
