use std::f64::consts::PI;

// tan(phi) = 2^(-n)
//
// Kn=sqrt(1+2^(-2n)}
//

fn rotatem((x,y):(i64,i64),n:usize)->(i64,i64) {
    // Rotate by atan(2^(-n))
    println!("-{:2}",n);
    (x + (y >> n), y - (x >> n))
}

fn rotatep((x,y):(i64,i64),n:usize)->(i64,i64) {
    // Rotate by atan(2^(-n))
    println!("+{:2}",n);
    (x - (y >> n), y + (x >> n))
}


// [-pi,pi[ -> [-2^(31),2^(31)-1[

fn main() {
    let sca = (1 << 30) as f64 / PI;
    let mut tan_phi : f64 = 1.0;
    let mut iphis = [0;32];
    let mut irhos = [0;32];
    println!("{:2} {:10} {:10} {:18}","i","phi","iphi","tan(phi)");
    for i in 0..32 {
	let phi = tan_phi.atan();
	let iphi = (phi * sca + 0.5).floor() as i64;
	println!("{:2} {:10.8} {:10} {:18.16}",i,phi,iphi,tan_phi);
	iphis[i] = iphi;
	irhos[i] = (((1.0 + 2.0_f64.powi(-(i as i32))).sqrt()) * (1 << 30) as f64 + 0.5).floor() as i64;
	tan_phi /= 2.0;
    }
    let th : f64 = 2.96789;
    let mut ith = (th * sca + 0.5).floor() as i64;
    let th2 = ith as f64 / sca;
    println!("th={} -> {} -> {}",th,ith,th2);
    let mut xy = (1 << 30,0);
    println!("{:2} {:10} {:10} {:10} {:10} {}",
	     "i","ith","iphis[i]","x","y","th");
    let mut xth = 0;

    let (xf,yf) = (xy.0 as f64,xy.1 as f64);
    let n0 = xf.hypot(yf);
    println!("NORM: {}",n0);
    for i in 0..32 {
	let (xf,yf) = (xy.0 as f64,xy.1 as f64);
	let thf = yf.atan2(xf);
	let ithe = (thf * sca + 0.5).floor() as i64;
	println!("CURRENT: {:+12}/{:+12} or ({:+12},{:+12}), THETA {:+16.14}, ERROR: {:+16.14}",
		 ith,ithe,xy.0,xy.1,thf,thf-th);

	loop {
	    let ith_cand = ith - iphis[i];
	    if ith_cand.abs() < ith.abs() {
		xy = rotatep(xy,i);
		ith = ith_cand;
		xth += iphis[i];
	    } else {
		let ith_cand = ith + iphis[i];
		if ith_cand.abs() < ith.abs() {
		    xy = rotatem(xy,i);
		    ith = ith_cand;
		    xth -= iphis[i];
		} else {
		    break;
		}
	    }
	}
    }
    let (xf,yf) = (xy.0 as f64,xy.1 as f64);
    let thf = yf.atan2(xf);
    let n1 = xf.hypot(yf);
    println!("{:10} {:10} {:10} {}",ith,xy.0,xy.1,thf);
    println!("NORM: {} ({})",n1,n1/n0);
}
