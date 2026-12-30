use super::*;
use serde_json::{json, Value};

// Values crossing the boundaries between the upstream product tables, codecs
// and device clients. Byte views share storage, including subarray offsets.
impl Ctx {
    pub(super) fn text(&self, s: impl Into<String>) -> V {
        let s = s.into();
        if s.is_empty() {
            S("")
        } else {
            self.alloc(Kind::Text(s))
        }
    }
    pub(super) fn is_text(&self, v: V) -> bool {
        matches!(v, S(_))
            || self
                .inspect(v, |n| matches!(n.kind, Kind::Text(_)))
                .unwrap_or(false)
    }
    pub(super) fn string(&self, v: V) -> String {
        match v {
            U => "undefined".into(),
            Null => "null".into(),
            B(x) => x.to_string(),
            D(x) if x == 0.0 => "0".into(),
            D(x) if x.is_infinite() => {
                if x < 0. {
                    "-Infinity".into()
                } else {
                    "Infinity".into()
                }
            }
            D(x) => x.to_string(),
            S(s) | Built(s) => s.into(),
            Id(i) => {
                let heap = self.heap.borrow();
                let n = &heap.nodes[i];
                match &n.kind {
                    Kind::Text(s) => s.clone(),
                    Kind::List(_)
                    | Kind::View(Span {
                        view: View::Unsigned | View::Signed,
                        ..
                    }) => {
                        drop(heap);
                        self.items(v)
                            .unwrap_or_default()
                            .into_iter()
                            .map(|x| {
                                if x.nil() {
                                    String::new()
                                } else {
                                    self.string(x)
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(",")
                    }
                    Kind::Class(s, ..) => (*s).into(),
                    _ => {
                        if let Some(msg) = n.field("message") {
                            self.string(msg)
                        } else {
                            "[object Object]".into()
                        }
                    }
                }
            }
        }
    }
    pub(super) fn concat(&self, values: &[V]) -> V {
        self.text(values.iter().map(|v| self.string(*v)).collect::<String>())
    }
    pub(super) fn num(&self, v: V) -> f64 {
        match v {
            D(n) => n,
            B(x) => x as u8 as f64,
            Null => 0.,
            U | Built(_) => f64::NAN,
            _ => {
                let s = self.string(v);
                let s = s.trim();
                if s.is_empty() {
                    return 0.;
                }
                if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                    return u64::from_str_radix(h, 16).map_or(f64::NAN, |i| i as f64);
                }
                s.parse().unwrap_or(f64::NAN)
            }
        }
    }
    pub(super) fn int(&self, v: V) -> i32 {
        (self.num(v).trunc() % 4294967296.) as i64 as i32
    }
    pub(super) fn truth(&self, v: V) -> bool {
        match v {
            U | Null | B(false) | S("") => false,
            D(x) => x != 0. && !x.is_nan(),
            _ => true,
        }
    }
    pub(super) fn eq(&self, a: V, b: V) -> bool {
        a == b || (self.is_text(a) && self.is_text(b) && self.string(a) == self.string(b))
    }
    pub(super) fn loose(&self, a: V, b: V) -> bool {
        if a.nil() || b.nil() {
            a.nil() && b.nil()
        } else if matches!(a, B(_) | D(_)) || matches!(b, B(_) | D(_)) {
            self.num(a) == self.num(b)
        } else {
            self.eq(a, b)
        }
    }
    pub(super) fn add(&self, a: V, b: V) -> V {
        if self.is_text(a) || self.is_text(b) || matches!(a, Id(_)) || matches!(b, Id(_)) {
            self.concat(&[a, b])
        } else {
            D(self.num(a) + self.num(b))
        }
    }
    pub(super) fn cmp(&self, a: V, b: V) -> f64 {
        if self.is_text(a) && self.is_text(b) {
            self.string(a).cmp(&self.string(b)) as i8 as f64
        } else {
            self.num(a) - self.num(b)
        }
    }
    pub(super) fn typeof_(&self, v: V) -> &'static str {
        match v {
            U => "undefined",
            S(_) => "string",
            B(_) => "boolean",
            D(_) => "number",
            Null => "object",
            Built(
                "Math" | "JSON" | "console" | "navigator" | "window" | "hid" | "performance"
                | "localStorage" | "crypto" | "globalThis",
            ) => "object",
            Built(_) => "function",
            Id(i) => match self.heap.borrow().nodes[i].kind {
                Kind::Text(_) => "string",
                Kind::Function(..) | Kind::Bound(..) | Kind::Resolve(..) | Kind::Class(..) => {
                    "function"
                }
                _ => "object",
            },
        }
    }
    pub(super) fn is_a(&self, v: V, t: V) -> bool {
        let mut k = self.inspect(v, |n| n.class).unwrap_or(U);
        while !k.undef() {
            if k == t
                || matches!(
                    (k, t),
                    (
                        Built("RangeError" | "TypeError" | "AggregateError"),
                        Built("Error")
                    )
                )
            {
                return true;
            }
            k = self.class_parts(k).map_or(U, |p| p.0)
        }
        self.inspect(v, |n| {
            matches!(
                (&n.kind, t),
                (Kind::Buffer(_), Built("ArrayBuffer"))
                    | (Kind::List(_), Built("Array"))
                    | (
                        Kind::View(Span {
                            view: View::Unsigned,
                            ..
                        }),
                        Built("Uint8Array")
                    )
                    | (
                        Kind::View(Span {
                            view: View::Signed,
                            ..
                        }),
                        Built("Int8Array")
                    )
                    | (
                        Kind::View(Span {
                            view: View::Data,
                            ..
                        }),
                        Built("DataView")
                    )
                    | (Kind::Map(_), Built("Map" | "WeakMap"))
                    | (Kind::Set(_), Built("Set" | "WeakSet"))
                    | (Kind::Promise(_), Built("Promise"))
            )
        })
        .unwrap_or(false)
    }
    pub(super) fn has(&self, key: V, obj: V) -> bool {
        self.own(obj, &self.string(key)) || self.get(obj, key).is_ok_and(|v| !v.undef())
    }
    pub(super) fn own(&self, obj: V, key: &str) -> bool {
        self.inspect(obj, |n| {
            n.field(key).is_some()
                || match &n.kind {
                    Kind::List(items) => {
                        key == "length" || key.parse::<usize>().is_ok_and(|x| x < items.len())
                    }
                    Kind::View(s) => key.parse::<usize>().is_ok_and(|x| x < s.len),
                    _ => false,
                }
        })
        .unwrap_or(false)
    }
    pub(super) fn obj(&self, props: &[(V, V)]) -> V {
        let mut n = Node::new(Kind::Plain);
        for &(k, v) in props {
            n.set(&self.string(k), v);
        }
        self.heap.borrow_mut().insert_node(n)
    }
    pub(super) fn pairs(&self, v: V) -> Vec<(String, V)> {
        if self.is_a(v, Built("Array")) || self.span(v).is_some() || self.is_text(v) {
            return self
                .items(v)
                .unwrap_or_default()
                .into_iter()
                .enumerate()
                .map(|(i, x)| (i.to_string(), x))
                .collect();
        }
        let mut p = self.inspect(v, |n| n.props.clone()).unwrap_or_default();
        p.sort_by_key(|(k, _)| k.parse::<u32>().unwrap_or(u32::MAX));
        p
    }
    pub(super) fn copy(&self, dst: V, src: V) -> R {
        for (k, v) in self.pairs(src) {
            self.set(dst, self.text(k), v)?;
        }
        Ok(dst)
    }
    pub(super) fn except(&self, src: V, keys: &[V]) -> R {
        let out = self.obj(&[]);
        self.copy(out, src)?;
        for &k in keys {
            self.delete(out, k);
        }
        Ok(out)
    }
    pub(super) fn delete(&self, v: V, key: V) -> V {
        let key = self.string(key);
        self.edit(v, |n| n.props.retain(|(k, _)| *k != key));
        B(true)
    }
    pub(super) fn get(&self, v: V, key: V) -> R {
        let k = self.string(key);
        let idx = k.parse::<usize>().ok();
        if v.nil() {
            return Err(self.text(format!("Missing value for {k}")));
        }
        if let Built(name) = v {
            return Ok(self.static_property(name, &k));
        }
        if self.is_text(v) {
            if k == "length" {
                return Ok(D(self.string(v).encode_utf16().count() as f64));
            }
            if let Some(i) = idx {
                return Ok(self.string(v).chars().nth(i).map_or(U, |ch| self.text(ch)));
            }
            return Ok(U);
        }
        let Id(i) = v else { return Ok(U) };
        let heap = self.heap.borrow();
        let node = &heap.nodes[i];
        if let Some(p) = node.field(&k) {
            return Ok(p);
        }
        match &node.kind {
            Kind::List(items) => {
                if k == "length" {
                    return Ok(D(items.len() as f64));
                }
                if let Some(i) = idx {
                    return Ok(arg(items, i));
                }
            }
            Kind::View(s) => {
                match k.as_str() {
                    "length" if s.view != View::Data => return Ok(D(s.len as f64)),
                    "byteLength" => return Ok(D(s.len as f64)),
                    "byteOffset" => return Ok(D(s.start as f64)),
                    "buffer" => return Ok(s.buffer),
                    _ => (),
                }
                if let Some(i) = idx {
                    if i >= s.len || s.view == View::Data {
                        return Ok(U);
                    }
                    if let Id(b) = s.buffer {
                        if let Kind::Buffer(bytes) = &heap.nodes[b].kind {
                            let x = bytes[s.start + i];
                            return Ok(D(if s.view == View::Signed {
                                x as i8 as f64
                            } else {
                                x as f64
                            }));
                        }
                    }
                }
            }
            Kind::Buffer(bytes) if k == "byteLength" => return Ok(D(bytes.len() as f64)),
            Kind::Map(pairs) if k == "size" => return Ok(D(pairs.len() as f64)),
            Kind::Set(items) if k == "size" => return Ok(D(items.len() as f64)),
            Kind::Class(name, ..) => {
                if k == "name" {
                    return Ok(S(name));
                }
                drop(heap);
                return self.lookup(v, v, &k, true);
            }
            Kind::Hardware(index)
                if k == "receiveInputReport" && self.io.input_supported(*index) =>
            {
                return Ok(Built("hidMethod"))
            }
            Kind::Hardware(_)
                if matches!(
                    k.as_str(),
                    "open"
                        | "close"
                        | "sendReport"
                        | "receiveFeatureReport"
                        | "sendFeatureReport"
                        | "addEventListener"
                        | "removeEventListener"
                ) =>
            {
                return Ok(Built("hidMethod"))
            }
            _ => (),
        }
        let class = node.class;
        drop(heap);
        if k == "constructor" {
            return Ok(class);
        }
        if !class.undef() {
            return self.lookup(class, v, &k, false);
        }
        Ok(U)
    }
    pub(super) fn set(&self, obj: V, key: V, val: V) -> R {
        let k = self.string(key);
        let Id(i) = obj else {
            return Err(S("Invalid property target"));
        };
        let idx = k.parse::<usize>().ok();
        if let (Some(span), Some(index)) = (self.span(obj), idx) {
            if index < span.len && span.view != View::Data {
                self.write_bytes(span, index, &[self.int(val) as u8])?;
            }
            return Ok(val);
        }
        let len = if k == "length" {
            self.num(val) as usize
        } else {
            0
        };
        let mut heap = self.heap.borrow_mut();
        let node = &mut heap.nodes[i];
        if let Kind::List(items) = &mut node.kind {
            if k == "length" {
                if len > MAX_ITEMS {
                    return Err(S("Invalid array length"));
                }
                items.resize(len, U);
                return Ok(val);
            }
            if let Some(i) = idx {
                if i >= MAX_ITEMS {
                    return Err(S("Invalid array index"));
                }
                if i >= items.len() {
                    items.resize(i + 1, U)
                }
                items[i] = val;
                return Ok(val);
            }
        }
        node.set(&k, val);
        Ok(val)
    }
    pub(super) fn literal(&self, s: &str) -> R {
        let json = serde_json::from_str(s).map_err(|_| S("Invalid JSON"))?;
        Ok(self.import(&json))
    }
    pub(super) fn import(&self, x: &Value) -> V {
        match x {
            Value::Null => Null,
            Value::Bool(b) => B(*b),
            Value::Number(n) => D(n.as_f64().unwrap_or_default()),
            Value::String(s) => self.text(s),
            Value::Array(a) => self.list(&a.iter().map(|v| self.import(v)).collect::<Vec<_>>()),
            Value::Object(p) => {
                let mut n = Node::new(Kind::Plain);
                n.props = p.iter().map(|(k, v)| (k.clone(), self.import(v))).collect();
                self.heap.borrow_mut().insert_node(n)
            }
        }
    }
    pub(super) fn export(&self, v: V, depth: u8) -> Value {
        if depth == 0 {
            return Value::Null;
        }
        match v {
            D(n) if n.fract() == 0.0 && n.abs() <= 9_007_199_254_740_991.0 => json!(n as i64),
            D(n) => json!(n),
            B(b) => json!(b),
            S(s) => json!(s),
            Id(_) if self.is_text(v) => json!(self.string(v)),
            Id(_) if self.is_a(v, Built("Array")) => Value::Array(
                self.items(v)
                    .unwrap_or_default()
                    .iter()
                    .map(|x| self.export(*x, depth - 1))
                    .collect(),
            ),
            Id(_) => Value::Object(
                self.pairs(v)
                    .into_iter()
                    .filter(|(_, v)| !v.undef() && self.typeof_(*v) != "function")
                    .map(|(k, v)| (k, self.export(v, depth - 1)))
                    .collect(),
            ),
            _ => Value::Null,
        }
    }
}
impl Arena {
    fn insert_node(&mut self, n: Node) -> V {
        if let Some(i) = self.free.pop() {
            self.nodes[i] = n;
            Id(i)
        } else {
            let i = self.nodes.len();
            self.nodes.push(n);
            Id(i)
        }
    }
}
