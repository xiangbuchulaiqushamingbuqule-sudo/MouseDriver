// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// bytech/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_bytech_index","bytechPollingCodeToHz",c.func(v_bytechPollingCodeToHz_1,false,None,&[]));
c.define("m_bytech_index","bytechPollingHzToCode",c.func(v_bytechPollingHzToCode_7,false,None,&[]));
c.define("m_bytech_index","bytechSetCrc",c.func(v_bytechSetCrc_13,false,None,&[]));
c.define("m_bytech_index","bytechBuildSensorQuery",c.func(v_bytechBuildSensorQuery_18,false,None,&[]));
c.define("m_bytech_index","bytechBuildBasicInfoQuery",c.func(v_bytechBuildBasicInfoQuery_20,false,None,&[]));
c.define("m_bytech_index","bytechBuildDpiStagesQuery",c.func(v_bytechBuildDpiStagesQuery_22,false,None,&[]));
c.define("m_bytech_index","bytechBuildSetPollingRate",c.func(v_bytechBuildSetPollingRate_25,false,None,&[]));
c.define("m_bytech_index","bytechBuildSetSensor",c.func(v_bytechBuildSetSensor_29,false,None,&[]));
c.define("m_bytech_index","bytechBuildSetDpi",c.func(v_bytechBuildSetDpi_33,false,None,&[]));
c.define("m_bytech_index","bytechBuildSetSleep",c.func(v_bytechBuildSetSleep_40,false,None,&[]));
c.define("m_bytech_index","bytechDecodeDpiValue",c.func(v_bytechDecodeDpiValue_43,false,None,&[]));
c.define("m_bytech_index","bytechActionFromCode",c.func(v_bytechActionFromCode_47,false,None,&[]));
c.define("m_bytech_index","bytechBuildFetchKeys",c.func(v_bytechBuildFetchKeys_53,false,None,&[]));
c.define("m_bytech_index","bytechBuildSetKeyChunk",c.func(v_bytechBuildSetKeyChunk_56,false,None,&[]));
c.define("m_bytech_index","BYTECH_VENDOR_ID",D(14126.0));
c.define("m_bytech_index","BYTECH_REPORT_ID",D(3.0));
c.define("m_bytech_index","BYTECH_PAYLOAD_LENGTH",D(63.0));
c.define("m_bytech_index","BYTECH_USAGE_PAGE",D(65280.0));
c.define("m_bytech_index","BYTECH_USAGE",D(1.0));
c.define("m_bytech_index","BYTECH_PIAO_PRODUCT_IDS",c.list(&[D(4116.0),D(4117.0)]));
c.define("m_bytech_index","BYTECH_POLLING_RATES",c.list(&[c.list(&[D(0.0),D(1000.0)]),c.list(&[D(1.0),D(500.0)]),c.list(&[D(2.0),D(250.0)]),c.list(&[D(3.0),D(125.0)]),c.list(&[D(4.0),D(8000.0)]),c.list(&[D(5.0),D(4000.0)]),c.list(&[D(6.0),D(2000.0)])]));
c.define("m_bytech_index","BYTECH_BUTTON_NAMES",c.list(&[S("Left Click"),S("Right Click"),S("Middle Click"),S("Back"),S("Forward"),S("DPI Loop")]));
c.define("m_bytech_index","BYTECH_BUTTON_ACTIONS",c.obj(&[(S("Left Click"),D(16843008.0)),
(S("Right Click"),D(16908544.0)),
(S("Middle Click"),D(16974080.0)),
(S("Forward"),D(17039616.0)),
(S("Back"),D(17105152.0)),
(S("DPI Loop"),D(84148224.0)),
(S("DPI Up"),D(83951616.0)),
(S("DPI Down"),D(84017152.0)),
(S("Disabled"),D(0.0))]));
c.define("m_bytech_index","BYTECH_BUTTON_OPTIONS",c.method(c.global("Object"),S("keys"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_BUTTON_ACTIONS")?])?);
Ok(U)
}
// callback @ 17
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_2=caps[0];
let v_c_5=Cell::new(U);
let v_v_6=arg(args,0);store(&v_c_5,c.get(v_v_6,D(0.0))?);
Ok(B(c.eq(v_c_5.get(),c.val(v_code_2))))
}
// bytechPollingCodeToHz @ 16
fn v_bytechPollingCodeToHz_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_2=c.slot(U);
c.assign(v_code_2,arg(args,0));
{
let v_match_3=Cell::new(U);
store(&v_match_3,c.method(c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_POLLING_RATES")?,S("find"),&[c.func(v_callback_4,false,Some(this),&[v_code_2])])?);
return Ok({if c.truth(v_match_3.get()){c.get(v_match_3.get(),D(1.0))?}else{D(1000.0)}});
}
Ok(U)
}
// callback @ 21
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_8=caps[0];
let v_h_11=Cell::new(U);
let v_v_12=arg(args,0);store(&v_h_11,c.get(v_v_12,D(1.0))?);
Ok(B(c.eq(v_h_11.get(),c.val(v_hz_8))))
}
// bytechPollingHzToCode @ 20
fn v_bytechPollingHzToCode_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_8=c.slot(U);
c.assign(v_hz_8,arg(args,0));
{
let v_match_9=Cell::new(U);
store(&v_match_9,c.method(c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_POLLING_RATES")?,S("find"),&[c.func(v_callback_10,false,Some(this),&[v_hz_8])])?);
return Ok({if c.truth(v_match_9.get()){c.get(v_match_9.get(),D(0.0))?}else{D(0.0)}});
}
Ok(U)
}
// bytechSetCrc @ 24
fn v_bytechSetCrc_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_14=Cell::new(U);
store(&v_payload_14,arg(args,0));
{
let v_sum_15=Cell::new(U);
store(&v_sum_15,D(0.0));
{let v_i_17=Cell::new(U);store(&v_i_17,D(1.0));'v_loop_16: while c.truth(B(c.cmp(v_i_17.get(),c.get(v_payload_14.get(),S("length"))?)<0.0)){c.step()?;'v_loop_16_next: {{

let _={store(&v_sum_15,D((c.int(c.add(v_sum_15.get(),{let left=c.get(v_payload_14.get(),v_i_17.get())?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64))};
}}let _={let old=v_i_17.get();let new=c.add(old,D(1.0));store(&v_i_17,new);old};}}
let _={let obj=v_payload_14.get();let key=D(0.0);c.set(obj,key,v_sum_15.get())?};
return Ok(v_payload_14.get());
}
Ok(U)
}
// bytechBuildSensorQuery @ 32
fn v_bytechBuildSensorQuery_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_19=Cell::new(U);
store(&v_packet_19,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_19.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_19.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_19.get();let key=D(3.0);c.set(obj,key,D(10.0))?};
let _={let obj=v_packet_19.get();let key=D(4.0);c.set(obj,key,D(79.0))?};
let _={let obj=v_packet_19.get();let key=D(5.0);c.set(obj,key,D(64.0))?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_19.get()])?);
}
Ok(U)
}
// bytechBuildBasicInfoQuery @ 41
fn v_bytechBuildBasicInfoQuery_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_21=Cell::new(U);
store(&v_packet_21,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_21.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_21.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_21.get();let key=D(3.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_packet_21.get();let key=D(4.0);c.set(obj,key,D(79.0))?};
let _={let obj=v_packet_21.get();let key=D(5.0);c.set(obj,key,D(129.0))?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_21.get()])?);
}
Ok(U)
}
// bytechBuildDpiStagesQuery @ 50
fn v_bytechBuildDpiStagesQuery_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_step_23=Cell::new(U);
store(&v_step_23,arg(args,0));
{
let v_packet_24=Cell::new(U);
store(&v_packet_24,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_24.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_24.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_24.get();let key=D(3.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_24.get();let key=D(4.0);c.set(obj,key,D(79.0))?};
let _={let obj=v_packet_24.get();let key=D(5.0);c.set(obj,key,c.add(D(65.0),v_step_23.get()))?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_24.get()])?);
}
Ok(U)
}
// bytechBuildSetPollingRate @ 59
fn v_bytechBuildSetPollingRate_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateCode_26=Cell::new(U);
let v_wireless_27=Cell::new(U);
store(&v_rateCode_26,arg(args,0));
store(&v_wireless_27,arg(args,1));
{
let v_packet_28=Cell::new(U);
store(&v_packet_28,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_28.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_28.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_packet_28.get();let key=D(3.0);c.set(obj,key,D(49.0))?};
let _={let obj=v_packet_28.get();let key=D(4.0);c.set(obj,key,D(53.0))?};
let _={let obj=v_packet_28.get();let key=D(5.0);c.set(obj,key,D(1.0))?};
if c.truth({let left=v_wireless_27.get();if c.truth(left){B(c.cmp(v_rateCode_26.get(),D(4.0))>=0.0)}else{left}}){{

let _={let obj=v_packet_28.get();let key=D(6.0);c.set(obj,key,v_rateCode_26.get())?};
}}else{{

let _={let obj=v_packet_28.get();let key=D(6.0);c.set(obj,key,D((c.int(D((c.int(v_rateCode_26.get())<<(c.int(D(4.0))&31))as f64))|c.int(v_rateCode_26.get()))as f64))?};
}}
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_28.get()])?);
}
Ok(U)
}
// bytechBuildSetSensor @ 74
fn v_bytechBuildSetSensor_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_30=Cell::new(U);
store(&v_options_30,arg(args,0));
{
let v_packet_31=Cell::new(U);
let v_flags_32=Cell::new(U);
store(&v_packet_31,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_31.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_31.get();let key=D(2.0);c.set(obj,key,D(3.0))?};
let _={let obj=v_packet_31.get();let key=D(3.0);c.set(obj,key,D(50.0))?};
let _={let obj=v_packet_31.get();let key=D(4.0);c.set(obj,key,D(53.0))?};
let _={let obj=v_packet_31.get();let key=D(5.0);c.set(obj,key,D(3.0))?};
let _={let obj=v_packet_31.get();let key=D(6.0);c.set(obj,key,c.get(v_options_30.get(),S("lod"))?)?};
let _={let obj=v_packet_31.get();let key=D(7.0);c.set(obj,key,c.get(v_options_30.get(),S("debounce"))?)?};
store(&v_flags_32,D(0.0));
if c.truth(B(c.eq(c.get(v_options_30.get(),S("workSpeedMode"))?,D(1.0)))){let _={store(&v_flags_32,D(64.0))};}else{if c.truth(B(c.eq(c.get(v_options_30.get(),S("workSpeedMode"))?,D(2.0)))){let _={store(&v_flags_32,D(128.0))};}}
if c.truth(c.get(v_options_30.get(),S("glassMode"))?){let _={let old=v_flags_32.get();let new=D((c.int(old)|c.int(D(2.0)))as f64);store(&v_flags_32,new);new};}
if c.truth(c.get(v_options_30.get(),S("angleSnap"))?){let _={let old=v_flags_32.get();let new=D((c.int(old)|c.int(D(1.0)))as f64);store(&v_flags_32,new);new};}
if c.truth(c.get(v_options_30.get(),S("rippleControl"))?){let _={let old=v_flags_32.get();let new=D((c.int(old)|c.int(D(16.0)))as f64);store(&v_flags_32,new);new};}
if c.truth(c.get(v_options_30.get(),S("motionSync"))?){let _={let old=v_flags_32.get();let new=D((c.int(old)|c.int(D(32.0)))as f64);store(&v_flags_32,new);new};}
let _={let obj=v_packet_31.get();let key=D(8.0);c.set(obj,key,v_flags_32.get())?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_31.get()])?);
}
Ok(U)
}
// bytechBuildSetDpi @ 99
fn v_bytechBuildSetDpi_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageIndex_34=Cell::new(U);
let v_dpi_35=Cell::new(U);
let v_stageCount_36=Cell::new(U);
store(&v_stageIndex_34,arg(args,0));
store(&v_dpi_35,arg(args,1));
let v_v_37=arg(args,2);store(&v_stageCount_36,if v_v_37.undef(){D(6.0)}else{v_v_37});
{
let v_packet_38=Cell::new(U);
let v_rawVal_39=Cell::new(U);
store(&v_packet_38,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_38.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_38.get();let key=D(2.0);c.set(obj,key,D(6.0))?};
let _={let obj=v_packet_38.get();let key=D(3.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_38.get();let key=D(4.0);c.set(obj,key,D(58.0))?};
let _={let obj=v_packet_38.get();let key=D(5.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_38.get();let key=D(6.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(c.add(v_stageIndex_34.get(),D(1.0)))&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(v_stageCount_36.get())&c.int(D(15.0)))as f64)))as f64))?};
store(&v_rawVal_39,{if c.truth(B(c.cmp(v_dpi_35.get(),D(30000.0))>=0.0)){v_dpi_35.get()}else{D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_35.get())/c.num(D(50.0)))])?)-c.num(D(1.0)))}});
let _={let obj=v_packet_38.get();let key=D(7.0);c.set(obj,key,D((c.int(v_rawVal_39.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_38.get();let key=D(8.0);c.set(obj,key,D((c.int(D((c.int(v_rawVal_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_38.get();let key=D(9.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_packet_38.get();let key=D(10.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_packet_38.get();let key=D(11.0);c.set(obj,key,D(255.0))?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_38.get()])?);
}
Ok(U)
}
// bytechBuildSetSleep @ 115
fn v_bytechBuildSetSleep_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_units_41=Cell::new(U);
store(&v_units_41,arg(args,0));
{
let v_packet_42=Cell::new(U);
store(&v_packet_42,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_42.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_42.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_packet_42.get();let key=D(3.0);c.set(obj,key,D(49.0))?};
let _={let obj=v_packet_42.get();let key=D(4.0);c.set(obj,key,D(53.0))?};
let _={let obj=v_packet_42.get();let key=D(5.0);c.set(obj,key,D(8.0))?};
let _={let obj=v_packet_42.get();let key=D(6.0);c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(255.0),v_units_41.get()])?])?)?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_42.get()])?);
}
Ok(U)
}
// bytechDecodeDpiValue @ 125
fn v_bytechDecodeDpiValue_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_low_44=Cell::new(U);
let v_high_45=Cell::new(U);
store(&v_low_44,arg(args,0));
store(&v_high_45,arg(args,1));
{
let v_val_46=Cell::new(U);
store(&v_val_46,D((c.int(D((c.int(v_low_44.get())&c.int(D(255.0)))as f64))|c.int(D((c.int(D((c.int(v_high_45.get())&c.int(D(255.0)))as f64))<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({if c.truth(B(c.cmp(v_val_46.get(),D(30000.0))>=0.0)){v_val_46.get()}else{D(c.num(c.add(v_val_46.get(),D(1.0)))*c.num(D(50.0)))}});
}
Ok(U)
}
// bytechActionFromCode @ 149
fn v_bytechActionFromCode_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_48=Cell::new(U);
store(&v_code_48,arg(args,0));
{

if c.truth({let left=B(c.eq(v_code_48.get(),D(84148480.0)));if !c.truth(left){B(c.eq(v_code_48.get(),D(84148224.0)))}else{left}}){return Ok(S("DPI Loop"));}
{'v_loop_49: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_BUTTON_ACTIONS")?])?)?{c.step()?;let v_name_50=Cell::new(U);
let v_val_51=Cell::new(U);let v_v_52=elem;store(&v_name_50,c.get(v_v_52,D(0.0))?);store(&v_val_51,c.get(v_v_52,D(1.0))?);'v_loop_49_next: {{

if c.truth(B(c.eq(v_val_51.get(),v_code_48.get()))){return Ok(v_name_50.get());}
}}}}
return Ok(S("Left Click"));
}
Ok(U)
}
// bytechBuildFetchKeys @ 158
fn v_bytechBuildFetchKeys_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_chunkIndex_54=Cell::new(U);
store(&v_chunkIndex_54,arg(args,0));
{
let v_packet_55=Cell::new(U);
store(&v_packet_55,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_55.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_55.get();let key=D(2.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_packet_55.get();let key=D(3.0);c.set(obj,key,v_chunkIndex_54.get())?};
let _={let obj=v_packet_55.get();let key=D(4.0);c.set(obj,key,D(79.0))?};
let _={let obj=v_packet_55.get();let key=D(5.0);c.set(obj,key,v_chunkIndex_54.get())?};
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_55.get()])?);
}
Ok(U)
}
// bytechBuildSetKeyChunk @ 167
fn v_bytechBuildSetKeyChunk_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_chunkIndex_57=Cell::new(U);
let v_offset_58=Cell::new(U);
let v_chunk_59=Cell::new(U);
let v_isLast_60=Cell::new(U);
store(&v_chunkIndex_57,arg(args,0));
store(&v_offset_58,arg(args,1));
store(&v_chunk_59,arg(args,2));
store(&v_isLast_60,arg(args,3));
{
let v_packet_61=Cell::new(U);
store(&v_packet_61,c.new_(c.global("Uint8Array"),&[c.load("m_bytech_index",super::m_bytech_index::init,"BYTECH_PAYLOAD_LENGTH")?])?);
let _={let obj=v_packet_61.get();let key=D(1.0);c.set(obj,key,D(80.0))?};
let _={let obj=v_packet_61.get();let key=D(2.0);c.set(obj,key,c.get(v_chunk_59.get(),S("length"))?)?};
let _={let obj=v_packet_61.get();let key=D(3.0);c.set(obj,key,c.add(D(128.0),v_chunkIndex_57.get()))?};
let _={let obj=v_packet_61.get();let key=D(4.0);c.set(obj,key,{if c.truth(v_isLast_60.get()){D(50.0)}else{D(49.0)}})?};
let _={let obj=v_packet_61.get();let key=D(5.0);c.set(obj,key,v_offset_58.get())?};
{let v_c_63=Cell::new(U);store(&v_c_63,D(0.0));'v_loop_62: while c.truth(B(c.cmp(v_c_63.get(),c.get(v_chunk_59.get(),S("length"))?)<0.0)){c.step()?;'v_loop_62_next: {{

let _={let obj=v_packet_61.get();let key=c.add(D(6.0),v_c_63.get());c.set(obj,key,c.get(v_chunk_59.get(),v_c_63.get())?)?};
}}let _={let old=v_c_63.get();let new=c.add(old,D(1.0));store(&v_c_63,new);old};}}
return Ok(c.call(c.load("m_bytech_index",super::m_bytech_index::init,"bytechSetCrc")?,U,&[v_packet_61.get()])?);
}
Ok(U)
}
