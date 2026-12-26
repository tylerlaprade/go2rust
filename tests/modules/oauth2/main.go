package main

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"time"

	"golang.org/x/oauth2"
	"golang.org/x/oauth2/clientcredentials"
)

func main() {
	issued := 0
	mux := http.NewServeMux()
	mux.HandleFunc("/token", func(w http.ResponseWriter, r *http.Request) {
		r.ParseForm()
		id, secret, _ := r.BasicAuth()
		fmt.Println("token", r.PostForm.Encode(), id, secret)
		w.Header().Set("Content-Type", "application/json")
		if r.PostForm.Get("code") == "bad" {
			w.WriteHeader(400)
			json.NewEncoder(w).Encode(map[string]string{"error": "invalid_grant", "error_description": "bad code"})
			return
		}
		issued++
		json.NewEncoder(w).Encode(map[string]any{"access_token": fmt.Sprint("t", issued), "token_type": "bearer", "refresh_token": "again", "expires_in": 3600, "scope": "read"})
	})
	mux.HandleFunc("/me", func(w http.ResponseWriter, r *http.Request) { io.WriteString(w, r.Header.Get("Authorization")) })
	s := httptest.NewServer(mux)
	defer s.Close()
	ctx := context.Background()
	c := &oauth2.Config{ClientID: "id", ClientSecret: "s&cret", Scopes: []string{"read", "write"}, RedirectURL: "http://localhost/done", Endpoint: oauth2.Endpoint{AuthURL: "https://auth.example/start", TokenURL: s.URL + "/token", AuthStyle: oauth2.AuthStyleInHeader}}
	fmt.Println(c.AuthCodeURL("state", oauth2.AccessTypeOffline, oauth2.S256ChallengeOption("verifier")))
	_, err := c.Exchange(ctx, "bad")
	var retrieve *oauth2.RetrieveError
	fmt.Println(err, errors.As(err, &retrieve), retrieve.ErrorCode, retrieve.Response.StatusCode)
	t, err := c.Exchange(ctx, "good", oauth2.VerifierOption("verifier"))
	if err != nil {
		panic(err)
	}
	fmt.Println(t.AccessToken, t.Type(), t.RefreshToken, t.Valid(), t.Extra("scope"), time.Until(t.Expiry) > 59*time.Minute)
	get := func(client *http.Client) {
		r, err := client.Get(s.URL + "/me")
		if err != nil {
			panic(err)
		}
		b, _ := io.ReadAll(r.Body)
		fmt.Println(string(b))
	}
	get(c.Client(ctx, t))
	t.Expiry = time.Now().Add(-time.Hour)
	fmt.Println(t.Valid())
	client := c.Client(ctx, t)
	get(client)
	get(client)
	cc := clientcredentials.Config{ClientID: "robot", ClientSecret: "x", TokenURL: s.URL + "/token", AuthStyle: oauth2.AuthStyleInParams}
	get(cc.Client(ctx))
}
