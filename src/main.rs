use std::fs::File;
use std::io::{BufRead,BufReader};
use std::path::Path;
use std::error::Error;

pub struct Message {
    pub func:u8,
    pub addr:u32,
    pub nibbles:usize,
    pub count:usize,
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
	if us.len() != 5 {
	    return err(&format!("Invalid number {} of columns",us.len()));
	}
	let func : u8 = us[0].parse()?;
	let addr : u32 = us[1].parse()?;
	let nibbles : usize = us[2].parse()?;
	let count : usize = us[3].parse()?;
	let data = unhex(us[4])?;
	Ok(Self{
	    func,
	    addr,
	    nibbles,
	    count,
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

fn main()->Result<(),Box<dyn Error>> {
    let msgs = Message::load("/home/berke/data/pocsag/messages.txt")?;
    let m = msgs.len();
    println!("Number of messages: {}",m);
    Ok(())
}
