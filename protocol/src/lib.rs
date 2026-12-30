//! Native ports of the OpenMouse 0.92.0 protocol clients.
//! Only compiled Rust code can register a function. The module tables are lazy:
//! enumerating a Razer does not instantiate the profiles of the other brands.
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, VecDeque},
    rc::Rc,
    time::{Duration, Instant},
};
use V::*;
mod builtins;
mod client;
mod collections;
mod events;
mod hid;
pub mod logitech;
mod value;
#[rustfmt::skip]
mod translated;

pub use client::*;
pub use hid::*;
pub use translated::{ENTRIES, VENDORS};

type Code = fn(&Ctx, V, &[V], &[V]) -> R;
type R<T = V> = Result<T, V>;
type Module = fn(&Ctx) -> R;
const MAX_ITEMS: usize = 1 << 20;
const MAX_STEPS: usize = 2_000_000;
const MAX_DEPTH: usize = 96;

#[derive(Debug, Copy, Clone, PartialEq, Default)]
enum V {
    #[default]
    U,
    Null,
    B(bool),
    D(f64),
    S(&'static str),
    Built(&'static str),
    Id(usize),
}
impl V {
    fn nil(self) -> bool {
        matches!(self, U | Null)
    }
    fn undef(self) -> bool {
        matches!(self, U)
    }
}
fn store(cell: &Cell<V>, value: V) -> V {
    cell.set(value);
    value
}
fn arg(a: &[V], i: usize) -> V {
    a.get(i).copied().unwrap_or(U)
}
enum Flow {
    Next,
    Return(V),
    Break,
    Continue,
}
#[derive(Clone, Copy, PartialEq)]
enum View {
    Unsigned,
    Signed,
    Data,
}
#[derive(Clone, Copy)]
struct Span {
    buffer: V,
    start: usize,
    len: usize,
    view: View,
}

type Method = (bool, bool, &'static str, V);
enum Kind {
    Empty,
    Plain,
    Slot(V),
    Text(String),
    List(Vec<V>),
    Buffer(Vec<u8>),
    View(Span),
    Map(Vec<(V, V)>),
    Set(Vec<V>),
    Pattern(&'static str, &'static str),
    Function(Code, bool, Option<V>, Rc<[V]>),
    Bound(V, V, Rc<[V]>),
    Class(&'static str, V, V, V, Vec<Method>),
    Promise(Option<R>),
    Resolve(V, bool),
    Hardware(usize),
    LocalTime([u16; 8]),
    Signal,
    Controller,
}
struct Node {
    kind: Kind,
    class: V,
    props: Vec<(String, V)>,
}
impl Node {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            class: U,
            props: vec![],
        }
    }
    fn field(&self, k: &str) -> Option<V> {
        self.props.iter().find(|(s, _)| s == k).map(|p| p.1)
    }
    fn set(&mut self, k: &str, v: V) {
        if let Some(p) = self.props.iter_mut().find(|(s, _)| s == k) {
            p.1 = v
        } else {
            self.props.push((k.to_owned(), v))
        }
    }
    fn edges(&self, q: &mut Vec<V>) {
        q.push(self.class);
        q.extend(self.props.iter().map(|p| p.1));
        match &self.kind {
            Kind::Slot(v) | Kind::Resolve(v, _) => q.push(*v),
            Kind::List(items) | Kind::Set(items) => q.extend(items),
            Kind::Map(pairs) => {
                for &(k, v) in pairs {
                    q.extend([k, v])
                }
            }
            Kind::View(span) => q.push(span.buffer),
            Kind::Function(_, _, this, caps) => {
                q.extend(this);
                q.extend(caps.iter())
            }
            Kind::Bound(f, v, args) => {
                q.extend([*f, *v]);
                q.extend(args.iter())
            }
            Kind::Class(_, base, init, ctor, methods) => {
                q.extend([*base, *init, *ctor]);
                q.extend(methods.iter().map(|p| p.3))
            }
            Kind::Promise(Some(Ok(v) | Err(v))) => q.push(*v),
            _ => (),
        }
    }
}
#[derive(Default)]
struct Arena {
    nodes: Vec<Node>,
    free: Vec<usize>,
}
impl Arena {
    fn insert(&mut self, kind: Kind) -> V {
        let n = Node::new(kind);
        if let Some(i) = self.free.pop() {
            self.nodes[i] = n;
            Id(i)
        } else {
            let i = self.nodes.len();
            self.nodes.push(n);
            Id(i)
        }
    }
    // Collect between transactions only. This releases even cyclic callback graphs.
    fn collect(&mut self, mut roots: Vec<V>) {
        let mut live = vec![false; self.nodes.len()];
        while let Some(v) = roots.pop() {
            if let Id(i) = v {
                if !live[i] {
                    live[i] = true;
                    self.nodes[i].edges(&mut roots)
                }
            }
        }
        self.free.clear();
        self.nodes
            .truncate(live.iter().rposition(|a| *a).map_or(0, |i| i + 1));
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if !live[i] {
                *node = Node::new(Kind::Empty);
                self.free.push(i)
            }
        }
        if self.nodes.capacity() > 4 * self.nodes.len().max(2048) {
            self.nodes.shrink_to_fit()
        }
    }
}
struct Ctx {
    heap: RefCell<Arena>,
    constants: RefCell<HashMap<(&'static str, &'static str), V>>,
    initialized: RefCell<HashMap<&'static str, R>>,
    depth: Cell<usize>,
    steps: Cell<usize>,
    deadline: Cell<Instant>,
    events: RefCell<events::Events>,
    io: Box<dyn Transport>,
    devices: RefCell<Vec<V>>,
    started: Instant,
    storage: RefCell<HashMap<String, String>>,
    faults: RefCell<Vec<String>>,
}
impl Ctx {
    fn new(io: Box<dyn Transport>) -> Self {
        let now = Instant::now();
        Self {
            heap: Default::default(),
            constants: Default::default(),
            initialized: Default::default(),
            depth: Cell::new(0),
            steps: Cell::new(0),
            deadline: Cell::new(now + Duration::from_secs(30)),
            events: Default::default(),
            io,
            devices: Default::default(),
            started: now,
            storage: Default::default(),
            faults: Default::default(),
        }
    }
    fn collect(&self, roots: &[V]) {
        let mut q = roots.to_vec();
        q.extend(self.constants.borrow().values());
        q.extend(self.devices.borrow().iter());
        self.events.borrow().edges(&mut q);
        self.heap.borrow_mut().collect(q);
    }
    fn begin(&self, timeout: Duration) {
        self.steps.set(0);
        self.deadline.set(Instant::now() + timeout);
        self.faults.borrow_mut().clear();
    }
    fn step(&self) -> R<()> {
        let steps = self.steps.get() + 1;
        self.steps.set(steps);
        if steps > MAX_STEPS {
            return Err(S("HID transaction operation limit reached"));
        }
        if steps % 128 == 0 && Instant::now() > self.deadline.get() {
            return Err(S("HID transaction timed out"));
        }
        Ok(())
    }
    fn fault(&self, text: String) -> V {
        let mut errors = self.faults.borrow_mut();
        if errors.len() < 8 {
            errors.push(text.clone())
        }
        self.text(text)
    }
    fn alloc(&self, kind: Kind) -> V {
        self.heap.borrow_mut().insert(kind)
    }
    fn inspect<T>(&self, v: V, f: impl FnOnce(&Node) -> T) -> Option<T> {
        if let Id(i) = v {
            Some(f(&self.heap.borrow().nodes[i]))
        } else {
            None
        }
    }
    fn edit<T>(&self, v: V, f: impl FnOnce(&mut Node) -> T) -> Option<T> {
        if let Id(i) = v {
            Some(f(&mut self.heap.borrow_mut().nodes[i]))
        } else {
            None
        }
    }
    fn slot(&self, v: V) -> V {
        self.alloc(Kind::Slot(v))
    }
    fn val(&self, v: V) -> V {
        self.inspect(v, |n| if let Kind::Slot(x) = n.kind { x } else { U })
            .unwrap_or(U)
    }
    fn assign(&self, slot: V, v: V) -> V {
        self.edit(slot, |n| n.kind = Kind::Slot(v));
        v
    }
    fn define(&self, m: &'static str, k: &'static str, v: V) -> V {
        self.constants.borrow_mut().insert((m, k), v);
        v
    }
    fn load(&self, m: &'static str, init: Module, k: &'static str) -> R {
        let status = self.initialized.borrow().get(m).copied();
        if let Some(r) = status {
            r?;
        } else {
            self.initialized.borrow_mut().insert(m, Ok(U));
            let r = init(self);
            self.initialized.borrow_mut().insert(m, r);
            r?;
        }
        self.constants
            .borrow()
            .get(&(m, k))
            .copied()
            .ok_or_else(|| self.fault(format!("Unknown protocol constant {m}.{k}")))
    }
    fn func(&self, code: Code, async_: bool, this: Option<V>, caps: &[V]) -> V {
        self.alloc(Kind::Function(code, async_, this, caps.into()))
    }
    fn class(
        &self,
        name: &'static str,
        parent: V,
        init: V,
        constructor: V,
        methods: &[Method],
    ) -> V {
        self.alloc(Kind::Class(
            name,
            parent,
            init,
            constructor,
            methods.to_vec(),
        ))
    }
    fn class_parts(&self, k: V) -> R<(V, V, V)> {
        self.inspect(k, |n| match n.kind {
            Kind::Class(_, p, i, f, _) => Some((p, i, f)),
            _ => None,
        })
        .flatten()
        .ok_or(S("Unknown class"))
    }
    fn base(&self, k: V, this: V, a: &[V]) -> R {
        let (parent, init, _) = self.class_parts(k)?;
        self.construct(parent, this, a)?;
        if !init.undef() {
            self.call(init, this, &[])?;
        }
        Ok(this)
    }
    fn construct(&self, k: V, this: V, a: &[V]) -> R {
        if let Built(name) = k {
            self.set(this, S("name"), S(name))?;
            self.set(this, S("message"), arg(a, 0))?;
            return Ok(this);
        }
        let (parent, init, f) = self.class_parts(k)?;
        if parent.undef() {
            if !init.undef() {
                self.call(init, this, &[])?;
            }
        } else if f.undef() {
            self.base(k, this, a)?;
        }
        if !f.undef() {
            let r = self.call(f, this, a)?;
            if matches!(r, Id(_)) && self.typeof_(r) == "object" {
                return Ok(r);
            }
        }
        Ok(this)
    }
    fn new_(&self, k: V, args: &[V]) -> R {
        if let Built(name) = k {
            return self.builtin(name, args);
        }
        let instance = self.obj(&[]);
        self.edit(instance, |n| n.class = k);
        self.construct(k, instance, args)
    }
    fn super_get(&self, k: V, this: V, key: V) -> R {
        self.lookup(self.class_parts(k)?.0, this, &self.string(key), false)
    }
    fn lookup(&self, mut k: V, this: V, key: &str, is_static: bool) -> R {
        while let Id(_) = k {
            let (parent, member) = self
                .inspect(k, |n| {
                    if let Kind::Class(_, p, _, _, methods) = &n.kind {
                        if is_static {
                            if let Some(v) = n.field(key) {
                                return (*p, Some((false, v)));
                            }
                        }
                        (
                            *p,
                            methods
                                .iter()
                                .find(|(s, _, name, _)| *s == is_static && *name == key)
                                .map(|(_, get, _, v)| (*get, *v)),
                        )
                    } else {
                        (U, None)
                    }
                })
                .unwrap();
            match member {
                Some((true, f)) => return self.call(f, this, &[]),
                Some((false, f)) => return Ok(f),
                _ => k = parent,
            }
        }
        Ok(U)
    }
    fn call(&self, f: V, this: V, a: &[V]) -> R {
        self.step()?;
        let depth = self.depth.get();
        if depth >= MAX_DEPTH {
            return Err(S("Protocol callback recursion limit"));
        }
        self.depth.set(depth + 1);
        let result = self.invoke(f, this, a);
        self.depth.set(depth);
        result
    }
    fn invoke(&self, f: V, this: V, a: &[V]) -> R {
        if let Built(name) = f {
            return self.builtin(name, a);
        }
        let Id(i) = f else {
            return Err(self.fault(format!("Not callable: {}", self.string(f))));
        };
        let heap = self.heap.borrow();
        match &heap.nodes[i].kind {
            Kind::Function(code, is_async, lex, caps) => {
                let (code, is_async, this, caps) =
                    (*code, *is_async, lex.unwrap_or(this), caps.clone());
                drop(heap);
                let r = code(self, this, a, &caps);
                if is_async {
                    Ok(self.ready(r))
                } else {
                    r
                }
            }
            Kind::Bound(fn_, obj, pre) => {
                let (func, obj, mut all) = (*fn_, *obj, pre.to_vec());
                drop(heap);
                all.extend(a);
                self.call(func, obj, &all)
            }
            Kind::Resolve(p, reject) => {
                let (p, reject) = (*p, *reject);
                drop(heap);
                let result = arg(a, 0);
                self.settle(p, if reject { Err(result) } else { Ok(result) });
                Ok(U)
            }
            _ => {
                drop(heap);
                Err(self.fault(format!("Invalid callback: {}", self.string(f))))
            }
        }
    }
}
