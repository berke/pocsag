use std::fs::File;
use std::io::{Read,BufReader,Write,BufWriter};
use std::path::Path;
use std::error::Error;
use clap::{Arg,App};
use dft::{Operation,Plan,c32};
use num_traits::identities::Zero;

trait Source<T> {
    fn read(&mut self)->T;
}

trait Sink<T> {
    fn write(&mut self,x:&T);
    fn write_many(&mut self,xs:&[T]) {
	for x in xs.iter() {
	    self.write(x);
	}
    }
}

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

// trait CallMe<T> {
//     fn call(&mut self,x:T);
// }

// struct RefHolder<'a,T,U> where for<'b> U:CallMe<&'b [T]> {
//     ptr:&'a T,
//     cb:U
// }

// impl<'a,T,U> CallMe<T> for RefHolder<'a,T,U> where for<'b> U:CallMe<&'b [T]>,T:Copy {
//     fn call(&mut self,x:T) {
// 	let xa = [*self.ptr];
// 	self.cb.call(&xa);
// 	println!("Done");
//     }
// }

// trait Sink2<T> {
//     fn write(&mut self,x:&T);
// }

// struct Chunkifier<S,T>
// where for<'b> S:Sink2<&'b [T]> {
//     sink:S,
//     m:usize,
//     xs:Vec<T>
// }

// impl<S,T> Chunkifier<S,T>
// where for<'b> S:Sink2<&'b [T]> {
//     pub fn new(sink:S,m:usize)->Self {
// 	let xs = Vec::with_capacity(m);
// 	Self{ sink,xs,m }
//     }
// }

// impl<S,T> Sink2<T> for Chunkifier<S,T>
// where for<'b> S:Sink2<&'b [T]>,T:Copy {
//     fn write(&mut self,x:&T) {
// 	self.xs.push(*x);
// 	if self.xs.len() == self.m {
// 	    self.sink.write(&&self.xs[0..self.m]);
// 	    self.xs.clear();
// 	}
//     }
// }

struct FractionalDecimator<S> {
    sink:S,
    p:usize,
    q:usize,
    e:usize
}

impl <S> FractionalDecimator<S> {
    fn new(sink:S,p:usize,q:usize)->Self {
	Self{ sink,p,q,e:0 }
    }
}

impl<S,T> Sink<T> for FractionalDecimator<S>
where S:Sink<T> {
    fn write(&mut self,x:&T) {
	self.e += self.p;
	if self.e >= self.q {
	    self.e -= self.q;
	    self.sink.write(x);
	}
    }
}

struct Downsampler<S> {
    sink:S,
    m:usize,
    i:usize,
    z:c32
}

impl<S> Downsampler<S>
where S:Sink<c32> {
    fn new(sink:S,m:usize)->Self {
	Self{ sink,m,i:0,z:c32::zero() }
    }
}

impl<S> Sink<c32> for Downsampler<S>
where S:Sink<c32> {
    fn write(&mut self,x:&c32) {
	self.z = self.z + *x;
	self.i += 1;
	if self.i == self.m {
	    let y = self.z / c32::from(self.m as f32);
	    self.sink.write(&y);
	    self.i = 0;
	}
    }
}

struct Decimator<S> {
    sink:S,
    m:usize,
    i:usize
}

impl<S> Decimator<S> {
    fn new(sink:S,m:usize)->Self {
	Self{ sink,m,i:0 }
    }
}

