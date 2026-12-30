// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// rawm/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_rawm_index","parseRawmIdentity",c.func(v_parseRawmIdentity_1,false,None,&[]));
c.define("m_rawm_index","requireNumber",c.func(v_requireNumber_15,false,None,&[]));
c.define("m_rawm_index","requireArray",c.func(v_requireArray_18,false,None,&[]));
c.define("m_rawm_index","requireBoolean",c.func(v_requireBoolean_21,false,None,&[]));
c.define("m_rawm_index","rawmCrc16",c.func(v_rawmCrc16_24,false,None,&[]));
c.define("m_rawm_index","finishRawmCommand",c.func(v_finishRawmCommand_29,false,None,&[]));
c.define("m_rawm_index","buildRawmMouseParams",c.func(v_buildRawmMouseParams_36,false,None,&[]));
c.define("m_rawm_index","buildRawmSleepCommand",c.func(v_buildRawmSleepCommand_62,false,None,&[]));
c.define("m_rawm_index","frameRawmEvents",c.func(v_frameRawmEvents_66,false,None,&[]));
c.define("m_rawm_index","buildRawmQuery",c.func(v_buildRawmQuery_73,false,None,&[]));
c.define("m_rawm_index","frameRawmEvent",c.func(v_frameRawmEvent_79,false,None,&[]));
c.define("m_rawm_index","rawmEventPayload",c.func(v_rawmEventPayload_83,false,None,&[]));
c.define("m_rawm_index","parseRawmQueryResult",c.func(v_parseRawmQueryResult_88,false,None,&[]));
c.define("m_rawm_index","RAWM_VENDOR_ID",D(6421.0));
c.define("m_rawm_index","RAWM_USAGE_PAGE",D(65280.0));
c.define("m_rawm_index","RAWM_USAGE",D(1.0));
c.define("m_rawm_index","RAWM_REPORT_ID",D(0.0));
c.define("m_rawm_index","RAWM_PACKET_SIZE",D(64.0));
c.define("m_rawm_index","RAWM_DEVICES",c.new_(c.global("Map"),&[c.literal("[[9000,{\"name\":\"Blade 1\",\"receiver\":false,\"verified\":true}],[9001,{\"name\":\"ML01\",\"receiver\":false,\"verified\":true}],[9002,{\"name\":\"RAWM receiver\",\"receiver\":true,\"verified\":true}],[9003,{\"name\":\"RAWM 8K receiver\",\"receiver\":true,\"verified\":true}],[9004,{\"name\":\"MH01\",\"receiver\":false,\"verified\":true}],[9005,{\"name\":\"SL01\",\"receiver\":false,\"verified\":true}],[9006,{\"name\":\"SH01\",\"receiver\":false,\"verified\":true}],[9007,{\"name\":\"SH01\",\"receiver\":false,\"verified\":true}],[9008,{\"name\":\"SH01 Pro\",\"receiver\":false,\"verified\":true}],[9009,{\"name\":\"MH01 Pro\",\"receiver\":false,\"verified\":true}],[9010,{\"name\":\"SH01 Pro\",\"receiver\":false,\"verified\":true}],[9011,{\"name\":\"ES21\",\"receiver\":false,\"verified\":true}],[9012,{\"name\":\"ES21 Pro\",\"receiver\":false,\"verified\":true}],[9013,{\"name\":\"RAWM 8K receiver\",\"receiver\":true,\"verified\":true}],[9014,{\"name\":\"DH8 receiver\",\"receiver\":true,\"verified\":true}],[9015,{\"name\":\"ES21M\",\"receiver\":false,\"verified\":true}],[9016,{\"name\":\"ER21 Pro\",\"receiver\":false,\"verified\":true}],[9017,{\"name\":\"ER21M\",\"receiver\":false,\"verified\":true}]]")?])?);
c.define("m_rawm_index","RAWM_PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_DEVICES")?,S("keys"),&[])?])?);
c.define("m_rawm_index","numberValue",c.func(v_callback_99,false,Some(this),&[]));
c.define("m_rawm_index","boolValue",c.func(v_callback_101,false,Some(this),&[]));
c.define("m_rawm_index","signedByteValue",c.func(v_callback_103,false,Some(this),&[]));
Ok(U)
}
// callback @ 45
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_6=Cell::new(U);
store(&v_item_6,arg(args,0));
Ok(B(c.eq(S(c.typeof_(v_item_6.get())),S("number"))))
}
// callback @ 50
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_8=Cell::new(U);
store(&v_item_8,arg(args,0));
Ok(B(c.eq(S(c.typeof_(v_item_8.get())),S("number"))))
}
// callback @ 61
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_10=Cell::new(U);
store(&v_item_10,arg(args,0));
Ok(B(c.eq(S(c.typeof_(v_item_10.get())),S("number"))))
}
// callback @ 64
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_12=Cell::new(U);
store(&v_item_12,arg(args,0));
Ok(B(c.eq(S(c.typeof_(v_item_12.get())),S("number"))))
}
// callback @ 66
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_14=Cell::new(U);
store(&v_item_14,arg(args,0));
Ok(B(c.eq(S(c.typeof_(v_item_14.get())),S("number"))))
}
// parseRawmIdentity @ 36
fn v_parseRawmIdentity_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_json_2=Cell::new(U);
store(&v_json_2,arg(args,0));
{
let v_value_3=Cell::new(U);
let v_glass_4=Cell::new(U);
store(&v_value_3,c.method(c.global("JSON"),S("parse"),&[v_json_2.get()])?);
store(&v_glass_4,c.get(v_value_3.get(),S("gm"))?);
return Ok(c.obj(&[(S("revision"),{if c.truth(B(c.eq(S(c.typeof_({let left=c.get(v_value_3.get(),S("revision"))?;if left.nil(){c.get(v_value_3.get(),S("r"))?}else{left}})),S("string")))){c.call(c.global("String"),U,&[{let left=c.get(v_value_3.get(),S("revision"))?;if left.nil(){c.get(v_value_3.get(),S("r"))?}else{left}}])?}else{U}}),
(S("battery"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("battery"))?])?),
(S("charging"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("chr"))?])?),
(S("dpi"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("cpi"))?])?),
(S("pollingRate"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("polling"))?])?),
(S("dpiLevels"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_value_3.get(),S("cpi_l"))?])?){c.method(c.get(v_value_3.get(),S("cpi_l"))?,S("filter"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{U}}),
(S("powerMode"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("pm"))?])?),
(S("deviceName"),{if c.truth(B(c.eq(S(c.typeof_(c.get(v_value_3.get(),S("dn"))?)),S("string")))){c.get(v_value_3.get(),S("dn"))?}else{U}}),
(S("productId"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("pi"))?])?),
(S("lod"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("lod"))?])?),
(S("keyDelay"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_value_3.get(),S("kd"))?])?){c.method(c.get(v_value_3.get(),S("kd"))?,S("filter"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{U}}),
(S("motionSync"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("ms"))?])?),
(S("angleTuning"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"signedByteValue")?,U,&[c.get(v_value_3.get(),S("at"))?])?),
(S("angleSnapping"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("as"))?])?),
(S("rippleControl"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("rctrl"))?])?),
(S("sleepTime"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("st"))?])?),
(S("wired"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("wired"))?])?),
(S("sensor"),{if c.truth(B(c.eq(S(c.typeof_(c.get(v_value_3.get(),S("sst"))?)),S("string")))){c.get(v_value_3.get(),S("sst"))?}else{U}}),
(S("glassMode"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[v_glass_4.get()])?){c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_glass_4.get(),D(0.0))?])?}else{c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[v_glass_4.get()])?}}),
(S("glassModeEnabled"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[v_glass_4.get()])?){c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_glass_4.get(),D(1.0))?])?}else{{if c.truth(B(c.eq(v_glass_4.get(),U))){U}else{D(1.0)}}}}),
(S("light"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("light"))?])?),
(S("cpiLevelColors"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_value_3.get(),S("cpi_l_c"))?])?){c.method(c.get(v_value_3.get(),S("cpi_l_c"))?,S("filter"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{U}}),
(S("onboard"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("ob"))?])?),
(S("txOutputPower"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("top"))?])?),
(S("batteryLevels"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_value_3.get(),S("bl"))?])?){c.method(c.get(v_value_3.get(),S("bl"))?,S("filter"),&[c.func(v_callback_11,false,Some(this),&[])])?}else{U}}),
(S("autoTxPower"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"numberValue")?,U,&[c.get(v_value_3.get(),S("atp"))?])?),
(S("onboardStatus"),{if c.truth(c.method(c.global("Array"),S("isArray"),&[c.get(v_value_3.get(),S("ocs"))?])?){c.method(c.get(v_value_3.get(),S("ocs"))?,S("filter"),&[c.func(v_callback_13,false,Some(this),&[])])?}else{U}}),
(S("crcSupported"),c.call(c.load("m_rawm_index",super::m_rawm_index::init,"boolValue")?,U,&[c.get(v_value_3.get(),S("crc"))?])?)]));
}
Ok(U)
}
// requireNumber @ 70
fn v_requireNumber_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_16=Cell::new(U);
let v_name_17=Cell::new(U);
store(&v_value_16,arg(args,0));
store(&v_name_17,arg(args,1));
{

if c.truth(B(c.eq(v_value_16.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("RAWM did not report "),v_name_17.get(),S("; refusing a partial configuration write.")])])?);}
return Ok(v_value_16.get());
}
Ok(U)
}
// requireArray @ 75
fn v_requireArray_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_19=Cell::new(U);
let v_name_20=Cell::new(U);
store(&v_value_19,arg(args,0));
store(&v_name_20,arg(args,1));
{

if c.truth(B(!c.truth(v_value_19.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("RAWM did not report "),v_name_20.get(),S("; refusing a partial configuration write.")])])?);}
return Ok(v_value_19.get());
}
Ok(U)
}
// requireBoolean @ 80
fn v_requireBoolean_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_22=Cell::new(U);
let v_name_23=Cell::new(U);
store(&v_value_22,arg(args,0));
store(&v_name_23,arg(args,1));
{

if c.truth(B(c.eq(v_value_22.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("RAWM did not report "),v_name_23.get(),S("; refusing a partial configuration write.")])])?);}
return Ok(v_value_22.get());
}
Ok(U)
}
// rawmCrc16 @ 85
fn v_rawmCrc16_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_25=Cell::new(U);
store(&v_bytes_25,arg(args,0));
{
let v_crc_26=Cell::new(U);
store(&v_crc_26,D(65535.0));
{'v_loop_27: for elem in c.items(v_bytes_25.get())?{c.step()?;let v_byte_28=Cell::new(U);store(&v_byte_28,elem);'v_loop_27_next: {{

let _={store(&v_crc_26,D((c.int(D((c.int(D((c.int(v_crc_26.get())>>(c.int(D(8.0))&31))as f64))|c.int(D((c.int(v_crc_26.get())<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64))};
let _={let old=v_crc_26.get();let new=D((c.int(old)^c.int(v_byte_28.get()))as f64);store(&v_crc_26,new);new};
let _={let old=v_crc_26.get();let new=D((c.int(old)^c.int(D((c.int(D((c.int(v_crc_26.get())&c.int(D(255.0)))as f64))>>(c.int(D(4.0))&31))as f64)))as f64);store(&v_crc_26,new);new};
let _={let old=v_crc_26.get();let new=D((c.int(old)^c.int(D((c.int(D((c.int(v_crc_26.get())<<(c.int(D(12.0))&31))as f64))&c.int(D(65535.0)))as f64)))as f64);store(&v_crc_26,new);new};
let _={let old=v_crc_26.get();let new=D((c.int(old)^c.int(D((c.int(D((c.int(D((c.int(v_crc_26.get())&c.int(D(255.0)))as f64))<<(c.int(D(5.0))&31))as f64))&c.int(D(65535.0)))as f64)))as f64);store(&v_crc_26,new);new};
}}}}
return Ok(D((c.int(v_crc_26.get())&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// finishRawmCommand @ 96
fn v_finishRawmCommand_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_30=Cell::new(U);
let v_crcSupported_31=Cell::new(U);
store(&v_command_30,arg(args,0));
store(&v_crcSupported_31,arg(args,1));
{
let v_base_32=Cell::new(U);
let v_length_33=Cell::new(U);
let v_crc_34=Cell::new(U);
let v_wrapped_35=Cell::new(U);
store(&v_base_32,c.method(c.global("Uint8Array"),S("from"),&[v_command_30.get()])?);
store(&v_length_33,c.get(v_base_32.get(),S("length"))?);
let _={let obj=v_base_32.get();let key=D(0.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(v_length_33.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(240.0)))as f64))|c.int(D((c.int(c.get(v_base_32.get(),D(0.0))?)&c.int(D(15.0)))as f64)))as f64))?};
let _={let obj=v_base_32.get();let key=D(1.0);c.set(obj,key,D((c.int(v_length_33.get())&c.int(D(255.0)))as f64))?};
if c.truth(B(!c.truth(v_crcSupported_31.get()))){return Ok(v_base_32.get());}
store(&v_crc_34,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"rawmCrc16")?,U,&[v_base_32.get()])?);
store(&v_wrapped_35,c.new_(c.global("Uint8Array"),&[c.add(v_length_33.get(),D(5.0))])?);
let _={let obj=v_wrapped_35.get();let key=D(0.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(c.get(v_wrapped_35.get(),S("length"))?)>>(c.int(D(4.0))&31))as f64))&c.int(D(240.0)))as f64))|c.int(D(3.0)))as f64))?};
let _={let obj=v_wrapped_35.get();let key=D(1.0);c.set(obj,key,D((c.int(c.get(v_wrapped_35.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_wrapped_35.get();let key=D(2.0);c.set(obj,key,D(36.0))?};
let _={let obj=v_wrapped_35.get();let key=D(3.0);c.set(obj,key,D((c.int(v_crc_34.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_wrapped_35.get();let key=D(4.0);c.set(obj,key,D((c.int(v_crc_34.get())>>(c.int(D(8.0))&31))as f64))?};
let _=c.method(v_wrapped_35.get(),S("set"),&[v_base_32.get(),D(5.0)])?;
return Ok(v_wrapped_35.get());
}
Ok(U)
}
// callback @ 127
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_50=Cell::new(U);
store(&v_value_50,arg(args,0));
Ok(B(!c.eq(D((c.int(v_value_50.get())&c.int(D(4294901760.0)))as f64),D(0.0))))
}
// callback @ 140
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_58=Cell::new(U);
store(&v_color_58,arg(args,0));
Ok(D((c.int(v_color_58.get())&c.int(D(7.0)))as f64))
}
// buildRawmMouseParams @ 114
fn v_buildRawmMouseParams_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_37=Cell::new(U);
store(&v_identity_37,arg(args,0));
{
let v_dpi_38=Cell::new(U);
let v_polling_39=Cell::new(U);
let v_light_40=Cell::new(U);
let v_levels_41=Cell::new(U);
let v_colors_42=Cell::new(U);
let v_keyDelay_43=Cell::new(U);
let v_batteryLevels_44=Cell::new(U);
let v_onboardStatus_45=Cell::new(U);
let v_bytes_46=Cell::new(U);
let v_wideDpi_47=Cell::new(U);
let v_wideLevels_48=Cell::new(U);
store(&v_dpi_38,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireNumber")?,U,&[c.get(v_identity_37.get(),S("dpi"))?,S("current DPI")])?);
store(&v_polling_39,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireNumber")?,U,&[c.get(v_identity_37.get(),S("pollingRate"))?,S("polling rate")])?);
store(&v_light_40,{let left=c.get(v_identity_37.get(),S("light"))?;if left.nil(){D(48.0)}else{left}});
store(&v_levels_41,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireArray")?,U,&[c.get(v_identity_37.get(),S("dpiLevels"))?,S("DPI stages")])?);
store(&v_colors_42,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireArray")?,U,&[c.get(v_identity_37.get(),S("cpiLevelColors"))?,S("DPI stage colors")])?);
store(&v_keyDelay_43,c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireArray")?,U,&[c.get(v_identity_37.get(),S("keyDelay"))?,S("button debounce values")])?);
store(&v_batteryLevels_44,{let left=c.get(v_identity_37.get(),S("batteryLevels"))?;if left.nil(){c.list(&[D(4100.0),D(4000.0),D(3950.0),D(3900.0),D(3850.0),D(3800.0),D(3750.0),D(3700.0),D(3500.0),D(3300.0),D(3100.0)])}else{left}});
store(&v_onboardStatus_45,{let left=c.get(v_identity_37.get(),S("onboardStatus"))?;if left.nil(){c.list(&[D(132.0),D(130.0),D(131.0),D(129.0)])}else{left}});
store(&v_bytes_46,c.list(&[D(3.0),D(0.0),D(21.0)]));
store(&v_wideDpi_47,B(!c.eq(D((c.int(v_dpi_38.get())&c.int(D(4294901760.0)))as f64),D(0.0))));
let _=c.method(v_bytes_46.get(),S("push"),&[{if c.truth(v_wideDpi_47.get()){D(0.0)}else{D((c.int(v_dpi_38.get())&c.int(D(255.0)))as f64)}},{if c.truth(v_wideDpi_47.get()){D(0.0)}else{D((c.int(D((c.int(v_dpi_38.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)}}])?;
let _=c.method(v_bytes_46.get(),S("push"),&[D((c.int(v_polling_39.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_polling_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),v_light_40.get()])?;
store(&v_wideLevels_48,c.method(v_levels_41.get(),S("some"),&[c.func(v_callback_49,false,Some(this),&[])])?);
let _=c.method(v_bytes_46.get(),S("push"),&[{if c.truth(v_wideLevels_48.get()){D(0.0)}else{c.get(v_levels_41.get(),S("length"))?}}])?;
if c.truth(B(!c.truth(v_wideLevels_48.get()))){{'v_loop_51: for elem in c.items(v_levels_41.get())?{c.step()?;let v_value_52=Cell::new(U);store(&v_value_52,elem);'v_loop_51_next: {let _=c.method(v_bytes_46.get(),S("push"),&[D((c.int(v_value_52.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_52.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;}}}}
let _=c.method(v_bytes_46.get(),S("push"),&[{let left=c.get(v_identity_37.get(),S("onboard"))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_identity_37.get(),S("powerMode"))?;if left.nil(){D(2.0)}else{left}}])?;
let _=c.method(v_bytes_46.get(),S("push"),&[{if c.truth(v_wideDpi_47.get()){D((c.int(v_dpi_38.get())&c.int(D(255.0)))as f64)}else{D(0.0)}},{if c.truth(v_wideDpi_47.get()){D((c.int(D((c.int(v_dpi_38.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)}else{D(0.0)}},{if c.truth(v_wideDpi_47.get()){D((c.int(D((c.int(v_dpi_38.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)}else{D(0.0)}},{if c.truth(v_wideDpi_47.get()){D((c.int(D((c.int(v_dpi_38.get())>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64)}else{D(0.0)}}])?;
let _=c.method(v_bytes_46.get(),S("push"),&[{if c.truth(v_wideLevels_48.get()){c.get(v_levels_41.get(),S("length"))?}else{D(0.0)}}])?;
if c.truth(v_wideLevels_48.get()){{'v_loop_53: for elem in c.items(v_levels_41.get())?{c.step()?;let v_value_54=Cell::new(U);store(&v_value_54,elem);'v_loop_53_next: {let _=c.method(v_bytes_46.get(),S("push"),&[D((c.int(v_value_54.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_54.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_54.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_54.get())>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64)])?;}}}}
let _=c.method(v_bytes_46.get(),S("push"),&{let mut v_v_55=Vec::new();v_v_55.push(c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireNumber")?,U,&[c.get(v_identity_37.get(),S("lod"))?,S("lift-off distance")])?);v_v_55.push(c.get(v_keyDelay_43.get(),S("length"))?);v_v_55.extend(c.items(v_keyDelay_43.get())?);v_v_55})?;
let _=c.method(v_bytes_46.get(),S("push"),&[c.call(c.global("Number"),U,&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireBoolean")?,U,&[c.get(v_identity_37.get(),S("motionSync"))?,S("Motion Sync")])?])?,D((c.int(c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireNumber")?,U,&[c.get(v_identity_37.get(),S("angleTuning"))?,S("angle tuning")])?)&c.int(D(255.0)))as f64),c.call(c.global("Number"),U,&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireBoolean")?,U,&[c.get(v_identity_37.get(),S("angleSnapping"))?,S("angle snapping")])?])?,c.call(c.global("Number"),U,&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"requireBoolean")?,U,&[c.get(v_identity_37.get(),S("rippleControl"))?,S("ripple control")])?])?])?;
let _=c.method(v_bytes_46.get(),S("push"),&{let mut v_v_56=Vec::new();v_v_56.push(c.get(v_colors_42.get(),S("length"))?);v_v_56.extend(c.items(c.method(v_colors_42.get(),S("map"),&[c.func(v_callback_57,false,Some(this),&[])])?)?);v_v_56})?;
let _=c.method(v_bytes_46.get(),S("push"),&[{let left=c.get(v_identity_37.get(),S("txOutputPower"))?;if left.nil(){D(255.0)}else{left}},c.get(v_batteryLevels_44.get(),S("length"))?])?;
{'v_loop_59: for elem in c.items(v_batteryLevels_44.get())?{c.step()?;let v_value_60=Cell::new(U);store(&v_value_60,elem);'v_loop_59_next: {let _=c.method(v_bytes_46.get(),S("push"),&[D((c.int(v_value_60.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_60.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?;}}}
let _=c.method(v_bytes_46.get(),S("push"),&{let mut v_v_61=Vec::new();v_v_61.push({let left=c.get(v_identity_37.get(),S("autoTxPower"))?;if left.nil(){D(1.0)}else{left}});v_v_61.push(c.get(v_onboardStatus_45.get(),S("length"))?);v_v_61.extend(c.items(v_onboardStatus_45.get())?);v_v_61})?;
let _=c.method(v_bytes_46.get(),S("push"),&[{let left=c.get(v_identity_37.get(),S("glassModeEnabled"))?;if left.nil(){D(0.0)}else{left}}])?;
return Ok(c.call(c.load("m_rawm_index",super::m_rawm_index::init,"finishRawmCommand")?,U,&[v_bytes_46.get(),B(c.eq(c.get(v_identity_37.get(),S("crcSupported"))?,B(true)))])?);
}
Ok(U)
}
// buildRawmSleepCommand @ 148
fn v_buildRawmSleepCommand_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_63=Cell::new(U);
let v_crcSupported_64=Cell::new(U);
store(&v_seconds_63,arg(args,0));
let v_v_65=arg(args,1);store(&v_crcSupported_64,if v_v_65.undef(){B(false)}else{v_v_65});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_63.get()])?));if !c.truth(left){B(c.cmp(v_seconds_63.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_63.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("RAWM sleep timeout must fit in 16 bits.")])?);}
return Ok(c.call(c.load("m_rawm_index",super::m_rawm_index::init,"finishRawmCommand")?,U,&[c.list(&[D(3.0),D(0.0),D(33.0),D((c.int(v_seconds_63.get())&c.int(D(255.0)))as f64),D((c.int(v_seconds_63.get())>>(c.int(D(8.0))&31))as f64)]),v_crcSupported_64.get()])?);
}
Ok(U)
}
// frameRawmEvents @ 153
fn v_frameRawmEvents_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_67=Cell::new(U);
let v_channel_68=Cell::new(U);
store(&v_payload_67,arg(args,0));
store(&v_channel_68,arg(args,1));
{
let v_maximum_69=Cell::new(U);
let v_frames_70=Cell::new(U);
store(&v_maximum_69,{if c.truth(B(c.eq(v_channel_68.get(),U))){D(63.0)}else{D(62.0)}});
store(&v_frames_70,c.list(&[]));
{let v_offset_72=Cell::new(U);store(&v_offset_72,D(0.0));'v_loop_71: while c.truth(B(c.cmp(v_offset_72.get(),c.get(v_payload_67.get(),S("length"))?)<0.0)){c.step()?;'v_loop_71_next: {{

let _=c.method(v_frames_70.get(),S("push"),&[c.call(c.load("m_rawm_index",super::m_rawm_index::init,"frameRawmEvent")?,U,&[c.method(v_payload_67.get(),S("slice"),&[v_offset_72.get(),c.add(v_offset_72.get(),v_maximum_69.get())])?,v_channel_68.get()])?])?;
}}let _={let old=v_offset_72.get();let new=c.add(old,v_maximum_69.get());store(&v_offset_72,new);new};}}
return Ok(v_frames_70.get());
}
Ok(U)
}
// buildRawmQuery @ 162
fn v_buildRawmQuery_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timestampSeconds_74=Cell::new(U);
let v_v_75=arg(args,0);store(&v_timestampSeconds_74,if v_v_75.undef(){c.method(c.global("Math"),S("floor"),&[D(c.num(c.method(c.global("Date"),S("now"),&[])?)/c.num(D(1000.0)))])?}else{v_v_75});
{
let v_packet_76=Cell::new(U);
store(&v_packet_76,c.new_(c.global("Uint8Array"),&[D(13.0)])?);
let _={let obj=v_packet_76.get();let key=D(0.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_packet_76.get();let key=D(1.0);c.set(obj,key,c.get(v_packet_76.get(),S("length"))?)?};
let _={let obj=v_packet_76.get();let key=D(2.0);c.set(obj,key,D(3.0))?};
{let v_index_78=Cell::new(U);store(&v_index_78,D(0.0));'v_loop_77: while c.truth(B(c.cmp(v_index_78.get(),D(8.0))<0.0)){c.step()?;'v_loop_77_next: {{

let _={let obj=v_packet_76.get();let key=c.add(D(5.0),v_index_78.get());c.set(obj,key,D((c.int(c.method(c.global("Math"),S("floor"),&[D(c.num(v_timestampSeconds_74.get())/c.num(D(c.num(D(2.0)).powf(c.num(D(c.num(v_index_78.get())*c.num(D(8.0))))))))])?)&c.int(D(255.0)))as f64))?};
}}let _={let old=v_index_78.get();let new=c.add(old,D(1.0));store(&v_index_78,new);new};}}
return Ok(v_packet_76.get());
}
Ok(U)
}
// frameRawmEvent @ 172
fn v_frameRawmEvent_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_80=Cell::new(U);
let v_channel_81=Cell::new(U);
store(&v_payload_80,arg(args,0));
store(&v_channel_81,arg(args,1));
{
let v_packet_82=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_80.get(),S("length"))?,{if c.truth(B(c.eq(v_channel_81.get(),U))){D(63.0)}else{D(62.0)}})>0.0)){return Err(c.new_(c.global("RangeError"),&[S("RAWM event payload exceeds one HID report.")])?);}
store(&v_packet_82,c.new_(c.global("Uint8Array"),&[c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_PACKET_SIZE")?])?);
if c.truth(B(c.eq(v_channel_81.get(),U))){{

let _={let obj=v_packet_82.get();let key=D(0.0);c.set(obj,key,D((c.int(D(128.0))|c.int(c.get(v_payload_80.get(),S("length"))?))as f64))?};
let _=c.method(v_packet_82.get(),S("set"),&[v_payload_80.get(),D(1.0)])?;
}}else{{

let _={let obj=v_packet_82.get();let key=D(0.0);c.set(obj,key,D((c.int(D(192.0))|c.int(D((c.int(v_channel_81.get())&c.int(D(63.0)))as f64)))as f64))?};
let _={let obj=v_packet_82.get();let key=D(1.0);c.set(obj,key,D((c.int(D(128.0))|c.int(c.get(v_payload_80.get(),S("length"))?))as f64))?};
let _=c.method(v_packet_82.get(),S("set"),&[v_payload_80.get(),D(2.0)])?;
}}
return Ok(v_packet_82.get());
}
Ok(U)
}
// rawmEventPayload @ 187
fn v_rawmEventPayload_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_84=Cell::new(U);
let v_channel_85=Cell::new(U);
store(&v_report_84,arg(args,0));
store(&v_channel_85,arg(args,1));
{
let v_offset_86=Cell::new(U);
let v_length_87=Cell::new(U);
store(&v_offset_86,D(0.0));
if c.truth(B(c.eq(D((c.int(c.get(v_report_84.get(),D(0.0))?)&c.int(D(192.0)))as f64),D(192.0)))){{

if c.truth({let left=B(!c.eq(v_channel_85.get(),U));if c.truth(left){B(!c.eq(D((c.int(c.get(v_report_84.get(),D(0.0))?)&c.int(D(63.0)))as f64),v_channel_85.get()))}else{left}}){return Ok(Null);}
let _={store(&v_offset_86,D(1.0))};
}}
if c.truth(B(!c.eq(D((c.int(c.get(v_report_84.get(),v_offset_86.get())?)&c.int(D(192.0)))as f64),D(128.0)))){return Ok(Null);}
store(&v_length_87,D((c.int(c.get(v_report_84.get(),v_offset_86.get())?)&c.int(D(63.0)))as f64));
return Ok(c.method(v_report_84.get(),S("slice"),&[c.add(v_offset_86.get(),D(1.0)),c.add(c.add(v_offset_86.get(),D(1.0)),v_length_87.get())])?);
}
Ok(U)
}
// callback @ 202
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stream_89=caps[0];
let v_index_92=caps[1];
let v_byte_97=Cell::new(U);
let v_offset_98=Cell::new(U);
store(&v_byte_97,arg(args,0));
store(&v_offset_98,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_stream_89),c.add(c.val(v_index_92),v_offset_98.get()))?,v_byte_97.get())))
}
// parseRawmQueryResult @ 199
fn v_parseRawmQueryResult_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stream_89=c.slot(U);
c.assign(v_stream_89,arg(args,0));
{
let v_sync_90=Cell::new(U);
store(&v_sync_90,c.list(&[D(255.0),D(255.0),D(255.0),D(255.0)]));
{let v_index_92=c.slot(U);c.assign(v_index_92,D(0.0));'v_loop_91: while c.truth(B(c.cmp(c.val(v_index_92),D(c.num(c.get(c.val(v_stream_89),S("length"))?)-c.num(c.get(v_sync_90.get(),S("length"))?)))<=0.0)){c.step()?;'v_loop_91_next: {{
let v_start_93=Cell::new(U);
let v_length_94=Cell::new(U);
let v_body_95=Cell::new(U);
if c.truth(B(!c.truth(c.method(v_sync_90.get(),S("every"),&[c.func(v_callback_96,false,Some(this),&[v_stream_89,v_index_92])])?))){break 'v_loop_91_next;}
store(&v_start_93,c.add(c.val(v_index_92),c.get(v_sync_90.get(),S("length"))?));
if c.truth(B(c.cmp(c.get(c.val(v_stream_89),S("length"))?,c.add(v_start_93.get(),D(2.0)))<0.0)){break 'v_loop_91_next;}
if c.truth(B(!c.eq(D((c.int(c.get(c.val(v_stream_89),v_start_93.get())?)&c.int(D(15.0)))as f64),D(2.0)))){break 'v_loop_91_next;}
store(&v_length_94,D((c.int(D((c.int(D((c.int(c.get(c.val(v_stream_89),v_start_93.get())?)&c.int(D(240.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(c.get(c.val(v_stream_89),c.add(v_start_93.get(),D(1.0)))?))as f64));
if c.truth({let left=B(c.cmp(v_length_94.get(),D(2.0))<0.0);if !c.truth(left){B(c.cmp(c.get(c.val(v_stream_89),S("length"))?,c.add(v_start_93.get(),v_length_94.get()))<0.0)}else{left}}){break 'v_loop_91_next;}
store(&v_body_95,c.method(c.val(v_stream_89),S("slice"),&[c.add(v_start_93.get(),D(2.0)),c.add(v_start_93.get(),v_length_94.get())])?);
if c.truth(B(c.eq(c.method(v_body_95.get(),S("at"),&[D(-c.num(D(1.0)))])?,D(0.0)))){let _={store(&v_body_95,c.method(v_body_95.get(),S("slice"),&[D(0.0),D(-c.num(D(1.0)))])?)};}
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_rawm_index",super::m_rawm_index::init,"parseRawmIdentity")?,U,&[c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[v_body_95.get()])?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_91;},Flow::Continue=>{break 'v_loop_91_next;}}}
}}let _={let old=c.val(v_index_92);let new=c.add(old,D(1.0));c.assign(v_index_92,new);new};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 28
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_100=Cell::new(U);
store(&v_value_100,arg(args,0));
Ok({if c.truth(B(c.eq(S(c.typeof_(v_value_100.get())),S("number")))){v_value_100.get()}else{U}})
}
// callback @ 29
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_102=Cell::new(U);
store(&v_value_102,arg(args,0));
Ok({if c.truth(B(c.eq(S(c.typeof_(v_value_102.get())),S("number")))){B(!c.eq(v_value_102.get(),D(0.0)))}else{U}})
}
// callback @ 30
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_104=Cell::new(U);
store(&v_value_104,arg(args,0));
{
let v_byte_105=Cell::new(U);
if c.truth(B(!c.eq(S(c.typeof_(v_value_104.get())),S("number")))){return Ok(U);}
store(&v_byte_105,D((c.int(v_value_104.get())&c.int(D(255.0)))as f64));
return Ok({if c.truth(B(c.cmp(v_byte_105.get(),D(128.0))>=0.0)){D(c.num(v_byte_105.get())-c.num(D(256.0)))}else{v_byte_105.get()}});
}
Ok(U)
}
