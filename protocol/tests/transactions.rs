mod common;
use common::*;
use openmouse_native::*;
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    time::Duration,
};

fn bind(vendor: u16, product: u16, io: impl Transport + 'static) -> Session {
    let row = catalog()
        .into_iter()
        .find(|r| r[1][0] == vendor && r[1][1] == product)
        .unwrap();
    let mut s = Session::new(Box::new(io), &[descriptor(&row[1])]).unwrap();
    let candidate = s.candidates().unwrap()[0];
    assert_eq!(row[0], candidate.driver);
    s.bind(candidate).unwrap();
    s.open().unwrap();
    s
}
struct X13(Rc<RefCell<Vec<u8>>>);
impl Transport for X13 {
    fn open(&self, _: usize) -> Result<(), String> {
        Ok(())
    }
    fn close(&self, _: usize) {}
    fn send(&self, _: usize, id: u8, feature: bool, b: &[u8]) -> Result<(), String> {
        assert!(feature);
        assert_eq!(id, 3);
        assert_eq!(b.len(), 39);
        self.0.borrow_mut().copy_from_slice(b);
        Ok(())
    }
    fn feature(&self, _: usize, id: u8) -> Result<Vec<u8>, String> {
        assert_eq!(id, 3);
        Ok([&[id][..], self.0.borrow().as_slice()].concat())
    }
    fn poll(&self, _: &[usize], _: Duration) -> Result<Option<Input>, String> {
        Ok(None)
    }
}
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
#[test]
fn x13_settings_preserve_untouched_fields() {
    // OpenMouse drivers/redgear/status-fixture.js, stored without the feature ID.
    let mut original =
        hex("05033100ff00000102030405060700ff000000ff000000ffffff0000ffffff00ffffffff000000");
    let bytes = Rc::new(RefCell::new(original.clone()));
    let mut session = bind(0x1b80, 46098, X13(bytes.clone()));
    let first = session.read().unwrap();
    assert_eq!(first.data["dpi"], 4000);
    assert_eq!(first.data["pollingRateHz"], 1000);
    assert!(first.select && first.rate && !first.edit);
    assert!(session.change(Change::Select(8)).is_err());
    assert_eq!(*bytes.borrow(), original);
    session.read().unwrap();
    session.change(Change::Select(1)).unwrap();
    original[0] = 1;
    assert_eq!(*bytes.borrow(), original);
    assert_eq!(session.read().unwrap().data["dpi"], 800);
    session.change(Change::Rate(125)).unwrap();
    original[1] = 0;
    assert_eq!(*bytes.borrow(), original);
    assert_eq!(session.read().unwrap().data["pollingRateHz"], 125);
}
#[derive(Default)]
struct Retro {
    inbox: RefCell<VecDeque<Vec<u8>>>,
    active: Cell<u8>,
    rate: Cell<u8>,
    second: Cell<u16>,
    link: Rc<Cell<bool>>,
}
impl Transport for Retro {
    fn open(&self, _: usize) -> Result<(), String> {
        Ok(())
    }
    fn close(&self, _: usize) {}
    fn send(&self, _: usize, id: u8, feature: bool, b: &[u8]) -> Result<(), String> {
        assert!(!feature);
        assert_eq!(id, 0);
        assert_eq!(b.len(), 64);
        let mut reply = vec![0; 64];
        reply[..4].copy_from_slice(&b[..4]);
        reply[3] |= 0x10;
        if b[0] == 6 {
            reply[0] = 0x26;
            reply[4] = self.link.get() as u8;
        } else {
            assert!(self.link.get());
            let mut ack = reply.clone();
            ack[0] = 0x21;
            self.inbox.borrow_mut().push_back(ack);
            match (b[2], b[3]) {
                (0x12, 1) => {
                    reply[4] = 6;
                    reply[5] = self.active.get();
                    reply[6..8].copy_from_slice(
                        &if self.active.get() == 0 {
                            400u16
                        } else {
                            self.second.get()
                        }
                        .to_le_bytes(),
                    );
                }
                (0x28, 1) => {
                    reply[4] = b[4];
                    reply[5] = 5;
                    reply[6..8].copy_from_slice(&400u16.to_le_bytes());
                    reply[10..12].copy_from_slice(&self.second.get().to_le_bytes());
                }
                (0x0d, 1) => {
                    reply[4] = 2;
                    reply[5] = self.rate.get();
                    reply[8..12].copy_from_slice(&[125, 0, 232, 3]);
                }
                (0x12, 4) => {
                    assert_eq!(b[4], 6);
                    self.active.set(b[5]);
                }
                (0x28, 4) => {
                    assert_eq!(b[5], 5);
                    self.second.set(u16::from_le_bytes([b[10], b[11]]));
                }
                (0x0d, 4) => {
                    assert_eq!(&b[10..14], &[125, 0, 232, 3]);
                    self.rate.set(b[5]);
                }
                (0x26 | 0x25 | 4, 1) => reply[4] = 1,
                _ => panic!("Unexpected request {:?}", &b[..8]),
            }
        }
        self.inbox.borrow_mut().push_back(reply);
        Ok(())
    }
    fn feature(&self, _: usize, _: u8) -> Result<Vec<u8>, String> {
        unreachable!()
    }
    fn poll(&self, _: &[usize], _: Duration) -> Result<Option<Input>, String> {
        Ok(self.inbox.borrow_mut().pop_front().map(|b| (0, 0, b)))
    }
}
#[test]
fn retro_r8_roundtrip_and_sleep() {
    let link = Rc::new(Cell::new(true));
    let mut s = bind(
        0x2dc8,
        0x5206,
        Retro {
            link: link.clone(),
            second: Cell::new(1600),
            ..Default::default()
        },
    );
    let st = s.read().unwrap();
    assert_eq!(st.data["dpiStages"], json!([400, 1600]));
    assert_eq!(st.data["pollingRateHz"], 125);
    assert!(st.edit && st.rate && st.select);
    assert!(s.change(Change::Set(1, 1234)).is_err());
    s.read().unwrap();
    s.change(Change::Select(1)).unwrap();
    let st = s.read().unwrap();
    assert_eq!(st.data["activeDpiStage"], 1);
    assert_eq!(st.data["dpi"], 1600);
    s.change(Change::Set(1, 1800)).unwrap();
    assert_eq!(s.read().unwrap().data["dpi"], 1800);
    s.change(Change::Rate(1000)).unwrap();
    assert_eq!(s.read().unwrap().data["pollingRateHz"], 1000);
    link.set(false);
    let offline = s.read().unwrap();
    assert_eq!(offline.data["ui"]["receiverOnly"], true);
    assert!(!offline.rate && !offline.select && !offline.edit);
    assert!(s.change(Change::Select(0)).is_err());
    link.set(true);
    assert_eq!(s.read().unwrap().data["dpi"], 1800);
}
