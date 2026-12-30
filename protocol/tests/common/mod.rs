#![allow(dead_code)]
use openmouse_native::*;
use serde_json::Value;
use std::time::Duration;
pub fn catalog() -> Vec<Value> {
    serde_json::from_str(include_str!("../catalog.json")).unwrap()
}
pub fn descriptor(d: &Value) -> Interface {
    let num = |v: &Value| v.as_u64().unwrap() as u16;
    let page = num(&d[2]);
    let usage = num(&d[3]);
    let mut root = Collection {
        page,
        usage,
        kind: 1,
        ..Default::default()
    };
    for report in d[5].as_array().unwrap() {
        for (i, direction) in [Direction::Input, Direction::Output, Direction::Feature]
            .into_iter()
            .enumerate()
        {
            if num(&report[0]) & (1 << i) != 0 {
                root.fields.push(Field {
                    direction,
                    id: num(&report[1]) as u8,
                    bits: 8,
                    count: num(&report[2]) as u32,
                    constant: false,
                })
            }
        }
    }
    let mut collections = vec![root];
    if let Some(extra) = d[6].as_array() {
        for col in extra {
            collections.push(Collection {
                page: num(&col[0]),
                usage: num(&col[1]),
                kind: 1,
                ..Default::default()
            })
        }
    }
    Interface {
        vendor: num(&d[0]),
        product: num(&d[1]),
        page,
        usage,
        name: d[4].as_str().unwrap().to_owned(),
        collections,
    }
}
pub struct Offline;
impl Transport for Offline {
    fn open(&self, _: usize) -> Result<(), String> {
        Err("offline".into())
    }
    fn close(&self, _: usize) {}
    fn send(&self, _: usize, _: u8, _: bool, _: &[u8]) -> Result<(), String> {
        panic!("discovery must not send reports")
    }
    fn feature(&self, _: usize, _: u8) -> Result<Vec<u8>, String> {
        panic!("discovery must not query reports")
    }
    fn poll(&self, _: &[usize], _: Duration) -> Result<Option<Input>, String> {
        Ok(None)
    }
}
