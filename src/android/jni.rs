// JNI 1.6 table offsets follow jni.h. Android arm64 and x86_64 hosts are
// little endian; jvalue slots are eight bytes, including for narrow scalars.
use core::ffi::CStr;
type P = usize;
type Name = &'static CStr;
#[derive(Copy, Clone)]
#[repr(transparent)]
pub(super) struct Env(pub P);
macro_rules! jni {
 ($e:expr,$index:expr,$ret:ty $(,$v:expr => $t:ty)*)=>{unsafe{
 let env=$e;
 let addr=*(*(env.0 as *const *const P)).add($index);
 let f:unsafe extern "system" fn(P,$($t),*)->$ret=core::mem::transmute(addr);
 f(env.0,$($v),*)
 }}
}
// Owned local references live only for the current invocation. Primitive
// values and borrowed native arguments carry no ownership.
pub(super) struct V(pub u64, Env);
pub(super) type R = Result<V, V>;
pub(super) fn bits(x: u64) -> V {
    V(x, Env(0))
}
pub(super) fn int(x: i32) -> V {
    bits(x as u64)
}
pub(super) fn float(x: f32) -> V {
    bits(x.to_bits() as u64)
}
pub(super) fn double(x: f64) -> V {
    bits(x.to_bits())
}
impl V {
    pub fn i(&self) -> i32 {
        self.0 as i32
    }
    pub fn l(&self) -> i64 {
        self.0 as i64
    }
    pub fn f(&self) -> f32 {
        f32::from_bits(self.0 as u32)
    }
    pub fn d(&self) -> f64 {
        f64::from_bits(self.0)
    }
    pub fn p(&self) -> P {
        self.0 as P
    }
    pub fn raw(mut self) -> u64 {
        self.1 = Env(0);
        self.0
    }
}
impl Clone for V {
    fn clone(&self) -> Self {
        if self.1 .0 == 0 || self.0 == 0 {
            bits(self.0)
        } else {
            V(jni!(self.1,25,P,self.p()=>P) as u64, self.1)
        }
    }
}
impl Drop for V {
    fn drop(&mut self) {
        if self.1 .0 != 0 && self.0 != 0 {
            jni!(self.1,23,(),self.p()=>P)
        }
    }
}
#[derive(Copy, Clone)]
#[allow(dead_code)]
pub(super) enum Kind {
    Object,
    Bool,
    Byte,
    Char,
    Short,
    Int,
    Long,
    Float,
    Double,
    Void,
}
use Kind::*;
#[derive(Copy, Clone)]
pub(super) enum Mode {
    Static,
    Virtual,
    Special,
}
use Mode::*;
macro_rules! read_value {
 ($env:expr,$k:expr,$index:expr,$stride:expr $(,$arg:expr=>$t:ty)*)=>{{
 let e=$env;
 let ix=$index+$stride*($k as usize);
 macro_rules! read {($ty:ty)=>{jni!(e,ix,$ty $(,$arg=>$t)*)}}
 match $k{
 Object=>V(read!(P) as u64,e),Bool=>int(read!(u8) as i32),Byte=>int(read!(i8) as i32),Char=>int(read!(u16) as i32),Short=>int(read!(i16) as i32),Int=>int(read!(i32)),Long=>bits(read!(i64) as u64),Float=>float(read!(f32)),Double=>double(read!(f64)),Void=>{read!(());bits(0)}
 }
 }}
}
impl Env {
    pub fn finish(self, r: R) -> u64 {
        match r {
            Ok(v) => v.raw(),
            Err(ex) => {
                jni!(self,13,i32,ex.p()=>P);
                0
            }
        }
    }
    fn check(self) -> Result<(), V> {
        if jni!(self, 228, u8) == 0 {
            return Ok(());
        }
        let ex = jni!(self, 15, P);
        jni!(self, 17, ());
        Err(V(ex as u64, self))
    }
    fn local(self, p: P) -> R {
        self.check()?;
        Ok(V(p as u64, self))
    }
    pub fn class(self, n: Name) -> R {
        self.local(jni!(self,6,P,n.as_ptr()=>*const core::ffi::c_char))
    }
    pub fn fail(self, n: Name) -> V {
        let c = match self.class(n) {
            Ok(c) => c,
            Err(x) => return x,
        };
        jni!(self,14,i32,c.p()=>P,c"Kabewe".as_ptr()=>*const core::ffi::c_char);
        self.check().err().unwrap_or(bits(0))
    }
    fn require(self, p: P) -> Result<(), V> {
        if p == 0 {
            Err(self.fail(c"java/lang/NullPointerException"))
        } else {
            Ok(())
        }
    }
    pub fn text(self, t: &[u16]) -> R {
        self.local(jni!(self,163,P,t.as_ptr()=>*const u16,t.len() as i32=>i32))
    }
    pub fn alloc(self, n: Name) -> R {
        let c = self.class(n)?;
        self.local(jni!(self,27,P,c.p()=>P))
    }
    pub fn same(self, a: P, b: P) -> bool {
        jni!(self,24,u8,a=>P,b=>P) != 0
    }
    pub fn instance(self, p: P, n: Name) -> Result<bool, V> {
        if p == 0 {
            return Ok(false);
        }
        let c = self.class(n)?;
        Ok(jni!(self,32,u8,p=>P,c.p()=>P) != 0)
    }
    pub fn cast(self, p: P, n: Name) -> Result<(), V> {
        if p != 0 && !self.instance(p, n)? {
            Err(self.fail(c"java/lang/ClassCastException"))
        } else {
            Ok(())
        }
    }
    pub fn monitor(self, p: P, enter: bool) -> Result<(), V> {
        self.require(p)?;
        jni!(self,if enter{217}else{218},i32,p=>P);
        self.check()
    }
    #[inline(never)]
    pub fn call(self, mode: Mode, owner: Name, name: Name, desc: Name, k: Kind, p: P, args: &[u64]) -> R {
        let c = self.class(owner)?;
        if !matches!(mode, Static) {
            self.require(p)?
        }
        let id = jni!(self,if matches!(mode,Static){113}else{33},P,c.p()=>P,name.as_ptr()=>*const core::ffi::c_char,desc.as_ptr()=>*const core::ffi::c_char);
        self.check()?;
        let a = args.as_ptr();
        let v = match mode {
            Virtual => read_value!(self,k,36,3,p=>P,id=>P,a=>*const u64),
            Special => read_value!(self,k,66,3,p=>P,c.p()=>P,id=>P,a=>*const u64),
            Static => read_value!(self,k,116,3,c.p()=>P,id=>P,a=>*const u64),
        };
        self.check()?;
        Ok(v)
    }
    #[inline(never)]
    pub fn field(self, stat: bool, owner: Name, name: Name, desc: Name, k: Kind, p: P, set: Option<u64>) -> R {
        let c = self.class(owner)?;
        let receiver = if stat {
            c.p()
        } else {
            self.require(p)?;
            p
        };
        let id = jni!(self,if stat{144}else{94},P,c.p()=>P,name.as_ptr()=>*const core::ffi::c_char,desc.as_ptr()=>*const core::ffi::c_char);
        self.check()?;
        let v = if let Some(x) = set {
            let i = if stat { 154 } else { 104 } + k as usize;
            macro_rules! put{($val:expr,$t:ty)=>{jni!(self,i,(),receiver=>P,id=>P,$val=>$t)}}
            match k {
                Object => put!(x as P, P),
                Bool => put!(x as u8, u8),
                Byte => put!(x as i8, i8),
                Char => put!(x as u16, u16),
                Short => put!(x as i16, i16),
                Int => put!(x as i32, i32),
                Long => put!(x as i64, i64),
                Float => put!(f32::from_bits(x as u32), f32),
                Double => put!(f64::from_bits(x), f64),
                Void => unreachable!(),
            }
            bits(0)
        } else {
            read_value!(self,k,(if stat{145}else{95}),1,receiver=>P,id=>P)
        };
        self.check()?;
        Ok(v)
    }
    pub fn length(self, p: P) -> R {
        self.require(p)?;
        Ok(int(jni!(self,171,i32,p=>P)))
    }
    pub fn array(self, k: Kind, n: i32, ty: Option<Name>) -> R {
        if n < 0 {
            return Err(self.fail(c"java/lang/NegativeArraySizeException"));
        }
        if let Some(name) = ty {
            let c = self.class(name)?;
            self.local(jni!(self,172,P,n=>i32,c.p()=>P,0=>P))
        } else {
            self.local(jni!(self,174+k as usize,P,n=>i32))
        }
    }
    pub fn at(self, k: Kind, p: P, i: i32, set: Option<u64>) -> R {
        if i < 0 || i >= self.length(p)?.i() {
            return Err(self.fail(c"java/lang/ArrayIndexOutOfBoundsException"));
        }
        if matches!(k, Object) {
            if let Some(v) = set {
                jni!(self,174,(),p=>P,i=>i32,v as P=>P);
                self.check()?;
                return Ok(bits(0));
            }
            return self.local(jni!(self,173,P,p=>P,i=>i32));
        }
        let mut x = set.unwrap_or(0);
        let ix = (if set.is_some() { 206 } else { 198 }) + k as usize;
        jni!(self,ix,(),p=>P,i=>i32,1=>i32,&mut x=>*mut u64);
        self.check()?;
        Ok(bits(x))
    }
}
impl Env {
    #[inline(never)]
    pub fn text16(self, s: &str) -> R {
        let mut buf = [0u16; 1024];
        let mut n = 0;
        for unit in s.encode_utf16() {
            buf[n] = unit;
            n += 1;
        }
        self.text(&buf[..n])
    }
}

impl Env {
    // ART intrinsifies String constructors. AllocObject + <init> leaves the
    // original string empty. Get the actual decoded object from Charset.
    pub fn decode_utf8(self, bytes: usize) -> R {
        let charset = self.field(true, c"java/nio/charset/StandardCharsets", c"UTF_8", c"Ljava/nio/charset/Charset;", Object, 0, None)?;
        let buf = self.call(Static, c"java/nio/ByteBuffer", c"wrap", c"([B)Ljava/nio/ByteBuffer;", Object, 0, &[bytes as u64])?;
        let chars = self.call(
            Virtual,
            c"java/nio/charset/Charset",
            c"decode",
            c"(Ljava/nio/ByteBuffer;)Ljava/nio/CharBuffer;",
            Object,
            charset.p(),
            &[buf.0],
        )?;
        self.call(Virtual, c"java/nio/CharBuffer", c"toString", c"()Ljava/lang/String;", Object, chars.p(), &[])
    }
}
