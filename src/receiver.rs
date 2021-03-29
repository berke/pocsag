mod fft_interface;

use std::fs::File;
use std::io::{Read,BufReader,Write,BufWriter};
use std::path::Path;
use std::error::Error;
use clap::{Arg,App};
use num_traits::identities::Zero;

use fft_interface::c32;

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

struct Chunkifier<S,T>
where for<'b> S:Sink<&'b [T]> {
    sink:S,
    m:usize,
    xs:Vec<T>
}

impl<S,T> Chunkifier<S,T>
where for<'b> S:Sink<&'b [T]> {
    pub fn new(m:usize,sink:S)->Self {
	let xs = Vec::with_capacity(m);
	Self{ sink,xs,m }
    }
}

impl<S,T> Sink<T> for Chunkifier<S,T>
where for<'b> S:Sink<&'b [T]>,T:Copy {
    fn write(&mut self,x:&T) {
	self.xs.push(*x);
	if self.xs.len() == self.m {
	    self.sink.write(&&self.xs[0..self.m]);
	    self.xs.clear();
	}
    }
}

struct Unchunkifier<S> {
    sink:S
}

impl<S> Unchunkifier<S> {
    pub fn new(sink:S)->Self {
	Self{ sink }
    }
}

impl<S,T> Sink<&[T]> for Unchunkifier<S>
where S:Sink<T>,T:Copy {
    fn write(&mut self,xs:&&[T]) {
	self.sink.write_many(*xs);
    }
}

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
    fn new(m:usize,sink:S)->Self {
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
	    self.z = c32::zero();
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
    plan:fft_interface::Plan,
    iplan:fft_interface::Plan,
    x:Vec<c32>,
    fx:Vec<c32>,
    xf:Vec<c32>,
    ixf:Vec<c32>,
    channels:Vec<FFTChannel<S>>,
    n:usize,
    p:usize,
    delta_f:f64,
    bw:f64
}

fn c32_zeros(n:usize)->Vec<c32> {
    let mut x = Vec::with_capacity(n);
    x.resize(n,c32::zero());
    x
}

impl<S> FFTChannelizer<S> {
    pub fn new(f_sam:f64,f_cap:f64,chans:Vec<(f64,S)>,bw:f64,
	       n:usize,
	       p:usize)->Self {
	let plan = fft_interface::make_plan(true,n);
	let iplan = fft_interface::make_plan(false,p);
	let x = c32_zeros(n);
	let fx = c32_zeros(n);
	let xf = c32_zeros(p);
	let ixf = c32_zeros(p);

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
		let remainder = c32_zeros(n);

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
	    fx,
	    xf,
	    ixf,
	    channels,
	    n,
	    p,
	    delta_f,
	    bw
	}
    }
}

// let fq = |j| {
//     if j <= n/2 {
// 	j as f64 * delta_f
//     } else {
// 	(n - j) as f64 * delta_f
//     }
// };

impl<S> Sink<&[c32]> for FFTChannelizer<S>
where S:Sink<c32> {
    fn write(&mut self,x:&&[c32]) {
	let &mut Self{ n,p,delta_f,bw,ref mut channels,.. } = self;

	let p2 = p/2;
	let p4 = p/4;
	let n4 = n/4;
	let n2 = n/2;
	let nbw = (bw / delta_f).ceil() as usize;

	let xp = &mut self.x;
	let fxp = &mut self.fx;

	for j in 0..n4 {
	    xp[j] = c32::zero();
	}
	for j in 0..n2 {
	    xp[n4 + j] = x[j];
	}
	for j in 0..n4 {
	    xp[n4 + n2 + j] = c32::zero();
	}
	fft_interface::transform(xp,fxp,&self.plan);

    	// Mapping
    	// ---------------------
    	// 0..p/2       0..p/2
    	// p/2..p       n-p/2..n              p/2 => n-p/2 = j-p+n

    	let p2n = |j| if j < p/2 { j } else { j + n - p };

	let xf = &mut self.xf;
	let ixf = &mut self.ixf;
    	for &mut FFTChannel{ shift,ref mut remainder,ref mut sink } in channels.iter_mut() {
    	    for jp in 0..p {
    	    	let jn = p2n(jp);
    	    	if jp < nbw || p-nbw < jp {
    	    	    let kn = (jn as isize + shift).rem_euclid(n as isize) as usize;
    	    	    xf[jp] = fxp[kn];
    	    	} else {
    	    	    xf[jp] = c32::zero();
    	    	}
    	    }

    	    fft_interface::transform(xf,ixf,&self.iplan);

    	    for j in 0..p4 {
    	    	remainder[p4 + j] += ixf[j];
    	    }
    	    sink.write_many(&remainder[0..p2]);

    	    for j in 0..p4 {
    	    	remainder[j] = ixf[p4 + j] + remainder[p4 + p2 + j];
    	    }
    	    for j in 0..p4 { // XXX
    	    	remainder[p4 + j] = ixf[p2 + j];
    	    }
    	}
    }
}

