// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hitscan/settings.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hitscan_settings","hitscanEncodePollingRate",c.func(v_hitscanEncodePollingRate_1,false,None,&[]));
c.define("m_hitscan_settings","hitscanDecodePollingRate",c.func(v_hitscanDecodePollingRate_6,false,None,&[]));
c.define("m_hitscan_settings","hitscanEncode3395Dpi",c.func(v_hitscanEncode3395Dpi_11,false,None,&[]));
c.define("m_hitscan_settings","hitscanDecode3395Dpi",c.func(v_hitscanDecode3395Dpi_17,false,None,&[]));
c.define("m_hitscan_settings","hitscanDecodeLiftOff",c.func(v_hitscanDecodeLiftOff_31,false,None,&[]));
c.define("m_hitscan_settings","hitscanPollingRatesFor",c.func(v_hitscanPollingRatesFor_33,false,None,&[]));
c.define("m_hitscan_settings","HITSCAN_SETTING_ADDRESS",c.obj(&[(S("pollingRate"),D(0.0)),
(S("dpiStageCount"),D(2.0)),
(S("activeDpiStage"),D(4.0)),
(S("liftOffDistance"),D(10.0)),
(S("debounce"),D(169.0)),
(S("motionSync"),D(171.0)),
(S("angleSnapping"),D(175.0)),
(S("rippleControl"),D(177.0)),
(S("autoSleep"),D(181.0)),
(S("sleepSelection"),D(183.0)),
(S("sensorMode"),D(185.0))]));
c.define("m_hitscan_settings","HITSCAN_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_hitscan_settings","pollingCodes",c.list(&[D(8.0),D(4.0),D(2.0),D(1.0),D(16.0),D(32.0),D(64.0)]));
c.define("m_hitscan_settings","HITSCAN_3395_DPI_VALUES",c.method(c.global("Object"),S("freeze"),&[c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(81.0))]),c.func(v_callback_36,false,Some(this),&[])])?)?);v_v_35.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(220.0))]),c.func(v_callback_39,false,Some(this),&[])])?)?);v_v_35})])?);
c.define("m_hitscan_settings","HITSCAN_SLEEP_UNIT_SECONDS",D(10.0));
c.define("m_hitscan_settings","HITSCAN_SLEEP_SECONDS",c.list(&[D(10.0),D(30.0),D(60.0),D(120.0),D(300.0),D(600.0),D(900.0),D(1800.0)]));
c.define("m_hitscan_settings","HITSCAN_DEBOUNCE_MAX_MS",D(8.0));
c.define("m_hitscan_settings","HITSCAN_LIFT_OFF_MILLIMETRES",c.list(&[D(1.0),D(2.0)]));
Ok(U)
}
// callback @ 19
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_2=caps[0];
let v_rate_5=Cell::new(U);
store(&v_rate_5,arg(args,0));
Ok(B(c.eq(v_rate_5.get(),c.val(v_hz_2))))
}
// hitscanEncodePollingRate @ 18
fn v_hitscanEncodePollingRate_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_2=c.slot(U);
c.assign(v_hz_2,arg(args,0));
{
let v_index_3=Cell::new(U);
store(&v_index_3,c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_POLLING_RATES")?,S("findIndex"),&[c.func(v_callback_4,false,Some(this),&[v_hz_2])])?);
if c.truth(B(c.cmp(v_index_3.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported Hitscan polling rate.")])?);}
return Ok(c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"pollingCodes")?,v_index_3.get())?);
}
Ok(U)
}
// callback @ 25
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_7=caps[0];
let v_code_10=Cell::new(U);
store(&v_code_10,arg(args,0));
Ok(B(c.eq(v_code_10.get(),c.val(v_value_7))))
}
// hitscanDecodePollingRate @ 24
fn v_hitscanDecodePollingRate_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_7=c.slot(U);
c.assign(v_value_7,arg(args,0));
{
let v_index_8=Cell::new(U);
store(&v_index_8,c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"pollingCodes")?,S("findIndex"),&[c.func(v_callback_9,false,Some(this),&[v_value_7])])?);
return Ok({if c.truth(B(c.cmp(v_index_8.get(),D(0.0))<0.0)){Null}else{c.get(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_POLLING_RATES")?,v_index_8.get())?}});
}
Ok(U)
}
// hitscanEncode3395Dpi @ 36
fn v_hitscanEncode3395Dpi_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_12=Cell::new(U);
store(&v_dpi_12,arg(args,0));
{
let v_scale_13=Cell::new(U);
let v_encoded_14=Cell::new(U);
let v_flags_15=Cell::new(U);
let v_low_16=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_12.get()])?));if !c.truth(left){B(c.cmp(v_dpi_12.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_12.get(),D(26000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_12.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Hitscan 3395 DPI must be 50..26000 in steps of 50.")])?);
}}
store(&v_scale_13,{if c.truth(B(c.cmp(v_dpi_12.get(),D(4050.0))>0.0)){D(2.0)}else{D(1.0)}});
store(&v_encoded_14,D(c.num(c.method(c.global("Math"),S("trunc"),&[D(c.num(v_dpi_12.get())/c.num(D(c.num(v_scale_13.get())*c.num(D(50.0)))))])?)-c.num(D(1.0))));
store(&v_flags_15,D((c.int({if c.truth(B(c.eq(v_scale_13.get(),D(2.0)))){D(17.0)}else{D(0.0)}})|c.int(D(c.num(D((c.int(v_encoded_14.get())>>(c.int(D(8.0))&31))as f64))*c.num(D(68.0)))))as f64));
store(&v_low_16,D((c.int(v_encoded_14.get())&c.int(D(255.0)))as f64));
return Ok(c.obj(&[(S("record"),c.method(c.global("Uint8Array"),S("of"),&[v_low_16.get(),v_low_16.get(),v_flags_15.get(),D((c.int(D(c.num(D(c.num(D(85.0))-c.num(D(c.num(v_low_16.get())*c.num(D(2.0))))))-c.num(v_flags_15.get())))&c.int(D(255.0)))as f64)])?),
(S("effectiveDpi"),D(c.num(D(c.num(c.add(v_encoded_14.get(),D(1.0)))*c.num(v_scale_13.get())))*c.num(D(50.0))))]));
}
Ok(U)
}
// callback @ 58
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_26=Cell::new(U);
store(&v_byte_26,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_26.get()])?));if !c.truth(left){B(c.cmp(v_byte_26.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_26.get(),D(255.0))>0.0)}else{left}})
}
// callback @ 70
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_18=caps[0];
let v_byte_29=Cell::new(U);
let v_index_30=Cell::new(U);
store(&v_byte_29,arg(args,0));
store(&v_index_30,arg(args,1));
Ok(B(c.eq(v_byte_29.get(),c.get(c.val(v_bytes_18),v_index_30.get())?)))
}
// hitscanDecode3395Dpi @ 56
fn v_hitscanDecode3395Dpi_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_18=c.slot(U);
c.assign(v_bytes_18,arg(args,0));
{
let v_x_19=Cell::new(U);
let v_y_20=Cell::new(U);
let v_flags_21=Cell::new(U);
let v_encoded_22=Cell::new(U);
let v_dpi_23=Cell::new(U);
let v_canonical_24=Cell::new(U);
if c.truth({let left={let left=B(!c.eq(c.get(c.val(v_bytes_18),S("length"))?,D(3.0)));if c.truth(left){B(!c.eq(c.get(c.val(v_bytes_18),S("length"))?,D(4.0)))}else{left}};if !c.truth(left){c.method(c.val(v_bytes_18),S("some"),&[c.func(v_callback_25,false,Some(this),&[])])?}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.eq(c.get(c.val(v_bytes_18),S("length"))?,D(4.0)));if c.truth(left){B(!c.eq(D((c.int(c.add(c.add(c.add(c.get(c.val(v_bytes_18),D(0.0))?,c.get(c.val(v_bytes_18),D(1.0))?),c.get(c.val(v_bytes_18),D(2.0))?),c.get(c.val(v_bytes_18),D(3.0))?))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){return Ok(Null);}
let v_v_27=c.val(v_bytes_18);store(&v_x_19,c.get(v_v_27,D(0.0))?);store(&v_y_20,c.get(v_v_27,D(1.0))?);store(&v_flags_21,c.get(v_v_27,D(2.0))?);
if c.truth({let left=B(!c.eq(v_x_19.get(),v_y_20.get()));if !c.truth(left){{let left={let left=B(!c.eq(v_flags_21.get(),D(0.0)));if c.truth(left){B(!c.eq(v_flags_21.get(),D(17.0)))}else{left}};if c.truth(left){B(!c.eq(v_flags_21.get(),D(85.0)))}else{left}}}else{left}}){return Ok(Null);}
store(&v_encoded_22,c.add(v_x_19.get(),{if c.truth(B(!c.eq(D((c.int(v_flags_21.get())&c.int(D(4.0)))as f64),D(0.0)))){D(256.0)}else{D(0.0)}}));
store(&v_dpi_23,D(c.num(c.add(v_encoded_22.get(),D(1.0)))*c.num({if c.truth(B(!c.eq(D((c.int(v_flags_21.get())&c.int(D(1.0)))as f64),D(0.0)))){D(100.0)}else{D(50.0)}})));
if c.truth({let left=B(c.cmp(v_dpi_23.get(),D(50.0))<0.0);if !c.truth(left){B(c.cmp(v_dpi_23.get(),D(26000.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_canonical_24,c.get(c.call(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"hitscanEncode3395Dpi")?,U,&[v_dpi_23.get()])?,S("record"))?);
return Ok({if c.truth(c.method(c.method(v_canonical_24.get(),S("subarray"),&[D(0.0),D(3.0)])?,S("every"),&[c.func(v_callback_28,false,Some(this),&[v_bytes_18])])?){v_dpi_23.get()}else{Null}});
}
Ok(U)
}
// hitscanDecodeLiftOff @ 86
fn v_hitscanDecodeLiftOff_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_32=Cell::new(U);
store(&v_code_32,arg(args,0));
{

return Ok({if c.truth({let left=B(c.eq(v_code_32.get(),D(1.0)));if !c.truth(left){B(c.eq(v_code_32.get(),D(2.0)))}else{left}}){v_code_32.get()}else{Null}});
}
Ok(U)
}
// hitscanPollingRatesFor @ 93
fn v_hitscanPollingRatesFor_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_transport_34=Cell::new(U);
store(&v_transport_34,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_transport_34.get(),S("8k-receiver")))){c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_POLLING_RATES")?}else{c.method(c.load("m_hitscan_settings",super::m_hitscan_settings::init,"HITSCAN_POLLING_RATES")?,S("slice"),&[D(0.0),D(6.0)])?}});
}
Ok(U)
}
// callback @ 49
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___37=Cell::new(U);
let v_index_38=Cell::new(U);
store(&v___37,arg(args,0));
store(&v_index_38,arg(args,1));
Ok(D(c.num(c.add(v_index_38.get(),D(1.0)))*c.num(D(50.0))))
}
// callback @ 50
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___40=Cell::new(U);
let v_index_41=Cell::new(U);
store(&v___40,arg(args,0));
store(&v_index_41,arg(args,1));
Ok(c.add(D(4100.0),D(c.num(v_index_41.get())*c.num(D(100.0)))))
}
