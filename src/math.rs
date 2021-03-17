use ndarray::{s,Array1,ArrayView1,Array2};
pub use std::f64::consts::PI;

pub fn blackman(m:usize)->Array1<f64> {
    Array1::from_shape_fn(
	m,
	|i|
	{
	    let k = (i - 1) as f64 / (m - 1) as f64;
	    0.42 - 0.5*(2.0*PI*k).cos()
		+ 0.08*(4.0*PI*k).cos()
	})
}

pub fn trapz(xs:ArrayView1<f64>,ys:ArrayView1<f64>)->f64 {
    let m = xs.dim();
    let mut s = 0.0;
    for i in 0..m-1 {
	s += (xs[[i+1]]-xs[[i]])*(ys[[i]]+ys[[i+1]])/2.0;
    }
    s
}
