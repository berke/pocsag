use std::fs::File;
use std::io::{Read,BufReader,Write,BufWriter};
use std::path::Path;
use std::error::Error;
use clap::{Arg,App};
use dft::{Operation,Plan,c32};
use num_traits::identities::Zero;

fn err<T>(u:&str)->Result<T,Box<dyn Error>> {
    Err(Box::new(std::io::Error::new(std::io::ErrorKind::Other,u)))
}

struct ChunkIterator {
    buf:BufReader<File>,
    x:Vec<u8>,
}

impl ChunkIterator {
    pub fn new<P:AsRef<Path>>(path:P,m:usize)->Result<Self,Box<dyn Error>> {
	let fd = File::open(path)?;
	let buf = BufReader::new(fd);
	let mut x = Vec::with_capacity(m);
	x.resize(m,0);
	Ok(Self{ buf,x })
    }

    pub fn next(&mut self)->Result<bool,Box<dyn Error>> {
	match self.buf.read_exact(&mut self.x) {
	    Err(e) => {
		if e.kind() == std::io::ErrorKind::UnexpectedEof {
		    return Ok(false);
		} else {
		    return Err(Box::new(e))
		}
	    },
	    _ => ()
	}
	Ok(true)
    }
}

trait Source {
    type Item;
    fn read(&mut self)->Self::Item;
}

trait Sink {
    type Item;
    fn write(&mut self,x:&Self::Item);
    fn write_many(&mut self,xs:&[Self::Item]) {
	for x in xs.iter() {
	    self.write(x);
	}
    }
}

struct FractionalDecimator<S> {
    sink:S,
    p:usize,
    q:usize,
    e:usize
}

impl <S> FractionalDecimator<S>
where S:Sink {
    fn new(sink:S,p:usize,q:usize)->Self {
	Self{ sink,p,q,e:0 }
    }
}

impl<S> Sink for FractionalDecimator<S>
where S:Sink {
    type Item = S::Item;
    fn write(&mut self,x:&Self::Item) {
	self.e += self.p;
	if self.e >= self.q {
	    self.e -= self.q;
	    self.sink.write(x);
	}
    }
}

struct Decimator<S> {
    sink:S,
    m:usize,
    i:usize
}

impl<S> Decimator<S>
where S:Sink {
    fn new(sink:S,m:usize)->Self {
	Self{ sink,m,i:0 }
    }
}

impl<S> Sink for Decimator<S>
where S:Sink {
    type Item = S::Item;
    fn write(&mut self,x:&Self::Item) {
	self.i += 1;
	if self.i == self.m {
	    self.i = 0;
	    self.sink.write(x);
	}
    }
}

struct FileSink {
    buf:BufWriter<File>
}

impl FileSink {
    pub fn new<P:AsRef<Path>>(path:P)->Result<Self,Box<dyn Error>> {
	let fd = File::create(path)?;
	let buf = BufWriter::new(fd);
	Ok(Self{ buf })
    }
}

impl Sink for FileSink {
    type Item = i16;

    fn write(&mut self,x:&i16) {
	let xb = x.to_le_bytes();
	self.buf.write(&xb).expect("Write error");
    }
}

struct FMDemod<S:Sink> {
    sink:S,
    prev:c32
}

impl<S:Sink> FMDemod<S> {
    pub fn new(sink:S)->Self {
	Self{ sink,prev:c32::zero() }
    }
}

impl<S> Sink for FMDemod<S>
where S:Sink<Item=f32> {
    type Item = c32;

    // Op /\ pq
    // (ax+by)/\(cx+dy) = adz-bcz
    fn write(&mut self,x:&c32) {
	let op = *x;
	let pq = op - self.prev;
	let y = op.re*pq.im - op.im*pq.re;
	self.prev = op;
	self.sink.write(&y);
    }
}

struct F32ToI16Le<S:Sink> {
    sink:S,
    gain:f32
}

impl<S> F32ToI16Le<S>
where S:Sink<Item=i16> {
    pub fn new(sink:S,gain:f32)->Self {
	Self{ sink,gain }
    }
}

impl<S> Sink for F32ToI16Le<S>
where S:Sink<Item=i16> {
    type Item = f32;

    fn write(&mut self,x:&f32) {
	let y = (self.gain * x).max(-32768.0).min(32767.0).floor() as i16;
	self.sink.write(&y);
    }
}

// 466.025e6 466.050e6 466.075e6 466.175e6 466.20625e6 466.23125e6

