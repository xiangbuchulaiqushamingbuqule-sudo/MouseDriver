// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/logitech/bolt.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_logitech_bolt","anyCollection",c.func(v_anyCollection_1,false,None,&[]));
c.define("m_drivers_logitech_bolt","hasHidppShortCollection",c.func(v_hasHidppShortCollection_6,false,None,&[]));
c.define("m_drivers_logitech_bolt","hasHidppLongCollection",c.func(v_hasHidppLongCollection_10,false,None,&[]));
c.define("m_drivers_logitech_bolt","hasHidppBluetoothCollection",c.func(v_hasHidppBluetoothCollection_14,false,None,&[]));
c.define("m_drivers_logitech_bolt","boltSupportScore",c.func(v_boltSupportScore_18,false,None,&[]));
c.define("m_drivers_logitech_bolt","collapseBoltPeers",c.func(v_collapseBoltPeers_21,false,None,&[]));
c.define("m_drivers_logitech_bolt","hidppIndexCandidates",c.func(v_hidppIndexCandidates_28,false,None,&[]));
c.define("m_drivers_logitech_bolt","classifyHidpp20Probe",c.func(v_classifyHidpp20Probe_32,false,None,&[]));
c.define("m_drivers_logitech_bolt","resolveBoltReportDevice",c.func(v_resolveBoltReportDevice_35,false,None,&[]));
c.define("m_drivers_logitech_bolt","BOLT_INDEX_PROBE_TIMEOUT_MS",D(800.0));
Ok(U)
}
// callback @ 12
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_matches_3=caps[0];
let v_collection_5=Cell::new(U);
store(&v_collection_5,arg(args,0));
Ok({let left=c.call(c.val(v_matches_3),U,&[v_collection_5.get()])?;if !c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"anyCollection")?,U,&[c.get(v_collection_5.get(),S("children"))?,c.val(v_matches_3)])?}else{left}})
}
// anyCollection @ 11
fn v_anyCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
let v_matches_3=c.slot(U);
store(&v_collections_2,arg(args,0));
c.assign(v_matches_3,arg(args,1));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_4,false,Some(this),&[v_matches_3])])?);
}
Ok(U)
}
// callback @ 16
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_9.get(),S("usage"))?,D(1.0)))}else{left}})
}
// hasHidppShortCollection @ 15
fn v_hasHidppShortCollection_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=Cell::new(U);
store(&v_device_7,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"anyCollection")?,U,&[c.get(v_device_7.get(),S("collections"))?,c.func(v_callback_8,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 20
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_13.get(),S("usagePage"))?,c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_13.get(),S("usage"))?,D(2.0)))}else{left}})
}
// hasHidppLongCollection @ 19
fn v_hasHidppLongCollection_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"anyCollection")?,U,&[c.get(v_device_11.get(),S("collections"))?,c.func(v_callback_12,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 30
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_17=Cell::new(U);
store(&v_collection_17,arg(args,0));
Ok(B(c.eq(c.get(v_collection_17.get(),S("usagePage"))?,c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_BLUETOOTH_USAGE_PAGE")?)))
}
// hasHidppBluetoothCollection @ 29
fn v_hasHidppBluetoothCollection_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"anyCollection")?,U,&[c.get(v_device_15.get(),S("collections"))?,c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// boltSupportScore @ 36
fn v_boltSupportScore_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
let v_supported_20=Cell::new(U);
store(&v_device_19,arg(args,0));
store(&v_supported_20,arg(args,1));
{

if c.truth(B(!c.truth(v_supported_20.get()))){return Ok(D(0.0));}
if c.truth({let left=c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[c.get(v_device_19.get(),S("productId"))?])?;if c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[v_device_19.get()])?}else{left}}){return Ok(D(8.0));}
return Ok(D(6.0));
}
Ok(U)
}
// callback @ 54
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_boltLongPresent_23=caps[0];
let v_device_27=Cell::new(U);
store(&v_device_27,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[c.get(v_device_27.get(),S("productId"))?])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppShortCollection")?,U,&[v_device_27.get()])?))}else{left}}){return Ok(B(true));}
if c.truth(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[v_device_27.get()])?){return Ok(B(true));}
return Ok(B(!c.truth(c.method(c.val(v_boltLongPresent_23),S("has"),&[c.get(v_device_27.get(),S("productId"))?])?)));
}
Ok(U)
}
// collapseBoltPeers @ 47
fn v_collapseBoltPeers_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_22=Cell::new(U);
store(&v_devices_22,arg(args,0));
{
let v_boltLongPresent_23=c.slot(U);
c.assign(v_boltLongPresent_23,c.new_(c.global("Set"),&[])?);
{'v_loop_24: for elem in c.items(v_devices_22.get())?{c.step()?;let v_device_25=Cell::new(U);store(&v_device_25,elem);'v_loop_24_next: {{

if c.truth({let left=c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[c.get(v_device_25.get(),S("productId"))?])?;if c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[v_device_25.get()])?}else{left}}){{

let _=c.method(c.val(v_boltLongPresent_23),S("add"),&[c.get(v_device_25.get(),S("productId"))?])?;
}}
}}}}
return Ok(c.method(v_devices_22.get(),S("filter"),&[c.func(v_callback_26,false,Some(this),&[v_boltLongPresent_23])])?);
}
Ok(U)
}
// hidppIndexCandidates @ 67
fn v_hidppIndexCandidates_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_29=Cell::new(U);
let v_knownReceiverIds_30=Cell::new(U);
store(&v_productId_29,arg(args,0));
store(&v_knownReceiverIds_30,arg(args,1));
{

if c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[v_productId_29.get()])?){return Ok(c.list(&{let mut v_v_31=Vec::new();v_v_31.extend(c.items(c.load("m_logitech_index",super::m_logitech_index::init,"BOLT_PAIRING_SLOTS")?)?);v_v_31}));}
if c.truth(c.method(v_knownReceiverIds_30.get(),S("has"),&[v_productId_29.get()])?){return Ok(c.list(&[c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_RECEIVER")?,c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?]));}
return Ok(c.list(&[c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?,c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_RECEIVER")?]));
}
Ok(U)
}
// classifyHidpp20Probe @ 81
fn v_classifyHidpp20Probe_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_33=Cell::new(U);
let v_isTimeout_34=Cell::new(U);
store(&v_error_33,arg(args,0));
store(&v_isTimeout_34,arg(args,1));
{

if c.truth(v_isTimeout_34.get()){return Ok(S("absent"));}
if c.truth({let left=B(!c.truth(B(c.is_a(v_error_33.get(),c.global("Error")))));if !c.truth(left){B(!c.truth(c.method(c.pattern("^The mouse rejected that",""),S("test"),&[c.get(v_error_33.get(),S("message"))?])?))}else{left}}){return Ok(S("unreachable"));}
if c.truth(c.method(c.pattern("HID\\+\\+ 1\\.0",""),S("test"),&[c.get(v_error_33.get(),S("message"))?])?){return Ok(S("absent"));}
return Ok(S("hidpp20"));
}
Ok(U)
}
// callback @ 99
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_36=caps[0];
let v_candidate_40=Cell::new(U);
store(&v_candidate_40,arg(args,0));
Ok({let left={let left={let left=B(!c.eq(v_candidate_40.get(),c.val(v_device_36)));if c.truth(left){B(c.eq(c.get(v_candidate_40.get(),S("vendorId"))?,c.get(c.val(v_device_36),S("vendorId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_candidate_40.get(),S("productId"))?,c.get(c.val(v_device_36),S("productId"))?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[v_candidate_40.get()])?}else{left}})
}
// resolveBoltReportDevice @ 94
fn v_resolveBoltReportDevice_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_36=c.slot(U);
let v_peers_37=Cell::new(U);
c.assign(v_device_36,arg(args,0));
store(&v_peers_37,arg(args,1));
{
let v_longPeer_38=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"isBoltReceiverProduct")?,U,&[c.get(c.val(v_device_36),S("productId"))?])?))){return Ok(c.val(v_device_36));}
if c.truth(c.call(c.load("m_drivers_logitech_bolt",super::m_drivers_logitech_bolt::init,"hasHidppLongCollection")?,U,&[c.val(v_device_36)])?){return Ok(c.val(v_device_36));}
store(&v_longPeer_38,c.method(v_peers_37.get(),S("find"),&[c.func(v_callback_39,false,Some(this),&[v_device_36])])?);
if c.truth(B(!c.truth(v_longPeer_38.get()))){{

return Err(c.new_(c.global("Error"),&[c.add(c.add(S("Logi Bolt needs the HID++ long-report interface (usage 2). "),S("Reconnect and authorize both Bolt HID++ collections, or pick the usage-2 interface. ")),S("Close Logi Options+ if the browser cannot open the device."))])?);
}}
return Ok(v_longPeer_38.get());
}
Ok(U)
}
