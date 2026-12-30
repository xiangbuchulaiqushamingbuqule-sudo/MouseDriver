//! Synthetic fixtures for the standalone OpenMouse Logitech helpers.
use openmouse_native::{
    logitech::{depot::*, *},
    Collection, Input, Interface, Transport,
};
use std::{cell::RefCell, cmp::Ordering, collections::VecDeque, time::Duration};

#[derive(Default)]
struct Receiver {
    queue: RefCell<VecDeque<Input>>,
    opened: RefCell<Vec<usize>>,
    closed: RefCell<Vec<usize>>,
    sent: RefCell<Vec<Vec<u8>>>,
}
impl Transport for Receiver {
    fn open(&self, i: usize) -> Result<(), String> {
        self.opened.borrow_mut().push(i);
        Ok(())
    }
    fn close(&self, i: usize) {
        self.closed.borrow_mut().push(i)
    }
    fn send(&self, i: usize, id: u8, feature: bool, body: &[u8]) -> Result<(), String> {
        assert_eq!((i, id, feature), (0, 0x10, false));
        self.sent.borrow_mut().push(body.to_vec());
        Ok(())
    }
    fn feature(&self, _: usize, _: u8) -> Result<Vec<u8>, String> {
        panic!("unexpected feature request")
    }
    fn poll(&self, ids: &[usize], _: Duration) -> Result<Option<Input>, String> {
        assert_eq!(ids, &[0, 1]);
        Ok(self.queue.borrow_mut().pop_front())
    }
}
fn ports(product: u16) -> Vec<Interface> {
    [1, 2, 3]
        .into_iter()
        .map(|usage| Interface {
            vendor: 0x046d,
            product,
            collections: vec![Collection {
                page: 0xff00,
                usage,
                ..Default::default()
            }],
            ..Default::default()
        })
        .collect()
}
fn empty() -> Input {
    (0, 16, vec![255, 143, 131, 181, 8, 0])
}
fn mouse() -> Input {
    (1, 17, vec![255, 131, 181, 0x51, 0x82])
}

#[test]
fn decode_product_specific_slot_offsets() {
    assert_eq!(
        pairing_request(0xc548, 1),
        Some([255, 131, 181, 0x51, 0, 0])
    );
    assert_eq!(
        pairing_request(0xc54d, 6),
        Some([255, 131, 181, 0x25, 0, 0])
    );
    assert_eq!(pairing_request(0xc548, 0), None);
    assert_eq!(pairing_request(0xc548, 7), None);
    let data = [255, 131, 181, 0x20, 1, 0, 0, 0, 0, 0, 0x48];
    assert_eq!(
        pairing_reply(0xc54d, 1, 17, &data),
        Some(SlotReply::Occupied(Kind::Trackball))
    );
    assert_eq!(pairing_reply(0xc54d, 2, 17, &data), None);
    assert_eq!(pairing_reply(0xc54d, 1, 17, &data[..10]), None);
    assert_eq!(
        pairing_reply(0xc548, 1, 16, &[255, 143, 131, 181, 7]),
        Some(SlotReply::Failed)
    );
    assert!(
        Kind::Trackball.is_pointing()
            && Kind::Touchpad.is_pointing()
            && !Kind::Keyboard.is_pointing()
    );
}

#[test]
fn split_receiver_returns_only_a_complete_table() {
    let fake = Receiver::default();
    fake.queue.borrow_mut().extend([
        (1, 17, vec![1, 2, 3]),
        mouse(),
        empty(),
        (1, 17, vec![255, 131, 181, 0x53, 0x11]),
        empty(),
        empty(),
        empty(),
    ]);
    let answer = read_pairings(&fake, &ports(0xc548), &[0], RECEIVER_PAIRING_TIMEOUT).unwrap();
    assert_eq!(
        answer,
        vec![
            Pairing {
                slot: 1,
                kind: Kind::Mouse
            },
            Pairing {
                slot: 3,
                kind: Kind::Keyboard
            }
        ]
    );
    assert_eq!(*fake.opened.borrow(), [1]);
    assert_eq!(*fake.closed.borrow(), [1]);
    assert_eq!(fake.sent.borrow().len(), 6);
    assert_eq!(fake.sent.borrow()[5], [255, 131, 181, 0x56, 0, 0]);
    for events in [
        vec![mouse()],
        vec![mouse(), (0, 16, vec![255, 143, 131, 181, 7])],
        vec![empty(); 6],
    ] {
        let test = Receiver::default();
        test.queue.borrow_mut().extend(events);
        assert_eq!(
            read_pairings(&test, &ports(0xc548), &[], RECEIVER_PAIRING_TIMEOUT),
            None
        );
        assert_eq!(*test.opened.borrow(), [0, 1]);
        assert_eq!(*test.closed.borrow(), [0, 1]);
    }
}

