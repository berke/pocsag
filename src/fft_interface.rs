use num_complex::Complex;

#[allow(non_camel_case_types)]
pub type c32 = Complex<f32>;

#[cfg(target_arch="arm")]
mod implem {
    use super::c32;

    pub struct Plan {
	data:*const libc::c_void,
	forward:bool
    }

    #[link(name="NE10")]
    extern "C" {
	static mut ne10_fft_alloc_c2c_float32 : extern fn(nfft:i32)->*const libc::c_void;
	static mut ne10_fft_c2c_1d_float32 : extern fn(*mut c32,
						       *const c32,
						       *const libc::c_void,
						       i32);
	fn ne10_init()->i32;
    }

    pub fn init() {
	if unsafe { ne10_init() } != 0 {
	    panic!("Could not initialize NE10 library");
	}
    }

    pub fn make_plan(forward:bool,m:usize)->Plan {
	unsafe {
	    let data = ne10_fft_alloc_c2c_float32(m as i32);
	    Plan{ data,forward }
	}
    }

    pub fn transform(x:&[c32],fx:&mut [c32],plan:&Plan) {
	unsafe {
	    ne10_fft_c2c_1d_float32(fx.as_mut_ptr(),
				    x.as_ptr(),
				    plan.data,
				    if plan.forward { 0 } else { 1 });
	}
    }
}

#[cfg(not(target_arch="arm"))]
mod implem {
    use dft::Operation;
    use super::c32;

    pub type Plan = dft::Plan<f32>;

    pub fn init() {
    }

    pub fn make_plan(forward:bool,m:usize)->Plan {
	Plan::new(if forward { Operation::Forward } else { Operation::Inverse },m)
    }

    pub fn transform(x:&[c32],fx:&mut [c32],plan:&Plan) {
	fx.copy_from_slice(x);
	dft::transform(fx,plan);
    }
}

pub use self::implem::*;
