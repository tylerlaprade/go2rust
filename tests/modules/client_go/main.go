package main

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"time"

	corev1 "k8s.io/api/core/v1"
	apierrors "k8s.io/apimachinery/pkg/api/errors"
	"k8s.io/apimachinery/pkg/api/resource"
	metav1 "k8s.io/apimachinery/pkg/apis/meta/v1"
	"k8s.io/apimachinery/pkg/labels"
	"k8s.io/apimachinery/pkg/types"
	"k8s.io/apimachinery/pkg/watch"
	"k8s.io/client-go/kubernetes"
	"k8s.io/client-go/rest"
	"k8s.io/client-go/tools/clientcmd"
)

func pod(name string) corev1.Pod {
	return corev1.Pod{TypeMeta: metav1.TypeMeta{Kind: "Pod", APIVersion: "v1"}, ObjectMeta: metav1.ObjectMeta{Name: name, Namespace: "shop", Labels: map[string]string{"app": name}, CreationTimestamp: metav1.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)}, Spec: corev1.PodSpec{Containers: []corev1.Container{{Name: "main", Image: "img:1", Resources: corev1.ResourceRequirements{Limits: corev1.ResourceList{corev1.ResourceMemory: resource.MustParse("1.5Gi")}}}}}, Status: corev1.PodStatus{Phase: corev1.PodRunning}}
}

func main() {
	s := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		fmt.Println("server", r.Method, r.URL.RequestURI(), r.Header.Get("Authorization"), r.Header.Get("Content-Type"), len(b) > 0)
		w.Header().Set("Content-Type", "application/json")
		answer := func(code int, v any) {
			w.WriteHeader(code)
			json.NewEncoder(w).Encode(v)
		}
		p := pod("web")
		switch {
		case r.URL.Query().Get("watch") != "":
			for i, kind := range []watch.EventType{watch.Added, watch.Modified, watch.Deleted} {
				p.ResourceVersion = fmt.Sprint(i)
				json.NewEncoder(w).Encode(map[string]any{"type": kind, "object": p})
				w.(http.Flusher).Flush()
			}
		case strings.HasSuffix(r.URL.Path, "/pods") && r.Method == "GET":
			answer(200, corev1.PodList{TypeMeta: metav1.TypeMeta{Kind: "PodList", APIVersion: "v1"}, Items: []corev1.Pod{p, pod("db")}})
		case strings.HasSuffix(r.URL.Path, "/pods/none"):
			answer(404, apierrors.NewNotFound(corev1.Resource("pods"), "none").Status())
		case strings.HasSuffix(r.URL.Path, "/log"):
			io.WriteString(w, "line 1\nline 2\n")
		case r.URL.Path == "/version":
			answer(200, map[string]string{"gitVersion": "v1.99.0"})
		case r.Method == "POST":
			var got corev1.ConfigMap
			fmt.Println(json.Unmarshal(b, &got), got.Data)
			got.UID = "u1"
			answer(201, got)
		default:
			answer(200, p)
		}
	}))
	defer s.Close()
	config := &rest.Config{Host: s.URL, BearerToken: "token", ContentConfig: rest.ContentConfig{ContentType: "application/json"}}
	c, err := kubernetes.NewForConfig(config)
	if err != nil {
		panic(err)
	}
	ctx := context.Background()
	pods := c.CoreV1().Pods("shop")
	list, err := pods.List(ctx, metav1.ListOptions{LabelSelector: "app in (web, db)", Limit: 5})
	if err != nil {
		panic(err)
	}
	for _, p := range list.Items {
		limit := p.Spec.Containers[0].Resources.Limits[corev1.ResourceMemory]
		fmt.Println(p.Name, p.Status.Phase, limit.Value(), limit.String(), p.CreationTimestamp.UTC())
	}
	_, err = pods.Get(ctx, "none", metav1.GetOptions{})
	fmt.Println(err, apierrors.IsNotFound(err), apierrors.ReasonForError(err))
	p, err := pods.Patch(ctx, "web", types.MergePatchType, []byte(`{"metadata":{"labels":{"x":"y"}}}`), metav1.PatchOptions{})
	fmt.Println(p.Name, err)
	m, err := c.CoreV1().ConfigMaps("shop").Create(ctx, &corev1.ConfigMap{ObjectMeta: metav1.ObjectMeta{Name: "conf"}, Data: map[string]string{"k": "v"}}, metav1.CreateOptions{})
	fmt.Println(m.UID, m.Name, err)
	fmt.Println(pods.Delete(ctx, "web", metav1.DeleteOptions{}))
	log, err := pods.GetLogs("web", &corev1.PodLogOptions{Container: "main"}).DoRaw(ctx)
	fmt.Printf("%q %v\n", log, err)
	w, err := pods.Watch(ctx, metav1.ListOptions{})
	if err != nil {
		panic(err)
	}
	for e := range w.ResultChan() {
		fmt.Println(e.Type, e.Object.(*corev1.Pod).ResourceVersion)
	}
	v, err := c.Discovery().ServerVersion()
	fmt.Println(v.GitVersion, err)

	sel, err := labels.Parse("app=web,tier notin (a,b),!old")
	fmt.Println(sel, err, sel.Matches(labels.Set{"app": "web", "tier": "c"}), sel.Matches(labels.Set{"app": "web", "old": ""}))
	for _, q := range []string{"100m", "1.5Gi", "2e3", "0.0001", "5x"} {
		r, err := resource.ParseQuantity(q)
		fmt.Println(r.String(), r.MilliValue(), err)
	}
	kube, err := clientcmd.RESTConfigFromKubeConfig([]byte("apiVersion: v1\nkind: Config\ncurrent-context: c\ncontexts: [{name: c, context: {cluster: k, user: u}}]\nclusters: [{name: k, cluster: {server: 'https://k.example:6443'}}]\nusers: [{name: u, user: {token: t}}]\n"))
	fmt.Println(kube.Host, kube.BearerToken, err)
}
