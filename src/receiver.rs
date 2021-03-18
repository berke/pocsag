mod math;

use std::fs::File;
use std::io::{Read,BufRead,BufReader,Write,BufWriter};
use std::path::Path;
use std::error::Error;
use std::collections::BTreeMap;
use chrono::{Utc,TimeZone,NaiveDateTime,DateTime};
use log::{trace,info,warn,error};
use clap::{Arg,App};
use dft::{Operation,Plan,c32};
use num_complex::Complex;
use ndarray::{s,Array1,ArrayView1,Array2};
use num_traits::identities::Zero;
use rand::prelude::*;
use math::*;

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
	    Err(e @ std::io::Error{ .. }) => {
		if e.kind() == std::io::ErrorKind::UnexpectedEof {
		    return Ok(false);
		} else {
		    return Err(Box::new(e))
		}
	    },
	    Err(e) => return Err(Box::new(e)),
	    _ => ()
	}
	Ok(true)
    }
}

struct RealSink {
    buf:BufWriter<File>,
    gain:f32,
    decimate:usize,
    index:usize,
    accu:f32,
    prev:f32
}

impl RealSink {
    pub fn new<P:AsRef<Path>>(path:P,gain:f32,decimate:usize)->Result<Self,Box<dyn Error>> {
	let fd = File::create(path)?;
	let buf = BufWriter::new(fd);
	Ok(Self{ buf,gain,decimate,index:0,prev:0.0,accu:0.0 })
    }

    pub fn write(&mut self,xs:&[c32])->Result<(),Box<dyn Error>> {
	let m = xs.len();
	let pi = std::f32::consts::PI;
	for i in 0..m {
	    let x = xs[i].arg();
	    let y = (x - self.prev).rem_euclid(pi) - pi/2.0;
	    self.accu += y;
	    self.prev = x;
	    if (i + 1 + self.index) % self.decimate == 0 {
		let y = (self.gain * self.accu).max(-32768.0).min(32767.0) as i16;
		let yb = y.to_le_bytes();
		self.buf.write(&yb)?;
		self.accu = 0.0;
	    }
	}
	self.index = (self.index + m).rem_euclid(self.decimate);
	Ok(())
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
    index:usize,
    prev:f32
}

impl<S:Sink> FMDemod<S> {
    pub fn new(sink:S)->Self {
	Self{ sink,index:0,prev:0.0 }
    }
}

impl<S> Sink for FMDemod<S>
where S:Sink<Item=f32> {
    type Item = c32;

    fn write(&mut self,x:&c32) {
	let pi = std::f32::consts::PI;
	let a = x.arg();
	let y = (a - self.prev).rem_euclid(pi) - pi/2.0;
	self.prev = a;
	self.sink.write(&a);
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
    simple_logger::SimpleLogger::new().init()?;
    let _ = hdf5::silence_errors();

    let args = App::new("receiver")
	.arg(Arg::with_name("input").short("i").value_name("PATH").help("IQ file to analyze").required(true))
	.arg(Arg::with_name("output").short("o").value_name("PATH").help("Base for output paths").required(true))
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
    let f_chans : Vec<f64> = args
	.values_of("f_chan").unwrap()
	.map(|x| x.parse().expect("Invalid channel frequency"))
	.collect();
    let out_fn = args.value_of("output").unwrap();

    let n = 8192;
    info!("FFT block size: {}",n);

    let deviation = 9e3;
    info!("FSK deviation: {} Hz",deviation);

    let delta_f = f_sam/n as f64;
    info!("FFT channel spacing: {} Hz",delta_f);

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

    let decimate = 128;
    let mut chan_out = Vec::new();
    let mut remainders = Vec::new();
    for c in 0..n_chan {
	info!("Channel {:2}:",c);
	let path = format!("{}-{:03}.raw",out_fn,c);
	info!("  Output path: {}",path);
	info!("  Gain: {}",gain);

	//let sink = RealSink::new(&format!("{}-{:03}.raw",out_fn,c),gain,decimate)?;
	//let sink = RealSink::new(out_fn,gain,decimate)?;

	let file = FileSink::new(out_fn)?;
	let conv = F32ToI16Le::new(file,gain);
	let decim = Decimator::new(conv,decimate);
	let demod = FMDemod::new(decim);
	chan_out.push(demod);

	let r = Array1::zeros(n);
	remainders.push(r);

	let sh = shifts[c];
	info!("  Shift: {}",sh);

	info!("  FFT channels:");
	for j in 0..n {
	    if fq(j) <= bw {
		let k = (j as isize + sh).rem_euclid(n as isize) as usize;
		info!("    {:4} {:4} {} {}",j,k,fq(j),fq(k));
	    }
	}
    }
    
    let mut chunks = ChunkIterator::new(in_fn,n)?;
    let plan = Plan::new(Operation::Forward,n);
    let iplan = Plan::new(Operation::Inverse,n);
    let mut x = Array1::zeros(n);
    let mut xf = Array1::zeros(n);

    let n4 = n/4;
    let n2 = n/2;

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
	let xs = x.as_slice_mut().unwrap();
	dft::transform(xs,&plan);

	for c in 0..n_chan {
	    let sh = shifts[c];
	    for j in 0..n {
		if fq(j) <= bw {
		    let k = (j as isize + sh).rem_euclid(n as isize) as usize;
		    xf[j] = xs[k];
		} else {
		    xf[j] = c32::zero();
		}
	    }
	    let xfs = xf.as_slice_mut().unwrap();
	    dft::transform(xfs,&iplan);

	    let rem = remainders[c].as_slice_mut().unwrap();
	    for j in 0..n4 {
		rem[n4 + j] += xfs[j];
	    }
	    chan_out[c].write_many(&rem[0..n2]);

	    for j in 0..n4 {
		rem[j] = xfs[n4 + j] + rem[n4 + n2 + j];
	    }
	    for j in 0..n4 { // XXX
		rem[n4 + j] = xfs[n2 + j];
	    }
	}
    }

    Ok(())
}
