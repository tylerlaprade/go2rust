package main

import (
	"context"
	"errors"
	"fmt"
	"net/http"

	"go.opentelemetry.io/otel"
	"go.opentelemetry.io/otel/attribute"
	"go.opentelemetry.io/otel/baggage"
	"go.opentelemetry.io/otel/codes"
	"go.opentelemetry.io/otel/propagation"
	"go.opentelemetry.io/otel/sdk/resource"
	"go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"
	api "go.opentelemetry.io/otel/trace"
)

type ids struct{ n byte }

func (i *ids) NewIDs(ctx context.Context) (api.TraceID, api.SpanID) {
	i.n++
	return api.TraceID{15: i.n}, api.SpanID{7: i.n}
}

func (i *ids) NewSpanID(context.Context, api.TraceID) api.SpanID {
	i.n++
	return api.SpanID{7: i.n}
}

func main() {
	out := tracetest.NewInMemoryExporter()
	res, err := resource.Merge(resource.NewSchemaless(attribute.String("service.name", "test")), resource.NewSchemaless(attribute.Int("n", 1)))
	if err != nil {
		panic(err)
	}
	p := trace.NewTracerProvider(trace.WithBatcher(out), trace.WithIDGenerator(&ids{}), trace.WithResource(res), trace.WithRawSpanLimits(trace.SpanLimits{AttributeCountLimit: 3, EventCountLimit: 2, LinkCountLimit: 2, AttributeValueLengthLimit: 5, AttributePerEventCountLimit: 2, AttributePerLinkCountLimit: 2}))
	otel.SetTracerProvider(p)
	otel.SetTextMapPropagator(propagation.NewCompositeTextMapPropagator(propagation.TraceContext{}, propagation.Baggage{}))
	tracer := otel.Tracer("lib", api.WithInstrumentationVersion("1.2"))
	ctx, root := tracer.Start(context.Background(), "root", api.WithSpanKind(api.SpanKindServer), api.WithAttributes(attribute.String("long", "0123456789"), attribute.Bool("b", true)))
	member, err := baggage.NewMember("user", "ann")
	bag, err2 := baggage.New(member)
	fmt.Println(err, err2)
	ctx = baggage.ContextWithBaggage(ctx, bag)
	_, child := tracer.Start(ctx, "child", api.WithLinks(api.LinkFromContext(ctx)))
	child.SetAttributes(attribute.IntSlice("list", []int{1, 2}), attribute.Float64("f", 1.5), attribute.Int("x", 1), attribute.Int("dropped", 2), attribute.Int("x", 9))
	for i := range 3 {
		child.AddEvent(fmt.Sprint("event", i), api.WithAttributes(attribute.Int("i", i)))
	}
	child.RecordError(errors.New("broken"))
	child.SetStatus(codes.Error, "failed")
	child.End()
	child.SetName("too late")
	h := http.Header{}
	otel.GetTextMapPropagator().Inject(ctx, propagation.HeaderCarrier(h))
	fmt.Println(h)
	remote := api.SpanContextFromContext(otel.GetTextMapPropagator().Extract(context.Background(), propagation.HeaderCarrier(h)))
	fmt.Println(remote.TraceID(), remote.SpanID(), remote.IsRemote(), remote.IsSampled())
	h.Set("traceparent", "00-zz-1-01")
	fmt.Println(api.SpanContextFromContext(otel.GetTextMapPropagator().Extract(context.Background(), propagation.HeaderCarrier(h))).IsValid())
	root.End()
	fmt.Println(p.ForceFlush(context.Background()))
	for _, s := range out.GetSpans() {
		fmt.Println(s.Name, s.SpanKind, s.SpanContext.TraceID(), s.SpanContext.SpanID(), s.Parent.SpanID(), s.Status, s.DroppedAttributes, s.DroppedEvents, len(s.Links), s.InstrumentationScope.Name, s.EndTime.After(s.StartTime) || s.EndTime.Equal(s.StartTime))
		for _, a := range s.Attributes {
			fmt.Println("  ", a.Key, a.Value.Type(), a.Value.String())
		}
		for _, e := range s.Events {
			fmt.Println("  ", e.Name, len(e.Attributes))
		}
	}
	fmt.Println(res)
	none := trace.NewTracerProvider(trace.WithSampler(trace.ParentBased(trace.TraceIDRatioBased(0))))
	_, s := none.Tracer("x").Start(context.Background(), "x")
	fmt.Println(s.IsRecording(), s.SpanContext().IsSampled())
	set := attribute.NewSet(attribute.Int("b", 1), attribute.Int("a", 2), attribute.Int("b", 3))
	fmt.Println(set.Encoded(attribute.DefaultEncoder()), set.Len())
	fmt.Println(p.Shutdown(context.Background()), len(out.GetSpans()))
}
