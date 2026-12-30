// Constants in types that take `&mut` of something; `[x; _]`; `{N}`.
mod g1 {
    #[derive(Debug)] struct C<'a, T: 'a, const N: usize> { v: &'a [T] }
    trait Tr<T> { fn cc<const N: usize>(&self) -> C<'_, T, {N}>; fn dd<const N: usize>(&self) -> C<'_, T, N>; fn ee<const N: usize>(&self) -> [T; {N}]; }
    impl<T: Copy + Default> Tr<T> for [T] {
        fn cc<const N: usize>(&self) -> C<'_, T, {N}> { C { v: &self[..self.len() - self.len() % N] } }
        fn dd<const N: usize>(&self) -> C<'_, T, N> { C { v: &self[..self.len() - self.len() % N] } }
        fn ee<const N: usize>(&self) -> [T; {N}] { [T::default(); {N}] }
    }
    struct D<const N: usize>; impl<const N: usize> D<{N}> { fn n(&self) -> usize { N } }
    impl<'a, T, const N: usize> Iterator for C<'a, T, {N}> { type Item = &'a [T]; fn next(&mut self) -> Option<&'a [T]> { if self.v.len() < N { None } else { let (a, b) = self.v.split_at(N); self.v = b; Some(a) } } }
    fn mk<const N: usize>() -> D<{N}> { D }
    pub fn main() {
        for x in [1i32, 2, 3, 4].dd::<2>() { println!("{:?}", x); }
        for x in [1i32, 2, 3, 4].cc::<2>() { println!("{:?}", x); }
        println!("{:?}", [1i32, 2, 3, 4].ee::<2>());
        println!("{:?}", mk::<3>().n()); println!("{:?}", D::<{2 + 2}>.n());
        let slice = &[1i32, 2, 3, 4, 5]; println!("{}", slice.cc::<3>().count());
        let slice = &[1i32, 2, 3, 4, 5]; for a in slice.cc::<3>() { println!("{:?}", a); }
    }
}

mod g2 {
    fn foo() -> [u8; 3] { let x: [u8; _] = [0; _]; x }
    fn n<const N: usize>() -> usize { N }
    #[derive(Debug, PartialEq)] struct S<const N: usize>([u8; N]);
    pub fn main() {
        println!("{:?}", foo());
        println!("{:?}", [0; _] == foo());
        let v: [i32; 4] = [7; _]; println!("{:?}", v);
        let s: S<2> = S([1; _]); println!("{:?}", s);
        let s: S<_> = S([1; 3]); println!("{:?}", s);
        let s: [[u8; _]; 2] = [[1; 3]; _]; println!("{:?}", s);
        fn f(x: [u8; 5]) -> usize { x.len() } println!("{}", f([0; _]));
        let v: [String; 2] = [const { String::new() }; _]; println!("{:?}", v);
    }
}

