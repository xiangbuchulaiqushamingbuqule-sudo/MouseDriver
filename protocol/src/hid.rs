use super::*;

/// Sends and unsolicited input carry the report ID separately. A synchronous
/// GET returns the complete device reply, including a numbered report prefix.
/// A native backend supplies only sibling collections on one physical device.
pub trait Transport {
    fn open(&self, device: usize) -> Result<(), String>;
    fn close(&self, device: usize);
    fn send(&self, device: usize, id: u8, feature: bool, body: &[u8]) -> Result<(), String>;
    fn feature(&self, device: usize, id: u8) -> Result<Vec<u8>, String>;
    fn input_supported(&self, _device: usize) -> bool {
        false
    }
    fn input(&self, _device: usize, _id: u8) -> Result<Vec<u8>, String> {
        Err("Synchronous input is unavailable".into())
    }
    fn poll(&self, devices: &[usize], timeout: Duration) -> Result<Option<Input>, String>;
}
pub type Input = (usize, u8, Vec<u8>);
#[derive(Default, Debug, Clone)]
pub struct Interface {
    pub vendor: u16,
    pub product: u16,
    pub name: String,
    pub page: u16,
    pub usage: u16,
    pub collections: Vec<Collection>,
}
#[derive(Default, Debug, Clone)]
pub struct Collection {
    pub page: u16,
    pub usage: u16,
    pub kind: u8,
    pub children: Vec<Collection>,
    pub fields: Vec<Field>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Input,
    Output,
    Feature,
}
#[derive(Clone, Debug)]
pub struct Field {
    pub id: u8,
    pub direction: Direction,
    pub bits: u32,
    pub count: u32,
    pub constant: bool,
}
impl Collection {
    pub fn bytes(&self, dir: Direction, id: u8) -> Option<usize> {
        let mut bits = 0usize;
        self.visit(&mut |f| {
            if f.id == id && f.direction == dir {
                bits = bits.saturating_add((f.bits as usize).saturating_mul(f.count as usize))
            }
        });
        (bits > 0).then_some(bits.div_ceil(8))
    }
    pub fn visit(&self, f: &mut impl FnMut(&Field)) {
        for item in &self.fields {
            f(item)
        }
        for child in &self.children {
            child.visit(f)
        }
    }
    fn value(&self, c: &Ctx) -> V {
        let reports = |dir| {
            let mut groups: Vec<(u8, Vec<V>)> = Vec::new();
            self.visit(&mut |f| {
                if f.direction != dir {
                    return;
                }
                let item = c.obj(&[
                    (S("reportCount"), D(f.count as f64)),
                    (S("reportSize"), D(f.bits as f64)),
                    (S("isConstant"), B(f.constant)),
                ]);
                if let Some(g) = groups.iter_mut().find(|g| g.0 == f.id) {
                    g.1.push(item)
                } else {
                    groups.push((f.id, vec![item]))
                }
            });
            c.list(
                &groups
                    .into_iter()
                    .map(|(id, items)| {
                        c.obj(&[(S("reportId"), D(id as f64)), (S("items"), c.list(&items))])
                    })
                    .collect::<Vec<_>>(),
            )
        };
        c.obj(&[
            (S("usagePage"), D(self.page as f64)),
            (S("usage"), D(self.usage as f64)),
            (S("type"), D(self.kind as f64)),
            (
                S("children"),
                c.list(&self.children.iter().map(|x| x.value(c)).collect::<Vec<_>>()),
            ),
            (S("inputReports"), reports(Direction::Input)),
            (S("outputReports"), reports(Direction::Output)),
            (S("featureReports"), reports(Direction::Feature)),
        ])
    }
}
impl Ctx {
    pub(super) fn attach(&self, info: &Interface) -> V {
        let index = self.devices.borrow().len();
        let d = self.alloc(Kind::Hardware(index));
        let collections = self.list(
            &info
                .collections
                .iter()
                .map(|col| col.value(self))
                .collect::<Vec<_>>(),
        );
        let name = self.text(&info.name);
        self.edit(d, |n| {
            for (k, v) in [
                ("vendorId", D(info.vendor as f64)),
                ("productId", D(info.product as f64)),
                ("productName", name),
                ("usagePage", D(info.page as f64)),
                ("usage", D(info.usage as f64)),
                ("opened", B(false)),
                ("collections", collections),
            ] {
                n.set(k, v)
            }
        });
        self.devices.borrow_mut().push(d);
        d
    }
    pub(super) fn hardware_id(&self, v: V) -> Option<usize> {
        self.inspect(v, |n| match n.kind {
            Kind::Hardware(i) => Some(i),
            _ => None,
        })
        .flatten()
    }
    pub(super) fn hardware(&self, i: usize, v: V, method: &str, a: &[V]) -> R {
        if matches!(method, "addEventListener" | "removeEventListener") {
            return self.listener(v, method, a);
        }
        let r = (|| -> R {
            let opened = self.truth(self.get(v, S("opened"))?);
            if method == "open" {
                if !opened {
                    self.io.open(i).map_err(|e| self.error(e))?;
                    self.set(v, S("opened"), B(true))?;
                }
                return Ok(U);
            }
            if method == "close" {
                if opened {
                    self.io.close(i);
                    self.set(v, S("opened"), B(false))?;
                }
                return Ok(U);
            }
            if !opened {
                return Err(self.error("Device not open"));
            }
            let id = match arg(a, 0) {
                D(n) if n.fract() == 0. && (0.0..=255.0).contains(&n) => n as u8,
                _ => return Err(self.error("Invalid report ID")),
            };
            match method {
                "sendReport" | "sendFeatureReport" => {
                    let data = self.bytes(arg(a, 1))?;
                    self.io
                        .send(i, id, method == "sendFeatureReport", &data)
                        .map_err(|e| self.error(e))?;
                    // One send can yield a burst of telemetry (Finalmouse
                    // wakeAll) or several acknowledgements on a second path.
                    // Drain only immediately ready frames. Bound the loop so
                    // a continuously reporting device cannot starve commands.
                    if self.events.borrow().listening() {
                        for _ in 0..32 {
                            if !self.poll_input(Duration::ZERO)? {
                                break;
                            }
                        }
                    }
                    Ok(U)
                }
                "receiveFeatureReport" | "receiveInputReport" => {
                    let data = if method == "receiveInputReport" {
                        self.io.input(i, id)
                    } else {
                        self.io.feature(i, id)
                    }
                    .map_err(|e| self.error(e))?;
                    Ok(self.byte_view(data, View::Data))
                }
                _ => Err(self.fault(format!("Unknown transport operation {method}"))),
            }
        })();
        Ok(self.ready(r))
    }
}
