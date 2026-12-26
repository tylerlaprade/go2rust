package main

import (
	"fmt"
	"math"
	"math/rand/v2"

	"gonum.org/v1/gonum/floats"
	"gonum.org/v1/gonum/integrate"
	"gonum.org/v1/gonum/mat"
	"gonum.org/v1/gonum/optimize"
	"gonum.org/v1/gonum/stat"
	"gonum.org/v1/gonum/stat/distuv"
)

func show(name string, m mat.Matrix) {
	fmt.Printf("%s = %.9g\n", name, mat.Formatted(m, mat.Prefix("    "), mat.Squeeze()))
}

func rounded(v ...float64) string { return fmt.Sprintf("%.9g", v) }

func main() {
	r := rand.New(rand.NewPCG(1, 2))
	a := mat.NewDense(3, 3, []float64{4, 1, 2, 1, 3, 0, 2, 0, 5})
	b := mat.NewVecDense(3, []float64{1, 2, 3})
	var c, inv mat.Dense
	c.Mul(a, a.T())
	show("aat", &c)
	fmt.Println(inv.Inverse(a), rounded(mat.Det(a), mat.Trace(a), mat.Norm(a, 2), mat.Cond(a, 1)))
	show("inv", &inv)
	var x mat.VecDense
	fmt.Println(x.SolveVec(a, b))
	fmt.Println(rounded(x.RawVector().Data...))
	singular := mat.NewDense(2, 2, []float64{1, 2, 2, 4})
	fmt.Println(new(mat.Dense).Inverse(singular))
	var eig mat.EigenSym
	fmt.Println(eig.Factorize(mat.NewSymDense(3, a.RawMatrix().Data), true), rounded(eig.Values(nil)...))
	var general mat.Eigen
	fmt.Println(general.Factorize(mat.NewDense(2, 2, []float64{0, 1, -1, 0}), mat.EigenRight), fmt.Sprintf("%.9g", general.Values(nil)))
	big := mat.NewDense(60, 40, nil)
	big.Apply(func(i, j int, _ float64) float64 { return r.NormFloat64() }, big)
	var svd mat.SVD
	fmt.Println(svd.Factorize(big, mat.SVDThin), rounded(svd.Values(nil)[:3]...), svd.Rank(1e-9))
	var u, v, back mat.Dense
	svd.UTo(&u)
	svd.VTo(&v)
	back.Product(&u, mat.NewDiagDense(40, svd.Values(nil)), v.T())
	fmt.Println(mat.EqualApprox(big, &back, 1e-10))
	var qr mat.QR
	qr.Factorize(big)
	var ls mat.Dense
	fmt.Println(qr.SolveTo(&ls, false, mat.NewDense(60, 1, big.RawMatrix().Data[:60])), rounded(ls.At(0, 0)))
	var chol mat.Cholesky
	fmt.Println(chol.Factorize(mat.NewSymDense(3, a.RawMatrix().Data)), rounded(chol.LogDet()))
	var product mat.Dense
	product.Mul(big, big.T())
	fmt.Println(rounded(mat.Sum(&product), product.At(7, 9)))
	var e mat.Dense
	e.Exp(mat.NewDense(2, 2, []float64{0, 1, -1, 0}))
	show("exp", &e)
	s := a.Slice(0, 2, 1, 3).(*mat.Dense)
	s.Set(0, 0, 9)
	show("a", a)

	xs, ys := big.RawMatrix().Data[:100], big.RawMatrix().Data[100:200]
	mean, dev := stat.MeanStdDev(xs, nil)
	alpha, beta := stat.LinearRegression(xs, ys, nil, false)
	fmt.Println(rounded(mean, dev, stat.Correlation(xs, ys, nil), alpha, beta, floats.Sum(xs), floats.Max(xs), floats.Dot(xs, ys)))
	n := distuv.Normal{Mu: 1, Sigma: 2, Src: rand.NewPCG(3, 4)}
	fmt.Println(rounded(n.CDF(2), n.Quantile(0.9), n.Rand(), distuv.StudentsT{Nu: 5, Sigma: 1}.CDF(1.3), distuv.Gamma{Alpha: 2.5, Beta: 1, Src: rand.NewPCG(5, 6)}.Rand()))
	grid := floats.Span(make([]float64, 101), 0, math.Pi)
	sines := make([]float64, len(grid))
	for i, g := range grid {
		sines[i] = math.Sin(g)
	}
	fmt.Println(rounded(integrate.Simpsons(grid, sines)))
	best, err := optimize.Minimize(optimize.Problem{Func: func(x []float64) float64 { return math.Pow(1-x[0], 2) + 100*math.Pow(x[1]-x[0]*x[0], 2) }}, []float64{-1, 2}, nil, &optimize.NelderMead{})
	fmt.Println(rounded(best.X...), rounded(best.F), best.Status, best.FuncEvaluations, err)
	defer func() { fmt.Println("recovered", recover()) }()
	c.Mul(a, big)
}
