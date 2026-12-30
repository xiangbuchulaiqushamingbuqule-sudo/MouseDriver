mod common;
use common::*;
use openmouse_native::*;
use serde_json::{json, Value};
use std::{
    cell::Cell,
    panic::{catch_unwind, resume_unwind, AssertUnwindSafe},
    rc::Rc,
    time::Duration,
};

// End a simulation at the first hardware boundary. No fabricated response is
// presented to code that could mistake it for a valid configuration page.
struct Capture(Rc<Cell<bool>>);
impl Capture {
    fn record(&self, kind: &str, id: u8, b: &[u8]) -> Result<(), String> {
        if self.0.replace(true) {
            return Err("end".into());
        }
        let mut v = vec![json!(kind), json!(id)];
        v.extend(b.iter().map(|x| json!(x)));
        resume_unwind(Box::new(v))
    }
}
impl Transport for Capture {
    fn open(&self, _: usize) -> Result<(), String> {
        Ok(())
    }
    fn close(&self, _: usize) {}
    fn send(&self, _: usize, id: u8, feature: bool, b: &[u8]) -> Result<(), String> {
        self.record(if feature { "set" } else { "out" }, id, b)
    }
    fn feature(&self, _: usize, id: u8) -> Result<Vec<u8>, String> {
        self.record("get", id, &[])?;
        unreachable!()
    }
    fn poll(&self, _: &[usize], timeout: Duration) -> Result<Option<Input>, String> {
        std::thread::sleep(timeout);
        Ok(None)
    }
}
#[test]
fn passive_clients_match_upstream() {
    let rows = catalog();
    let samples: Value = serde_json::from_str(include_str!("passive.json")).unwrap();
    let expected: Vec<Value> = serde_json::from_str(include_str!("probes.json")).unwrap();
    assert_eq!(samples.as_object().unwrap().len(), 12);
    for (index, row) in rows.iter().enumerate() {
        if !expected[index].is_null() {
            continue;
        }
        let stop = Rc::new(Cell::new(true));
        let mut s = Session::new(Box::new(Capture(stop)), &[descriptor(&row[1])]).unwrap();
        let name = ENTRIES[index].1;
        s.bind(Candidate {
            interface: 0,
            driver: index,
            score: 0,
        })
        .unwrap();
        s.open().unwrap();
        for _ in 0..2 {
            let actual = s.read().unwrap_or_else(|e| panic!("{name}: {e}"));
            for (k, v) in samples[index.to_string()].as_object().unwrap() {
                assert_eq!(&actual.data[k], v, "{name}: {k}")
            }
        }
    }
}
#[test]
fn first_transfers_match_upstream() {
    let expected: Vec<Value> = serde_json::from_str(include_str!("probes.json")).unwrap();
    let rows = catalog();
    let mut errors = Vec::new();
    let mut count = 0;
    assert_eq!(rows.len(), expected.len());
    for (i, row) in rows.iter().enumerate() {
        let Some(bytes) = expected[i].as_array() else {
            continue;
        };
        count += 1;
        let stop = Rc::new(Cell::new(false));
        let mut session =
            Session::new(Box::new(Capture(stop.clone())), &[descriptor(&row[1])]).unwrap();
        session
            .bind(Candidate {
                interface: 0,
                driver: i,
                score: 0,
            })
            .unwrap();
        let r = catch_unwind(AssertUnwindSafe(|| {
            session.open().and_then(|_| session.read())
        }));
        stop.set(true);
        let actual = match r {
            Ok(r) => {
                errors.push(format!("{i}. {} no transfer {:?}", ENTRIES[i].1, r.err()));
                continue;
            }
            Err(e) => match e.downcast::<Vec<Value>>() {
                Ok(v) => v,
                Err(e) => resume_unwind(e),
            },
        };
        match i {
            22..=26 => assert_eq!(
                actual[1..].iter().map(|v| v.as_u64().unwrap()).sum::<u64>() & 255,
                0x55
            ),
            31 => assert!(matches!(actual[4].as_u64(), Some(2 | 3 | 4 | 6 | 9 | 14))),
            45 => {
                let ts = u64::from_le_bytes(std::array::from_fn(|j| {
                    actual[8 + j].as_u64().unwrap() as u8
                }));
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                assert!(now.abs_diff(ts) < 10);
            }
            _ => (),
        }
        if actual.len() != bytes.len()
            || actual
                .iter()
                .zip(bytes)
                .any(|(v, e)| !e.is_null() && e != v)
        {
            let first = actual
                .iter()
                .zip(bytes)
                .position(|(v, e)| !e.is_null() && e != v);
            errors.push(format!(
                "{i}. {} mismatch {first:?} ({} vs {}): {:?} vs {:?}",
                ENTRIES[i].1,
                actual.len(),
                bytes.len(),
                &actual[..actual.len().min(10)],
                &bytes[..bytes.len().min(10)]
            ))
        }
    }
    eprintln!("Checked {count} initial requests");
    assert_eq!(count, 120);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
