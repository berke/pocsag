use std::f64::consts::PI;

// tan(phi) = 2^(-n)
//
// Kn=sqrt(1+2^(-2n)}
//

fn rotatem((x,y):(i64,i64),n:usize)->(i64,i64) {
    // Rotate by atan(2^(-n))
    (x + (y >> n), y - (x >> n))
}

fn rotatep((x,y):(i64,i64),n:usize)->(i64,i64) {
    // Rotate by atan(2^(-n))
    (x - (y >> n), y + (x >> n))
}


// [-pi,pi[ -> [-2^(31),2^(31)-1[

fn main() {
    let sca = (1 << 30) as f64 / PI;
    let mut tan_phi : f64 = 1.0;
    let mut iphis = [0;32];
    println!("{:2} {:10} {:10} {:18}","i","phi","iphi","tan(phi)");
    for i in 0..32 {
	let phi = tan_phi.atan();
	let iphi = (phi * sca + 0.5).floor() as i64;
	println!("{:2} {:10.8} {:10} {:18.16}",i,phi,iphi,tan_phi);
	iphis[i] = iphi;
	tan_phi /= 2.0;
    }
    let th : f64 = 0.46364761;
    let mut ith = (th * sca + 0.5).floor() as i64;
    let th2 = ith as f64 / sca;
    println!("th={} -> {} -> {}",th,ith,th2);
    let mut xy = (1 << 30,0);
    println!("{:2} {:10} {:10} {:10} {:10} {}",
	     "i","ith","iphis[i]","x","y","th");
    let mut xth = 0;
    loop {
	if ith.abs() == 0 {
	    break;
	}

	for i in 0..32 {
	    let (xf,yf) = (xy.0 as f64,xy.1 as f64);
	    let thf = yf.atan2(xf);
	    let ithe = (thf * sca + 0.5).floor() as i64;
	    println!("CURRENT: {:+12}/{:+12} or ({:+12},{:+12}), THETA {:+16.14}, ERROR: {:+16.14}",
		     ith,ithe,xy.0,xy.1,thf,thf-th);

	    loop {
		let ith_cand = ith - iphis[i];
		if ith_cand.abs() >= ith.abs() {
		    break;
		}
		println!("IMPROVED P {} to {} ({})",ith,ith_cand,
			 (ith_cand as f64/ith as f64).abs());
		xy = rotatep(xy,i);
		ith = ith_cand;
		xth += iphis[i];

		let (xf,yf) = (xy.0 as f64,xy.1 as f64);
		let thf = yf.atan2(xf);
		let xthact = (thf * sca + 0.5).floor() as i64;
		println!("ACTUAL: {}, EXPECTED: {}",xthact,xth);
	    }


	    loop {
		let ith_cand = ith + iphis[i];
		if ith_cand.abs() >= ith.abs() {
		    break;
		}
		println!("IMPROVED M {} to {} ({})",ith,ith_cand,
			 (ith_cand as f64/ith as f64).abs());
		xy = rotatem(xy,i);
		ith = ith_cand;
		xth -= iphis[i];

		let (xf,yf) = (xy.0 as f64,xy.1 as f64);
		let thf = yf.atan2(xf);
		let xthact = (thf * sca + 0.5).floor() as i64;
		println!("ACTUAL: {}, EXPECTED: {}",xthact,xth);
	    }

	}
    }
    let (xf,yf) = (xy.0 as f64,xy.1 as f64);
    let thf = yf.atan2(xf);
    println!("{:10} {:10} {:10} {}",ith,xy.0,xy.1,thf);
}
