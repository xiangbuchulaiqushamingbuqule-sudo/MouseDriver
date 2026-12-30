use super::*;
use regex::RegexBuilder;
#[cfg(windows)]
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(
        algorithm: *mut std::ffi::c_void,
        buffer: *mut u8,
        len: u32,
        flags: u32,
    ) -> i32;
}
fn random(bytes: &mut [u8]) -> R<()> {
    #[cfg(windows)]
    {
        // BCRYPT_USE_SYSTEM_PREFERRED_RNG. The buffer is writable for exactly len bytes.
        if unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                2,
            )
        } == 0
        {
            return Ok(());
        }
    }
    #[cfg(not(windows))]
    {
        use std::io::Read;
        if std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(bytes))
            .is_ok()
        {
            return Ok(());
        }
    }
    Err(S("System random generator unavailable"))
}
impl Ctx {
    pub(super) fn global(&self, name: &'static str) -> V {
        match name {
            "document" | "module" => U,
            _ => Built(name),
        }
    }
    pub(super) fn static_property(&self, owner: &str, key: &str) -> V {
        match (owner, key) {
            ("Number", "NaN") => D(f64::NAN),
            ("Number", "MAX_SAFE_INTEGER") => D(9007199254740991.),
            ("Number", "POSITIVE_INFINITY") => D(f64::INFINITY),
            ("Number", "EPSILON") => D(f64::EPSILON),
            ("navigator", "hid") => Built("hid"),
            ("navigator", "userAgent") => S("Windows"),
            ("globalThis", "navigator") => Built("navigator"),
            ("window" | "globalThis", "setTimeout") => Built("setTimeout"),
            ("window" | "globalThis", "clearTimeout") => Built("clearTimeout"),
            ("hid", "getDevices") => Built("getDevices"),
            ("hid", "requestDevice") => Built("requestDevice"),
            ("Number", "isInteger") => Built("isInteger"),
            ("Number", "isFinite") => Built("isFinite"),
            ("Number", "parseInt") => Built("parseInt"),
            ("Array", "isArray") => Built("isArray"),
            _ => U,
        }
    }
    pub(super) fn error(&self, msg: impl Into<String>) -> V {
        let v = self.obj(&[(S("message"), self.text(msg)), (S("name"), S("Error"))]);
        self.edit(v, |n| n.class = Built("Error"));
        v
    }
    pub(super) fn builtin(&self, name: &'static str, a: &[V]) -> R {
        let x = arg(a, 0);
        let y = arg(a, 1);
        Ok(match name {
            "Date" => {
                // The RapidSync LCD expects one coherent snapshot in the host's local time.
                #[cfg(windows)]
                {
                    #[link(name = "kernel32")]
                    extern "system" {
                        fn GetLocalTime(time: *mut [u16; 8]);
                    }
                    let mut fields = [0; 8];
                    // SYSTEMTIME consists of eight contiguous WORDs.
                    unsafe { GetLocalTime(&mut fields) }
                    self.alloc(Kind::LocalTime(fields))
                }
                #[cfg(not(windows))]
                return Err(S("Local LCD clock sync is Windows-only"));
            }
            "Number" => D(if a.is_empty() { 0. } else { self.num(x) }),
            "String" => {
                if a.is_empty() {
                    S("")
                } else {
                    self.text(self.string(x))
                }
            }
            "Boolean" => B(self.truth(x)),
            "isNaN" => B(self.num(x).is_nan()),
            "isInteger" => B(matches!(x,D(n) if n.fract()==0.)),
            "isFinite" => B(matches!(x,D(n) if n.is_finite())),
            "isArray" => B(self.is_a(x, Built("Array"))),
            "parseInt" => {
                let s = self.string(x);
                let s = s.trim_start();
                let minus = s.starts_with('-');
                let mut s = s.trim_start_matches(['+', '-']);
                let mut radix = self.int(y) as u32;
                let hex = s.starts_with("0x") || s.starts_with("0X");
                if radix == 0 {
                    radix = if hex { 16 } else { 10 }
                }
                if hex && radix == 16 {
                    s = &s[2..]
                }
                if !(2..=36).contains(&radix) {
                    return Ok(D(f64::NAN));
                }
                let part: String = s.chars().take_while(|c| c.is_digit(radix)).collect();
                D(u64::from_str_radix(&part, radix).map_or(f64::NAN, |n| {
                    if minus {
                        -(n as f64)
                    } else {
                        n as f64
                    }
                }))
            }
            "Uint8Array" => self.buffer_view(View::Unsigned, a)?,
            "Int8Array" => self.buffer_view(View::Signed, a)?,
            "DataView" => self.buffer_view(View::Data, a)?,
            "ArrayBuffer" | "Array" => {
                if name == "Array" && (a.len() != 1 || !matches!(x, D(_))) {
                    return Ok(self.list(a));
                }
                let n = self.num(x) as usize;
                if n > MAX_ITEMS {
                    return Err(S("Array too large"));
                }
                if name == "Array" {
                    self.alloc(Kind::List(vec![U; n]))
                } else {
                    self.alloc(Kind::Buffer(vec![0; n]))
                }
            }
            "Map" | "Set" | "WeakSet" | "WeakMap" => {
                let set = name.ends_with("Set");
                let v = self.alloc(if set {
                    Kind::Set(vec![])
                } else {
                    Kind::Map(vec![])
                });
                if !x.nil() {
                    for item in self.items(x)? {
                        if set {
                            self.dict_method(v, "add", &[item])?;
                        } else {
                            self.dict_method(
                                v,
                                "set",
                                &[self.get(item, D(0.))?, self.get(item, D(1.))?],
                            )?;
                        }
                    }
                }
                v
            }
            "Error" | "TypeError" | "RangeError" | "AggregateError" => {
                let v = self.obj(&[
                    (S("name"), S(name)),
                    (S("message"), if name == "AggregateError" { y } else { x }),
                ]);
                self.edit(v, |n| n.class = Built(name));
                v
            }
            "Promise" => self.promise(x)?,
            "setTimeout" | "setInterval" | "clearInterval" | "clearTimeout" => {
                self.timer(name, a)?
            }
            "getDevices" => self.ready(Ok(self.list(&self.devices.borrow()))),
            "requestDevice" => self.ready(Err(self.error("No interactive device selection"))),
            "TextDecoder" | "TextEncoder" => Built(name),
            "Event" => self.obj(&[(S("type"), x)]),
            "AbortController" => {
                let sig = self.alloc(Kind::Signal);
                self.set(sig, S("aborted"), B(false))?;
                let controller = self.alloc(Kind::Controller);
                self.set(controller, S("signal"), sig)?;
                controller
            }
            "structuredClone" => self.clone_data(x, 0)?,
            _ => return Err(self.fault(format!("Unknown constructor {name}"))),
        })
    }
    fn clone_data(&self, x: V, depth: usize) -> R {
        if depth > 24 {
            return Err(S("Object depth"));
        }
        if !matches!(x, Id(_)) || self.is_text(x) {
            return Ok(x);
        }
        if let Some(span) = self.span(x) {
            return Ok(self.byte_view(self.bytes(x)?, span.view));
        }
        if self.is_a(x, Built("Array")) {
            return Ok(self.list(
                &self
                    .items(x)?
                    .into_iter()
                    .map(|e| self.clone_data(e, depth + 1))
                    .collect::<R<Vec<_>>>()?,
            ));
        }
        let v = self.obj(&[]);
        for (k, val) in self.pairs(x) {
            self.set(v, self.text(k), self.clone_data(val, depth + 1)?)?;
        }
        Ok(v)
    }
    fn static_method(&self, owner: &'static str, key: &str, a: &[V]) -> R {
        let x = arg(a, 0);
        let y = arg(a, 1);
        if let Built(name) = self.static_property(owner, key) {
            return self.builtin(name, a);
        }
        Ok(match (owner, key) {
            ("hid", "addEventListener" | "removeEventListener") => {
                return self.listener(Built("hid"), key, a)
            }
            ("Object", "freeze") => x,
            ("Object", "hasOwn") => B(self.own(x, &self.string(y))),
            ("Object", "assign") => {
                for &v in a.iter().skip(1) {
                    self.copy(x, v)?;
                }
                x
            }
            ("Object", "entries" | "keys" | "values") => self.list(
                &self
                    .pairs(x)
                    .into_iter()
                    .map(|(k, v)| match key {
                        "entries" => self.list(&[self.text(k), v]),
                        "keys" => self.text(k),
                        _ => v,
                    })
                    .collect::<Vec<_>>(),
            ),
            ("Object", "fromEntries") => {
                let obj = self.obj(&[]);
                for pair in self.items(x)? {
                    self.set(obj, self.get(pair, D(0.))?, self.get(pair, D(1.))?)?;
                }
                obj
            }
            ("JSON", "stringify") => self.text(self.export(x, 24).to_string()),
            ("JSON", "parse") => self.literal(&self.string(x))?,
            ("Uint8Array", "of") => self.byte_view(
                a.iter().map(|v| self.int(*v) as u8).collect(),
                View::Unsigned,
            ),
            ("Uint8Array" | "Array", "from") => {
                let mut items = self.items(x)?;
                if !y.undef() {
                    for (i, v) in items.iter_mut().enumerate() {
                        *v = self.call(y, arg(a, 2), &[*v, D(i as f64)])?
                    }
                }
                if owner == "Uint8Array" {
                    self.byte_view(
                        items.iter().map(|v| self.int(*v) as u8).collect(),
                        View::Unsigned,
                    )
                } else {
                    self.list(&items)
                }
            }
            ("String", "fromCharCode") => self.text(String::from_utf16_lossy(
                &a.iter().map(|v| self.int(*v) as u16).collect::<Vec<_>>(),
            )),
            ("TextEncoder", "encode") => {
                self.byte_view(self.string(x).into_bytes(), View::Unsigned)
            }
            ("TextDecoder", "decode") => {
                self.text(String::from_utf8_lossy(&self.bytes(x)?).trim_start_matches('\u{feff}'))
            }
            ("Math", op) => {
                let n = self.num(x);
                D(match op {
                    "round" => (n + 0.5).floor(),
                    "trunc" => n.trunc(),
                    "floor" => n.floor(),
                    "ceil" => n.ceil(),
                    "abs" => n.abs(),
                    "log2" => n.log2(),
                    "sign" => {
                        if n == 0. {
                            n
                        } else {
                            n.signum()
                        }
                    }
                    "fround" => n as f32 as f64,
                    "max" | "min" => {
                        let max = op == "max";
                        let mut value = if max {
                            f64::NEG_INFINITY
                        } else {
                            f64::INFINITY
                        };
                        for &v in a {
                            let val = self.num(v);
                            if val.is_nan() {
                                return Ok(D(val));
                            }
                            value = if max { value.max(val) } else { value.min(val) }
                        }
                        value
                    }
                    "random" => {
                        let mut b = [0; 4];
                        random(&mut b)?;
                        u32::from_ne_bytes(b) as f64 / 4294967296.
                    }
                    _ => return Err(self.fault(format!("Unknown Math.{op}"))),
                })
            }
            ("Number", "isNaN") => B(matches!(x,D(n) if n.is_nan())),
            ("Date", "now") => D(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as f64),
            ("performance", "now") => D(self.started.elapsed().as_secs_f64() * 1000.),
            ("crypto", "getRandomValues") => {
                let s = self.span(x).ok_or(S("Missing bytes"))?;
                let mut buf = vec![0; s.len];
                random(&mut buf)?;
                self.write_bytes(s, 0, &buf)?;
                x
            }
            ("Promise", method) => self.promise_static(method, x)?,
            ("localStorage", "getItem") => self
                .storage
                .borrow()
                .get(&self.string(x))
                .map_or(Null, |s| self.text(s)),
            ("localStorage", "setItem") => {
                self.storage
                    .borrow_mut()
                    .insert(self.string(x), self.string(y));
                U
            }
            ("AbortSignal", "any") => self.any_signal(x)?,
            ("console", _) => U,
            _ => return Err(self.fault(format!("Unknown {owner}.{key}"))),
        })
    }
    pub(super) fn pattern(&self, s: &'static str, flags: &'static str) -> V {
        self.alloc(Kind::Pattern(s, flags))
    }
    fn regex(&self, v: V) -> R<Option<(regex::Regex, bool)>> {
        let pat = self
            .inspect(v, |n| match n.kind {
                Kind::Pattern(s, f) => Some((s, f)),
                _ => None,
            })
            .flatten();
        if let Some((s, f)) = pat {
            let pattern = s.replace("\\0", "\\x00");
            let re = RegexBuilder::new(&pattern)
                .case_insensitive(f.contains('i'))
                .build()
                .map_err(|_| self.fault(format!("Unsupported pattern {s}")))?;
            return Ok(Some((re, f.contains('g'))));
        }
        Ok(None)
    }
    fn captures(&self, pat: V, s: &str) -> R {
        let (re, _) = self.regex(pat)?.ok_or(S("Missing pattern"))?;
        Ok(re.captures(s).map_or(Null, |cap| {
            self.list(
                &cap.iter()
                    .map(|m| m.map_or(U, |m| self.text(m.as_str())))
                    .collect::<Vec<_>>(),
            )
        }))
    }
    fn string_method(&self, v: V, key: &str, a: &[V]) -> R {
        let s = self.string(v);
        let x = arg(a, 0);
        let y = arg(a, 1);
        Ok(match key {
            "trim" => self.text(s.trim()),
            "toLowerCase" => self.text(s.to_lowercase()),
            "toUpperCase" => self.text(s.to_uppercase()),
            "startsWith" => B(s.starts_with(&self.string(x))),
            "endsWith" => B(s.ends_with(&self.string(x))),
            "includes" => B(s.contains(&self.string(x))),
            "indexOf" => D(s.find(&self.string(x)).map_or(-1., |i| i as f64)),
            "charAt" => {
                let index = self.int(x);
                if index < 0 {
                    S("")
                } else {
                    s.chars()
                        .nth(index as usize)
                        .map_or(S(""), |c| self.text(c.to_string()))
                }
            }
            "charCodeAt" => D(s
                .encode_utf16()
                .nth(self.num(x) as usize)
                .map_or(f64::NAN, |n| n as f64)),
            "padStart" => {
                let pad = if y.undef() {
                    " ".into()
                } else {
                    self.string(y)
                };
                let len = (self.num(x) as usize)
                    .min(65536)
                    .saturating_sub(s.chars().count());
                self.text(pad.chars().cycle().take(len).collect::<String>() + &s)
            }
            "slice" | "substring" => {
                let n = s.chars().count();
                let index = |v: V, default| {
                    if v.undef() {
                        return default;
                    }
                    let i = self.int(v);
                    if i < 0 && key == "slice" {
                        n.saturating_add_signed(i as isize)
                    } else {
                        (i.max(0) as usize).min(n)
                    }
                };
                let (mut i, mut j) = (index(x, 0), index(y, n));
                if key == "substring" && i > j {
                    std::mem::swap(&mut i, &mut j)
                }
                self.text(
                    s.chars()
                        .skip(i)
                        .take(j.saturating_sub(i))
                        .collect::<String>(),
                )
            }
            "split" => {
                let pieces = if x.undef() {
                    vec![v]
                } else if self
                    .inspect(x, |n| matches!(n.kind, Kind::Pattern("\\+(?!$)", _)))
                    .unwrap_or(false)
                {
                    let mut parts: Vec<V> = s
                        .trim_end_matches('+')
                        .split('+')
                        .map(|p| self.text(p))
                        .collect();
                    if s.ends_with('+') {
                        parts.push(S("+"))
                    }
                    parts
                } else if let Some((re, _)) = self.regex(x)? {
                    re.split(&s).map(|p| self.text(p)).collect()
                } else if self.string(x).is_empty() {
                    self.items(v)?
                } else {
                    s.split(&self.string(x)).map(|p| self.text(p)).collect()
                };
                self.list(&pieces)
            }
            "match" => self.captures(x, &s)?,
            "replace" | "replaceAll" => {
                let repl = self.string(y);
                if let Some((re, all)) = self.regex(x)? {
                    self.text(if all {
                        re.replace_all(&s, repl.as_str())
                    } else {
                        re.replace(&s, repl.as_str())
                    })
                } else if key == "replaceAll" {
                    self.text(s.replace(&self.string(x), &repl))
                } else {
                    self.text(s.replacen(&self.string(x), &repl, 1))
                }
            }
            "toString" | "toLocaleString" => v,
            _ => return Err(self.fault(format!("Unknown string method {key}"))),
        })
    }
    pub(super) fn method(&self, v: V, property: V, a: &[V]) -> R {
        self.step()?;
        let key = self.string(property);
        let x = arg(a, 0);
        if let Built(owner) = v {
            return self.static_method(owner, &key, a);
        }
        if self.is_text(v) {
            return self.string_method(v, &key, a);
        }
        if let D(n) = v {
            return Ok(match key.as_str() {
                "toString" => match self.int(x) {
                    2 => self.text(format!("{:b}", n as u64)),
                    16 => self.text(format!("{:x}", n as u64)),
                    _ => self.text(self.string(v)),
                },
                "toLocaleString" => self.text(self.string(v)),
                "toFixed" => self.text(format!("{:.*}", self.int(x).clamp(0, 32) as usize, n)),
                _ => return Err(self.fault(format!("Unknown number method {key}"))),
            });
        }
        if let Id(i) = v {
            let h = self.heap.borrow();
            match &h.nodes[i].kind {
                Kind::List(_) | Kind::View(_) => {
                    drop(h);
                    return self.array_method(v, &key, a);
                }
                Kind::Map(_) | Kind::Set(_) => {
                    drop(h);
                    return self.dict_method(v, &key, a);
                }
                Kind::Buffer(bytes) if key == "slice" => {
                    let start = self.relative(x, bytes.len(), 0);
                    let end = self
                        .relative(arg(a, 1), bytes.len(), bytes.len())
                        .max(start);
                    let data = bytes[start..end].to_vec();
                    drop(h);
                    return Ok(self.alloc(Kind::Buffer(data)));
                }
                Kind::Pattern(..) => {
                    drop(h);
                    let r = self.captures(v, &self.string(x))?;
                    return Ok(if key == "test" { B(!r.nil()) } else { r });
                }
                Kind::Promise(_) => {
                    drop(h);
                    return self.promise_method(v, &key, a);
                }
                Kind::LocalTime(t) => {
                    let n = match key.as_str() {
                        "getFullYear" => t[0],
                        "getMonth" => t[1] - 1,
                        "getDay" => t[2],
                        "getDate" => t[3],
                        "getHours" => t[4],
                        "getMinutes" => t[5],
                        "getSeconds" => t[6],
                        _ => return Err(S("Unknown clock field")),
                    };
                    return Ok(D(f64::from(n)));
                }
                Kind::Hardware(idx) => {
                    let idx = *idx;
                    drop(h);
                    return self.hardware(idx, v, &key, a);
                }
                Kind::Signal | Kind::Controller => {
                    drop(h);
                    return self.signal(v, &key, a);
                }
                Kind::Function(..) | Kind::Bound(..) | Kind::Resolve(..) => {
                    drop(h);
                    match key.as_str() {
                        "bind" => {
                            return Ok(self.alloc(Kind::Bound(
                                v,
                                x,
                                a.get(1..).unwrap_or_default().into(),
                            )))
                        }
                        "call" => return self.call(v, x, a.get(1..).unwrap_or_default()),
                        "apply" => return self.call(v, x, &self.items(arg(a, 1))?),
                        _ => (),
                    }
                }
                _ => (),
            }
        }
        let method = self.get(v, property)?;
        if method.undef() {
            if key == "toString" {
                return Ok(self.text(self.string(v)));
            }
            return Err(self.fault(format!("Missing method {key}")));
        }
        self.call(method, v, a)
    }
}
