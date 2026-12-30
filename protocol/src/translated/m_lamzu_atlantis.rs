// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// lamzu/atlantis.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeRequest",c.func(v_lamzuAtlantisEncodeRequest_1,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeReply",c.func(v_lamzuAtlantisDecodeReply_6,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisFieldIsIntact",c.func(v_lamzuAtlantisFieldIsIntact_9,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisSealField",c.func(v_lamzuAtlantisSealField_14,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeDpiStage",c.func(v_lamzuAtlantisDecodeDpiStage_20,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeDpiStage",c.func(v_lamzuAtlantisEncodeDpiStage_27,false,None,&[]));
c.define("m_lamzu_atlantis","sensor3955BandMultiplier",c.func(v_sensor3955BandMultiplier_32,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeDpiStage3955",c.func(v_lamzuAtlantisDecodeDpiStage3955_35,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeDpiStage3955",c.func(v_lamzuAtlantisEncodeDpiStage3955_44,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeDpiStageOm76",c.func(v_lamzuAtlantisDecodeDpiStageOm76_60,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeDpiStageOm76",c.func(v_lamzuAtlantisEncodeDpiStageOm76_71,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisOm76DpiOptions",c.func(v_lamzuAtlantisOm76DpiOptions_84,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodePollingRate",c.func(v_lamzuAtlantisDecodePollingRate_103,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodePollingRate",c.func(v_lamzuAtlantisEncodePollingRate_112,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeLiftOffDistance",c.func(v_lamzuAtlantisDecodeLiftOffDistance_131,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeLiftOffDistance",c.func(v_lamzuAtlantisEncodeLiftOffDistance_137,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisLiftOffScale",c.func(v_lamzuAtlantisLiftOffScale_143,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisNearestLiftOffStop",c.func(v_lamzuAtlantisNearestLiftOffStop_148,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeAngleTuning",c.func(v_lamzuAtlantisDecodeAngleTuning_150,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisEncodeAngleTuning",c.func(v_lamzuAtlantisEncodeAngleTuning_152,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeBattery",c.func(v_lamzuAtlantisDecodeBattery_154,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisDecodeFirmware",c.func(v_lamzuAtlantisDecodeFirmware_158,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisModelFromProductName",c.func(v_lamzuAtlantisModelFromProductName_161,false,None,&[]));
c.define("m_lamzu_atlantis","lamzuAtlantisProduct",c.func(v_lamzuAtlantisProduct_164,false,None,&[]));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_VENDOR_ID",D(13652.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_USAGE_PAGE",D(65282.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_USAGE",D(2.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_REPORT_ID",c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?);
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_PACKET_LENGTH",c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_PACKET_LENGTH")?);
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_PAYLOAD_OFFSET",D(5.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MAX_PAYLOAD",D(10.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_COMMAND",c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_COMMAND")?);
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_WRITE_ACTIVE_PROFILE",D(15.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_CLEAR_SETTINGS",D(9.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_FLASH",{let v_obj_167=c.obj(&[]);c.copy(v_obj_167,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?)?;
c.set(v_obj_167,S("dpiStageCount"),D(2.0))?;
c.set(v_obj_167,S("dpiStageColors"),D(44.0))?;
c.set(v_obj_167,S("buttonActions"),D(96.0))?;
c.set(v_obj_167,S("highPerformance"),D(185.0))?;
c.set(v_obj_167,S("angleTune"),D(189.0))?;
c.set(v_obj_167,S("angleTuneState"),D(191.0))?;
c.set(v_obj_167,S("sensor3955DpiValues"),D(6912.0))?;v_obj_167});
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_STAGE_STRIDE",D(4.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_SENSOR3955_STAGE_STRIDE",D(6.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MAX_DPI_STAGES",D(8.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_PROFILE_COUNT",D(4.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_DPI_STEP",D(50.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MIN_DPI",D(50.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MAX_DPI",D(26000.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_TIMER_STEP_SECONDS",D(10.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MAX_TIMER_SECONDS",D(c.num(D(255.0))*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_TIMER_STEP_SECONDS")?)));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_SLEEP_OPTIONS",c.list(&[D(10.0),D(30.0),D(60.0),D(300.0),D(600.0),D(1800.0)]));
c.define("m_lamzu_atlantis","RATES_WIRED",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_lamzu_atlantis","RATES_4K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(62735.0),c.obj(&[(S("model"),S("Atlantis")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"RATES_WIRED")?),
(S("rateFamily"),S("wired")),
(S("verified"),B(true))])]),c.list(&[D(62733.0),c.obj(&[(S("model"),S("Atlantis")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"RATES_WIRED")?),
(S("rateFamily"),S("wired")),
(S("verified"),B(false))])]),c.list(&[D(62736.0),c.obj(&[(S("model"),S("Atlantis")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"RATES_4K")?),
(S("rateFamily"),S("pulsar")),
(S("verified"),B(true))])])])])?);
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_POLLING_RATES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(1000.0)]),c.list(&[D(32.0),D(2000.0)]),c.list(&[D(64.0),D(4000.0)]),c.list(&[D(128.0),D(8000.0)])]));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_PULSAR_POLLING_RATES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(2000.0)]),c.list(&[D(32.0),D(4000.0)]),c.list(&[D(64.0),D(8000.0)])]));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_LIFT_OFF_DISTANCES",c.list(&[c.list(&[D(1.0),S("Low")]),c.list(&[D(2.0),S("Medium")])]));
c.define("m_lamzu_atlantis","SENSOR3955_DPI_RANGES",c.list(&[c.obj(&[(S("min"),D(1.0)),
(S("flags"),D(0.0))]),c.obj(&[(S("min"),D(42002.0)),
(S("flags"),D(17.0))])]));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_CID",D(11.0));
c.define("m_lamzu_atlantis","LAMZU_ATLANTIS_MODELS_BY_MID",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),S("Atlantis OG V2")]),c.list(&[D(2.0),S("Atlantis Mini")]),c.list(&[D(3.0),S("Thorn")]),c.list(&[D(4.0),S("Maya")]),c.list(&[D(5.0),S("Paro")]),c.list(&[D(9.0),S("Atlantis Nordic-R'lyeh")])])])?);
Ok(U)
}
// lamzuAtlantisEncodeRequest @ 182
fn v_lamzuAtlantisEncodeRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_2=Cell::new(U);
store(&v_spec_2,arg(args,0));
{
let v_payload_3=Cell::new(U);
let v_address_4=Cell::new(U);
let v_packet_5=Cell::new(U);
store(&v_payload_3,{let left=c.get(v_spec_2.get(),S("payload"))?;if left.nil(){c.list(&[])}else{left}});
if c.truth(B(c.cmp(c.get(v_payload_3.get(),S("length"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_PAYLOAD")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A CompX report-8 frame carries at most "),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_PAYLOAD")?,S(" payload bytes.")])])?);
}}
store(&v_address_4,{let left=c.get(v_spec_2.get(),S("address"))?;if left.nil(){D(0.0)}else{left}});
store(&v_packet_5,c.new_(c.global("Uint8Array"),&[c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PACKET_LENGTH")?])?);
let _={let obj=v_packet_5.get();let key=D(0.0);c.set(obj,key,c.get(v_spec_2.get(),S("command"))?)?};
let _={let obj=v_packet_5.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(v_address_4.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_5.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_4.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_5.get();let key=D(4.0);c.set(obj,key,c.get(v_payload_3.get(),S("length"))?)?};
let _=c.method(v_packet_5.get(),S("set"),&[v_payload_3.get(),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PAYLOAD_OFFSET")?])?;
let _={let obj=v_packet_5.get();let key=D(c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PACKET_LENGTH")?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_5.get()])?)?};
return Ok(v_packet_5.get());
}
Ok(U)
}
// lamzuAtlantisDecodeReply @ 203
fn v_lamzuAtlantisDecodeReply_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_7=Cell::new(U);
store(&v_body_7,arg(args,0));
{
let v_packet_8=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_body_7.get(),S("length"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PACKET_LENGTH")?)<0.0)){return Ok(Null);}
store(&v_packet_8,c.method(v_body_7.get(),S("subarray"),&[D(0.0),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PACKET_LENGTH")?])?);
if c.truth(B(!c.eq(c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarPacketChecksum")?,U,&[v_packet_8.get()])?,c.get(v_packet_8.get(),D(c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PACKET_LENGTH")?)-c.num(D(1.0))))?))){return Ok(Null);}
return Ok(c.obj(&[(S("command"),{let left=c.get(v_packet_8.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}),
(S("error"),{let left=c.get(v_packet_8.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("address"),D((c.int(D((c.int({let left=c.get(v_packet_8.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_packet_8.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("payload"),c.method(v_packet_8.get(),S("slice"),&[c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PAYLOAD_OFFSET")?,c.add(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PAYLOAD_OFFSET")?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_PAYLOAD")?)])?),
(S("declaredLength"),c.method(c.global("Math"),S("min"),&[{let left=c.get(v_packet_8.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_MAX_PAYLOAD")?])?)]));
}
Ok(U)
}
// lamzuAtlantisFieldIsIntact @ 221
fn v_lamzuAtlantisFieldIsIntact_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_10=Cell::new(U);
store(&v_field_10,arg(args,0));
{
let v_sum_11=Cell::new(U);
store(&v_sum_11,D(0.0));
{'v_loop_12: for elem in c.items(v_field_10.get())?{c.step()?;let v_byte_13=Cell::new(U);store(&v_byte_13,elem);'v_loop_12_next: {let _={store(&v_sum_11,D((c.int(c.add(v_sum_11.get(),v_byte_13.get()))&c.int(D(255.0)))as f64))};}}}
return Ok(B(c.eq(v_sum_11.get(),D(85.0))));
}
Ok(U)
}
// lamzuAtlantisSealField @ 228
fn v_lamzuAtlantisSealField_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_values_15=Cell::new(U);
store(&v_values_15,arg(args,0));
{
let v_sum_16=Cell::new(U);
store(&v_sum_16,D(0.0));
{'v_loop_17: for elem in c.items(v_values_15.get())?{c.step()?;let v_value_18=Cell::new(U);store(&v_value_18,elem);'v_loop_17_next: {let _={store(&v_sum_16,D((c.int(c.add(v_sum_16.get(),v_value_18.get()))&c.int(D(255.0)))as f64))};}}}
return Ok(c.list(&{let mut v_v_19=Vec::new();v_v_19.extend(c.items(v_values_15.get())?);v_v_19.push(D((c.int(D(c.num(D(85.0))-c.num(v_sum_16.get())))&c.int(D(255.0)))as f64));v_v_19}));
}
Ok(U)
}
// callback @ 248
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_25=Cell::new(U);
let v_high_26=Cell::new(U);
store(&v_low_25,arg(args,0));
store(&v_high_26,arg(args,1));
Ok(D(c.num(c.add(c.add(D((c.int(D((c.int(v_high_26.get())&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64),v_low_25.get()),D(1.0)))*c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_DPI_STEP")?)))
}
// lamzuAtlantisDecodeDpiStage @ 244
fn v_lamzuAtlantisDecodeDpiStage_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_21=Cell::new(U);
store(&v_field_21,arg(args,0));
{
let v_flags_22=Cell::new(U);
let v_axis_23=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_field_21.get(),S("length"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?)<0.0);if !c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_field_21.get()])?))}else{left}}){return Ok(Null);}
store(&v_flags_22,{let left=c.get(v_field_21.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_axis_23,c.func(v_callback_24,false,Some(this),&[]));
return Ok(c.obj(&[(S("x"),c.call(v_axis_23.get(),U,&[{let left=c.get(v_field_21.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(v_flags_22.get())>>(c.int(D(2.0))&31))as f64)])?),
(S("y"),c.call(v_axis_23.get(),U,&[{let left=c.get(v_field_21.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(v_flags_22.get())>>(c.int(D(6.0))&31))as f64)])?)]));
}
Ok(U)
}
// lamzuAtlantisEncodeDpiStage @ 260
fn v_lamzuAtlantisEncodeDpiStage_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_28=Cell::new(U);
store(&v_dpi_28,arg(args,0));
{
let v_value_29=Cell::new(U);
let v_low_30=Cell::new(U);
let v_high_31=Cell::new(U);
store(&v_value_29,D(c.num(D(c.num(v_dpi_28.get())/c.num(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_DPI_STEP")?)))-c.num(D(1.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_29.get()])?));if !c.truth(left){B(c.cmp(v_value_29.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_29.get(),D(1023.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("A legacy DPI stage holds 50 to 51,200 DPI in 50 DPI steps.")])?);
}}
store(&v_low_30,D((c.int(v_value_29.get())&c.int(D(255.0)))as f64));
store(&v_high_31,D((c.int(v_value_29.get())>>(c.int(D(8.0))&31))as f64));
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisSealField")?,U,&[c.list(&[v_low_30.get(),v_low_30.get(),D((c.int(D((c.int(v_high_31.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_31.get())<<(c.int(D(6.0))&31))as f64)))as f64)])])?);
}
Ok(U)
}
// sensor3955BandMultiplier @ 279
fn v_sensor3955BandMultiplier_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flags_33=Cell::new(U);
store(&v_flags_33,arg(args,0));
{
let v_multiplier_34=Cell::new(U);
store(&v_multiplier_34,D(1.0));
if c.truth(D((c.int(v_flags_33.get())&c.int(D(1.0)))as f64)){let _={let old=v_multiplier_34.get();let new=D(c.num(old)*c.num(D(2.0)));store(&v_multiplier_34,new);new};}
if c.truth(D((c.int(v_flags_33.get())&c.int(D(2.0)))as f64)){let _={let old=v_multiplier_34.get();let new=D(c.num(old)*c.num(D(2.0)));store(&v_multiplier_34,new);new};}
return Ok(v_multiplier_34.get());
}
Ok(U)
}
// callback @ 303
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_40=Cell::new(U);
let v_high_41=Cell::new(U);
let v_extraBits_42=Cell::new(U);
let v_bandFlags_43=Cell::new(U);
store(&v_low_40,arg(args,0));
store(&v_high_41,arg(args,1));
store(&v_extraBits_42,arg(args,2));
store(&v_bandFlags_43,arg(args,3));
Ok(D(c.num(c.add(D((c.int(D((c.int(D((c.int(v_extraBits_42.get())<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(v_high_41.get())<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(v_low_40.get()))as f64),D(1.0)))*c.num(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"sensor3955BandMultiplier")?,U,&[v_bandFlags_43.get()])?)))
}
// lamzuAtlantisDecodeDpiStage3955 @ 299
fn v_lamzuAtlantisDecodeDpiStage3955_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_36=Cell::new(U);
store(&v_field_36,arg(args,0));
{
let v_flags_37=Cell::new(U);
let v_decode_38=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_field_36.get(),S("length"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_SENSOR3955_STAGE_STRIDE")?)<0.0);if !c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_field_36.get()])?))}else{left}}){return Ok(Null);}
store(&v_flags_37,{let left=c.get(v_field_36.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_decode_38,c.func(v_callback_39,false,Some(this),&[]));
return Ok(c.obj(&[(S("x"),c.call(v_decode_38.get(),U,&[{let left=c.get(v_field_36.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_field_36.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(D((c.int(v_flags_37.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64),D((c.int(v_flags_37.get())&c.int(D(3.0)))as f64)])?),
(S("y"),c.call(v_decode_38.get(),U,&[{let left=c.get(v_field_36.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_field_36.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(D((c.int(v_flags_37.get())>>(c.int(D(6.0))&31))as f64))&c.int(D(3.0)))as f64),D((c.int(D((c.int(v_flags_37.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(3.0)))as f64)])?)]));
}
Ok(U)
}
// callback @ 316
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_53=Cell::new(U);
store(&v_dpi_53,arg(args,0));
{
let v_band_54=Cell::new(U);
let v_range_55=Cell::new(U);
let v_value_56=Cell::new(U);
let v_extraBits_57=Cell::new(U);
let v_nibble_58=Cell::new(U);
store(&v_band_54,D(c.num(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"SENSOR3955_DPI_RANGES")?,S("length"))?)-c.num(D(1.0))));
{'v_loop_59: while c.truth({let left=B(c.cmp(v_band_54.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_dpi_53.get(),c.get(c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"SENSOR3955_DPI_RANGES")?,v_band_54.get())?,S("min"))?)<0.0)}else{left}}){c.step()?;'v_loop_59_next: {let _={let old=v_band_54.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_band_54,new);new};}}}
store(&v_range_55,c.get(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"SENSOR3955_DPI_RANGES")?,v_band_54.get())?);
store(&v_value_56,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(v_dpi_53.get())/c.num(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"sensor3955BandMultiplier")?,U,&[c.get(v_range_55.get(),S("flags"))?])?))])?)-c.num(D(1.0))));
store(&v_extraBits_57,D((c.int(v_value_56.get())>>(c.int(D(16.0))&31))as f64));
store(&v_nibble_58,D((c.int(D((c.int(v_extraBits_57.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(c.get(v_range_55.get(),S("flags"))?)&c.int(D(3.0)))as f64)))as f64));
return Ok(c.obj(&[(S("value"),v_value_56.get()),
(S("nibble"),v_nibble_58.get())]));
}
Ok(U)
}
// lamzuAtlantisEncodeDpiStage3955 @ 315
fn v_lamzuAtlantisEncodeDpiStage3955_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiX_45=Cell::new(U);
let v_dpiY_46=Cell::new(U);
store(&v_dpiX_45,arg(args,0));
let v_v_47=arg(args,1);store(&v_dpiY_46,if v_v_47.undef(){v_dpiX_45.get()}else{v_v_47});
{
let v_encodeAxis_48=Cell::new(U);
let v_x_49=Cell::new(U);
let v_y_50=Cell::new(U);
let v_flags_51=Cell::new(U);
store(&v_encodeAxis_48,c.func(v_callback_52,false,Some(this),&[]));
store(&v_x_49,c.call(v_encodeAxis_48.get(),U,&[v_dpiX_45.get()])?);
store(&v_y_50,c.call(v_encodeAxis_48.get(),U,&[v_dpiY_46.get()])?);
store(&v_flags_51,D((c.int(D((c.int(c.get(v_x_49.get(),S("nibble"))?)&c.int(D(15.0)))as f64))|c.int(D((c.int(D((c.int(c.get(v_y_50.get(),S("nibble"))?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64)))as f64));
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisSealField")?,U,&[c.list(&[D((c.int(c.get(v_x_49.get(),S("value"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_x_49.get(),S("value"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_y_50.get(),S("value"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_y_50.get(),S("value"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_flags_51.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// callback @ 351
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_67=Cell::new(U);
let v_extraBits_68=Cell::new(U);
let v_band_69=Cell::new(U);
store(&v_low_67,arg(args,0));
store(&v_extraBits_68,arg(args,1));
store(&v_band_69,arg(args,2));
{
let v_raw_70=Cell::new(U);
store(&v_raw_70,D((c.int(D((c.int(D((c.int(v_extraBits_68.get())&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64))|c.int(v_low_67.get()))as f64));
if c.truth(B(c.eq(v_band_69.get(),D(0.0)))){return Ok({if c.truth(B(c.cmp(v_raw_70.get(),D(999.0))<=0.0)){D(c.num(c.add(v_raw_70.get(),D(1.0)))*c.num(D(10.0)))}else{Null}});}
if c.truth(B(c.eq(v_band_69.get(),D(2.0)))){return Ok({if c.truth({let left=B(c.cmp(v_raw_70.get(),D(101.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_70.get(),D(300.0))<=0.0)}else{left}}){D(c.num(v_raw_70.get())*c.num(D(100.0)))}else{Null}});}
if c.truth(B(c.eq(v_band_69.get(),D(3.0)))){return Ok({if c.truth({let left=B(c.cmp(v_raw_70.get(),D(151.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_70.get(),D(225.0))<=0.0)}else{left}}){D(c.num(v_raw_70.get())*c.num(D(200.0)))}else{Null}});}
return Ok(Null);
}
Ok(U)
}
// lamzuAtlantisDecodeDpiStageOm76 @ 347
fn v_lamzuAtlantisDecodeDpiStageOm76_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_61=Cell::new(U);
store(&v_field_61,arg(args,0));
{
let v_flags_62=Cell::new(U);
let v_decodeAxis_63=Cell::new(U);
let v_x_64=Cell::new(U);
let v_y_65=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_field_61.get(),S("length"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_STAGE_STRIDE")?)<0.0);if !c.truth(left){B(!c.truth(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisFieldIsIntact")?,U,&[v_field_61.get()])?))}else{left}}){return Ok(Null);}
store(&v_flags_62,{let left=c.get(v_field_61.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_decodeAxis_63,c.func(v_callback_66,false,Some(this),&[]));
store(&v_x_64,c.call(v_decodeAxis_63.get(),U,&[{let left=c.get(v_field_61.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(v_flags_62.get())>>(c.int(D(2.0))&31))as f64),D((c.int(v_flags_62.get())&c.int(D(3.0)))as f64)])?);
store(&v_y_65,c.call(v_decodeAxis_63.get(),U,&[{let left=c.get(v_field_61.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D((c.int(v_flags_62.get())>>(c.int(D(6.0))&31))as f64),D((c.int(D((c.int(v_flags_62.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(3.0)))as f64)])?);
if c.truth({let left=B(c.eq(v_x_64.get(),Null));if !c.truth(left){B(c.eq(v_y_65.get(),Null))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("x"),v_x_64.get()),
(S("y"),v_y_65.get())]));
}
Ok(U)
}
// callback @ 371
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_80=Cell::new(U);
store(&v_dpi_80,arg(args,0));
{
let v_raw_81=Cell::new(U);
let v_dpiExNibble_82=Cell::new(U);
let v_high_83=Cell::new(U);
store(&v_raw_81,U);
store(&v_dpiExNibble_82,U);
if c.truth({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_80.get()])?;if c.truth(left){B(c.cmp(v_dpi_80.get(),D(10.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_80.get(),D(10000.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_80.get())%c.num(D(10.0))),D(0.0)))}else{left}}){{

let _={store(&v_raw_81,D(c.num(D(c.num(v_dpi_80.get())/c.num(D(10.0))))-c.num(D(1.0))))};
let _={store(&v_dpiExNibble_82,D(0.0))};
}}else{if c.truth({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_80.get()])?;if c.truth(left){B(c.cmp(v_dpi_80.get(),D(10100.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_80.get(),D(30000.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_80.get())%c.num(D(100.0))),D(0.0)))}else{left}}){{

let _={store(&v_raw_81,D(c.num(v_dpi_80.get())/c.num(D(100.0))))};
let _={store(&v_dpiExNibble_82,D(2.0))};
}}else{if c.truth({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_80.get()])?;if c.truth(left){B(c.cmp(v_dpi_80.get(),D(30200.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_80.get(),D(45000.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_80.get())%c.num(D(200.0))),D(0.0)))}else{left}}){{

let _={store(&v_raw_81,D(c.num(v_dpi_80.get())/c.num(D(200.0))))};
let _={store(&v_dpiExNibble_82,D(3.0))};
}}else{{

return Err(c.new_(c.global("Error"),&[S("OM76 DPI must be 10–10,000 (step 10), 10,100–30,000 (step 100), or 30,200–45,000 (step 200).")])?);
}}}}
store(&v_high_83,D((c.int(D((c.int(v_raw_81.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64));
return Ok(c.obj(&[(S("low"),D((c.int(v_raw_81.get())&c.int(D(255.0)))as f64)),
(S("nibble"),D((c.int(D((c.int(v_high_83.get())<<(c.int(D(2.0))&31))as f64))|c.int(v_dpiExNibble_82.get()))as f64))]));
}
Ok(U)
}
// lamzuAtlantisEncodeDpiStageOm76 @ 370
fn v_lamzuAtlantisEncodeDpiStageOm76_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiX_72=Cell::new(U);
let v_dpiY_73=Cell::new(U);
store(&v_dpiX_72,arg(args,0));
let v_v_74=arg(args,1);store(&v_dpiY_73,if v_v_74.undef(){v_dpiX_72.get()}else{v_v_74});
{
let v_encodeAxis_75=Cell::new(U);
let v_x_76=Cell::new(U);
let v_y_77=Cell::new(U);
let v_flags_78=Cell::new(U);
store(&v_encodeAxis_75,c.func(v_callback_79,false,Some(this),&[]));
store(&v_x_76,c.call(v_encodeAxis_75.get(),U,&[v_dpiX_72.get()])?);
store(&v_y_77,c.call(v_encodeAxis_75.get(),U,&[v_dpiY_73.get()])?);
store(&v_flags_78,D((c.int(D((c.int(c.get(v_x_76.get(),S("nibble"))?)&c.int(D(15.0)))as f64))|c.int(D((c.int(D((c.int(c.get(v_y_77.get(),S("nibble"))?)&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64)))as f64));
return Ok(c.call(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"lamzuAtlantisSealField")?,U,&[c.list(&[c.get(v_x_76.get(),S("low"))?,c.get(v_y_77.get(),S("low"))?,v_flags_78.get()])])?);
}
Ok(U)
}
// callback @ 405
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_95=Cell::new(U);
let v_step_96=Cell::new(U);
store(&v_value_95,arg(args,0));
store(&v_step_96,arg(args,1));
Ok(D(c.num(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_value_95.get())/c.num(v_step_96.get()))])?)*c.num(v_step_96.get())))
}
// lamzuAtlantisOm76DpiOptions @ 403
fn v_lamzuAtlantisOm76DpiOptions_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minDpi_85=Cell::new(U);
let v_maxDpi_86=Cell::new(U);
let v_v_87=arg(args,0);store(&v_minDpi_85,if v_v_87.undef(){D(10.0)}else{v_v_87});
let v_v_88=arg(args,1);store(&v_maxDpi_86,if v_v_88.undef(){D(45000.0)}else{v_v_88});
{
let v_options_89=Cell::new(U);
let v_alignUp_90=Cell::new(U);
let v_lowEnd_91=Cell::new(U);
let v_midEnd_92=Cell::new(U);
let v_highEnd_93=Cell::new(U);
store(&v_options_89,c.list(&[]));
store(&v_alignUp_90,c.func(v_callback_94,false,Some(this),&[]));
store(&v_lowEnd_91,c.method(c.global("Math"),S("min"),&[v_maxDpi_86.get(),D(10000.0)])?);
{let v_dpi_98=Cell::new(U);store(&v_dpi_98,c.call(v_alignUp_90.get(),U,&[c.method(c.global("Math"),S("max"),&[D(10.0),v_minDpi_85.get()])?,D(10.0)])?);'v_loop_97: while c.truth(B(c.cmp(v_dpi_98.get(),v_lowEnd_91.get())<=0.0)){c.step()?;'v_loop_97_next: {let _=c.method(v_options_89.get(),S("push"),&[v_dpi_98.get()])?;}let _={let old=v_dpi_98.get();let new=c.add(old,D(10.0));store(&v_dpi_98,new);new};}}
store(&v_midEnd_92,c.method(c.global("Math"),S("min"),&[v_maxDpi_86.get(),D(30000.0)])?);
{let v_dpi_100=Cell::new(U);store(&v_dpi_100,c.call(v_alignUp_90.get(),U,&[c.method(c.global("Math"),S("max"),&[D(10100.0),v_minDpi_85.get()])?,D(100.0)])?);'v_loop_99: while c.truth(B(c.cmp(v_dpi_100.get(),v_midEnd_92.get())<=0.0)){c.step()?;'v_loop_99_next: {let _=c.method(v_options_89.get(),S("push"),&[v_dpi_100.get()])?;}let _={let old=v_dpi_100.get();let new=c.add(old,D(100.0));store(&v_dpi_100,new);new};}}
store(&v_highEnd_93,c.method(c.global("Math"),S("min"),&[v_maxDpi_86.get(),D(45000.0)])?);
{let v_dpi_102=Cell::new(U);store(&v_dpi_102,c.call(v_alignUp_90.get(),U,&[c.method(c.global("Math"),S("max"),&[D(30200.0),v_minDpi_85.get()])?,D(200.0)])?);'v_loop_101: while c.truth(B(c.cmp(v_dpi_102.get(),v_highEnd_93.get())<=0.0)){c.step()?;'v_loop_101_next: {let _=c.method(v_options_89.get(),S("push"),&[v_dpi_102.get()])?;}let _={let old=v_dpi_102.get();let new=c.add(old,D(200.0));store(&v_dpi_102,new);new};}}
return Ok(v_options_89.get());
}
Ok(U)
}
// callback @ 421
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_104=caps[0];
let v_encoded_110=Cell::new(U);
let v_v_111=arg(args,0);store(&v_encoded_110,c.get(v_v_111,D(0.0))?);
Ok(B(c.eq(v_encoded_110.get(),c.val(v_raw_104))))
}
// lamzuAtlantisDecodePollingRate @ 417
fn v_lamzuAtlantisDecodePollingRate_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_104=c.slot(U);
let v_family_105=Cell::new(U);
c.assign(v_raw_104,arg(args,0));
let v_v_106=arg(args,1);store(&v_family_105,if v_v_106.undef(){S("wired")}else{v_v_106});
{
let v_table_107=Cell::new(U);
store(&v_table_107,{if c.truth(B(c.eq(v_family_105.get(),S("pulsar")))){c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PULSAR_POLLING_RATES")?}else{c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_POLLING_RATES")?}});
return Ok({let left='v_opt_108: {c.get({let optional=c.method(v_table_107.get(),S("find"),&[c.func(v_callback_109,false,Some(this),&[v_raw_104])])?;if optional.nil(){break 'v_opt_108 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 429
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_113=caps[0];
let v_rate_119=Cell::new(U);
let v_v_120=arg(args,0);store(&v_rate_119,c.get(v_v_120,D(1.0))?);
Ok(B(c.eq(v_rate_119.get(),c.val(v_hertz_113))))
}
// callback @ 431
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_113=caps[0];
let v_rate_122=Cell::new(U);
let v_v_123=arg(args,0);store(&v_rate_122,c.get(v_v_123,D(1.0))?);
Ok(B(c.eq(v_rate_122.get(),c.val(v_hertz_113))))
}
// callback @ 435
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_125=Cell::new(U);
let v_v_126=arg(args,0);store(&v_encoded_125,c.get(v_v_126,D(0.0))?);
Ok(B(c.cmp(v_encoded_125.get(),D(16.0))>=0.0))
}
// callback @ 436
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_128=Cell::new(U);
let v_v_129=arg(args,0);store(&v_encoded_128,c.get(v_v_129,D(0.0))?);
Ok(B(c.cmp(v_encoded_128.get(),D(8.0))<=0.0))
}
// lamzuAtlantisEncodePollingRate @ 427
fn v_lamzuAtlantisEncodePollingRate_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_113=c.slot(U);
let v_family_114=Cell::new(U);
c.assign(v_hertz_113,arg(args,0));
store(&v_family_114,arg(args,1));
{
let v_candidates_115=Cell::new(U);
let v_preferred_116=Cell::new(U);
if c.truth(B(c.eq(v_family_114.get(),S("pulsar")))){{

return Ok({let left='v_opt_117: {c.get({let optional=c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PULSAR_POLLING_RATES")?,S("find"),&[c.func(v_callback_118,false,Some(this),&[v_hertz_113])])?;if optional.nil(){break 'v_opt_117 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}}
store(&v_candidates_115,c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_POLLING_RATES")?,S("filter"),&[c.func(v_callback_121,false,Some(this),&[v_hertz_113])])?);
if c.truth(B(c.eq(c.get(v_candidates_115.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_preferred_116,{if c.truth(B(c.eq(v_family_114.get(),S("receiver")))){c.method(v_candidates_115.get(),S("find"),&[c.func(v_callback_124,false,Some(this),&[])])?}else{c.method(v_candidates_115.get(),S("find"),&[c.func(v_callback_127,false,Some(this),&[])])?}});
return Ok({let left='v_opt_130: {c.get({let optional={let left=v_preferred_116.get();if left.nil(){c.get(v_candidates_115.get(),D(0.0))?}else{left}};if optional.nil(){break 'v_opt_130 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 440
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_132=caps[0];
let v_encoded_135=Cell::new(U);
let v_v_136=arg(args,0);store(&v_encoded_135,c.get(v_v_136,D(0.0))?);
Ok(B(c.eq(v_encoded_135.get(),c.val(v_raw_132))))
}
// lamzuAtlantisDecodeLiftOffDistance @ 439
fn v_lamzuAtlantisDecodeLiftOffDistance_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_132=c.slot(U);
c.assign(v_raw_132,arg(args,0));
{

return Ok({let left='v_opt_133: {c.get({let optional=c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_134,false,Some(this),&[v_raw_132])])?;if optional.nil(){break 'v_opt_133 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 443
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_138=caps[0];
let v_name_141=Cell::new(U);
let v_v_142=arg(args,0);store(&v_name_141,c.get(v_v_142,D(1.0))?);
Ok(B(c.eq(v_name_141.get(),c.val(v_value_138))))
}
// lamzuAtlantisEncodeLiftOffDistance @ 442
fn v_lamzuAtlantisEncodeLiftOffDistance_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_138=c.slot(U);
c.assign(v_value_138,arg(args,0));
{

return Ok({let left='v_opt_139: {c.get({let optional=c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_140,false,Some(this),&[v_value_138])])?;if optional.nil(){break 'v_opt_139 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// lamzuAtlantisLiftOffScale @ 451
fn v_lamzuAtlantisLiftOffScale_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_144=Cell::new(U);
let v_millimetres_145=Cell::new(U);
store(&v_code_144,arg(args,0));
store(&v_millimetres_145,arg(args,1));
{
let v_height_146=Cell::new(U);
store(&v_height_146,c.get(v_millimetres_145.get(),D(c.num(v_code_144.get())-c.num(D(1.0))))?);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_144.get()])?));if !c.truth(left){B(c.eq(v_height_146.get(),U))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("value"),v_code_144.get()),
(S("min"),D(1.0)),
(S("max"),c.get(v_millimetres_145.get(),S("length"))?),
(S("millimetres"),v_height_146.get()),
(S("minMillimetres"),c.get(v_millimetres_145.get(),D(0.0))?),
(S("maxMillimetres"),c.get(v_millimetres_145.get(),D(c.num(c.get(v_millimetres_145.get(),S("length"))?)-c.num(D(1.0))))?),
(S("millimetresByCode"),c.list(&{let mut v_v_147=Vec::new();v_v_147.extend(c.items(v_millimetres_145.get())?);v_v_147}))]));
}
Ok(U)
}
// lamzuAtlantisNearestLiftOffStop @ 466
fn v_lamzuAtlantisNearestLiftOffStop_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_149=Cell::new(U);
store(&v_millimetres_149,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_millimetres_149.get(),D(1.0))<0.0)){S("Low")}else{{if c.truth(B(c.cmp(v_millimetres_149.get(),D(1.5))<0.0)){S("Medium")}else{S("High")}}}});
}
Ok(U)
}
// lamzuAtlantisDecodeAngleTuning @ 470
fn v_lamzuAtlantisDecodeAngleTuning_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_151=Cell::new(U);
store(&v_raw_151,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_raw_151.get(),D(128.0))>=0.0)){D(c.num(v_raw_151.get())-c.num(D(256.0)))}else{v_raw_151.get()}});
}
Ok(U)
}
// lamzuAtlantisEncodeAngleTuning @ 473
fn v_lamzuAtlantisEncodeAngleTuning_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_153=Cell::new(U);
store(&v_degrees_153,arg(args,0));
{

return Ok(D((c.int(v_degrees_153.get())&c.int(D(255.0)))as f64));
}
Ok(U)
}
// lamzuAtlantisDecodeBattery @ 485
fn v_lamzuAtlantisDecodeBattery_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_155=Cell::new(U);
store(&v_payload_155,arg(args,0));
{
let v_percent_156=Cell::new(U);
let v_millivolts_157=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_155.get(),S("length"))?,D(4.0))<0.0)){return Ok(c.obj(&[(S("percent"),Null),
(S("millivolts"),Null),
(S("charging"),B(false))]));}
store(&v_percent_156,{let left=c.get(v_payload_155.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_millivolts_157,D((c.int(D((c.int({let left=c.get(v_payload_155.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_155.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percent_156.get(),D(100.0))<=0.0)){v_percent_156.get()}else{Null}}),
(S("millivolts"),{if c.truth(B(c.cmp(v_millivolts_157.get(),D(0.0))>0.0)){v_millivolts_157.get()}else{Null}}),
(S("charging"),B(c.eq({let left=c.get(v_payload_155.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(1.0))))]));
}
Ok(U)
}
// lamzuAtlantisDecodeFirmware @ 497
fn v_lamzuAtlantisDecodeFirmware_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_159=Cell::new(U);
let v_payload_160=Cell::new(U);
store(&v_label_159,arg(args,0));
store(&v_payload_160,arg(args,1));
{

if c.truth(B(c.cmp(c.get(v_payload_160.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(c.concat(&[S(""),v_label_159.get(),S(" v"),{let left=c.get(v_payload_160.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},S("."),c.method(c.method({let left=c.get(v_payload_160.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// lamzuAtlantisModelFromProductName @ 534
fn v_lamzuAtlantisModelFromProductName_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productName_162=Cell::new(U);
store(&v_productName_162,arg(args,0));
{

return Ok({if c.truth(B(c.eq('v_opt_163: {c.method({let recv=v_productName_162.get();if recv.nil(){break 'v_opt_163 U;}c.method(recv,S("trim"),&[])?},S("toUpperCase"),&[])?},S("LAMZU MAYA")))){S("Maya")}else{U}});
}
Ok(U)
}
// lamzuAtlantisProduct @ 537
fn v_lamzuAtlantisProduct_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_165=Cell::new(U);
let v_productId_166=Cell::new(U);
store(&v_vendorId_165,arg(args,0));
store(&v_productId_166,arg(args,1));
{

if c.truth(B(!c.eq(v_vendorId_165.get(),c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_VENDOR_ID")?))){return Ok(U);}
return Ok(c.method(c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_PRODUCTS")?,S("get"),&[v_productId_166.get()])?);
}
Ok(U)
}
