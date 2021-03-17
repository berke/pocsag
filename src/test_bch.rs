fn residue(mut x:u32,d:u32,m:usize)->u32 {
    let mut r = 0;
    let mut s = 1;
    while x != 0 {
	// println!("R x={:032b} r={:032b} s={:032b}",x,r,s);
	if x & 1 != 0 {
	    r ^= s;
	}
	x >>= 1;
	s <<= 1;
	if s & (1 << m) != 0 {
	    s ^= d;
	    s &= (1 << m) - 1;
	}
    }
    r
}

fn main() {
    let size = 20;
    let degree = 10;
    let poly_powers = [0,3,5,6,8,9];
    let mut poly : u32 = 0;
    for i in poly_powers.iter() {
	poly |= 1 << i;
    }
    println!("poly = {:032b}",poly);

    let residue_of = |w:u32|->u32 {
	let r0 = residue(w >> 1,poly,degree);
	let parity = (w.count_ones() ^ r0.count_ones()) & 1;
	(r0 << 1) | (1 ^ parity)
    };
    
    let mut residues = [0;20];
    for i in 0..size {
	let w = 1 << i;
	let wp = w << degree;
	let r0 = residue(wp,poly,degree);
	let r = (r0 << 1) | (1 ^ (r0.count_ones() & 1));
	residues[i] = r;
	println!("{:2} {:020b} {:011b}",i,w,r);
    }

    let m = 1 << size;
    let mut codewords = Vec::with_capacity(m);
    codewords.resize(m,0);
    for w in 0..m as u32 {
	let wp = w << degree;
	let r = residue(wp,poly,degree);
	let cw0 = wp ^ r;
	let cw = (cw0 << 1) | (1 ^ (cw0.count_ones() & 1));
	codewords[w as usize] = cw;
	let rs = residue_of(cw);
	if rs != 0 {
	    panic!("Expected zero, got {:010b}",rs);
	}
    }

    // let mut d_min = 32;
    // for i in 0..m {
    // 	if i & 0xff == 0 {
    // 	    println!("{}...",i);
    // 	}
    // 	for j in i+1..m {
    // 	    let d = (codewords[i] ^ codewords[j]).count_ones();
    // 	    if d < d_min {
    // 		d_min = d;
    // 		println!("d({},{})={}",i,j,d);
    // 	    }
    // 	}
    // }
    // println!("d_min = {}",d_min);

    if false {
	let mut d_min = 32;
	for i in 0..size {
	    for j in i+1..size {
		let d = (residues[i] ^ residues[j]).count_ones();
		if d < d_min {
		    d_min = d;
		    println!("d({},{})={}",i,j,d);
		}
	    }
	}
	println!("d_min = {}",d_min);
    }

    let uncorrectable = !0;
    let data_unaffected = !1;

    let n = 1 << (degree + 1);
    let mut decoder = Vec::with_capacity(n);
    decoder.resize(n,uncorrectable);

    for i in 0..size {
	decoder[residues[i] as usize] = 1 << (i + degree + 1);
    }
    for i1 in 0..size {
	for i2 in i1 + 1..size {
	    let r = (residues[i1] ^ residues[i2]) as usize;
	    if decoder[r] != !0 {
		panic!("Conflict: {} {}",i1,i2);
	    }
	    decoder[r] = (1 << i1) ^ (1 << i2);
	}
    }
    for i in 0..degree + 1 {
	decoder[1 << i] = data_unaffected;
    }

    #[derive(Debug)]
    enum CorrectionResult {
	NoError(u32),
	Corrected(u32,usize),
	Uncorrectable
    }

    let correct = |w| {
	let r = residue_of(w);
	// println!("w={:032b}",w);
	print!("r={:011b} ",r);
	if r == 0 {
	    return CorrectionResult::NoError(w >> degree);
	}
	let y = decoder[r as usize];
	if y == uncorrectable {
	    return CorrectionResult::Uncorrectable
	}
	if y == data_unaffected {
	    return CorrectionResult::Corrected(w >> degree,0);
	}
	CorrectionResult::Corrected(
	    (w ^ y) >> degree,
	    y.count_ones() as usize)
    };

    let w1 = codewords[123456];
    let c1 = correct(w1);
    println!("{:032b} -> {:?}",w1,c1);

    for i in 0..32 {
	let w2 = w1 ^ (1<<i);
	let c2 = correct(w2);
	println!("{:2} : {:032b} -> {:?}",i,w2,c2);
    }
}