struct IQToComplex<S> {
    sink:S,
    x:Vec<c32>
}

impl<S> IQToComplex<S> {
    pub fn new(m:usize,sink:S)->Self {
	let mut x = Vec::with_capacity(m);
	x.resize(m,c32::zero());
	Self{ sink,x }
    }
}

impl<S> Sink<&[u8]> for IQToComplex<S>
where for<'a> S:Sink<&'a [c32]> {
    fn write(&mut self,u:&&[u8]) {
	let m = self.x.len();
	for i in 0..m {
	    self.x[i] = c32::new(u[2*i] as f32 - 128.0,u[2*i+1] as f32 - 128.0);
	}
	self.sink.write(&&self.x[0..]);
    }
}

// 0         1         2         3         4           5
// 466.025e6 466.050e6 466.075e6 466.175e6 466.20625e6 466.23125e6

fn main()->Result<(),Box<dyn Error>> {
    let args = App::new("receiver")
	.arg(Arg::with_name("input").short("i").value_name("PATH").help("IQ file to analyze").required(true))
	.arg(Arg::with_name("output").short("o").value_name("PATH").help("Output path").required(true).multiple(true))
	.arg(Arg::with_name("gain").short("g").value_name("FACTOR").help("Gain").default_value("1.0").required(true))
	.arg(Arg::with_name("downsampling").short("d").value_name("FACTOR").help("Downsampling factor").default_value("1").required(true))
	.arg(Arg::with_name("f_cap").short("0").value_name("Hz").help("Capture frequency").required(true))
	.arg(Arg::with_name("f_sam").short("S").value_name("Hz").help("Sample rate").required(true))
	.arg(Arg::with_name("f_chan").short("c").value_name("Hz").help("Channel center frequencies").required(true).multiple(true))
	.arg(Arg::with_name("f_out").short("F").value_name("Hz").help("Output sample rate").required(true).default_value("22050"))
	.arg(Arg::with_name("n_fft").short("n").value_name("SAMPLES").help("FFT block size").required(true).default_value("8192"))
	.arg(Arg::with_name("p_ifft").short("p").value_name("SAMPLES").help("IFFT block size").required(true).default_value("512"))
	.arg(Arg::with_name("bw").short("w").value_name("Hz").help("Bandwidth").default_value("27e3").required(true).multiple(true))
	.get_matches();

    fft_interface::init();

    let in_fn = args.value_of("input").unwrap();
    let f_cap : f64 = args.value_of("f_cap").unwrap().parse().expect("Invalid capture frequency");
    let f_sam0 : f64 = args.value_of("f_sam").unwrap().parse().expect("Invalid sample rate");
    let f_out : f64 = args.value_of("f_out").unwrap().parse().expect("Invalid output sample rate");
    let gain : f32 = args.value_of("gain").unwrap().parse().expect("Invalid gain");
    let bw : f64 = args.value_of("bw").unwrap().parse().expect("Invalid bandwidth");
    let d : usize = args.value_of("downsampling").unwrap().parse().expect("Invalid downsampling value");
    let out_fns : Vec<&str> = args.values_of("output").unwrap().collect();
    let f_chans : Vec<f64> = args
	.values_of("f_chan").unwrap()
	.map(|x| x.parse().expect("Invalid channel frequency"))
	.collect();

    let f_sam = f_sam0 / d as f64;

    let n : usize = args.value_of("n_fft").unwrap().parse().expect("Invalid FFT block size");
    println!("FFT block size: {}",n);

    let deviation = 9e3;
    println!("FSK deviation: {} Hz",deviation);

    let delta_f = f_sam/n as f64;
    println!("FFT channel spacing: {} Hz",delta_f);

    let n_chan = f_chans.len();

    let p : usize = args.value_of("p_ifft").unwrap().parse().expect("Invalid IFFT block size");

    let mut chan_out = Vec::new();
    for c in 0..n_chan {
	println!("Channel {:2}:",c);
	let path = out_fns[c];
	println!("  Output path: {}",path);
	println!("  Gain: {}",gain);

	let file = FileSink::new(path)?;
	let conv = F32ToI16Le::new(file,gain);
	let decim = FractionalDecimator::new(conv,f_out.floor() as usize,(f_sam.floor() as usize*p)/n);
	let demod = FMDemod::new(decim);
	chan_out.push((f_chans[c],demod));
    }

    let channelizer = FFTChannelizer::new(f_sam,f_cap,chan_out,bw,n,p);
    
    let chunk = Chunkifier::new(n/2,channelizer);

    let dsam = Downsampler::new(d,chunk);
    
    let uchunk = Unchunkifier::new(dsam);

    let mut iqtocplx = IQToComplex::new(n/2,uchunk);

    let mut chunks = ChunkIterator::new(in_fn,n)?;

    while chunks.next()? {
    	iqtocplx.write(&(&chunks.x[0..]));
    }

    Ok(())
}
