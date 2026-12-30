// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// zaopin/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_zaopin_index","zaopinEncodeHandshake",c.func(v_zaopinEncodeHandshake_1,false,None,&[]));
c.define("m_zaopin_index","zaopinDecodeHandshake",c.func(v_zaopinDecodeHandshake_7,false,None,&[]));
c.define("m_zaopin_index","zaopinModelForMid",c.func(v_zaopinModelForMid_9,false,None,&[]));
c.define("m_zaopin_index","zaopinMaxPollingHz",c.func(v_zaopinMaxPollingHz_11,false,None,&[]));
c.define("m_zaopin_index","zaopinProduct",c.func(v_zaopinProduct_13,false,None,&[]));
c.define("m_zaopin_index","ZAOPIN_VENDOR_ID",D(13652.0));
c.define("m_zaopin_index","ZAOPIN_CID",D(7.0));
c.define("m_zaopin_index","ZAOPIN_HANDSHAKE_KEY",c.list(&[D(79.0),D(77.0),D(83.0),D(1.0)]));
c.define("m_zaopin_index","PAW3395",c.obj(&[(S("sensor"),S("PAW3395")),
(S("maxDpi"),D(26000.0))]));
c.define("m_zaopin_index","PAW3950",c.obj(&[(S("sensor"),S("PAW3950")),
(S("maxDpi"),D(30000.0))]));
c.define("m_zaopin_index","MODELS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),{let v_obj_16=c.obj(&[]);c.set(v_obj_16,S("model"),S("Z1 PRO"))?;
c.copy(v_obj_16,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3395")?)?;v_obj_16}]),c.list(&[D(2.0),{let v_obj_17=c.obj(&[]);c.set(v_obj_17,S("model"),S("Z2"))?;
c.copy(v_obj_17,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3395")?)?;v_obj_17}]),c.list(&[D(11.0),{let v_obj_18=c.obj(&[]);c.set(v_obj_18,S("model"),S("Z2"))?;
c.copy(v_obj_18,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3395")?)?;v_obj_18}]),c.list(&[D(3.0),{let v_obj_19=c.obj(&[]);c.set(v_obj_19,S("model"),S("Z2 mini"))?;
c.copy(v_obj_19,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3395")?)?;v_obj_19}]),c.list(&[D(4.0),{let v_obj_20=c.obj(&[]);c.set(v_obj_20,S("model"),S("Z1 PRO MAX"))?;
c.copy(v_obj_20,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3950")?)?;v_obj_20}]),c.list(&[D(5.0),{let v_obj_21=c.obj(&[]);c.set(v_obj_21,S("model"),S("Z2 MAX"))?;
c.copy(v_obj_21,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3950")?)?;v_obj_21}]),c.list(&[D(6.0),{let v_obj_22=c.obj(&[]);c.set(v_obj_22,S("model"),S("Z2 mini MAX"))?;
c.copy(v_obj_22,c.load("m_zaopin_index",super::m_zaopin_index::init,"PAW3950")?)?;v_obj_22}])])])?);
c.define("m_zaopin_index","ZAOPIN_3950_LIFT_OFF_STOP_CODES",c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_3950_LIFT_OFF_STOP_CODES")?);
c.define("m_zaopin_index","MAX_POLLING_HZ",c.list(&[D(1000.0),D(4000.0),D(1000.0),D(8000.0),D(2000.0),D(8000.0)]));
c.define("m_zaopin_index","ZAOPIN_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_zaopin_index","ZAOPIN_PRODUCT_IDS",c.list(&[D(62756.0),D(62758.0),D(62759.0)]));
c.define("m_zaopin_index","SHARED",c.literal("{\"brand\":\"Zaopin\",\"model\":\"mouse\",\"pollingRates\":[125,250,500,1000],\"rateFamily\":\"pulsar\",\"dpiLayout\":\"legacy\",\"verified\":false,\"minDpi\":50,\"maxDpi\":26000,\"dpiStep\":50,\"maxDpiStages\":8,\"maxDebounceMs\":20,\"supportsLiftOffDistance\":false,\"supportsSleepTimeout\":false,\"supportsHyperMode\":false,\"supportsPerformanceMode\":false}")?);
c.define("m_zaopin_index","ZAOPIN_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(62758.0),{let v_obj_23=c.obj(&[]);c.copy(v_obj_23,c.load("m_zaopin_index",super::m_zaopin_index::init,"SHARED")?)?;
c.set(v_obj_23,S("wireless"),B(false))?;
c.set(v_obj_23,S("verified"),B(true))?;v_obj_23}]),c.list(&[D(62756.0),{let v_obj_24=c.obj(&[]);c.copy(v_obj_24,c.load("m_zaopin_index",super::m_zaopin_index::init,"SHARED")?)?;
c.set(v_obj_24,S("wireless"),B(true))?;
c.set(v_obj_24,S("verified"),B(true))?;v_obj_24}]),c.list(&[D(62759.0),{let v_obj_25=c.obj(&[]);c.copy(v_obj_25,c.load("m_zaopin_index",super::m_zaopin_index::init,"SHARED")?)?;
c.set(v_obj_25,S("wireless"),B(true))?;v_obj_25}])])])?);
Ok(U)
}
// callback @ 32
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_6=Cell::new(U);
store(&v_value_6,arg(args,0));
Ok(D((c.int(v_value_6.get())&c.int(D(255.0)))as f64))
}
// zaopinEncodeHandshake @ 31
fn v_zaopinEncodeHandshake_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_2=Cell::new(U);
let v_v_3=arg(args,0);store(&v_key_2,if v_v_3.undef(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{v_v_3});
{

return Ok(c.list(&{let mut v_v_4=Vec::new();v_v_4.extend(c.items(c.method(c.method(v_key_2.get(),S("slice"),&[D(0.0),D(4.0)])?,S("map"),&[c.func(v_callback_5,false,Some(this),&[])])?)?);v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4.push(D(0.0));v_v_4}));
}
Ok(U)
}
// zaopinDecodeHandshake @ 39
fn v_zaopinDecodeHandshake_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// zaopinModelForMid @ 57
fn v_zaopinModelForMid_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mid_10=Cell::new(U);
store(&v_mid_10,arg(args,0));
{

return Ok(c.method(c.load("m_zaopin_index",super::m_zaopin_index::init,"MODELS")?,S("get"),&[v_mid_10.get()])?);
}
Ok(U)
}
// zaopinMaxPollingHz @ 67
fn v_zaopinMaxPollingHz_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_type_12=Cell::new(U);
store(&v_type_12,arg(args,0));
{

return Ok(c.get(c.load("m_zaopin_index",super::m_zaopin_index::init,"MAX_POLLING_HZ")?,v_type_12.get())?);
}
Ok(U)
}
// zaopinProduct @ 103
fn v_zaopinProduct_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_14=Cell::new(U);
let v_productId_15=Cell::new(U);
store(&v_vendorId_14,arg(args,0));
store(&v_productId_15,arg(args,1));
{

if c.truth(B(!c.eq(v_vendorId_14.get(),c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_VENDOR_ID")?))){return Ok(U);}
return Ok(c.method(c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_PRODUCTS")?,S("get"),&[v_productId_15.get()])?);
}
Ok(U)
}
