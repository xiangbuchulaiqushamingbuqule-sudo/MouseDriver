//! Differential replay of offline test devices supplied by OpenMouse 0.92.0.
//! This test never opens an operating system handle.
use openmouse_native::*;
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    panic::{catch_unwind, resume_unwind, AssertUnwindSafe},
    rc::Rc,
    time::{Duration, Instant},
};
fn val(v: &Value) -> u16 {
    v.as_u64().unwrap_or_default() as u16
}
fn arr(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn collection(d: &Value) -> Collection {
    let mut c = Collection {
        page: val(&d["usagePage"]),
        usage: val(&d["usage"]),
        kind: 1,
        children: arr(&d["children"]).iter().map(collection).collect(),
        fields: vec![],
    };
    for (name, direction) in [
        ("featureReports", Direction::Feature),
        ("inputReports", Direction::Input),
        ("outputReports", Direction::Output),
    ] {
        for r in arr(&d[name]) {
            let items = arr(&r["items"]);
            if items.is_empty() {
                c.fields.push(Field {
                    id: val(&r["reportId"]) as u8,
                    direction,
                    count: 0,
                    bits: 8,
                    constant: false,
                })
            }
            for item in items {
                c.fields.push(Field {
                    id: val(&r["reportId"]) as u8,
                    direction,
                    bits: val(&item["reportSize"]) as u32,
                    count: val(&item["reportCount"]) as u32,
                    constant: item["isConstant"] == true,
                });
            }
        }
    }
    c
}
fn descriptor(d: &Value) -> Interface {
    let collections: Vec<_> = arr(&d["c"]).iter().map(collection).collect();
    Interface {
        vendor: val(&d["v"]),
        product: val(&d["p"]),
        name: d["n"].as_str().unwrap_or("").into(),
        page: collections.first().map_or(0, |c| c.page),
        usage: collections.first().map_or(0, |c| c.usage),
        collections,
    }
}
fn bytes(x: &Value) -> Vec<u8> {
    let s = x.as_str().unwrap_or("");
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
// Stop before inventing a success reply for any simulated setting command.
struct FirstTransfer;
struct Tape {
    probing: Cell<bool>,
    idx: Cell<usize>,
    driver: usize,
    software_id: Cell<u8>,
    steps: Vec<Value>,
    start: Instant,
    failed: RefCell<Option<String>>,
    done: Cell<bool>,
}
struct Replay(Rc<Tape>);
impl Tape {
    fn fail(&self, msg: String) -> ! {
        *self.failed.borrow_mut() = Some(msg);
        resume_unwind(Box::new(()))
    }
    fn advance(
        &self,
        port: usize,
        action: &str,
        id: u8,
        body: Option<&[u8]>,
    ) -> Result<Vec<u8>, String> {
        if self.done.get() {
            return Err("closed".into());
        }
        let i = self.idx.get();
        let Some(op) = self.steps.get(i) else {
            self.fail(format!("extra {action}/{id}"))
        };
        if usize::from(val(&op[4])) != port {
            self.fail(format!("expected interface {} got {port}", val(&op[4])));
        }
        if op[0] != action || val(&op[1]) != u16::from(id) {
            self.fail(format!("expected {}/{} got {action}/{id}", op[0], op[1]))
        }
        self.idx.set(i + 1);
        let mut expected = bytes(&op[2]);
        if self.driver == 31 {
            if let Some(data) = body {
                if !matches!(data[2] & 15, 2 | 3 | 4 | 6 | 9 | 14) {
                    self.fail("Invalid HID++ software ID".into())
                }
                self.software_id.set(data[2] & 15);
            }
            expected[2] = (expected[2] & 0xf0) | self.software_id.get()
        }
        if let Some(data) = body {
            if self.driver == 45 && data.starts_with(&[0x8d, 1, 13, 3]) {
                let ts = u64::from_le_bytes(data[6..14].try_into().unwrap());
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                if ts.abs_diff(now) > 10 {
                    self.fail("Bad RAWM clock".into())
                }
                expected[6..14].copy_from_slice(&data[6..14]);
            }
            if ((22..=26).contains(&self.driver) || self.driver == 69)
                && data.len() == 16
                && data[0] == 1
                && expected.len() == 16
            {
                if data.iter().copied().fold(id, u8::wrapping_add) != 0x55 {
                    self.fail("bad nonce checksum".into())
                }
                expected[5..9].copy_from_slice(&data[5..9]);
                expected[15] = data[15];
            }
            if data != expected.as_slice() {
                let idx = expected
                    .iter()
                    .zip(data)
                    .position(|(a, b)| a != b)
                    .unwrap_or(data.len().min(expected.len()));
                self.fail(format!(
                    "byte {idx}, expected {}B {:?} got {}B {:?}",
                    expected.len(),
                    &expected[..expected.len().min(10)],
                    data.len(),
                    &data[..data.len().min(10)]
                ))
            }
        }
        if self.probing.get() {
            resume_unwind(Box::new(FirstTransfer));
        }
        if let Some(e) = op[3].as_str() {
            return Err(e.into());
        }
        Ok(expected)
    }
}
impl Transport for Replay {
    fn open(&self, _: usize) -> Result<(), String> {
        Ok(())
    }
    fn close(&self, _: usize) {}
    fn send(&self, port: usize, id: u8, feature: bool, body: &[u8]) -> Result<(), String> {
        self.0
            .advance(port, if feature { "f" } else { "o" }, id, Some(body))
            .map(drop)
    }
    fn feature(&self, port: usize, id: u8) -> Result<Vec<u8>, String> {
        self.0.advance(port, "g", id, None)
    }
    fn input_supported(&self, port: usize) -> bool {
        self.0
            .steps
            .iter()
            .any(|s| s[0] == "r" && usize::from(val(&s[4])) == port)
    }
    fn input(&self, port: usize, id: u8) -> Result<Vec<u8>, String> {
        self.0.advance(port, "r", id, None)
    }
    fn poll(&self, ports: &[usize], timeout: Duration) -> Result<Option<Input>, String> {
        let tape = &self.0;
        if tape.done.get() {
            return Ok(None);
        }
        if tape.start.elapsed() > Duration::from_secs(12) {
            tape.fail("stalled".into())
        }
        {
            if let Some(op) = tape.steps.get(tape.idx.get()).filter(|r| r[0] == "i") {
                let id = val(&op[1]) as u8;
                let port = usize::from(val(&op[4]));
                if ports.contains(&port) {
                    return tape
                        .advance(port, "i", id, None)
                        .map(|data| Some((port, id, data)));
                }
            }
            std::thread::sleep(timeout);
        }
        Ok(None)
    }
}
fn change(action: &Value) -> Change {
    match action[0].as_str().unwrap() {
        "dpi" => Change::Dpi(val(&action[1])),
        "rate" => Change::Rate(val(&action[1])),
        "stage" => Change::Select(usize::from(val(&action[1]))),
        "edit" => Change::Set(usize::from(val(&action[1])), val(&action[2])),
        _ => panic!("Unknown action"),
    }
}
fn replay(row: &Value, probe: Option<&Value>) -> Result<(), String> {
    let i = val(&row["id"]) as usize;
    let mut steps = arr(&row["trace"]).to_owned();
    if let Some(p) = probe {
        steps.push(p[2].clone())
    }
    let tape = Rc::new(Tape {
        probing: Cell::new(false),
        idx: Cell::new(0),
        driver: i,
        software_id: Cell::new(0),
        steps,
        start: Instant::now(),
        failed: RefCell::new(None),
        done: Cell::new(false),
    });
    let mut interfaces = vec![descriptor(&row["d"])];
    interfaces.extend(arr(&row["peers"]).iter().map(descriptor));
    let mut s = Session::new(Box::new(Replay(tape.clone())), &interfaces)?;
    s.bind(Candidate {
        interface: 0,
        driver: i,
        score: 0,
    })?;
    let r = catch_unwind(AssertUnwindSafe(|| {
        s.open()?;
        for action in arr(&row["settings"]) {
            s.read()?;
            if action[0] != "live" {
                let outcome = s.change(change(action));
                if row["rejected"] == true {
                    if outcome.is_ok() {
                        return Err("accepted a rejected command".into());
                    }
                } else {
                    outcome?;
                }
            }
        }
        let status = s.read()?;
        if let Some(p) = probe {
            if tape.idx.get() + 1 != tape.steps.len() {
                return Err("Incomplete initial read".into());
            }
            tape.probing.set(true);
            s.change(change(&p[1]))?;
            return Err("No setting command sent".into());
        }
        Ok(status)
    }));
    tape.done.set(true);
    let status = match r {
        Ok(r) => r,
        Err(e) => {
            if e.is::<FirstTransfer>() && probe.is_some() && tape.idx.get() == tape.steps.len() {
                return Ok(());
            }
            if let Some(msg) = tape.failed.borrow().clone() {
                Err(msg)
            } else {
                resume_unwind(e)
            }
        }
    };
    let result = status.map_err(|e| format!("{}/{} {e}", tape.idx.get(), tape.steps.len()))?;
    let mut errors = vec![];
    if tape.idx.get() != tape.steps.len() {
        errors.push(format!("consumed {}/{}", tape.idx.get(), tape.steps.len()))
    }
    for (k, v) in row["expected"].as_object().unwrap() {
        if &result.data[k] != v {
            errors.push(format!("{k} expected {v} got {}", result.data[k]))
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(", "))
    }
}
#[test]
fn reference_status() {
    let path = std::env::var("OM_REPLAY").unwrap_or_else(|_| "tests/traces.json".into());
    let rows: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    if std::env::var_os("OM_REPLAY").is_none() {
        assert_eq!(rows.len(), ENTRIES.len());
        assert!(rows.iter().enumerate().all(|(i, t)| t["id"] == i));
        assert!(rows.windows(2).all(|w| val(&w[0]["id"]) < val(&w[1]["id"])));
    }
    run(&rows, &[]);
}
#[test]
fn alternate_models_and_connections() {
    let variants: Vec<Value> = serde_json::from_slice(include_bytes!("variants.json")).unwrap();
    assert_eq!(variants.len(), 250);
    assert_eq!(
        variants
            .iter()
            .map(|r| val(&r["id"]))
            .collect::<std::collections::HashSet<_>>()
            .len(),
        58
    );
    // Don't allow a split-interface fixture to silently lose its other
    // channel when refreshing test data. These cases depend on both paths.
    for id in [10, 33] {
        assert!(variants.iter().any(|r| r["id"] == id
            && !arr(&r["peers"]).is_empty()
            && arr(&r["trace"]).iter().any(|op| op[4] == 1)));
    }
    run(&variants, &[]);
}
#[test]
fn identity_failure_and_microsoft_input_paths() {
    let cases: Vec<Value> = serde_json::from_slice(include_bytes!("interfaces.json")).unwrap();
    assert_eq!(cases.len(), 3);
    assert_eq!(cases[0]["expected"]["dpi"], 0);
    assert_eq!(cases[0]["expected"]["pollingRateHz"], 0);
    assert!(arr(&cases[1]["trace"])
        .iter()
        .any(|op| op[0] == "r" && op[1] == 39));
    assert!(arr(&cases[2]["trace"])
        .iter()
        .any(|op| op[0] == "i" && op[1] == 39));
    run(&cases, &[]);
}
// Each driver has a packet dictionary. A complete scenario reads status,
// refreshes or attempts a setting (including refusal), then reads again.
#[test]
fn full_sequences() {
    let base: Vec<Value> = serde_json::from_slice(include_bytes!("traces.json")).unwrap();
    let groups: Vec<Value> = serde_json::from_slice(include_bytes!("sequences.json")).unwrap();
    let commands: Vec<Value> = serde_json::from_slice(include_bytes!("commands.json")).unwrap();
    assert_eq!(groups.len(), ENTRIES.len());
    let mut rows = vec![];
    let mut refusals = 0;
    for (id, group) in groups.iter().enumerate() {
        assert_eq!(group["id"], id);
        let items = arr(&group["sequences"]);
        let settings: Vec<_> = commands
            .iter()
            .filter(|r| r[0] == id)
            .map(|r| &r[1])
            .collect();
        assert_eq!(items.len(), settings.len() + 1);
        assert_eq!(
            items.iter().filter(|s| s["command"][0] == "live").count(),
            1
        );
        for cmd in settings {
            assert!(
                items.iter().any(|s| s["command"] == *cmd),
                "missing command {id} {cmd}"
            );
        }
        for item in items {
            let trace: Vec<Value> = arr(&item["packets"])
                .iter()
                .map(|index| arr(&group["ops"])[index.as_u64().unwrap() as usize].clone())
                .collect();
            let rejected = item["rejected"] == true;
            if rejected {
                refusals += 1;
            }
            rows.push(serde_json::json!({
                "id":id,"d":base[id]["d"],"trace":trace,"expected":item["expected"],
                "settings":[item["command"]],"rejected":rejected,
            }));
        }
    }
    assert_eq!(rows.len(), ENTRIES.len() + commands.len());
    assert!(refusals > 0 && refusals < commands.len());
    eprintln!(
        "{} transfers including {refusals} rejected commands",
        rows.iter().map(|r| arr(&r["trace"]).len()).sum::<usize>()
    );
    run(&rows, &[]);
}

#[test]
fn setting_requests() {
    let data = std::fs::read(
        std::env::var("OM_CONTROLS").unwrap_or_else(|_| "tests/commands.json".to_owned()),
    )
    .unwrap();
    let probes: Vec<Value> = serde_json::from_slice(&data).unwrap();
    assert!(!probes.is_empty());
    let rows: Vec<Value> = serde_json::from_slice(include_bytes!("traces.json")).unwrap();
    run(&rows, &probes);
}
fn run(rows: &[Value], probes: &[Value]) {
    let cases = if probes.is_empty() {
        rows.len()
    } else {
        probes.len()
    };
    let outcomes = std::sync::Mutex::new(vec![]);
    let threads = 6;
    std::thread::scope(|pool| {
        for t in 0..threads {
            let out = &outcomes;
            let rows = &rows;
            std::thread::Builder::new()
                .stack_size(16 * 1024 * 1024)
                .spawn_scoped(pool, move || {
                    for index in (t..cases).step_by(threads) {
                        let probe = probes.get(index);
                        let row = &rows[probe.map_or(index, |p| val(&p[0]) as usize)];
                        let i = val(&row["id"]) as usize;
                        if let Err(e) = replay(row, probe) {
                            let action = probe.map_or_else(
                                || format!("#{} {}", index, row["settings"]),
                                |p| p[1].to_string(),
                            );
                            out.lock()
                                .unwrap()
                                .push(format!("{i:03} {} {action} {e}", ENTRIES[i].1))
                        }
                    }
                })
                .unwrap();
        }
    });
    let mut errors = outcomes.into_inner().unwrap();
    errors.sort();
    eprintln!(
        "{}/{} {} matched",
        cases - errors.len(),
        cases,
        if probes.is_empty() {
            "full status replays"
        } else {
            "setting requests"
        }
    );
    for e in &errors {
        eprintln!("{e}")
    }
    assert!(errors.is_empty());
}
