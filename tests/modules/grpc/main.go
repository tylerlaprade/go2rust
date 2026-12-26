package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"net"
	"time"

	"google.golang.org/grpc"
	"google.golang.org/grpc/codes"
	"google.golang.org/grpc/credentials/insecure"
	"google.golang.org/grpc/encoding/gzip"
	"google.golang.org/grpc/health"
	healthpb "google.golang.org/grpc/health/grpc_health_v1"
	"google.golang.org/grpc/metadata"
	"google.golang.org/grpc/status"
	"google.golang.org/protobuf/types/known/durationpb"
	"google.golang.org/protobuf/types/known/wrapperspb"
)

type words interface{}

func say(_ any, ctx context.Context, decode func(any) error, _ grpc.UnaryServerInterceptor) (any, error) {
	in := &wrapperspb.StringValue{}
	if err := decode(in); err != nil {
		return nil, err
	}
	md, _ := metadata.FromIncomingContext(ctx)
	grpc.SetHeader(ctx, metadata.Pairs("x-seen", fmt.Sprint(md.Get("x-user"))))
	grpc.SetTrailer(ctx, metadata.Pairs("x-end-bin", "\x00\x01"))
	switch in.Value {
	case "fail":
		s, _ := status.New(codes.InvalidArgument, "bad wörd").WithDetails(durationpb.New(1e9))
		return nil, s.Err()
	case "panic":
		return nil, errors.New("plain")
	case "slow":
		<-ctx.Done()
		return nil, ctx.Err()
	}
	return wrapperspb.String("you said " + in.Value), nil
}

func chat(_ any, s grpc.ServerStream) error {
	for n := 0; ; n++ {
		in := &wrapperspb.StringValue{}
		if err := s.RecvMsg(in); err == io.EOF {
			return s.SendMsg(wrapperspb.String(fmt.Sprint(n, " in all")))
		} else if err != nil {
			return err
		}
		if err := s.SendMsg(wrapperspb.String("<" + in.Value + ">")); err != nil {
			return err
		}
	}
}

func main() {
	l, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		panic(err)
	}
	s := grpc.NewServer(grpc.UnaryInterceptor(func(ctx context.Context, q any, info *grpc.UnaryServerInfo, next grpc.UnaryHandler) (any, error) {
		a, err := next(ctx, q)
		fmt.Println("server", info.FullMethod, status.Code(err))
		return a, err
	}))
	s.RegisterService(&grpc.ServiceDesc{ServiceName: "test.Words", HandlerType: (*words)(nil), Methods: []grpc.MethodDesc{{MethodName: "Say", Handler: say}}, Streams: []grpc.StreamDesc{{StreamName: "Chat", Handler: chat, ServerStreams: true, ClientStreams: true}}}, struct{}{})
	h := health.NewServer()
	h.SetServingStatus("words", healthpb.HealthCheckResponse_NOT_SERVING)
	healthpb.RegisterHealthServer(s, h)
	go s.Serve(l)
	c, err := grpc.NewClient(l.Addr().String(), grpc.WithTransportCredentials(insecure.NewCredentials()))
	if err != nil {
		panic(err)
	}
	ctx := metadata.AppendToOutgoingContext(context.Background(), "x-user", "ann")
	for _, word := range []string{"hello", "fail", "panic", "slow"} {
		ctx, cancel := ctx, context.CancelFunc(func() {})
		if word == "slow" {
			ctx, cancel = context.WithTimeout(ctx, 200*time.Millisecond)
		}
		var header, trailer metadata.MD
		out := &wrapperspb.StringValue{}
		err := c.Invoke(ctx, "/test.Words/Say", wrapperspb.String(word), out, grpc.Header(&header), grpc.Trailer(&trailer), grpc.UseCompressor(gzip.Name))
		st := status.Convert(err)
		fmt.Printf("%q %v %q %d %v %q\n", out.Value, st.Code(), st.Message(), len(st.Details()), header.Get("x-seen"), trailer.Get("x-end-bin"))
		cancel()
	}
	stream, err := c.NewStream(ctx, &grpc.StreamDesc{ServerStreams: true, ClientStreams: true}, "/test.Words/Chat")
	if err != nil {
		panic(err)
	}
	for _, word := range []string{"a", "b", "c"} {
		stream.SendMsg(wrapperspb.String(word))
		out := &wrapperspb.StringValue{}
		fmt.Println(stream.RecvMsg(out), out.Value)
	}
	stream.CloseSend()
	out := &wrapperspb.StringValue{}
	fmt.Println(stream.RecvMsg(out), out.Value, stream.RecvMsg(out))
	fmt.Println(status.Code(c.Invoke(ctx, "/test.Words/Nope", out, out)), status.Code(c.Invoke(ctx, "/none.Such/Say", out, out)))
	for _, name := range []string{"", "words", "other"} {
		r, err := healthpb.NewHealthClient(c).Check(ctx, &healthpb.HealthCheckRequest{Service: name})
		fmt.Println(r.GetStatus(), err)
	}
	fmt.Println(c.Close())
	s.GracefulStop()
	fmt.Println(status.Code(c.Invoke(ctx, "/test.Words/Say", out, out)))
}
