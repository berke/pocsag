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
	let cw = (cw0 << 1) | (cw0.count_ones() & 1);
	codewords[w as usize] = cw;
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