#[test]
fn parse_depot_and_resolve_the_right_binary() {
    assert_eq!(FEATURE_ID, 0xd0);
    let mut data = vec![0x10, 1, 0x17, 0x20];
    let index = br#"{"files":[{"name":"fallback.img"},{"name":"model.dfu"}]}"#;
    for field in [index.as_slice(), &[1, 2], &[4, 5, 6]] {
        data.extend((field.len() as u32).to_le_bytes());
        data.extend(field);
    }
    for n in 0..data.len() {
        assert!(parse_archive(&data[..n]).is_err())
    }
    let files = parse_archive(&data).unwrap();
    let manifest = r#"{"resources":[{"key":"blob","src":"model.dfu"}]}"#;
    assert_eq!(
        resolve_binary(&files, Some(manifest), Some("blob")).unwrap(),
        [4, 5, 6]
    );
    assert_eq!(resolve_binary(&files, None, None).unwrap(), [1, 2]);
    data.push(255);
    assert!(parse_archive(&data).is_err());
    let pkg=Package::parse(r#"{"contents":[{"version":"1.12.3","binaryFileKey":{"key":"blob","hash":"test"},"interfaceInfos":[{"interfaceId":"046D_c094"},{"interfaceId":"046d_C094"}],"startBlockers":["BLOCKER_CONNECT_USB",3]}],"updateRequired":true}"#).unwrap();
    let item = pkg.for_interface("046D_C094").unwrap();
    assert_eq!(item.interfaces, ["046d_c094"]);
    assert!(pkg.rules.required);
    assert_eq!(item.rules.blockers, ["BLOCKER_CONNECT_USB"]);
    assert_eq!(item.key.as_deref(), Some("blob"));
    assert!(pkg.for_interface("046d_ffff").is_none());
    assert_eq!(compare_versions(&item.version, "1.9.7"), Ordering::Greater);
    assert_eq!(compare_versions("01.2.0-beta", "1.2"), Ordering::Equal);
    assert_eq!(compare_versions("1.2", "1.2.1"), Ordering::Less);
    for text in ["", r#"{}"#, r#"{"contents":[{"version":""}]}"#] {
        assert!(Package::parse(text).is_err())
    }
}

#[derive(Default)]
struct MemoryOnly(Vec<String>);
impl Bootloader for MemoryOnly {
    fn enter(&mut self) -> Result<(), String> {
        self.0.push("start".into());
        Ok(())
    }
    fn erase(&mut self) -> Result<(), String> {
        self.0.push("erase".into());
        Ok(())
    }
    fn write_block(&mut self, n: usize, b: &[u8]) -> Result<(), String> {
        self.0.push(format!("{n} {}", b.len()));
        Ok(())
    }
    fn await_complete(&mut self) -> Result<(), String> {
        self.0.push("complete".into());
        Ok(())
    }
}
#[test]
fn all_preconditions_precede_the_first_transport_operation() {
    let mut sink = MemoryOnly::default();
    let mut content = Content::default();
    content.rules.blockers.push("BLOCKER_CONNECT_USB".into());
    let valid = Preconditions {
        confirmed: true,
        hash_verified: true,
        wired: true,
    };
    let data = [1, 2, 3, 4, 5];
    for (gates, n, bytes) in [
        (
            Preconditions {
                confirmed: false,
                ..valid
            },
            2,
            data.as_slice(),
        ),
        (
            Preconditions {
                hash_verified: false,
                ..valid
            },
            2,
            &data,
        ),
        (
            Preconditions {
                wired: false,
                ..valid
            },
            2,
            &data,
        ),
        (valid, 0, &data),
        (valid, 2, &[][..]),
    ] {
        assert!(stream(&mut sink, &content, bytes, gates, n, |_, _| panic!()).is_err());
        assert!(sink.0.is_empty());
    }
    let mut progress = vec![];
    stream(&mut sink, &content, &data, valid, 2, |written, total| {
        progress.push((written, total))
    })
    .unwrap();
    assert_eq!(progress, [(2, 5), (4, 5), (5, 5)]);
    assert_eq!(sink.0, ["start", "erase", "0 2", "2 2", "4 1", "complete"]);
}
