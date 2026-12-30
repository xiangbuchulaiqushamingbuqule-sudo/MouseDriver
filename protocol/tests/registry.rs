mod common;
use common::*;
use openmouse_native::*;
#[test]
fn registry_matches_upstream() {
    let rows = catalog();
    assert_eq!(rows.len(), ENTRIES.len());
    let interfaces: Vec<_> = rows.iter().map(|row| descriptor(&row[1])).collect();
    let all = Session::new(Box::new(Offline), &interfaces).unwrap();
    let mut errors = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let id = row[0].as_u64().unwrap() as usize;
        assert_eq!(i, id);
        let name = ENTRIES[id].1;
        assert!(
            VENDORS.contains(&interfaces[i].vendor),
            "{name} missing VID"
        );
        let expected: Vec<(usize, i32)> = serde_json::from_value(row[2].clone()).unwrap();
        let mut found = vec![];
        for (j, entry) in ENTRIES.iter().enumerate() {
            match all.supports(j, i) {
                Ok(Some(score)) => found.push((j, score)),
                Ok(None) => (),
                Err(e) => {
                    errors.push(format!("{} rejected {name} with {e}", entry.1));
                    break;
                }
            }
        }
        if found != expected {
            errors.push(format!("match {name}: {found:?} expected {expected:?}"))
        }
        let mut one = Session::new(Box::new(Offline), &interfaces[i..=i]).unwrap();
        let actual = one.candidates().unwrap();
        let filtered: Vec<_> = actual
            .iter()
            .map(|target| (target.driver, target.score))
            .collect();
        assert_eq!(
            filtered,
            expected.iter().take(1).copied().collect::<Vec<_>>(),
            "vendor prefilter for {name}"
        );
        if let Err(e) = one.bind(Candidate {
            driver: id,
            interface: 0,
            score: 0,
        }) {
            errors.push(format!("create {name}: {e}"));
            continue;
        }
        assert_eq!(
            one.has_magnetic_buttons(),
            matches!(
                name,
                "LamzuHidClient" | "Keychron8kHidClient" | "GWolvesHidClient"
            ),
            "magnetic button capabilities of {name}"
        );
        for method in [
            "readStatus",
            "setDpi",
            "setDpiStageValue",
            "setActiveDpiStage",
            "setPollingRate",
            "setDpiForStage",
            "setDpiForSlot",
        ] {
            let expected = row[3].as_array().unwrap().iter().any(|v| v == method);
            if one.has_method(method) != expected {
                errors.push(format!("method {name}.{method}"))
            }
        }
    }
    errors.dedup();
    assert!(
        errors.is_empty(),
        "{} discrepancies:\n{}",
        errors.len(),
        errors
            .iter()
            .take(24)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
#[test]
fn unknown_interfaces_do_not_match() {
    let info = Interface {
        vendor: 0xffff,
        product: 0x9876,
        page: 0xff01,
        usage: 1,
        ..Default::default()
    };
    assert!(Session::new(Box::new(Offline), &[info])
        .unwrap()
        .candidates()
        .unwrap()
        .is_empty());
}