mod g4 {
    struct E<const N: usize>; impl<const N: usize> E<N> { fn n(&self) -> usize { N } }
    struct P { a: usize, b: [usize; 3], c: Option<usize> }
    impl P { const fn up(&mut self, by: usize) -> usize { self.a += by; self.b[1] = self.a; self.a } const fn get(&self) -> usize { self.a + self.b[1] } const fn aa(&mut self) -> &mut usize { &mut self.a } }
    const fn bump(x: &mut usize) { *x += 1; }
    const fn swp(a: &mut usize, b: &mut usize) { let t = *a; *a = *b; *b = t; }
    const fn fill(v: &mut [usize; 4]) { let mut i = 0; while i < v.len() { v[i] = i * i; i += 1; } }
    const fn sum(v: &[usize]) -> usize { let mut i = 0; let mut s = 0; while i < v.len() { s += v[i]; i += 1; } s }
    const fn new() -> P { P { a: 1, b: [0; 3], c: Some(4) } }
    const fn fib(n: usize) -> usize { if n < 2 { n } else { fib(n - 1) + fib(n - 2) } }
    const fn deep(n: usize) -> usize { if n == 0 { 0 } else { 1 + deep(n - 1) } }
    enum Boo { X = Boo::Y as isize * 2, Y = 9, Z }
    pub fn main() {
        println!("{}", E::<{ let mut x = 0; let r = &mut x; *r += 5; { let y = &x; *y } }>.n());
        println!("{}", E::<{ let mut x = 4; bump(&mut x); bump(&mut x); x }>.n());
        println!("{}", E::<{ let mut x = 4; let mut y = 9; swp(&mut x, &mut y); x * 10 + y }>.n());
        println!("{}", E::<{ let mut v = [0; 4]; fill(&mut v); sum(&v) }>.n());
        println!("{}", E::<{ let mut p = new(); let k = p.up(3); bump(&mut p.a); bump(&mut p.b[2]); p.get() * 100 + k * 10 + p.b[2] }>.n());
        println!("{}", E::<{ let mut p = new(); if let Some(x) = &mut p.c { *x += 3; } match &p.c { Some(x) => *x, None => 0 } }>.n());
        println!("{}", E::<{ let mut p = new(); let P { a, b, .. } = &mut p; *a = 7; b[0] = 6; p.a * 10 + p.b[0] }>.n());
        println!("{}", E::<{ let mut a = 1; let mut b = 2; let mut r = &mut a; *r = 5; r = &mut b; *r = 6; a * 10 + b }>.n());
        println!("{}", E::<{ let mut a = 1; let old = std::mem::replace(&mut a, 8); let mut b = 3; std::mem::swap(&mut a, &mut b); a * 100 + b * 10 + old }>.n());
        println!("{}", E::<{ let mut p = new(); let r = &mut p; r.up(2); let q = &mut *r; q.up(1); q.a }>.n());
        println!("{}", E::<{ fib(12) }>.n());
        println!("{}", E::<{ deep(100) }>.n());
        println!("{}", E::<{ Boo::X as usize + Boo::Z as usize }>.n());
        println!("{}", E::<{ let mut p = new(); *p.aa() = 9; p.a }>.n());
        println!("{}", E::<{ let mut t = (1, 2); let (a, b) = &mut t; *a = 5; *b += *a; t.0 * 10 + t.1 }>.n());
    }
}

