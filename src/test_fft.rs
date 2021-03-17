mod math;

use std::error::Error;
use dft::{Operation,Plan,c64};
use num_complex::Complex;
use ndarray::{s,Array1,ArrayView1,Array2};
use num_traits::identities::Zero;
use rand::prelude::*;
use crate::math::*;

// 1024 : 1.72e-10
fn dft_vec(x:&mut [c64],i:usize) {
    let m = x.len();
    for j in 0..m {
	// Index i gives number of turns
	// Total 2*pi*i
	// 2*pi*i*j/m
	let theta = -2.0*PI*i as f64*j as f64/m as f64;
	x[j] = c64::from_polar(&1.0,&theta);
    }
}

// 1024 : 2.32e-8
fn dft_vec2(x:&mut [c64],i:usize) {
    let m = x.len();
    let dtheta = -2.0*PI*i as f64/m as f64;
    let mut theta = 0.0;
    for j in 0..m {
	// Index i gives number of turns
	// Total 2*pi*i
	// 2*pi*i*j/m
	x[j] = c64::from_polar(&1.0,&theta);
	theta += dtheta;
    }
}

fn modiff(m:usize,i:usize,j:usize)->usize {
    if i >= j {
	i - j
    } else {
	i + m - j
    }
}

fn modadd(m:usize,i:usize,j:usize)->usize {
    let k = i + j;
    if k >= m {
	k - m
    } else {
	k
    }
}

fn circon(x:&[c64],y:&[c64],z:&mut [c64]) {
    let m = x.len();
    if y.len() != m || z.len() != m {
	panic!("Mismatched lengths");
    }
    for i in 0..m {
	let mut s = c64::zero();
	for j in 0..m {
	    s += x[modiff(m,i,j)]*y[j]
	}
	z[i] = s;
    }
}

fn circon_fft(plan:&Plan<f64>,
	      iplan:&Plan<f64>,
	      x:&[c64],y:&[c64],z:&mut [c64]) {
    let m = x.len();
    let mut xf = Vec::from(x);
    dft::transform(&mut xf,&plan);
    let mut yf = Vec::from(y);
    dft::transform(&mut yf,&plan);
    for i in 0..m {
	yf[i] *= xf[i];
    }
    dft::transform(&mut yf,&iplan);
    for i in 0..m {
	z[i] = yf[i];
    }
}

fn slow_convolve<T>(x:&[T],g:&[T],y:&mut [T])
where T:num_traits::Num + Copy {
    let m = x.len();
    let n = g.len();
    let p = y.len();
    if m + n - 1 != p {
	panic!("Output vector should have size {}, got {}", m + n - 1, p);
    }

    for k in 0..p {
	y[k] = T::zero();
    }

    for k in 0..n {
	// g[0] * x
	//   0       g[1] * x
	//   0         0        g[2] * x
	// --------------------------------
	for i in 0..m {
	    y[i + k] = y[i + k] + g[k] * x[i];
	}
    }
}

fn fast_convolve(x:&[c64],g:&[c64],y:&mut [c64]) {
    let m = x.len();
    let n = g.len();
    let p = y.len();
    if m + n - 1 != p {
	panic!("Output vector should have size {}, got {}", m + n - 1, p);
    }

    let q = n.next_power_of_two();
    let plan = Plan::new(Operation::Forward,2*q);
    let iplan = Plan::new(Operation::Inverse,2*q);

    let zero = c64::zero();
    let mut buf = Vec::with_capacity(2*q);
    let mut ker = Vec::with_capacity(2*q);
    buf.resize(2*q,zero);
    ker.resize(2*q,zero);

    ker[0..n].copy_from_slice(g);
    ker[n..2*q].fill(zero);
    dft::transform(&mut ker,&plan);

    y.fill(zero);

    let nch = (m + q - 1) / q;
    for ich in 0..nch {
	let i1 = ich * q;
	let i2 = i1 + q;
	let i2m = m.min(i2);
	buf[0..i2m-i1].copy_from_slice(&x[i1..i2m]);
	buf[i2m-i1..].fill(zero);
	dft::transform(&mut buf,&plan);
	for j in 0..2*q {
	    buf[j] = buf[j] * ker[j];
	}
	dft::transform(&mut buf,&iplan);
	for j in 0..2*q {
	    if i1 + j < p {
		y[i1 + j] = y[i1 + j] + buf[j];
	    }
	}
    }
}

fn main() {
    let x : Vec<c64> = vec![1,2,3,0,0,0,3,2,1,0,0,0,1,0,0,1,1,1,0,0,1000,100,10,1,0,0,0].iter().map(|&x| (x as f64).into()).collect();
    let g : Vec<c64> = vec![1,2,-1].iter().map(|&x| (x as f64).into()).collect();
    let p = x.len() + g.len() - 1;
    let mut y1 = Array1::<c64>::zeros(p);
    slow_convolve(&x,&g,&mut y1.as_slice_mut().unwrap());
    println!("y1 = {}",y1);
    let mut y2 = Array1::<c64>::zeros(p);
    fast_convolve(&x,&g,&mut y2.as_slice_mut().unwrap());
    println!("y2 = {}",y2);
    let mut e = Array1::<f64>::zeros(x.len() + g.len() - 1);
    let mut e_max : f64 = 0.0;
    for j in 0..p {
	// e[j] = norm_of(y1[j] - y2[j]);
	e_max = e_max.max(e[j]);
    }
    println!("y1 - y2 = {}",e);
    println!("e_max = {:e}",e_max);
}