fn main()->Result<(),Box<dyn Error>> {
    let args = App::new("receiver")
	.arg(Arg::with_name("input").short("i").value_name("PATH").help("IQ file to analyze").required(true))
	.arg(Arg::with_name("output").short("o").value_name("PATH").help("Output path").required(true).multiple(true))
	.arg(Arg::with_name("gain").short("g").value_name("FACTOR").help("Gain").default_value("1.0").required(true))
	.arg(Arg::with_name("f_cap").short("0").value_name("Hz").help("Capture frequency").required(true))
	.arg(Arg::with_name("f_sam").short("S").value_name("Hz").help("Sample rate").required(true))
	.arg(Arg::with_name("f_chan").short("c").value_name("Hz").help("Channel center frequencies").required(true).multiple(true))
	.arg(Arg::with_name("bw").short("w").value_name("Hz").help("Bandwidth").default_value("27e3").required(true).multiple(true))
	.get_matches();

    let in_fn = args.value_of("input").unwrap();
    let f_cap : f64 = args.value_of("f_cap").unwrap().parse().expect("Invalid capture frequency");
    let f_sam : f64 = args.value_of("f_sam").unwrap().parse().expect("Invalid sample frequency");
    let gain : f32 = args.value_of("gain").unwrap().parse().expect("Invalid gain");
    let bw : f64 = args.value_of("bw").unwrap().parse().expect("Invalid bandwidth");
    let out_fns : Vec<&str> = args.values_of("output").unwrap().collect();
    let f_chans : Vec<f64> = args
	.values_of("f_chan").unwrap()
	.map(|x| x.parse().expect("Invalid channel frequency"))
	.collect();

    let n = 8192;
    println!("FFT block size: {}",n);

    let deviation = 9e3;
    println!("FSK deviation: {} Hz",deviation);

    let delta_f = f_sam/n as f64;
    println!("FFT channel spacing: {} Hz",delta_f);

    let shifts : Vec<isize> = f_chans.iter()
	.map(|f_chan| {
	    let shift = (f_chan - f_cap) / delta_f;
	    if shift < 0.0 {
		panic!("Channel frequency {} is below capture frequency {}",
		       f_chan,f_cap);
	    }
	    if shift.fract() > 1e-3 {
		panic!("Channel frequency {} has offset {} which is not a multiple of {}",
		       f_chan,f_chan - f_cap,delta_f);
	    }
	    shift as isize
	})
	.collect();

    let n_chan = shifts.len();

    let fq = |j| {
	if j <= n/2 {
	    j as f64 * delta_f
	} else {
	    (n - j) as f64 * delta_f
	}
    };

    let p = 512;
    let p2 = p/2;
    let p4 = p/4;

    let f_out : f64 = 22015.0;
    // let decimate = 4;
    let mut chan_out = Vec::new();
    let mut remainders = Vec::new();
    for c in 0..n_chan {
	println!("Channel {:2}:",c);
	let path = out_fns[c];
	println!("  Output path: {}",path);
	println!("  Gain: {}",gain);

	//let sink = RealSink::new(&format!("{}-{:03}.raw",out_fn,c),gain,decimate)?;
	//let sink = RealSink::new(out_fn,gain,decimate)?;

	let file = FileSink::new(path)?;
	let conv = F32ToI16Le::new(file,gain);
	let decim = FractionalDecimator::new(conv,f_out.floor() as usize,(f_sam.floor() as usize*p)/n);
	let demod = FMDemod::new(decim);
	chan_out.push(demod);

	let mut r = Vec::with_capacity(n);
	r.resize(p,c32::zero()); // Array1::zeros(n);
	remainders.push(r);

	let sh = shifts[c];
	println!("  Shift: {}",sh);

	let mut cnt = 0;
	for j in 0..n {
	    if fq(j) <= bw {
		cnt += 1;
	    }
	}
	println!("  FFT channels used: {}",cnt);
	// 	let k = (j as isize + sh).rem_euclid(n as isize) as usize;
	// 	println!("    {:4} {:4} {} {}",j,k,fq(j),fq(k));
	//     }
	// }
    }
    
    let mut chunks = ChunkIterator::new(in_fn,n)?;
    let plan = Plan::new(Operation::Forward,n);
    let iplan = Plan::new(Operation::Inverse,p);
    let mut x = Vec::with_capacity(n);
    x.resize(n,c32::zero());
    let mut xf = Vec::with_capacity(p);
    xf.resize(p,c32::zero());

    let n4 = n/4;
    let n2 = n/2;

    let nbw = (bw / delta_f).ceil() as usize;

    while chunks.next()? {
	for j in 0..n4 {
	    x[j] = c32::zero();
	}
	for j in 0..n2 {
	    x[n4 + j] = c32::new(chunks.x[2*j] as f32 - 128.0,chunks.x[2*j+1] as f32 - 128.0);
	}
	for j in 0..n4 {
	    x[n4 + n2 + j] = c32::zero();
	}
	dft::transform(&mut x,&plan);

	// Mapping
	// ---------------------
	// 0..p/2       0..p/2
	// p/2..p       n-p/2..n              p/2 => n-p/2 = j-p+n

	let p2n = |j| if j < p/2 { j } else { j + n - p };

	for c in 0..n_chan {
	    let sh = shifts[c];

	    for jp in 0..p {
		let jn = p2n(jp);
		if jp < nbw || p-nbw < jp {
		    let kn = (jn as isize + sh).rem_euclid(n as isize) as usize;
		    xf[jp] = x[kn];
		} else {
		    xf[jp] = c32::zero();
		}
	    }

	    dft::transform(&mut xf,&iplan);

	    let rem = &mut remainders[c];
	    for j in 0..p4 {
		rem[p4 + j] += xf[j];
	    }
	    chan_out[c].write_many(&rem[0..p2]);

	    for j in 0..p4 {
		rem[j] = xf[p4 + j] + rem[p4 + p2 + j];
	    }
	    for j in 0..p4 { // XXX
		rem[p4 + j] = xf[p2 + j];
	    }
	}
    }

    Ok(())
}
