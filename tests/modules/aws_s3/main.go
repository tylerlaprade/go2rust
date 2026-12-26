package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"sync"

	"github.com/aws/aws-sdk-go-v2/aws"
	"github.com/aws/aws-sdk-go-v2/service/s3"
	"github.com/aws/aws-sdk-go-v2/service/s3/types"
	"github.com/aws/smithy-go"
)

type store struct {
	mu      sync.Mutex
	objects map[string]string
	fail    int
}

func (s *store) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	s.mu.Lock()
	defer s.mu.Unlock()
	key := strings.TrimPrefix(r.URL.Path, "/bucket/")
	b, _ := io.ReadAll(r.Body)
	fmt.Println("server", r.Method, r.URL.RequestURI(), r.Header.Get("Content-Type"), strings.HasPrefix(r.Header.Get("Authorization"), "AWS4-HMAC-SHA256 Credential=id/"), len(b) > 0)
	if s.fail > 0 {
		s.fail--
		w.WriteHeader(503)
		return
	}
	switch {
	case r.Method == "PUT":
		s.objects[key] = string(b)
		w.Header().Set("ETag", `"tag"`)
	case r.Method == "GET" && r.URL.Query().Get("list-type") == "2":
		keys := []string{}
		for k := range s.objects {
			if strings.HasPrefix(k, r.URL.Query().Get("prefix")) && k > r.URL.Query().Get("continuation-token") {
				keys = append(keys, k)
			}
		}
		slices.Sort(keys)
		more := len(keys) > 2
		if more {
			keys = keys[:2]
		}
		fmt.Fprintf(w, `<?xml version="1.0"?><ListBucketResult><Name>bucket</Name><IsTruncated>%v</IsTruncated>`, more)
		if more {
			fmt.Fprintf(w, "<NextContinuationToken>%s</NextContinuationToken>", keys[1])
		}
		for _, k := range keys {
			fmt.Fprintf(w, "<Contents><Key>%s</Key><Size>%d</Size><LastModified>2026-01-02T03:04:05.000Z</LastModified><StorageClass>STANDARD</StorageClass></Contents>", k, len(s.objects[k]))
		}
		io.WriteString(w, "</ListBucketResult>")
	case r.Method == "GET" || r.Method == "HEAD":
		v, ok := s.objects[key]
		if !ok {
			w.WriteHeader(404)
			if r.Method == "GET" {
				io.WriteString(w, `<Error><Code>NoSuchKey</Code><Message>nothing there</Message><RequestId>1</RequestId></Error>`)
			}
			return
		}
		w.Header().Set("X-Amz-Meta-Owner", "ann")
		w.Header().Set("Content-Length", fmt.Sprint(len(v)))
		io.WriteString(w, v)
	case r.Method == "DELETE":
		delete(s.objects, key)
		w.WriteHeader(204)
	}
}

func main() {
	st := &store{objects: map[string]string{}}
	server := httptest.NewServer(st)
	defer server.Close()
	c := s3.New(s3.Options{Region: "us-east-1", BaseEndpoint: &server.URL, UsePathStyle: true, RequestChecksumCalculation: aws.RequestChecksumCalculationWhenRequired, Credentials: aws.CredentialsProviderFunc(func(context.Context) (aws.Credentials, error) {
		return aws.Credentials{AccessKeyID: "id", SecretAccessKey: "secret"}, nil
	})})
	ctx := context.Background()
	for i, key := range []string{"a/1 é.txt", "a/2", "a/3", "b/1"} {
		r, err := c.PutObject(ctx, &s3.PutObjectInput{Bucket: aws.String("bucket"), Key: &key, Body: strings.NewReader(strings.Repeat("x", i+1)), ContentType: aws.String("text/plain"), Metadata: map[string]string{"owner": "ann"}})
		if err != nil {
			panic(err)
		}
		fmt.Println(aws.ToString(r.ETag))
	}
	st.fail = 1
	g, err := c.GetObject(ctx, &s3.GetObjectInput{Bucket: aws.String("bucket"), Key: aws.String("a/2")})
	if err != nil {
		panic(err)
	}
	b, err := io.ReadAll(g.Body)
	fmt.Println(string(b), err, *g.ContentLength, g.Metadata)
	_, err = c.GetObject(ctx, &s3.GetObjectInput{Bucket: aws.String("bucket"), Key: aws.String("none")})
	var missing *types.NoSuchKey
	var api smithy.APIError
	fmt.Println(errors.As(err, &missing), errors.As(err, &api), api.ErrorCode(), api.ErrorMessage())
	_, err = c.HeadObject(ctx, &s3.HeadObjectInput{Bucket: aws.String("bucket"), Key: aws.String("none")})
	var notFound *types.NotFound
	fmt.Println(errors.As(err, &notFound))
	pages := s3.NewListObjectsV2Paginator(c, &s3.ListObjectsV2Input{Bucket: aws.String("bucket"), Prefix: aws.String("a/")})
	for pages.HasMorePages() {
		p, err := pages.NextPage(ctx)
		if err != nil {
			panic(err)
		}
		for _, o := range p.Contents {
			fmt.Println(*o.Key, *o.Size, o.LastModified, o.StorageClass)
		}
	}
	_, err = c.DeleteObject(ctx, &s3.DeleteObjectInput{Bucket: aws.String("bucket"), Key: aws.String("a/2")})
	fmt.Println(err, len(st.objects))
	_, err = c.PutObject(ctx, &s3.PutObjectInput{})
	fmt.Println(err)
	signed, err := s3.NewPresignClient(c).PresignGetObject(ctx, &s3.GetObjectInput{Bucket: aws.String("bucket"), Key: aws.String("a/3")})
	fmt.Println(err, signed.Method, strings.Contains(signed.URL, "X-Amz-Expires=900"), len(signed.URL) > 200)
}
