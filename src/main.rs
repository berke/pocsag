use std::fs::File;
use std::io::{BufRead,BufReader};
use std::path::Path;
use std::error::Error;
use std::collections::BTreeMap;
use chrono::{Utc,TimeZone,NaiveDateTime,DateTime};

#[derive(Debug)]
pub struct Message {
    pub func:u8,
    pub addr:u32,
    pub time:f64,
    pub nibbles:usize,
    pub data:Vec<u8>
}

fn err<T>(u:&str)->Result<T,Box<dyn Error>> {
    Err(Box::new(std::io::Error::new(std::io::ErrorKind::Other,u)))
}

fn unhex(u:&str)->Result<Vec<u8>,Box<dyn Error>> {
    let u : Vec<Option<u32>> = u.chars().map(|c| c.to_digit(16)).collect();
    let m = u.len();
    if m & 1 != 0 {
	return err("Odd length for unhex");
    }
    let n = m / 2;
    let mut v = Vec::with_capacity(m);
    v.resize(n,0);
    for j in 0..n {
	if let (Some(x0),Some(x1)) = (u[2*j],u[2*j+1]) {
	    v[j] = ((x0 as u8) << 4) | x1 as u8;
	} else {
	    return err("Invalid hexadecimal digit");
	}
    }
    Ok(v)
}

impl Message {
    pub fn parse_from(u:&str)->Result<Self,Box<dyn Error>> {
	let us : Vec<&str> = u.split('\t').collect();
	let c = us.len();
	if c != 4 && c != 5 {
	    return err(&format!("Invalid number {} of columns",us.len()));
	}
	let func : u8 = us[0].parse()?;
	let addr : u32 = us[1].parse()?;
	let time : f64 = us[2].parse()?;
	let nibbles : usize = us[3].parse()?;
	let data =
	    if c == 4 {
		vec![]
	    } else {
		unhex(us[4])?
	    };
	Ok(Self{
	    func,
	    addr,
	    time,
	    nibbles,
	    data
	})
    }

    pub fn load<P:AsRef<Path>>(path:P)->Result<Vec<Self>,Box<dyn Error>> {
	let fd = File::open(path)?;
	let mut file = BufReader::new(fd);
	let mut u0 = String::new();
	let mut ms = Vec::new();
	for row in 0.. {
	    u0.clear();
	    let m = file.read_line(&mut u0)?;
	    if m == 0 {
		break;
	    }
	    let u = u0.trim();
	    if row == 0 {
		println!("Header: {}",u);
		continue;
	    }
	    match Message::parse_from(u) {
		Ok(msg) => ms.push(msg),
		Err(e) => println!("Line {}: {}",row,e)
	    }
	}
	Ok(ms)
    }
}

pub struct Histogram {
    counts:Vec<usize>
}

impl Histogram {
    pub fn new(m:usize)->Self {
	let mut counts = Vec::with_capacity(m);
	counts.resize(m,0);
	Self{ counts }
    }
    pub fn add(&mut self,x:usize) {
	self.counts[x] += 1;
    }

    pub fn print256(&self) {
	let hc = &self.counts;

	print!("  ");
	for h in 0..15 {
	    print!("       .{:X}",h);
	}
	println!("");
	
	for h in 0..15 {
	    print!("{:X}.",h);
	    for l in 0..15 {
		let b = (h << 4) | l;
		print!(" {:8}",hc[b]);
	    }
	    println!("");
	}
    }

    pub fn print(&self) {
	let hc = &self.counts;
	for i in 0..hc.len() {
	    if hc[i] != 0 {
		println!(" {:8} {:8}",i,hc[i]);
	    }
	}
    }
}

pub struct SparseHistogram {
    counts:BTreeMap<usize,usize>
}

impl SparseHistogram {
    pub fn new()->Self {
	let counts = BTreeMap::new();
	Self{ counts }
    }

    pub fn add(&mut self,x:usize) {
	if let Some(c) = self.counts.get_mut(&x) {
	    *c += 1;
	} else {
	    self.counts.insert(x,1);
	}
    }

    pub fn print(&self) {
	for (k,c) in self.counts.iter() {
	    println!(" {:8} {:8}",k,c);
	}
    }
}


fn main()->Result<(),Box<dyn Error>> {
    let msgs : Vec<Message> = Message::load("/home/berke/data/sql-pocsag/poc.dat")?;

    let filt = |msg:&Message|->bool {
	msg.addr == 25176 && msg.nibbles * 4 == 620
	//msg.addr == 528389 //&& msg.nibbles == 155
	// msg.data.len() >= 5 &&
	//     msg.data[0] == 0xea &&
	//     msg.data[1] == 0x27 &&
	//     msg.data[2] == 0x0e &&
	//     msg.data[3] == 0xa2
	    // msg.data[1] == 0x48 &&
	    // msg.data[2] == 0x43 &&
	    // msg.data[3] == 0x2b &&
	    // msg.data[4] == 0x64
    };
    
    let msgs : Vec<&Message> = msgs.iter().filter(|msg| filt(msg)).collect();
    let m = msgs.len();
    println!("Number of messages: {}",m);

    // Histograms

    let max_nibbles = msgs.iter().fold(0,|q,msg| q.max(msg.nibbles));
    println!("Longest message: {} nibbles",max_nibbles);

    let mut addr_hist = SparseHistogram::new();

    println!("Messages:");
    println!("---------");
    let mut size_hist = Histogram::new(max_nibbles + 1);
    let mut hist = Histogram::new(256);
    let mut hist_m2 = vec![Histogram::new(256),Histogram::new(256)];
    let mut hist_pos = Vec::new();
    hist_pos.resize_with(8,|| Histogram::new(256));
    for msg in msgs.iter() {
	// println!("Message: {:?}",msg);
	let mut i = 0;
	size_hist.add(msg.nibbles);
	addr_hist.add(msg.addr as usize);

	let pop = msg.data.iter().fold(0,|n,b| n + b.count_ones());
	let ts = Utc.timestamp(msg.time.floor() as i64,
				(msg.time.fract() * 1e9 + 0.5).floor() as u32);
	print!("{:14} {:07} {:1} {:04} {:04} ",
	       ts.format("%Y-%m-%d %H:%M:%S"),
	       msg.addr,msg.func,pop,4*msg.nibbles);
	for &b in msg.data.iter() {
	    let mut x = b;
	    for j in 0..8 {
		print!("{}",
		       if x & 0x80 != 0 {
			   "#"
		       } else {
			   " "
		       });
		x = x.rotate_left(1);
	    }
	    let b = b as usize;
	    hist.add(b);
	    hist_m2[i % 2].add(b);
	    if i < hist_pos.len() {
		hist_pos[i].add(b);
	    }
	    i += 1;
	}
	println!("");
    }
    println!("");

    println!("Address histogram");
    println!("-----------------");
    addr_hist.print();
    println!("");

    println!("Size histogram (nibbles)");
    println!("------------------------");
    size_hist.print();
    println!("");

    println!("Byte histogram");
    println!("--------------");
    hist.print256();
    println!("");

    println!("Byte histogram (0 mod 2)");
    println!("------------------------");
    hist_m2[0].print256();
    println!("");

    println!("Byte histogram (1 mod 2)");
    println!("------------------------");
    hist_m2[1].print256();
    println!("");

    for j in 0..hist_pos.len() {
	println!("Byte histogram (position {:3})",j);
	println!("---------------------------");
	hist_pos[j].print256();
	println!("");
    }

    Ok(())
}