mod h1 {
    const C0: usize = 1;
    const C1: usize = C0 + 1;
    const C2: usize = C1 + 1;
    const C3: usize = C2 + 1;
    const C4: usize = C3 + 1;
    const C5: usize = C4 + 1;
    const C6: usize = C5 + 1;
    const C7: usize = C6 + 1;
    const C8: usize = C7 + 1;
    const C9: usize = C8 + 1;
    const C10: usize = C9 + 1;
    const C11: usize = C10 + 1;
    const C12: usize = C11 + 1;
    const C13: usize = C12 + 1;
    const C14: usize = C13 + 1;
    const C15: usize = C14 + 1;
    const C16: usize = C15 + 1;
    const C17: usize = C16 + 1;
    const C18: usize = C17 + 1;
    const C19: usize = C18 + 1;
    const C20: usize = C19 + 1;
    const C21: usize = C20 + 1;
    const C22: usize = C21 + 1;
    const C23: usize = C22 + 1;
    const C24: usize = C23 + 1;
    const C25: usize = C24 + 1;
    const C26: usize = C25 + 1;
    const C27: usize = C26 + 1;
    const C28: usize = C27 + 1;
    const C29: usize = C28 + 1;
    const C30: usize = C29 + 1;
    const C31: usize = C30 + 1;
    const C32: usize = C31 + 1;
    const C33: usize = C32 + 1;
    const C34: usize = C33 + 1;
    const C35: usize = C34 + 1;
    const C36: usize = C35 + 1;
    const C37: usize = C36 + 1;
    const C38: usize = C37 + 1;
    const C39: usize = C38 + 1;
    const C40: usize = C39 + 1;
    const C41: usize = C40 + 1;
    const C42: usize = C41 + 1;
    const C43: usize = C42 + 1;
    const C44: usize = C43 + 1;
    const C45: usize = C44 + 1;
    const C46: usize = C45 + 1;
    const C47: usize = C46 + 1;
    const C48: usize = C47 + 1;
    const C49: usize = C48 + 1;
    const C50: usize = C49 + 1;
    const C51: usize = C50 + 1;
    const C52: usize = C51 + 1;
    const C53: usize = C52 + 1;
    const C54: usize = C53 + 1;
    const C55: usize = C54 + 1;
    const C56: usize = C55 + 1;
    const C57: usize = C56 + 1;
    const C58: usize = C57 + 1;
    const C59: usize = C58 + 1;
    const C60: usize = C59 + 1;
    const C61: usize = C60 + 1;
    const C62: usize = C61 + 1;
    const C63: usize = C62 + 1;
    const C64: usize = C63 + 1;
    const C65: usize = C64 + 1;
    const C66: usize = C65 + 1;
    const C67: usize = C66 + 1;
    const C68: usize = C67 + 1;
    const C69: usize = C68 + 1;
    const C70: usize = C69 + 1;
    const C71: usize = C70 + 1;
    const C72: usize = C71 + 1;
    const C73: usize = C72 + 1;
    const C74: usize = C73 + 1;
    const C75: usize = C74 + 1;
    const C76: usize = C75 + 1;
    const C77: usize = C76 + 1;
    const C78: usize = C77 + 1;
    const C79: usize = C78 + 1;
    const C80: usize = C79 + 1;
    const C81: usize = C80 + 1;
    const C82: usize = C81 + 1;
    const C83: usize = C82 + 1;
    const C84: usize = C83 + 1;
    const C85: usize = C84 + 1;
    const C86: usize = C85 + 1;
    const C87: usize = C86 + 1;
    const C88: usize = C87 + 1;
    const C89: usize = C88 + 1;
    const C90: usize = C89 + 1;
    const C91: usize = C90 + 1;
    const C92: usize = C91 + 1;
    const C93: usize = C92 + 1;
    const C94: usize = C93 + 1;
    const C95: usize = C94 + 1;
    const C96: usize = C95 + 1;
    const C97: usize = C96 + 1;
    const C98: usize = C97 + 1;
    const C99: usize = C98 + 1;
    const C100: usize = C99 + 1;
    const C101: usize = C100 + 1;
    const C102: usize = C101 + 1;
    const C103: usize = C102 + 1;
    const C104: usize = C103 + 1;
    const C105: usize = C104 + 1;
    const C106: usize = C105 + 1;
    const C107: usize = C106 + 1;
    const C108: usize = C107 + 1;
    const C109: usize = C108 + 1;
    const C110: usize = C109 + 1;
    const C111: usize = C110 + 1;
    const C112: usize = C111 + 1;
    const C113: usize = C112 + 1;
    const C114: usize = C113 + 1;
    const C115: usize = C114 + 1;
    const C116: usize = C115 + 1;
    const C117: usize = C116 + 1;
    const C118: usize = C117 + 1;
    const C119: usize = C118 + 1;
    const C120: usize = C119 + 1;
    const C121: usize = C120 + 1;
    const C122: usize = C121 + 1;
    const C123: usize = C122 + 1;
    const C124: usize = C123 + 1;
    const C125: usize = C124 + 1;
    const C126: usize = C125 + 1;
    const C127: usize = C126 + 1;
    const C128: usize = C127 + 1;
    const C129: usize = C128 + 1;
    const C130: usize = C129 + 1;
    const C131: usize = C130 + 1;
    const C132: usize = C131 + 1;
    const C133: usize = C132 + 1;
    const C134: usize = C133 + 1;
    const C135: usize = C134 + 1;
    const C136: usize = C135 + 1;
    const C137: usize = C136 + 1;
    const C138: usize = C137 + 1;
    const C139: usize = C138 + 1;
    const C140: usize = C139 + 1;
    const C141: usize = C140 + 1;
    const C142: usize = C141 + 1;
    const C143: usize = C142 + 1;
    const C144: usize = C143 + 1;
    const C145: usize = C144 + 1;
    const C146: usize = C145 + 1;
    const C147: usize = C146 + 1;
    const C148: usize = C147 + 1;
    const C149: usize = C148 + 1;
    const C150: usize = C149 + 1;
    const C151: usize = C150 + 1;
    const C152: usize = C151 + 1;
    const C153: usize = C152 + 1;
    const C154: usize = C153 + 1;
    const C155: usize = C154 + 1;
    const C156: usize = C155 + 1;
    const C157: usize = C156 + 1;
    const C158: usize = C157 + 1;
    const C159: usize = C158 + 1;
    const C160: usize = C159 + 1;
    const C161: usize = C160 + 1;
    const C162: usize = C161 + 1;
    const C163: usize = C162 + 1;
    const C164: usize = C163 + 1;
    const C165: usize = C164 + 1;
    const C166: usize = C165 + 1;
    const C167: usize = C166 + 1;
    const C168: usize = C167 + 1;
    const C169: usize = C168 + 1;
    const C170: usize = C169 + 1;
    const C171: usize = C170 + 1;
    const C172: usize = C171 + 1;
    const C173: usize = C172 + 1;
    const C174: usize = C173 + 1;
    const C175: usize = C174 + 1;
    const C176: usize = C175 + 1;
    const C177: usize = C176 + 1;
    const C178: usize = C177 + 1;
    const C179: usize = C178 + 1;
    const C180: usize = C179 + 1;
    const C181: usize = C180 + 1;
    const C182: usize = C181 + 1;
    const C183: usize = C182 + 1;
    const C184: usize = C183 + 1;
    const C185: usize = C184 + 1;
    const C186: usize = C185 + 1;
    const C187: usize = C186 + 1;
    const C188: usize = C187 + 1;
    const C189: usize = C188 + 1;
    const C190: usize = C189 + 1;
    const C191: usize = C190 + 1;
    const C192: usize = C191 + 1;
    const C193: usize = C192 + 1;
    const C194: usize = C193 + 1;
    const C195: usize = C194 + 1;
    const C196: usize = C195 + 1;
    const C197: usize = C196 + 1;
    const C198: usize = C197 + 1;
    const C199: usize = C198 + 1;
    const C200: usize = C199 + 1;
    const C201: usize = C200 + 1;
    const C202: usize = C201 + 1;
    const C203: usize = C202 + 1;
    const C204: usize = C203 + 1;
    const C205: usize = C204 + 1;
    const C206: usize = C205 + 1;
    const C207: usize = C206 + 1;
    const C208: usize = C207 + 1;
    const C209: usize = C208 + 1;
    const C210: usize = C209 + 1;
    const C211: usize = C210 + 1;
    const C212: usize = C211 + 1;
    const C213: usize = C212 + 1;
    const C214: usize = C213 + 1;
    const C215: usize = C214 + 1;
    const C216: usize = C215 + 1;
    const C217: usize = C216 + 1;
    const C218: usize = C217 + 1;
    const C219: usize = C218 + 1;
    const C220: usize = C219 + 1;
    const C221: usize = C220 + 1;
    const C222: usize = C221 + 1;
    const C223: usize = C222 + 1;
    const C224: usize = C223 + 1;
    const C225: usize = C224 + 1;
    const C226: usize = C225 + 1;
    const C227: usize = C226 + 1;
    const C228: usize = C227 + 1;
    const C229: usize = C228 + 1;
    const C230: usize = C229 + 1;
    const C231: usize = C230 + 1;
    const C232: usize = C231 + 1;
    const C233: usize = C232 + 1;
    const C234: usize = C233 + 1;
    const C235: usize = C234 + 1;
    const C236: usize = C235 + 1;
    const C237: usize = C236 + 1;
    const C238: usize = C237 + 1;
    const C239: usize = C238 + 1;
    const C240: usize = C239 + 1;
    const C241: usize = C240 + 1;
    const C242: usize = C241 + 1;
    const C243: usize = C242 + 1;
    const C244: usize = C243 + 1;
    const C245: usize = C244 + 1;
    const C246: usize = C245 + 1;
    const C247: usize = C246 + 1;
    const C248: usize = C247 + 1;
    const C249: usize = C248 + 1;
    const C250: usize = C249 + 1;
    const C251: usize = C250 + 1;
    const C252: usize = C251 + 1;
    const C253: usize = C252 + 1;
    const C254: usize = C253 + 1;
    const C255: usize = C254 + 1;
    const C256: usize = C255 + 1;
    const C257: usize = C256 + 1;
    const C258: usize = C257 + 1;
    const C259: usize = C258 + 1;
    const C260: usize = C259 + 1;
    const C261: usize = C260 + 1;
    const C262: usize = C261 + 1;
    const C263: usize = C262 + 1;
    const C264: usize = C263 + 1;
    const C265: usize = C264 + 1;
    const C266: usize = C265 + 1;
    const C267: usize = C266 + 1;
    const C268: usize = C267 + 1;
    const C269: usize = C268 + 1;
    const C270: usize = C269 + 1;
    const C271: usize = C270 + 1;
    const C272: usize = C271 + 1;
    const C273: usize = C272 + 1;
    const C274: usize = C273 + 1;
    const C275: usize = C274 + 1;
    const C276: usize = C275 + 1;
    const C277: usize = C276 + 1;
    const C278: usize = C277 + 1;
    const C279: usize = C278 + 1;
    const C280: usize = C279 + 1;
    const C281: usize = C280 + 1;
    const C282: usize = C281 + 1;
    const C283: usize = C282 + 1;
    const C284: usize = C283 + 1;
    const C285: usize = C284 + 1;
    const C286: usize = C285 + 1;
    const C287: usize = C286 + 1;
    const C288: usize = C287 + 1;
    const C289: usize = C288 + 1;
    const C290: usize = C289 + 1;
    const C291: usize = C290 + 1;
    const C292: usize = C291 + 1;
    const C293: usize = C292 + 1;
    const C294: usize = C293 + 1;
    const C295: usize = C294 + 1;
    const C296: usize = C295 + 1;
    const C297: usize = C296 + 1;
    const C298: usize = C297 + 1;
    const C299: usize = C298 + 1;
    const C300: usize = C299 + 1;
    const C301: usize = C300 + 1;
    const C302: usize = C301 + 1;
    const C303: usize = C302 + 1;
    const C304: usize = C303 + 1;
    const C305: usize = C304 + 1;
    const C306: usize = C305 + 1;
    const C307: usize = C306 + 1;
    const C308: usize = C307 + 1;
    const C309: usize = C308 + 1;
    const C310: usize = C309 + 1;
    const C311: usize = C310 + 1;
    const C312: usize = C311 + 1;
    const C313: usize = C312 + 1;
    const C314: usize = C313 + 1;
    const C315: usize = C314 + 1;
    const C316: usize = C315 + 1;
    const C317: usize = C316 + 1;
    const C318: usize = C317 + 1;
    const C319: usize = C318 + 1;
    const C320: usize = C319 + 1;
    const C321: usize = C320 + 1;
    const C322: usize = C321 + 1;
    const C323: usize = C322 + 1;
    const C324: usize = C323 + 1;
    const C325: usize = C324 + 1;
    const C326: usize = C325 + 1;
    const C327: usize = C326 + 1;
    const C328: usize = C327 + 1;
    const C329: usize = C328 + 1;
    const C330: usize = C329 + 1;
    const C331: usize = C330 + 1;
    const C332: usize = C331 + 1;
    const C333: usize = C332 + 1;
    const C334: usize = C333 + 1;
    const C335: usize = C334 + 1;
    const C336: usize = C335 + 1;
    const C337: usize = C336 + 1;
    const C338: usize = C337 + 1;
    const C339: usize = C338 + 1;
    const C340: usize = C339 + 1;
    const C341: usize = C340 + 1;
    const C342: usize = C341 + 1;
    const C343: usize = C342 + 1;
    const C344: usize = C343 + 1;
    const C345: usize = C344 + 1;
    const C346: usize = C345 + 1;
    const C347: usize = C346 + 1;
    const C348: usize = C347 + 1;
    const C349: usize = C348 + 1;
    const C350: usize = C349 + 1;
    const C351: usize = C350 + 1;
    const C352: usize = C351 + 1;
    const C353: usize = C352 + 1;
    const C354: usize = C353 + 1;
    const C355: usize = C354 + 1;
    const C356: usize = C355 + 1;
    const C357: usize = C356 + 1;
    const C358: usize = C357 + 1;
    const C359: usize = C358 + 1;
    const C360: usize = C359 + 1;
    const C361: usize = C360 + 1;
    const C362: usize = C361 + 1;
    const C363: usize = C362 + 1;
    const C364: usize = C363 + 1;
    const C365: usize = C364 + 1;
    const C366: usize = C365 + 1;
    const C367: usize = C366 + 1;
    const C368: usize = C367 + 1;
    const C369: usize = C368 + 1;
    const C370: usize = C369 + 1;
    const C371: usize = C370 + 1;
    const C372: usize = C371 + 1;
    const C373: usize = C372 + 1;
    const C374: usize = C373 + 1;
    const C375: usize = C374 + 1;
    const C376: usize = C375 + 1;
    const C377: usize = C376 + 1;
    const C378: usize = C377 + 1;
    const C379: usize = C378 + 1;
    const C380: usize = C379 + 1;
    const C381: usize = C380 + 1;
    const C382: usize = C381 + 1;
    const C383: usize = C382 + 1;
    const C384: usize = C383 + 1;
    const C385: usize = C384 + 1;
    const C386: usize = C385 + 1;
    const C387: usize = C386 + 1;
    const C388: usize = C387 + 1;
    const C389: usize = C388 + 1;
    pub fn main() { println!("{}", [0u8; C389].len()); println!("{}", C389); }
}

fn main() {
    g1::main();
    g2::main();
    g4::main();
    h1::main();
}