impl<S,T> Sink<T> for Decimator<S>
where S:Sink<T> {
    fn write(&mut self,x:&T) {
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

impl Sink<i16> for FileSink {
    fn write(&mut self,x:&i16) {
	let xb = x.to_le_bytes();
	self.buf.write(&xb).expect("Write error");
    }
}

struct FMDemod1<S> {
    sink:S,
    prev:f32
}

impl<S> FMDemod1<S> where S:Sink<f32> {
    pub fn new(sink:S)->Self {
	Self{ sink,prev:0.0 }
    }
}

impl<S> Sink<c32> for FMDemod1<S>
where S:Sink<f32> {
    fn write(&mut self,x:&c32) {
	let pi = std::f32::consts::PI;
	let a = x.arg();
	let y = (self.prev - a).rem_euclid(pi) - pi/2.0;
	self.prev = a;
	self.sink.write(&y);
    }
}

struct FMDemod<S> {
    sink:S,
    prev:c32
}

impl<S> FMDemod<S> where S:Sink<f32> {
    pub fn new(sink:S)->Self {
	Self{ sink,prev:c32::zero() }
    }
}

impl<S> Sink<c32> for FMDemod<S>
where S:Sink<f32> {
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

struct F32ToI16Le<S> {
    sink:S,
    gain:f32
}

impl<S> F32ToI16Le<S>
where S:Sink<i16> {
    pub fn new(sink:S,gain:f32)->Self {
	Self{ sink,gain }
    }
}

impl<S> Sink<f32> for F32ToI16Le<S>
where S:Sink<i16> {
    fn write(&mut self,x:&f32) {
	let y = (self.gain * x).max(-32768.0).min(32767.0).floor() as i16;
	self.sink.write(&y);
    }
}

struct FFTChannel<S> {
    shift:isize,
    remainder:Vec<c32>,
    sink:S
}

struct FFTChannelizer<S> {
    plan:Plan<f32>,
    iplan:Plan<f32>,
    x:Vec<c32>,
    xf:Vec<c32>,
    channels:Vec<FFTChannel<S>>,
    n:usize,
    p:usize,
    delta_f:f64,
    bw:f64
}

impl<S> FFTChannelizer<S> {
    pub fn new(f_sam:f64,f_cap:f64,chans:Vec<(f64,S)>,bw:f64,
	       n:usize,
	       p:usize)->Self {
	let plan = Plan::new(Operation::Forward,n);
	let iplan = Plan::new(Operation::Inverse,p);
	let mut x = Vec::with_capacity(n);
	x.resize(n,c32::zero());
	let mut xf = Vec::with_capacity(p);
	xf.resize(p,c32::zero());

	let delta_f = f_sam/n as f64;

	let channels : Vec<FFTChannel<S>> = chans
	    .into_iter()
	    .map(|(f_chan,sink)| {
		let shift = (f_chan - f_cap) / delta_f;
		if shift < 0.0 {
		    panic!("Channel frequency {} is below capture frequency {}",
			   f_chan,f_cap);
		}
		if shift.fract() > 1e-3 {
		    panic!("Channel frequency {} has offset {} which is not a multiple of {}",
			   f_chan,f_chan - f_cap,delta_f);
		}
		let shift = shift as isize;
		let mut remainder = Vec::with_capacity(n);
		remainder.resize(p,c32::zero());

		FFTChannel {
		    shift,
		    remainder,
		    sink
		}
	    })
	    .collect();

	Self{
	    plan,
	    iplan,
	    x,
	    xf,
	    channels,
	    n,
	    p,
	    delta_f,
	    bw
	}
    }
}

impl<S> Sink<&[u8]> for FFTChannelizer<S>
where S:Sink<c32> {
    fn write(&mut self,x:&&[u8]) {
	let &mut Self{ n,p,delta_f,bw,ref mut channels,.. } = self;

	// let fq = |j| {
	//     if j <= n/2 {
	// 	j as f64 * delta_f
	//     } else {
	// 	(n - j) as f64 * delta_f
	//     }
	// };

	let p2 = p/2;
	let p4 = p/4;
	let n4 = n/4;
	let n2 = n/2;
	let nbw = (bw / delta_f).ceil() as usize;

	let xp = &mut self.x;

	for j in 0..n4 {
	    xp[j] = c32::zero();
	}
	for j in 0..n2 {
	    xp[n4 + j] = c32::new(x[2*j] as f32 - 128.0,x[2*j+1] as f32 - 128.0);
	}
	for j in 0..n4 {
	    xp[n4 + n2 + j] = c32::zero();
	}
	dft::transform(xp,&self.plan);

    	// Mapping
    	// ---------------------
    	// 0..p/2       0..p/2
    	// p/2..p       n-p/2..n              p/2 => n-p/2 = j-p+n

    	let p2n = |j| if j < p/2 { j } else { j + n - p };

	let xf = &mut self.xf;
    	for &mut FFTChannel{ shift,ref mut remainder,ref mut sink } in channels.iter_mut() {
    	    for jp in 0..p {
    	    	let jn = p2n(jp);
    	    	if jp < nbw || p-nbw < jp {
    	    	    let kn = (jn as isize + shift).rem_euclid(n as isize) as usize;
    	    	    xf[jp] = xp[kn];
    	    	} else {
    	    	    xf[jp] = c32::zero();
    	    	}
    	    }

    	    dft::transform(xf,&self.iplan);

    	    for j in 0..p4 {
    	    	remainder[p4 + j] += xf[j];
    	    }
    	    sink.write_many(&remainder[0..p2]);

    	    for j in 0..p4 {
    	    	remainder[j] = xf[p4 + j] + remainder[p4 + p2 + j];
    	    }
    	    for j in 0..p4 { // XXX
    	    	remainder[p4 + j] = xf[p2 + j];
    	    }
    	}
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
	.arg(Arg::with_name("f_out").short("F").value_name("Hz").help("Output sample rate").required(true).default_value("22050"))
	.arg(Arg::with_name("n_fft").short("n").value_name("SAMPLES").help("FFT block size").required(true).default_value("8192"))
	.arg(Arg::with_name("p_ifft").short("p").value_name("SAMPLES").help("IFFT block size").required(true).default_value("512"))
	.arg(Arg::with_name("bw").short("w").value_name("Hz").help("Bandwidth").default_value("27e3").required(true).multiple(true))
	.get_matches();

    let in_fn = args.value_of("input").unwrap();
    let f_cap : f64 = args.value_of("f_cap").unwrap().parse().expect("Invalid capture frequency");
    let f_sam : f64 = args.value_of("f_sam").unwrap().parse().expect("Invalid sample rate");
    let f_out : f64 = args.value_of("f_out").unwrap().parse().expect("Invalid output sample rate");
    let gain : f32 = args.value_of("gain").unwrap().parse().expect("Invalid gain");
    let bw : f64 = args.value_of("bw").unwrap().parse().expect("Invalid bandwidth");
    let out_fns : Vec<&str> = args.values_of("output").unwrap().collect();
    let f_chans : Vec<f64> = args
	.values_of("f_chan").unwrap()
	.map(|x| x.parse().expect("Invalid channel frequency"))
	.collect();

    let n : usize = args.value_of("n_fft").unwrap().parse().expect("Invalid FFT block size");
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

    let p : usize = args.value_of("p_ifft").unwrap().parse().expect("Invalid IFFT block size");
    let p2 = p/2;
    let p4 = p/4;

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
	let demod = FMDemod1::new(decim);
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
