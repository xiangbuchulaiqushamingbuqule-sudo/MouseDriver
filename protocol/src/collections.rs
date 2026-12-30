use super::*;

impl Ctx {
    pub(super) fn list(&self, items: &[V]) -> V {
        self.alloc(Kind::List(items.to_vec()))
    }
    pub(super) fn span(&self, v: V) -> Option<Span> {
        self.inspect(v, |n| {
            if let Kind::View(s) = n.kind {
                Some(s)
            } else {
                None
            }
        })
        .flatten()
    }
    pub(super) fn byte_view(&self, bytes: Vec<u8>, view: View) -> V {
        let len = bytes.len();
        let buffer = self.alloc(Kind::Buffer(bytes));
        self.alloc(Kind::View(Span {
            buffer,
            start: 0,
            len,
            view,
        }))
    }
    pub(super) fn buffer_view(&self, view: View, args: &[V]) -> R {
        let raw = arg(args, 0);
        if let Some(size) = self
            .inspect(raw, |n| {
                if let Kind::Buffer(b) = &n.kind {
                    Some(b.len())
                } else {
                    None
                }
            })
            .flatten()
        {
            let start = self.num(arg(args, 1)) as usize;
            if start > size {
                return Err(S("Invalid byte offset"));
            }
            let len = if arg(args, 2).undef() {
                size - start
            } else {
                self.num(arg(args, 2)) as usize
            };
            if len > size - start {
                return Err(S("Invalid byte length"));
            }
            return Ok(self.alloc(Kind::View(Span {
                buffer: raw,
                start,
                len,
                view,
            })));
        }
        if view == View::Data {
            return Err(S("Missing buffer"));
        }
        let bytes = if let D(n) = raw {
            if n < 0. || n > MAX_ITEMS as f64 {
                return Err(S("Invalid buffer size"));
            }
            vec![0; n as usize]
        } else if raw.nil() {
            vec![]
        } else {
            self.bytes(raw)?
        };
        Ok(self.byte_view(bytes, view))
    }
    pub(super) fn write_bytes(&self, span: Span, index: usize, data: &[u8]) -> R<()> {
        if index > span.len || data.len() > span.len - index {
            return Err(S("Byte write outside report"));
        }
        self.edit(span.buffer, |n| {
            if let Kind::Buffer(b) = &mut n.kind {
                b[span.start + index..span.start + index + data.len()].copy_from_slice(data)
            }
        });
        Ok(())
    }
    pub(super) fn bytes(&self, v: V) -> R<Vec<u8>> {
        if let Some(s) = self.span(v) {
            return self
                .inspect(s.buffer, |n| match &n.kind {
                    Kind::Buffer(b) => Ok(b[s.start..s.start + s.len].to_vec()),
                    _ => Err(S("Invalid data view")),
                })
                .ok_or(S("Invalid buffer"))?;
        }
        if self.is_a(v, Built("ArrayBuffer")) {
            return Ok(self
                .inspect(v, |n| {
                    if let Kind::Buffer(b) = &n.kind {
                        b.clone()
                    } else {
                        vec![]
                    }
                })
                .unwrap());
        }
        Ok(self.items(v)?.iter().map(|x| self.int(*x) as u8).collect())
    }
    pub(super) fn items(&self, v: V) -> R<Vec<V>> {
        if self.is_text(v) {
            return Ok(self.string(v).chars().map(|x| self.text(x)).collect());
        }
        if let Some(s) = self.span(v) {
            return Ok(self
                .bytes(v)?
                .iter()
                .map(|&x| {
                    D(if s.view == View::Signed {
                        x as i8 as f64
                    } else {
                        x as f64
                    })
                })
                .collect());
        }
        let Id(i) = v else {
            return Err(S("Expected iterable"));
        };
        let heap = self.heap.borrow();
        match &heap.nodes[i].kind {
            Kind::List(items) | Kind::Set(items) => Ok(items.clone()),
            Kind::Map(map) => {
                let entries = map.clone();
                drop(heap);
                Ok(entries
                    .into_iter()
                    .map(|(k, v)| self.list(&[k, v]))
                    .collect())
            }
            _ => {
                drop(heap);
                let n = self.num(self.get(v, S("length"))?) as usize;
                if n > MAX_ITEMS {
                    return Err(S("Array length outside protocol limits"));
                }
                (0..n).map(|i| self.get(v, D(i as f64))).collect()
            }
        }
    }
    pub(super) fn rest(&self, v: V, start: usize) -> R {
        Ok(self.list(self.items(v)?.get(start..).unwrap_or_default()))
    }
    pub(super) fn relative(&self, index: V, len: usize, default: usize) -> usize {
        if index.undef() {
            return default;
        }
        let n = self.num(index) as isize;
        if n < 0 {
            len.saturating_add_signed(n)
        } else {
            len.min(n as usize)
        }
    }
    pub(super) fn data_method(&self, view: Span, key: &str, a: &[V]) -> R {
        let index = self.num(arg(a, 0)) as usize;
        let write = key.starts_with("set");
        let little = self.truth(arg(a, if write { 2 } else { 1 }));
        let size = match key.get(3..) {
            Some("Uint8" | "Int8") => 1,
            Some("Uint16" | "Int16") => 2,
            Some("Uint32" | "Int32" | "Float32") => 4,
            Some("Float64") => 8,
            _ => return Err(self.fault(format!("Unknown byte operation {key}"))),
        };
        if index > view.len || size > view.len - index {
            return Err(S("Byte access outside report"));
        }
        if write {
            let v = arg(a, 1);
            let mut buf = match key {
                "setFloat32" => (self.num(v) as f32).to_bits() as u64,
                "setFloat64" => self.num(v).to_bits(),
                _ => self.int(v) as u64,
            }
            .to_le_bytes();
            if !little {
                buf[..size].reverse()
            }
            self.write_bytes(view, index, &buf[..size])?;
            return Ok(U);
        }
        let mut b = [0u8; 8];
        self.inspect(view.buffer, |n| {
            if let Kind::Buffer(bytes) = &n.kind {
                b[..size].copy_from_slice(&bytes[view.start + index..view.start + index + size])
            }
        });
        if !little {
            b[..size].reverse()
        }
        let num = u64::from_le_bytes(b);
        Ok(D(match key {
            "getInt8" => num as i8 as f64,
            "getInt16" => num as i16 as f64,
            "getInt32" => num as i32 as f64,
            "getFloat32" => f32::from_bits(num as u32) as f64,
            "getFloat64" => f64::from_bits(num),
            _ => num as f64,
        }))
    }
    pub(super) fn dict_method(&self, v: V, key: &str, a: &[V]) -> R {
        let k = arg(a, 0);
        let val = arg(a, 1);
        let Id(i) = v else {
            return Err(S("Invalid collection"));
        };
        let h = self.heap.borrow();
        let pos = match &h.nodes[i].kind {
            Kind::Map(p) => p.iter().position(|(x, _)| self.eq(*x, k)),
            Kind::Set(items) => items.iter().position(|x| self.eq(*x, k)),
            _ => None,
        };
        match key {
            "get" => {
                return Ok(if let (Kind::Map(p), Some(idx)) = (&h.nodes[i].kind, pos) {
                    p[idx].1
                } else {
                    U
                })
            }
            "has" => return Ok(B(pos.is_some())),
            "keys" | "values" | "entries" | "forEach" => {
                let pairs = match &h.nodes[i].kind {
                    Kind::Map(p) => p.clone(),
                    Kind::Set(s) => s.iter().map(|&v| (v, v)).collect(),
                    _ => vec![],
                };
                drop(h);
                let mut out = vec![];
                for (x, y) in pairs {
                    match key {
                        "forEach" => {
                            self.call(k, val, &[y, x, v])?;
                        }
                        "keys" => out.push(x),
                        "values" => out.push(y),
                        _ => out.push(self.list(&[x, y])),
                    }
                }
                return Ok(if key == "forEach" { U } else { self.list(&out) });
            }
            _ => (),
        }
        drop(h);
        let mut h = self.heap.borrow_mut();
        match (&mut h.nodes[i].kind, key) {
            (Kind::Map(p), "set") => {
                if let Some(x) = pos {
                    p[x].1 = val
                } else {
                    p.push((k, val))
                }
                Ok(v)
            }
            (Kind::Set(s), "add") => {
                if pos.is_none() {
                    s.push(k)
                }
                Ok(v)
            }
            (Kind::Map(p), "delete") => {
                if let Some(x) = pos {
                    p.remove(x);
                }
                Ok(B(pos.is_some()))
            }
            (Kind::Set(s), "delete") => {
                if let Some(x) = pos {
                    s.remove(x);
                }
                Ok(B(pos.is_some()))
            }
            (Kind::Map(p), "clear") => {
                p.clear();
                Ok(U)
            }
            (Kind::Set(s), "clear") => {
                s.clear();
                Ok(U)
            }
            _ => {
                drop(h);
                Err(self.fault(format!("Unknown map operation {key}")))
            }
        }
    }
    pub(super) fn array_method(&self, v: V, key: &str, a: &[V]) -> R {
        let x = arg(a, 0);
        let y = arg(a, 1);
        let view = self.span(v);
        if let Some(s) = view {
            if key == "set" {
                self.write_bytes(s, self.num(y) as usize, &self.bytes(x)?)?;
                return Ok(U);
            }
            if s.view == View::Data {
                return self.data_method(s, key, a);
            }
            // Read only the requested field of a potentially large profile memory.
            if matches!(key, "slice" | "subarray") {
                let start = self.relative(x, s.len, 0);
                let end = self.relative(y, s.len, s.len).max(start);
                let span = Span {
                    start: s.start + start,
                    len: end - start,
                    ..s
                };
                if key == "subarray" {
                    return Ok(self.alloc(Kind::View(span)));
                }
                let data = self
                    .inspect(span.buffer, |n| match &n.kind {
                        Kind::Buffer(b) => Some(b[span.start..span.start + span.len].to_vec()),
                        _ => None,
                    })
                    .flatten()
                    .ok_or(S("Invalid byte slice"))?;
                return Ok(self.byte_view(data, span.view));
            }
        }
        if matches!(key, "push" | "pop" | "shift" | "unshift") {
            return self
                .edit(v, |n| {
                    let Kind::List(items) = &mut n.kind else {
                        return Err(S("Fixed array"));
                    };
                    if items.len() + a.len() > MAX_ITEMS {
                        return Err(S("Array too long"));
                    }
                    Ok(match key {
                        "push" => {
                            items.extend(a);
                            D(items.len() as f64)
                        }
                        "pop" => items.pop().unwrap_or(U),
                        "shift" => {
                            if items.is_empty() {
                                U
                            } else {
                                items.remove(0)
                            }
                        }
                        _ => {
                            items.splice(0..0, a.iter().copied());
                            D(items.len() as f64)
                        }
                    })
                })
                .ok_or(S("Invalid array"))?;
        }
        let mut items = self.items(v)?;
        let len = items.len();
        let create = |items: &[V]| {
            if let Some(s) = view {
                self.byte_view(items.iter().map(|x| self.int(*x) as u8).collect(), s.view)
            } else {
                self.list(items)
            }
        };
        let put = |items: Vec<V>| -> R {
            if let Some(s) = view {
                self.write_bytes(
                    s,
                    0,
                    &items.iter().map(|x| self.int(*x) as u8).collect::<Vec<_>>(),
                )?
            } else {
                self.edit(v, |n| n.kind = Kind::List(items));
            }
            Ok(v)
        };
        match key {
            "slice" | "subarray" => {
                let start = self.relative(x, len, 0);
                let end = self.relative(y, len, len).max(start);
                Ok(create(&items[start..end]))
            }
            "at" => {
                let i = self.int(x);
                let j = if i < 0 {
                    len as i64 + i as i64
                } else {
                    i as i64
                };
                Ok(arg(&items, j as usize))
            }
            "includes" | "indexOf" | "lastIndexOf" => {
                let pos = if key == "lastIndexOf" {
                    items.iter().rposition(|i| self.eq(*i, x))
                } else {
                    let begin = self.relative(y, len, 0);
                    items[begin..]
                        .iter()
                        .position(|i| self.eq(*i, x))
                        .map(|i| i + begin)
                };
                Ok(if key == "includes" {
                    B(pos.is_some())
                } else {
                    D(pos.map_or(-1., |i| i as f64))
                })
            }
            "join" | "toString" => {
                let delim = if x.undef() {
                    ",".to_owned()
                } else {
                    self.string(x)
                };
                Ok(self.text(
                    items
                        .iter()
                        .map(|e| {
                            if e.nil() {
                                String::new()
                            } else {
                                self.string(*e)
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(&delim),
                ))
            }
            "fill" => {
                let start = self.relative(y, len, 0);
                let end = self.relative(arg(a, 2), len, len).max(start);
                items[start..end].fill(x);
                put(items)
            }
            "splice" => {
                let start = self.relative(x, len, 0);
                let take = if a.len() < 2 {
                    len - start
                } else {
                    (self.num(y) as usize).min(len - start)
                };
                let removed = items
                    .splice(
                        start..start + take,
                        a.get(2..).unwrap_or_default().iter().copied(),
                    )
                    .collect::<Vec<_>>();
                put(items)?;
                Ok(self.list(&removed))
            }
            "reverse" => {
                items.reverse();
                put(items)
            }
            "sort" => {
                let mut err = None;
                items.sort_by(|l, r| {
                    if x.undef() {
                        return if view.is_some() {
                            self.num(*l).total_cmp(&self.num(*r))
                        } else {
                            self.string(*l).cmp(&self.string(*r))
                        };
                    }
                    match self.call(x, U, &[*l, *r]) {
                        Ok(v) => self
                            .num(v)
                            .partial_cmp(&0.)
                            .unwrap_or(std::cmp::Ordering::Equal),
                        Err(e) => {
                            err = Some(e);
                            std::cmp::Ordering::Equal
                        }
                    }
                });
                if let Some(e) = err {
                    return Err(e);
                }
                put(items)
            }
            "concat" => {
                for &e in a {
                    if self.is_a(e, Built("Array")) {
                        items.extend(self.items(e)?)
                    } else {
                        items.push(e)
                    }
                }
                Ok(self.list(&items))
            }
            "entries" | "keys" | "values" => Ok(self.list(
                &items
                    .iter()
                    .enumerate()
                    .map(|(i, &e)| match key {
                        "keys" => D(i as f64),
                        "values" => e,
                        _ => self.list(&[D(i as f64), e]),
                    })
                    .collect::<Vec<_>>(),
            )),
            "reduce" => {
                let mut it = items.into_iter().enumerate();
                let mut acc = if a.len() >= 2 {
                    y
                } else {
                    it.next().ok_or(S("Empty reduce"))?.1
                };
                for (i, item) in it {
                    acc = self.call(x, U, &[acc, item, D(i as f64), v])?
                }
                Ok(acc)
            }
            "map" | "filter" | "find" | "findIndex" | "forEach" | "some" | "every" | "flatMap"
            | "flat" => {
                let mut out = vec![];
                for (i, e) in items.into_iter().enumerate() {
                    let r = if key == "flat" {
                        e
                    } else {
                        self.call(x, y, &[e, D(i as f64), v])?
                    };
                    let yes = self.truth(r);
                    match key {
                        "map" => out.push(r),
                        "filter" if yes => out.push(e),
                        "find" if yes => return Ok(e),
                        "findIndex" if yes => return Ok(D(i as f64)),
                        "some" if yes => return Ok(B(true)),
                        "every" if !yes => return Ok(B(false)),
                        "flatMap" | "flat" => {
                            if self.is_a(r, Built("Array")) {
                                out.extend(self.items(r)?)
                            } else {
                                out.push(r)
                            }
                        }
                        _ => (),
                    }
                }
                Ok(match key {
                    "some" => B(false),
                    "every" => B(true),
                    "find" | "forEach" => U,
                    "findIndex" => D(-1.),
                    _ => create(&out),
                })
            }
            _ => Err(self.fault(format!("Unknown array method {key}"))),
        }
    }
}
