use super::*;
struct Timer {
    id: u32,
    at: Instant,
    period: Option<Duration>,
    callback: V,
    args: Vec<V>,
}
#[derive(Clone, Copy)]
struct Reaction {
    source: V,
    dest: V,
    ok: V,
    err: V,
    finally: bool,
}
#[derive(Default)]
pub(super) struct Events {
    timers: Vec<Timer>,
    serial: u32,
    listeners: Vec<(V, String, V, bool)>,
    reactions: Vec<Reaction>,
    queue: VecDeque<(Reaction, R)>,
}
impl Events {
    pub(super) fn listening(&self) -> bool {
        self.listeners.iter().any(|(_, k, _, _)| k == "inputreport")
    }
    pub(super) fn edges(&self, q: &mut Vec<V>) {
        for t in &self.timers {
            q.push(t.callback);
            q.extend(&t.args)
        }
        for (v, _, f, _) in &self.listeners {
            q.extend([*v, *f]);
        }
        for r in self.reactions.iter().chain(self.queue.iter().map(|p| &p.0)) {
            q.extend([r.source, r.dest, r.ok, r.err]);
        }
        for (_, Ok(x) | Err(x)) in &self.queue {
            q.push(*x)
        }
    }
}
impl Ctx {
    fn pending(&self) -> V {
        self.alloc(Kind::Promise(None))
    }
    fn state(&self, v: V) -> Option<R> {
        self.inspect(v, |n| {
            if let Kind::Promise(r) = n.kind {
                r
            } else {
                Some(Ok(v))
            }
        })
        .unwrap_or(Some(Ok(v)))
    }
    pub(super) fn ready(&self, r: R) -> V {
        if let Ok(v) = r {
            if self.is_a(v, Built("Promise")) {
                return v;
            }
        }
        self.alloc(Kind::Promise(Some(r)))
    }
    pub(super) fn promise(&self, executor: V) -> R {
        let p = self.pending();
        let f = self.alloc(Kind::Resolve(p, false));
        let g = self.alloc(Kind::Resolve(p, true));
        if let Err(e) = self.call(executor, U, &[f, g]) {
            self.settle(p, Err(e))
        }
        Ok(p)
    }
    fn subscribe(&self, r: Reaction) {
        if let Some(result) = self.state(r.source) {
            self.events.borrow_mut().queue.push_back((r, result))
        } else {
            self.events.borrow_mut().reactions.push(r)
        }
    }
    pub(super) fn settle(&self, p: V, r: R) {
        if self.state(p).is_some() {
            return;
        }
        if let Ok(v) = r {
            if v != p && self.is_a(v, Built("Promise")) {
                self.subscribe(Reaction {
                    source: v,
                    dest: p,
                    ok: U,
                    err: U,
                    finally: false,
                });
                return;
            }
        }
        self.edit(p, |n| n.kind = Kind::Promise(Some(r)));
        let mut events = self.events.borrow_mut();
        // A completed race must not retain an unreachable cancelled timeout.
        events.reactions.retain(|r| r.dest != p);
        let mut i = 0;
        while i < events.reactions.len() {
            if events.reactions[i].source == p {
                let reaction = events.reactions.remove(i);
                events.queue.push_back((reaction, r));
            } else {
                i += 1
            }
        }
    }
    pub(super) fn promise_method(&self, v: V, method: &str, a: &[V]) -> R {
        let (ok, err, finally) = match method {
            "then" => (arg(a, 0), arg(a, 1), false),
            "catch" => (U, arg(a, 0), false),
            "finally" => (arg(a, 0), arg(a, 0), true),
            _ => return Err(self.fault(format!("Unknown completion {method}"))),
        };
        let dest = self.pending();
        self.subscribe(Reaction {
            source: v,
            dest,
            ok,
            err,
            finally,
        });
        Ok(dest)
    }
    pub(super) fn promise_static(&self, method: &str, x: V) -> R {
        match method {
            "resolve" => Ok(self.ready(Ok(x))),
            "reject" => Ok(self.ready(Err(x))),
            "all" | "allSettled" => {
                let mut out = vec![];
                for v in self.items(x)? {
                    let result = self.wait(v);
                    if method == "all" {
                        match result {
                            Ok(r) => out.push(r),
                            Err(e) => return Ok(self.ready(Err(e))),
                        }
                    } else {
                        out.push(match result {
                            Ok(z) => self.obj(&[(S("status"), S("fulfilled")), (S("value"), z)]),
                            Err(e) => self.obj(&[(S("status"), S("rejected")), (S("reason"), e)]),
                        })
                    }
                }
                Ok(self.ready(Ok(self.list(&out))))
            }
            "race" => {
                let dest = self.pending();
                for source in self.items(x)? {
                    self.subscribe(Reaction {
                        source,
                        dest,
                        ok: U,
                        err: U,
                        finally: false,
                    })
                }
                Ok(dest)
            }
            _ => Err(self.fault(format!("Unknown Promise.{method}"))),
        }
    }
    fn flush(&self) -> R<()> {
        loop {
            let next = self.events.borrow_mut().queue.pop_front();
            let Some((r, value)) = next else { break };
            self.step()?;
            let (handler, x) = match value {
                Ok(v) => (r.ok, v),
                Err(e) => (r.err, e),
            };
            let result = if handler.nil() {
                value
            } else if r.finally {
                match self.call(handler, U, &[]).and_then(|p| self.wait(p)) {
                    Ok(_) => value,
                    Err(e) => Err(e),
                }
            } else {
                self.call(handler, U, &[x])
            };
            self.settle(r.dest, result);
        }
        Ok(())
    }
    pub(super) fn wait(&self, v: V) -> R {
        loop {
            self.step()?;
            self.flush()?;
            if let Some(r) = self.state(v) {
                return r;
            }
            self.pump(Duration::from_millis(25))?;
        }
    }
    pub(super) fn timer(&self, method: &str, a: &[V]) -> R {
        let callback = arg(a, 0);
        let mut events = self.events.borrow_mut();
        if method.starts_with("clear") {
            let id = self.num(callback) as u32;
            events.timers.retain(|t| t.id != id);
            return Ok(U);
        }
        events.serial = events.serial.wrapping_add(1);
        let id = events.serial;
        let delay = Duration::from_millis((self.num(arg(a, 1)) as u64).clamp(1, 86400000));
        events.timers.push(Timer {
            id,
            at: Instant::now() + delay,
            period: (method == "setInterval").then_some(delay),
            callback,
            args: a.get(2..).unwrap_or_default().to_vec(),
        });
        Ok(D(id as f64))
    }
    pub(super) fn listener(&self, v: V, key: &str, a: &[V]) -> R {
        let name = self.string(arg(a, 0));
        let callback = arg(a, 1);
        let opts = arg(a, 2);
        let once = !opts.nil() && self.truth(self.get(opts, S("once"))?);
        let mut events = self.events.borrow_mut();
        let current = events
            .listeners
            .iter()
            .position(|(obj, kind, f, _)| *obj == v && *kind == name && *f == callback);
        if key == "addEventListener" {
            if current.is_none() {
                events.listeners.push((v, name, callback, once))
            }
        } else if let Some(i) = current {
            events.listeners.remove(i);
        }
        Ok(U)
    }
    fn dispatch(&self, v: V, name: &str, event: V) -> R<()> {
        let callbacks = self
            .events
            .borrow()
            .listeners
            .iter()
            .filter(|(obj, k, _, _)| *obj == v && k == name)
            .map(|p| p.2)
            .collect::<Vec<_>>();
        self.events
            .borrow_mut()
            .listeners
            .retain(|(obj, k, _, once)| !*once || *obj != v || k != name);
        for f in callbacks {
            self.call(f, v, &[event])?;
        }
        Ok(())
    }
    pub(super) fn signal(&self, v: V, key: &str, a: &[V]) -> R {
        match key {
            "addEventListener" | "removeEventListener" => self.listener(v, key, a),
            "abort" => {
                let sig = self.get(v, S("signal"))?;
                if !self.truth(self.get(sig, S("aborted"))?) {
                    self.set(sig, S("aborted"), B(true))?;
                    self.set(sig, S("reason"), arg(a, 0))?;
                    self.dispatch(sig, "abort", self.obj(&[(S("target"), sig)]))?;
                }
                Ok(U)
            }
            "throwIfAborted" => {
                if self.truth(self.get(v, S("aborted"))?) {
                    Err(self.get(v, S("reason"))?)
                } else {
                    Ok(U)
                }
            }
            _ => Err(self.fault(format!("Unknown signal {key}"))),
        }
    }
    pub(super) fn any_signal(&self, v: V) -> R {
        fn abort(c: &Ctx, _: V, _: &[V], caps: &[V]) -> R {
            c.signal(caps[0], "abort", &[c.get(caps[1], S("reason"))?])
        }
        let controller = self.builtin("AbortController", &[])?;
        for source in self.items(v)? {
            if self.truth(self.get(source, S("aborted"))?) {
                abort(self, U, &[], &[controller, source])?;
                break;
            }
            let f = self.func(abort, false, None, &[controller, source]);
            self.listener(
                source,
                "addEventListener",
                &[S("abort"), f, self.obj(&[(S("once"), B(true))])],
            )?;
        }
        self.get(controller, S("signal"))
    }
    // A worker serializes all operations on a physical device. No UI-thread waits.
    pub(super) fn pump(&self, limit: Duration) -> R<bool> {
        self.flush()?;
        let now = Instant::now();
        if now >= self.deadline.get() {
            return Err(S("HID transaction timed out"));
        }
        let mut wait = limit.min(self.deadline.get().saturating_duration_since(now));
        let mut events = self.events.borrow_mut();
        if let Some((i, t)) = events.timers.iter().enumerate().min_by_key(|(_, t)| t.at) {
            if t.at <= now {
                let mut timer = events.timers.remove(i);
                let callback = timer.callback;
                let args = timer.args.clone();
                if let Some(period) = timer.period {
                    timer.at = now + period;
                    events.timers.push(timer)
                }
                drop(events);
                self.call(callback, U, &args)?;
                self.flush()?;
                return Ok(true);
            }
            wait = wait.min(t.at - now);
        }
        drop(events);
        self.poll_input(wait)
    }
    pub(super) fn poll_input(&self, wait: Duration) -> R<bool> {
        let events = self.events.borrow();
        let mut sources = vec![];
        for (dev, name, _, _) in &events.listeners {
            if name == "inputreport" {
                if let Some(i) = self.hardware_id(*dev) {
                    if !sources.contains(&i) {
                        sources.push(i)
                    }
                }
            }
        }
        drop(events);
        if sources.is_empty() {
            if !wait.is_zero() {
                std::thread::sleep(wait)
            }
            return Ok(false);
        }
        if let Some((idx, id, bytes)) = self.io.poll(&sources, wait).map_err(|e| self.error(e))? {
            let device = arg(&self.devices.borrow(), idx);
            let data = self.byte_view(bytes, View::Data);
            let event = self.obj(&[
                (S("type"), S("inputreport")),
                (S("device"), device),
                (S("target"), device),
                (S("reportId"), D(id as f64)),
                (S("data"), data),
            ]);
            self.dispatch(device, "inputreport", event)?;
            self.flush()?;
            return Ok(true);
        }
        Ok(false)
    }
}
