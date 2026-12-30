// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// scyrox/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_scyrox_index","scyroxEncodeHandshake",c.func(v_scyroxEncodeHandshake_1,false,None,&[]));
c.define("m_scyrox_index","scyroxDecodeHandshake",c.func(v_scyroxDecodeHandshake_7,false,None,&[]));
c.define("m_scyrox_index","scyroxModelForMid",c.func(v_scyroxModelForMid_9,false,None,&[]));
c.define("m_scyrox_index","scyroxProduct",c.func(v_scyroxProduct_11,false,None,&[]));
c.define("m_scyrox_index","SCYROX_VENDOR_ID",D(13652.0));
c.define("m_scyrox_index","SCYROX_V8S_CID",D(62.0));
c.define("m_scyrox_index","SCYROX_V8S_MID",D(5.0));
c.define("m_scyrox_index","SCYROX_CID",D(62.0));
c.define("m_scyrox_index","SCYROX_V8_MIDS",c.list(&[D(1.0),D(10.0),D(11.0)]));
c.define("m_scyrox_index","SCYROX_V6_MIDS",c.list(&[D(2.0),D(12.0),D(13.0)]));
c.define("m_scyrox_index","SCYROX_HANDSHAKE_KEY",c.list(&[D(79.0),D(77.0),D(83.0),D(1.0)]));
c.define("m_scyrox_index","SCYROX_TYPE_WIRED_8K",D(3.0));
c.define("m_scyrox_index","SCYROX_PRODUCT_IDS",c.list(&[D(62741.0),D(62743.0),D(62966.0),D(62967.0)]));
c.define("m_scyrox_index","SCYROX_V8S_20K_ADDRESS",D(8.0));
c.define("m_scyrox_index","SCYROX_V8S_LIFT_OFF_MILLIMETRES",c.list(&[D(0.7),D(0.9),D(1.2),D(1.4),D(1.6)]));
c.define("m_scyrox_index","RATES_V8S",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_scyrox_index","SCYROX_POLLING_RATES_8K",c.load("m_scyrox_index",super::m_scyrox_index::init,"RATES_V8S")?);
c.define("m_scyrox_index","RATES_V8_WIRED",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_scyrox_index","SCYROX_3950_LIFT_OFF_STOP_CODES",c.obj(&[(S("Low"),D(3.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]));
c.define("m_scyrox_index","SCYROX_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(62741.0),c.obj(&[(S("brand"),S("Scyrox")),
(S("model"),S("V8S")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_scyrox_index",super::m_scyrox_index::init,"RATES_V8S")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("sensor3955")),
(S("verified"),B(true)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(50000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(false)),
(S("liftOffMillimetres"),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_V8S_LIFT_OFF_MILLIMETRES")?),
(S("supportsHyperMode"),B(false)),
(S("supportsAngleTuning"),B(true)),
(S("supportsFactoryReset"),B(true)),
(S("mirrorSleepToPerformanceTime"),B(true))])]),c.list(&[D(62743.0),c.obj(&[(S("brand"),S("Scyrox")),
(S("model"),S("V8S")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_scyrox_index",super::m_scyrox_index::init,"RATES_V8S")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("sensor3955")),
(S("verified"),B(true)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(50000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(false)),
(S("liftOffMillimetres"),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_V8S_LIFT_OFF_MILLIMETRES")?),
(S("supportsHyperMode"),B(false)),
(S("supportsAngleTuning"),B(true)),
(S("supportsFactoryReset"),B(true)),
(S("mirrorSleepToPerformanceTime"),B(true))])]),c.list(&[D(62966.0),c.obj(&[(S("brand"),S("Scyrox")),
(S("model"),S("V8")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_scyrox_index",super::m_scyrox_index::init,"RATES_V8_WIRED")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("legacy")),
(S("verified"),B(true)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(30000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(false)),
(S("liftOffStopCodes"),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_3950_LIFT_OFF_STOP_CODES")?),
(S("supportsAngleTuning"),B(true)),
(S("supportsFactoryReset"),B(true)),
(S("maxDebounceMs"),D(30.0)),
(S("supportsHyperMode"),B(false)),
(S("mirrorSleepToPerformanceTime"),B(true))])]),c.list(&[D(62967.0),c.obj(&[(S("brand"),S("Scyrox")),
(S("model"),S("V8")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_scyrox_index",super::m_scyrox_index::init,"RATES_V8S")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("legacy")),
(S("verified"),B(true)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(30000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(false)),
(S("liftOffStopCodes"),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_3950_LIFT_OFF_STOP_CODES")?),
(S("supportsAngleTuning"),B(true)),
(S("supportsFactoryReset"),B(true)),
(S("maxDebounceMs"),D(30.0)),
(S("supportsHyperMode"),B(false)),
(S("mirrorSleepToPerformanceTime"),B(true))])])])])?);
Ok(U)
}
// callback @ 49
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_6=Cell::new(U);
store(&v_value_6,arg(args,0));
Ok(D((c.int(v_value_6.get())&c.int(D(255.0)))as f64))
}
// scyroxEncodeHandshake @ 48
fn v_scyroxEncodeHandshake_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_random_2=Cell::new(U);
let v_v_3=arg(args,0);store(&v_random_2,if v_v_3.undef(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{v_v_3});
{

return Ok(c.list(&{let mut v_v_4=Vec::new();v_v_4.extend(c.items(c.method(c.method(v_random_2.get(),S("slice"),&[D(0.0),D(4.0)])?,S("map"),&[c.func(v_callback_5,false,Some(this),&[])])?)?);v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4}));
}
Ok(U)
}
// scyroxDecodeHandshake @ 57
fn v_scyroxDecodeHandshake_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_8=Cell::new(U);
store(&v_payload_8,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_8.get(),S("length"))?,D(7.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("cid"),c.get(v_payload_8.get(),D(4.0))?),
(S("mid"),c.get(v_payload_8.get(),D(5.0))?),
(S("type"),c.get(v_payload_8.get(),D(6.0))?)]));
}
Ok(U)
}
// scyroxModelForMid @ 63
fn v_scyroxModelForMid_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mid_10=Cell::new(U);
store(&v_mid_10,arg(args,0));
{

if c.truth(c.method(c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_V8_MIDS")?,S("includes"),&[v_mid_10.get()])?){return Ok(S("V8"));}
if c.truth(c.method(c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_V6_MIDS")?,S("includes"),&[v_mid_10.get()])?){return Ok(S("V6"));}
return Ok(U);
}
Ok(U)
}
// scyroxProduct @ 235
fn v_scyroxProduct_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_12=Cell::new(U);
let v_productId_13=Cell::new(U);
store(&v_vendorId_12,arg(args,0));
store(&v_productId_13,arg(args,1));
{

if c.truth(B(!c.eq(v_vendorId_12.get(),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_VENDOR_ID")?))){return Ok(U);}
return Ok(c.method(c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_PRODUCTS")?,S("get"),&[v_productId_13.get()])?);
}
Ok(U)
}
