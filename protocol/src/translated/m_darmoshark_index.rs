// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// darmoshark/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_darmoshark_index","darmosharkFinishPacket",c.func(v_darmosharkFinishPacket_1,false,None,&[]));
c.define("m_darmoshark_index","darmosharkVerifyChecksum",c.func(v_darmosharkVerifyChecksum_9,false,None,&[]));
c.define("m_darmoshark_index","darmosharkBuildCommand",c.func(v_darmosharkBuildCommand_15,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodeStatus",c.func(v_darmosharkDecodeStatus_22,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodeVersion",c.func(v_darmosharkDecodeVersion_36,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodeSensor",c.func(v_darmosharkDecodeSensor_47,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeSensor",c.func(v_darmosharkEncodeSensor_59,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodePollingRateByte",c.func(v_darmosharkDecodePollingRateByte_69,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodePollingRateByte",c.func(v_darmosharkEncodePollingRateByte_73,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodeSystem",c.func(v_darmosharkDecodeSystem_76,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeSystem",c.func(v_darmosharkEncodeSystem_79,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeButtonRead",c.func(v_darmosharkEncodeButtonRead_84,false,None,&[]));
c.define("m_darmoshark_index","darmosharkDecodeButtonReply",c.func(v_darmosharkDecodeButtonReply_88,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeButtonWrite",c.func(v_darmosharkEncodeButtonWrite_92,false,None,&[]));
c.define("m_darmoshark_index","darmosharkButtonLabel",c.func(v_darmosharkButtonLabel_97,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeProfileSwitch",c.func(v_darmosharkEncodeProfileSwitch_106,false,None,&[]));
c.define("m_darmoshark_index","darmosharkEncodeSave",c.func(v_darmosharkEncodeSave_110,false,None,&[]));
c.define("m_darmoshark_index","countBits",c.func(v_countBits_113,false,None,&[]));
c.define("m_darmoshark_index","clamp",c.func(v_clamp_118,false,None,&[]));
c.define("m_darmoshark_index","readU16LE",c.func(v_readU16LE_122,false,None,&[]));
c.define("m_darmoshark_index","writeU16LE",c.func(v_writeU16LE_125,false,None,&[]));
c.define("m_darmoshark_index","DARMOSHARK_VENDOR_ID",D(6421.0));
c.define("m_darmoshark_index","DARMOSHARK_USAGE_PAGE",D(65290.0));
c.define("m_darmoshark_index","DARMOSHARK_USAGE",D(1.0));
c.define("m_darmoshark_index","DARMOSHARK_REPORT_ID",D(0.0));
c.define("m_darmoshark_index","DARMOSHARK_PACKET_SIZE",D(64.0));
c.define("m_darmoshark_index","DARMOSHARK_ROUTE_BIT",D(64.0));
c.define("m_darmoshark_index","DARMOSHARK_CHECKSUM_SEED",D(161.0));
c.define("m_darmoshark_index","DARMOSHARK_POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_darmoshark_index","DARMOSHARK_DPI_MIN",D(50.0));
c.define("m_darmoshark_index","DARMOSHARK_DPI_STEP",D(50.0));
c.define("m_darmoshark_index","DARMOSHARK_DEFAULT_MAX_DPI",D(30000.0));
c.define("m_darmoshark_index","DARMOSHARK_DPI_STAGE_COUNT",D(5.0));
c.define("m_darmoshark_index","DARMOSHARK_DEFAULT_DPI_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(4800.0)]));
c.define("m_darmoshark_index","DARMOSHARK_PROFILE_COUNT",D(5.0));
c.define("m_darmoshark_index","DARMOSHARK_ANGLE_MIN",D(-c.num(D(30.0))));
c.define("m_darmoshark_index","DARMOSHARK_ANGLE_MAX",D(30.0));
c.define("m_darmoshark_index","DARMOSHARK_DEBOUNCE_MAX_MS",D(20.0));
c.define("m_darmoshark_index","DARMOSHARK_SLEEP_MINUTES",c.list(&[D(1.0),D(3.0),D(5.0),D(10.0),D(15.0),D(20.0),D(25.0),D(30.0),D(35.0),D(40.0),D(60.0),D(120.0),D(240.0)]));
c.define("m_darmoshark_index","DARMOSHARK_SLEEP_MAX_MINUTES",D(240.0));
c.define("m_darmoshark_index","DARMOSHARK_POWER_MODES",c.list(&[S("Off"),S("Esports Mode"),S("Overclocked Gaming Mode")]));
c.define("m_darmoshark_index","DARMOSHARK_LOD_BY_LEVEL",c.obj(&[(S("Low"),D(0.0)),
(S("Medium"),D(1.0)),
(S("High"),D(2.0))]));
c.define("m_darmoshark_index","DARMOSHARK_MICE",c.literal("[{\"productId\":2050,\"name\":\"Darmoshark M5 Air V2\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2051,\"name\":\"Darmoshark M9\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2054,\"name\":\"Darmoshark M2 SE\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2055,\"name\":\"Darmoshark M3 Ultra\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2056,\"name\":\"Darmoshark M5 V2\",\"maxDpi\":30000,\"verified\":true},{\"productId\":2057,\"name\":\"Darmoshark M3 Micro V2\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2058,\"name\":\"Darmoshark M6\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2065,\"name\":\"Darmoshark M4\",\"maxDpi\":30000,\"verified\":false},{\"productId\":2066,\"name\":\"Darmoshark M6 Ultra\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2068,\"name\":\"Darmoshark AIR28\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2069,\"name\":\"Darmoshark M5 V2S\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2070,\"name\":\"Darmoshark M9 Pro\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2071,\"name\":\"Darmoshark M5 Air V2S\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2072,\"name\":\"Darmoshark M3 Micro V2S\",\"maxDpi\":40000,\"verified\":false},{\"productId\":2073,\"name\":\"Darmoshark M2 Ultra\",\"maxDpi\":40000,\"verified\":false}]")?);
c.define("m_darmoshark_index","DARMOSHARK_RECEIVERS",c.list(&[c.obj(&[(S("productId"),D(2049.0)),
(S("name"),S("Darmoshark 8KPL Receiver")),
(S("verified"),B(true))]),c.obj(&[(S("productId"),D(2053.0)),
(S("name"),S("Darmoshark 8K NRF Receiver")),
(S("verified"),B(false))])]));
c.define("m_darmoshark_index","DARMOSHARK_MOUSE_BY_PID",c.new_(c.global("Map"),&[c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_MICE")?,S("map"),&[c.func(v_callback_129,false,Some(this),&[])])?])?);
c.define("m_darmoshark_index","DARMOSHARK_RECEIVER_BY_PID",c.new_(c.global("Map"),&[c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_RECEIVERS")?,S("map"),&[c.func(v_callback_131,false,Some(this),&[])])?])?);
c.define("m_darmoshark_index","DARMOSHARK_PRODUCT_IDS",c.list(&{let mut v_v_133=Vec::new();v_v_133.extend(c.items(c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_RECEIVERS")?,S("map"),&[c.func(v_callback_134,false,Some(this),&[])])?)?);v_v_133.extend(c.items(c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_MICE")?,S("map"),&[c.func(v_callback_136,false,Some(this),&[])])?)?);v_v_133}));
c.define("m_darmoshark_index","DARMOSHARK_COMMAND",c.literal("{\"version\":[0,129,0],\"status\":[1,129,1],\"switchProfile\":[2,130,2],\"readButton\":[3,130,3],\"writeButton\":[3,133,4],\"readSensor\":[4,129,1],\"writeSensor\":[4,188,2],\"readSystem\":[4,131,3],\"writeSystem\":[4,144,4],\"save\":[10,129,1]}")?);
c.define("m_darmoshark_index","DARMOSHARK_BUTTONS",c.list(&[c.obj(&[(S("name"),S("Left")),
(S("index"),D(0.0))]),c.obj(&[(S("name"),S("Right")),
(S("index"),D(1.0))]),c.obj(&[(S("name"),S("Middle")),
(S("index"),D(2.0))]),c.obj(&[(S("name"),S("Forward")),
(S("index"),D(3.0))]),c.obj(&[(S("name"),S("Back")),
(S("index"),D(4.0))]),c.obj(&[(S("name"),S("Scroll Up")),
(S("index"),D(10.0))]),c.obj(&[(S("name"),S("Scroll Down")),
(S("index"),D(11.0))])]));
c.define("m_darmoshark_index","DARMOSHARK_BUTTON_ACTIONS",c.literal("[[\"Left Click\",[1,0,240,0]],[\"Right Click\",[1,0,241,0]],[\"Middle Click\",[1,0,242,0]],[\"Back\",[1,0,243,0]],[\"Forward\",[1,0,244,0]],[\"Scroll Up\",[1,0,248,1]],[\"Scroll Down\",[1,0,248,255]],[\"DPI Loop\",[7,0,3,0]],[\"DPI +\",[7,0,1,0]],[\"DPI -\",[7,0,2,0]],[\"Disabled\",[0,0,0,0]]]")?);
c.define("m_darmoshark_index","MACRO_ACTION_PREFIX",D(9.0));
Ok(U)
}
// darmosharkFinishPacket @ 125
fn v_darmosharkFinishPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_2=Cell::new(U);
let v_routeToMouse_3=Cell::new(U);
store(&v_packet_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_routeToMouse_3,if v_v_4.undef(){B(false)}else{v_v_4});
{
let v_result_5=Cell::new(U);
let v_sum_6=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_2.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Darmoshark packet must be "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?,S(" bytes.")])])?);
}}
store(&v_result_5,c.new_(c.global("Uint8Array"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?])?);
let _=c.method(v_result_5.get(),S("set"),&[v_packet_2.get()])?;
if c.truth(v_routeToMouse_3.get()){{

let _={let obj=v_result_5.get();let key=D(0.0);c.set(obj,key,D((c.int({let left=c.get(v_result_5.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})|c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64))?};
}}
store(&v_sum_6,D(0.0));
{let v_index_8=Cell::new(U);store(&v_index_8,D(0.0));'v_loop_7: while c.truth(B(c.cmp(v_index_8.get(),D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_7_next: {{

let _={let old=v_sum_6.get();let new=c.add(old,{let left=c.get(v_result_5.get(),v_index_8.get())?;if left.nil(){D(0.0)}else{left}});store(&v_sum_6,new);new};
}}let _={let old=v_index_8.get();let new=c.add(old,D(1.0));store(&v_index_8,new);new};}}
let _={let obj=v_result_5.get();let key=D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)-c.num(D(1.0)));c.set(obj,key,D((c.int(D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_CHECKSUM_SEED")?)-c.num(D((c.int(v_sum_6.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_result_5.get());
}
Ok(U)
}
// darmosharkVerifyChecksum @ 142
fn v_darmosharkVerifyChecksum_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_10=Cell::new(U);
store(&v_packet_10,arg(args,0));
{
let v_sum_11=Cell::new(U);
let v_expected_12=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_10.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?))){return Ok(B(false));}
store(&v_sum_11,D(0.0));
{let v_index_14=Cell::new(U);store(&v_index_14,D(0.0));'v_loop_13: while c.truth(B(c.cmp(v_index_14.get(),D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_13_next: {{

let _={let old=v_sum_11.get();let new=c.add(old,{let left=c.get(v_packet_10.get(),v_index_14.get())?;if left.nil(){D(0.0)}else{left}});store(&v_sum_11,new);new};
}}let _={let old=v_index_14.get();let new=c.add(old,D(1.0));store(&v_index_14,new);new};}}
store(&v_expected_12,D((c.int(D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_CHECKSUM_SEED")?)-c.num(D((c.int(v_sum_11.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
return Ok(B(c.eq(c.get(v_packet_10.get(),D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)-c.num(D(1.0))))?,v_expected_12.get())));
}
Ok(U)
}
// darmosharkBuildCommand @ 152
fn v_darmosharkBuildCommand_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_16=Cell::new(U);
let v_payload_17=Cell::new(U);
let v_routeToMouse_18=Cell::new(U);
store(&v_header_16,arg(args,0));
let v_v_19=arg(args,1);store(&v_payload_17,if v_v_19.undef(){c.list(&[])}else{v_v_19});
let v_v_20=arg(args,2);store(&v_routeToMouse_18,if v_v_20.undef(){B(false)}else{v_v_20});
{
let v_packet_21=Cell::new(U);
store(&v_packet_21,c.new_(c.global("Uint8Array"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?])?);
let _={let obj=v_packet_21.get();let key=D(0.0);c.set(obj,key,c.get(v_header_16.get(),D(0.0))?)?};
let _={let obj=v_packet_21.get();let key=D(2.0);c.set(obj,key,c.get(v_header_16.get(),D(1.0))?)?};
let _={let obj=v_packet_21.get();let key=D(3.0);c.set(obj,key,c.get(v_header_16.get(),D(2.0))?)?};
let _=c.method(v_packet_21.get(),S("set"),&[v_payload_17.get(),D(4.0)])?;
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkFinishPacket")?,U,&[v_packet_21.get(),v_routeToMouse_18.get()])?);
}
Ok(U)
}
// darmosharkDecodeStatus @ 165
fn v_darmosharkDecodeStatus_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_23=Cell::new(U);
store(&v_bytes_23,arg(args,0));
{
let v_family_24=Cell::new(U);
let v_isHibernate_25=Cell::new(U);
let v_isStatus_26=Cell::new(U);
let v_pairedVendorId_27=Cell::new(U);
let v_pairedProductId_28=Cell::new(U);
let v_rawMaxRates_29=Cell::new(U);
let v_maxPollingRateCount_30=Cell::new(U);
let v_online_31=Cell::new(U);
let v_rawCharge_32=Cell::new(U);
let v_chargeState_33=Cell::new(U);
let v_batteryPercent_34=Cell::new(U);
let v_profileIndex_35=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_23.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Darmoshark status reply must be 64 bytes.")])?);
}}
store(&v_family_24,D((c.int({let left=c.get(v_bytes_23.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64));
store(&v_isHibernate_25,{let left={let left=B(c.eq(c.get(v_bytes_23.get(),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_bytes_23.get(),D(2.0))?,D(135.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_23.get(),D(3.0))?,D(3.0)))}else{left}});
store(&v_isStatus_26,{let left=B(c.eq(v_family_24.get(),D(1.0)));if c.truth(left){B(c.eq(c.get(v_bytes_23.get(),D(3.0))?,D(1.0)))}else{left}});
if c.truth({let left=B(!c.truth(v_isStatus_26.get()));if c.truth(left){B(!c.truth(v_isHibernate_25.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected Darmoshark status reply header.")])?);
}}
store(&v_pairedVendorId_27,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_23.get(),D(6.0)])?);
store(&v_pairedProductId_28,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_23.get(),D(8.0)])?);
store(&v_rawMaxRates_29,{let left=c.get(v_bytes_23.get(),D(5.0))?;if left.nil(){c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("length"))?}else{left}});
store(&v_maxPollingRateCount_30,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"clamp")?,U,&[{let left=v_rawMaxRates_29.get();if !c.truth(left){c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("length"))?}else{left}},D(1.0),c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("length"))?])?);
store(&v_online_31,{let left=B(!c.truth(v_isHibernate_25.get()));if c.truth(left){c.call(c.global("Boolean"),U,&[c.get(v_bytes_23.get(),D(4.0))?])?}else{left}});
store(&v_rawCharge_32,{let left=c.get(v_bytes_23.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_chargeState_33,{if c.truth(B(c.eq(v_rawCharge_32.get(),D(3.0)))){D(0.0)}else{v_rawCharge_32.get()}});
store(&v_batteryPercent_34,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"clamp")?,U,&[{let left=c.get(v_bytes_23.get(),D(11.0))?;if left.nil(){D(0.0)}else{left}},D(0.0),D(100.0)])?);
store(&v_profileIndex_35,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"clamp")?,U,&[{let left=c.get(v_bytes_23.get(),D(12.0))?;if left.nil(){D(0.0)}else{left}},D(0.0),D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?)-c.num(D(1.0)))])?);
return Ok(c.obj(&[(S("online"),v_online_31.get()),
(S("maxPollingRateCount"),v_maxPollingRateCount_30.get()),
(S("pairedVendorId"),v_pairedVendorId_27.get()),
(S("pairedProductId"),v_pairedProductId_28.get()),
(S("chargeState"),v_chargeState_33.get()),
(S("batteryPercent"),v_batteryPercent_34.get()),
(S("profileIndex"),v_profileIndex_35.get())]));
}
Ok(U)
}
// callback @ 204
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_major_45=Cell::new(U);
let v_minorPatch_46=Cell::new(U);
store(&v_major_45,arg(args,0));
store(&v_minorPatch_46,arg(args,1));
Ok(c.concat(&[S("v"),v_major_45.get(),S("."),D((c.int(D((c.int(v_minorPatch_46.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64),S("."),D((c.int(v_minorPatch_46.get())&c.int(D(15.0)))as f64),S("")]))
}
// darmosharkDecodeVersion @ 196
fn v_darmosharkDecodeVersion_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_37=Cell::new(U);
store(&v_bytes_37,arg(args,0));
{
let v_family_38=Cell::new(U);
let v_formatBcd_39=Cell::new(U);
let v_firmware_40=Cell::new(U);
let v_mcu2_41=Cell::new(U);
let v_tailVid_42=Cell::new(U);
let v_tailPid_43=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_37.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Darmoshark version reply must be 64 bytes.")])?);
}}
store(&v_family_38,D((c.int({let left=c.get(v_bytes_37.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64));
if c.truth({let left=B(!c.eq(v_family_38.get(),D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_bytes_37.get(),D(3.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected Darmoshark version reply header.")])?);
}}
store(&v_formatBcd_39,c.func(v_callback_44,false,Some(this),&[]));
store(&v_firmware_40,c.call(v_formatBcd_39.get(),U,&[{let left=c.get(v_bytes_37.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_37.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}])?);
store(&v_mcu2_41,c.call(v_formatBcd_39.get(),U,&[{let left=c.get(v_bytes_37.get(),D(21.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_37.get(),D(20.0))?;if left.nil(){D(0.0)}else{left}}])?);
store(&v_tailVid_42,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_37.get(),D(33.0)])?);
store(&v_tailPid_43,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_37.get(),D(35.0)])?);
return Ok(c.obj(&[(S("firmware"),v_firmware_40.get()),
(S("mcu2Firmware"),{if c.truth(B(c.eq(v_mcu2_41.get(),S("v0.0.0")))){Null}else{v_mcu2_41.get()}}),
(S("pairedVendorId"),{if c.truth(B(!c.eq(v_tailVid_42.get(),D(0.0)))){v_tailVid_42.get()}else{Null}}),
(S("pairedProductId"),{if c.truth(B(!c.eq(v_tailPid_43.get(),D(0.0)))){v_tailPid_43.get()}else{Null}})]));
}
Ok(U)
}
// callback @ 245
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_48=caps[0];
let v___57=Cell::new(U);
let v_stage_58=Cell::new(U);
store(&v___57,arg(args,0));
store(&v_stage_58,arg(args,1));
Ok(c.list(&[c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[c.val(v_bytes_48),c.add(D(15.0),D(c.num(v_stage_58.get())*c.num(D(4.0))))])?,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[c.val(v_bytes_48),c.add(D(17.0),D(c.num(v_stage_58.get())*c.num(D(4.0))))])?]))
}
// darmosharkDecodeSensor @ 217
fn v_darmosharkDecodeSensor_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_48=c.slot(U);
c.assign(v_bytes_48,arg(args,0));
{
let v_family_49=Cell::new(U);
let v_stageCount_50=Cell::new(U);
let v_rawAngle_51=Cell::new(U);
let v_angleTuning_52=Cell::new(U);
let v_fullSpeed_53=Cell::new(U);
let v_maxSpeed_54=Cell::new(U);
let v_powerMode_55=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_bytes_48),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Darmoshark sensor reply must be 64 bytes.")])?);
}}
store(&v_family_49,D((c.int({let left=c.get(c.val(v_bytes_48),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64));
if c.truth({let left=B(!c.eq(v_family_49.get(),D(4.0)));if !c.truth(left){B(!c.eq(c.get(c.val(v_bytes_48),D(3.0))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected Darmoshark sensor reply header.")])?);
}}
store(&v_stageCount_50,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"clamp")?,U,&[{let left=c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"countBits")?,U,&[{let left=c.get(c.val(v_bytes_48),D(14.0))?;if left.nil(){D(0.0)}else{left}}])?;if !c.truth(left){c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?}else{left}},D(1.0),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?])?);
store(&v_rawAngle_51,{let left=c.get(c.val(v_bytes_48),D(12.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_angleTuning_52,{if c.truth(B(c.cmp(v_rawAngle_51.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?)<=0.0)){v_rawAngle_51.get()}else{D(c.num(v_rawAngle_51.get())-c.num(D(256.0)))}});
store(&v_fullSpeed_53,{let left=c.get(c.val(v_bytes_48),D(7.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_maxSpeed_54,{let left=c.get(c.val(v_bytes_48),D(8.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_powerMode_55,{if c.truth(B(!c.eq(v_maxSpeed_54.get(),D(0.0)))){S("Overclocked Gaming Mode")}else{{if c.truth(B(!c.eq(v_fullSpeed_53.get(),D(0.0)))){S("Esports Mode")}else{S("Off")}}}});
return Ok(c.obj(&[(S("angleSnapping"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_48),D(4.0))?])?),
(S("rippleControl"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_48),D(5.0))?])?),
(S("motionSync"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_bytes_48),D(6.0))?])?),
(S("powerMode"),v_powerMode_55.get()),
(S("reserved"),c.list(&[{let left=c.get(c.val(v_bytes_48),D(9.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_48),D(10.0))?;if left.nil(){D(0.0)}else{left}}])),
(S("lodCode"),{let left=c.get(c.val(v_bytes_48),D(11.0))?;if left.nil(){D(0.0)}else{left}}),
(S("angleTuning"),v_angleTuning_52.get()),
(S("activeStage"),c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"clamp")?,U,&[{let left=c.get(c.val(v_bytes_48),D(13.0))?;if left.nil(){D(0.0)}else{left}},D(0.0),D(c.num(v_stageCount_50.get())-c.num(D(1.0)))])?),
(S("stageCount"),v_stageCount_50.get()),
(S("stages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?)]),c.func(v_callback_56,false,Some(this),&[v_bytes_48])])?),
(S("colors"),c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_48),S("slice"),&[D(43.0),D(58.0)])?])?)]));
}
Ok(U)
}
// callback @ 287
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_63=caps[0];
let v_x_65=Cell::new(U);
let v_y_66=Cell::new(U);
let v_stage_67=Cell::new(U);
let v_v_68=arg(args,0);store(&v_x_65,c.get(v_v_68,D(0.0))?);store(&v_y_66,c.get(v_v_68,D(1.0))?);
store(&v_stage_67,arg(args,1));
{

let _=c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"writeU16LE")?,U,&[c.val(v_packet_63),c.add(D(15.0),D(c.num(v_stage_67.get())*c.num(D(4.0)))),v_x_65.get()])?;
let _=c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"writeU16LE")?,U,&[c.val(v_packet_63),c.add(D(17.0),D(c.num(v_stage_67.get())*c.num(D(4.0)))),v_y_66.get()])?;
}
Ok(U)
}
// darmosharkEncodeSensor @ 253
fn v_darmosharkEncodeSensor_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_60=Cell::new(U);
let v_routeToMouse_61=Cell::new(U);
store(&v_sensor_60,arg(args,0));
let v_v_62=arg(args,1);store(&v_routeToMouse_61,if v_v_62.undef(){B(false)}else{v_v_62});
{
let v_packet_63=c.slot(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_sensor_60.get(),S("stageCount"))?])?));if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("stageCount"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("stageCount"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage count must be between 1 and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_sensor_60.get(),S("activeStage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("activeStage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("activeStage"))?,c.get(v_sensor_60.get(),S("stageCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Active DPI stage must be between 0 and "),D(c.num(c.get(v_sensor_60.get(),S("stageCount"))?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_sensor_60.get(),S("angleTuning"))?])?));if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("angleTuning"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("angleTuning"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Angle tuning must be between "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MIN")?,S(" and "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ANGLE_MAX")?,S(" degrees.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_sensor_60.get(),S("lodCode"))?])?));if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("lodCode"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_sensor_60.get(),S("lodCode"))?,D(2.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Lift-off distance code must be 0, 1, or 2.")])?);
}}
if c.truth(B(!c.eq(c.get(c.get(v_sensor_60.get(),S("stages"))?,S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Darmoshark requires "),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_DPI_STAGE_COUNT")?,S(" DPI stage entries.")])])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POWER_MODES")?,S("includes"),&[c.get(v_sensor_60.get(),S("powerMode"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Darmoshark power mode: "),c.get(v_sensor_60.get(),S("powerMode"))?,S(".")])])?);
}}
c.assign(v_packet_63,c.new_(c.global("Uint8Array"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?])?);
let _={let obj=c.val(v_packet_63);let key=D(0.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSensor"))?,D(0.0))?)?};
let _={let obj=c.val(v_packet_63);let key=D(2.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSensor"))?,D(1.0))?)?};
let _={let obj=c.val(v_packet_63);let key=D(3.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSensor"))?,D(2.0))?)?};
let _={let obj=c.val(v_packet_63);let key=D(4.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_60.get(),S("angleSnapping"))?])?)?};
let _={let obj=c.val(v_packet_63);let key=D(5.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_60.get(),S("rippleControl"))?])?)?};
let _={let obj=c.val(v_packet_63);let key=D(6.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_sensor_60.get(),S("motionSync"))?])?)?};
let _={let obj=c.val(v_packet_63);let key=D(7.0);c.set(obj,key,{if c.truth(B(c.eq(c.get(v_sensor_60.get(),S("powerMode"))?,S("Esports Mode")))){D(1.0)}else{D(0.0)}})?};
let _={let obj=c.val(v_packet_63);let key=D(8.0);c.set(obj,key,{if c.truth(B(c.eq(c.get(v_sensor_60.get(),S("powerMode"))?,S("Overclocked Gaming Mode")))){D(1.0)}else{D(0.0)}})?};
let _={let obj=c.val(v_packet_63);let key=D(9.0);c.set(obj,key,D((c.int(c.get(c.get(v_sensor_60.get(),S("reserved"))?,D(0.0))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_63);let key=D(10.0);c.set(obj,key,D((c.int(c.get(c.get(v_sensor_60.get(),S("reserved"))?,D(1.0))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_63);let key=D(11.0);c.set(obj,key,D((c.int(c.get(v_sensor_60.get(),S("lodCode"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_63);let key=D(12.0);c.set(obj,key,D((c.int(c.get(v_sensor_60.get(),S("angleTuning"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_63);let key=D(13.0);c.set(obj,key,D((c.int(c.get(v_sensor_60.get(),S("activeStage"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_packet_63);let key=D(14.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_sensor_60.get(),S("stageCount"))?)&31))as f64))-c.num(D(1.0))))?};
let _=c.method(c.get(v_sensor_60.get(),S("stages"))?,S("forEach"),&[c.func(v_callback_64,false,Some(this),&[v_packet_63])])?;
let _=c.method(c.val(v_packet_63),S("set"),&[c.method(c.get(v_sensor_60.get(),S("colors"))?,S("slice"),&[D(0.0),D(15.0)])?,D(43.0)])?;
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkFinishPacket")?,U,&[c.val(v_packet_63),v_routeToMouse_61.get()])?);
}
Ok(U)
}
// darmosharkDecodePollingRateByte @ 298
fn v_darmosharkDecodePollingRateByte_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rawRate_70=Cell::new(U);
store(&v_rawRate_70,arg(args,0));
{
let v_index_71=Cell::new(U);
let v_rate_72=Cell::new(U);
store(&v_index_71,{if c.truth(B(c.cmp(v_rawRate_70.get(),D(1.0))>0.0)){D(c.num(v_rawRate_70.get())-c.num(D(1.0)))}else{D(0.0)}});
store(&v_rate_72,c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,v_index_71.get())?);
if c.truth(B(c.eq(v_rate_72.get(),U))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown Darmoshark polling rate byte: 0x"),c.method(v_rawRate_70.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_rate_72.get());
}
Ok(U)
}
// darmosharkEncodePollingRateByte @ 307
fn v_darmosharkEncodePollingRateByte_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_74=Cell::new(U);
store(&v_rateHz_74,arg(args,0));
{
let v_index_75=Cell::new(U);
store(&v_index_75,c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_POLLING_RATES")?,S("indexOf"),&[v_rateHz_74.get()])?);
if c.truth(B(c.cmp(v_index_75.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Darmoshark polling rate: "),v_rateHz_74.get(),S(" Hz.")])])?);
}}
return Ok({if c.truth(B(c.cmp(v_index_75.get(),D(0.0))>0.0)){c.add(v_index_75.get(),D(1.0))}else{D(0.0)}});
}
Ok(U)
}
// darmosharkDecodeSystem @ 315
fn v_darmosharkDecodeSystem_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_77=Cell::new(U);
store(&v_bytes_77,arg(args,0));
{
let v_family_78=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_77.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Darmoshark system reply must be 64 bytes.")])?);
}}
store(&v_family_78,D((c.int({let left=c.get(v_bytes_77.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64));
if c.truth({let left=B(!c.eq(v_family_78.get(),D(4.0)));if !c.truth(left){B(!c.eq(c.get(v_bytes_77.get(),D(3.0))?,D(3.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected Darmoshark system reply header.")])?);
}}
return Ok(c.obj(&[(S("sleepSeconds"),c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_77.get(),D(4.0)])?),
(S("bleSleepSeconds"),c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"readU16LE")?,U,&[v_bytes_77.get(),D(6.0)])?),
(S("pollingRateHz"),c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkDecodePollingRateByte")?,U,&[{let left=c.get(v_bytes_77.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}])?),
(S("debounceMs"),{let left=c.get(v_bytes_77.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}}),
(S("reserved"),c.method(c.global("Array"),S("from"),&[c.method(v_bytes_77.get(),S("slice"),&[D(10.0),D(20.0)])?])?)]));
}
Ok(U)
}
// darmosharkEncodeSystem @ 332
fn v_darmosharkEncodeSystem_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_system_80=Cell::new(U);
let v_routeToMouse_81=Cell::new(U);
store(&v_system_80,arg(args,0));
let v_v_82=arg(args,1);store(&v_routeToMouse_81,if v_v_82.undef(){B(false)}else{v_v_82});
{
let v_packet_83=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_system_80.get(),S("sleepSeconds"))?])?));if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("sleepSeconds"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("sleepSeconds"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Sleep timeout must be between 0 and 65535 seconds.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_system_80.get(),S("bleSleepSeconds"))?])?));if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("bleSleepSeconds"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("bleSleepSeconds"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("BLE sleep timeout must be between 0 and 65535 seconds.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_system_80.get(),S("debounceMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("debounceMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_system_80.get(),S("debounceMs"))?,D(30.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Debounce time must be between 0 and 30 ms.")])?);
}}
store(&v_packet_83,c.new_(c.global("Uint8Array"),&[c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?])?);
let _={let obj=v_packet_83.get();let key=D(0.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSystem"))?,D(0.0))?)?};
let _={let obj=v_packet_83.get();let key=D(2.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSystem"))?,D(1.0))?)?};
let _={let obj=v_packet_83.get();let key=D(3.0);c.set(obj,key,c.get(c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeSystem"))?,D(2.0))?)?};
let _=c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"writeU16LE")?,U,&[v_packet_83.get(),D(4.0),c.get(v_system_80.get(),S("sleepSeconds"))?])?;
let _=c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"writeU16LE")?,U,&[v_packet_83.get(),D(6.0),c.get(v_system_80.get(),S("bleSleepSeconds"))?])?;
let _={let obj=v_packet_83.get();let key=D(8.0);c.set(obj,key,c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkEncodePollingRateByte")?,U,&[c.get(v_system_80.get(),S("pollingRateHz"))?])?)?};
let _={let obj=v_packet_83.get();let key=D(9.0);c.set(obj,key,D((c.int(c.get(v_system_80.get(),S("debounceMs"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(v_packet_83.get(),S("set"),&[c.method(c.get(v_system_80.get(),S("reserved"))?,S("slice"),&[D(0.0),D(10.0)])?,D(10.0)])?;
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkFinishPacket")?,U,&[v_packet_83.get(),v_routeToMouse_81.get()])?);
}
Ok(U)
}
// darmosharkEncodeButtonRead @ 354
fn v_darmosharkEncodeButtonRead_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_85=Cell::new(U);
let v_routeToMouse_86=Cell::new(U);
store(&v_buttonIndex_85,arg(args,0));
let v_v_87=arg(args,1);store(&v_routeToMouse_86,if v_v_87.undef(){B(false)}else{v_v_87});
{

return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("readButton"))?,c.list(&[D((c.int(v_buttonIndex_85.get())&c.int(D(255.0)))as f64)]),v_routeToMouse_86.get()])?);
}
Ok(U)
}
// darmosharkDecodeButtonReply @ 358
fn v_darmosharkDecodeButtonReply_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_89=Cell::new(U);
let v_expectedIndex_90=Cell::new(U);
store(&v_bytes_89,arg(args,0));
store(&v_expectedIndex_90,arg(args,1));
{
let v_family_91=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_89.get(),S("length"))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PACKET_SIZE")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Darmoshark button reply must be 64 bytes.")])?);
}}
store(&v_family_91,D((c.int({let left=c.get(v_bytes_89.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D((!c.int(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_ROUTE_BIT")?))as f64)))as f64));
if c.truth({let left=B(!c.eq(v_family_91.get(),D(3.0)));if !c.truth(left){B(!c.eq(c.get(v_bytes_89.get(),D(3.0))?,D(3.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected Darmoshark button reply header.")])?);
}}
if c.truth({let left=B(!c.eq(v_expectedIndex_90.get(),U));if c.truth(left){B(!c.eq(c.get(v_bytes_89.get(),D(4.0))?,v_expectedIndex_90.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Expected button index "),v_expectedIndex_90.get(),S(", got "),c.get(v_bytes_89.get(),D(4.0))?,S(".")])])?);
}}
return Ok(c.list(&[{let left=c.get(v_bytes_89.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_89.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_89.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_89.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}]));
}
Ok(U)
}
// darmosharkEncodeButtonWrite @ 372
fn v_darmosharkEncodeButtonWrite_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonIndex_93=Cell::new(U);
let v_code_94=Cell::new(U);
let v_routeToMouse_95=Cell::new(U);
store(&v_buttonIndex_93,arg(args,0));
store(&v_code_94,arg(args,1));
let v_v_96=arg(args,2);store(&v_routeToMouse_95,if v_v_96.undef(){B(false)}else{v_v_96});
{

return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("writeButton"))?,c.list(&[D((c.int(v_buttonIndex_93.get())&c.int(D(255.0)))as f64),c.get(v_code_94.get(),D(0.0))?,c.get(v_code_94.get(),D(1.0))?,c.get(v_code_94.get(),D(2.0))?,c.get(v_code_94.get(),D(3.0))?]),v_routeToMouse_95.get()])?);
}
Ok(U)
}
// callback @ 379
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_98=caps[0];
let v_byte_104=Cell::new(U);
let v_index_105=Cell::new(U);
store(&v_byte_104,arg(args,0));
store(&v_index_105,arg(args,1));
Ok(B(c.eq(v_byte_104.get(),c.get(c.val(v_code_98),v_index_105.get())?)))
}
// callback @ 379
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_98=caps[0];
let v_bytes_101=Cell::new(U);
let v_v_102=arg(args,0);store(&v_bytes_101,c.get(v_v_102,D(1.0))?);
Ok(c.method(v_bytes_101.get(),S("every"),&[c.func(v_callback_103,false,Some(this),&[v_code_98])])?)
}
// darmosharkButtonLabel @ 376
fn v_darmosharkButtonLabel_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_98=c.slot(U);
c.assign(v_code_98,arg(args,0));
{

if c.truth(B(c.eq(c.get(c.val(v_code_98),D(0.0))?,c.load("m_darmoshark_index",super::m_darmoshark_index::init,"MACRO_ACTION_PREFIX")?))){return Ok(S("Macro"));}
return Ok({let left='v_opt_99: {c.get({let optional=c.method(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_100,false,Some(this),&[v_code_98])])?;if optional.nil(){break 'v_opt_99 U;}optional},D(0.0))?};if left.nil(){S("Custom")}else{left}});
}
Ok(U)
}
// darmosharkEncodeProfileSwitch @ 382
fn v_darmosharkEncodeProfileSwitch_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileIndex_107=Cell::new(U);
let v_routeToMouse_108=Cell::new(U);
store(&v_profileIndex_107,arg(args,0));
let v_v_109=arg(args,1);store(&v_routeToMouse_108,if v_v_109.undef(){B(false)}else{v_v_109});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profileIndex_107.get()])?));if !c.truth(left){B(c.cmp(v_profileIndex_107.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profileIndex_107.get(),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Profile index must be between 0 and "),D(c.num(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("switchProfile"))?,c.list(&[v_profileIndex_107.get()]),v_routeToMouse_108.get()])?);
}
Ok(U)
}
// darmosharkEncodeSave @ 389
fn v_darmosharkEncodeSave_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_routeToMouse_111=Cell::new(U);
let v_v_112=arg(args,0);store(&v_routeToMouse_111,if v_v_112.undef(){B(false)}else{v_v_112});
{

return Ok(c.call(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"darmosharkBuildCommand")?,U,&[c.get(c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_COMMAND")?,S("save"))?,c.list(&[]),v_routeToMouse_111.get()])?);
}
Ok(U)
}
// countBits @ 392
fn v_countBits_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_114=Cell::new(U);
store(&v_value_114,arg(args,0));
{
let v_count_115=Cell::new(U);
store(&v_count_115,D(0.0));
{let v_rest_117=Cell::new(U);store(&v_rest_117,D((c.int(v_value_114.get())&c.int(D(255.0)))as f64));'v_loop_116: while c.truth(B(c.cmp(v_rest_117.get(),D(0.0))>0.0)){c.step()?;'v_loop_116_next: {{

let _={let old=v_count_115.get();let new=c.add(old,D((c.int(v_rest_117.get())&c.int(D(1.0)))as f64));store(&v_count_115,new);new};
}}let _={let old=v_rest_117.get();let new=D((c.int(old)>>(c.int(D(1.0))&31))as f64);store(&v_rest_117,new);new};}}
return Ok(v_count_115.get());
}
Ok(U)
}
// clamp @ 399
fn v_clamp_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_119=Cell::new(U);
let v_min_120=Cell::new(U);
let v_max_121=Cell::new(U);
store(&v_value_119,arg(args,0));
store(&v_min_120,arg(args,1));
store(&v_max_121,arg(args,2));
{

return Ok(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_value_119.get(),v_min_120.get()])?,v_max_121.get()])?);
}
Ok(U)
}
// readU16LE @ 402
fn v_readU16LE_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_123=Cell::new(U);
let v_offset_124=Cell::new(U);
store(&v_bytes_123,arg(args,0));
store(&v_offset_124,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_bytes_123.get(),v_offset_124.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_123.get(),c.add(v_offset_124.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16LE @ 405
fn v_writeU16LE_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_126=Cell::new(U);
let v_offset_127=Cell::new(U);
let v_value_128=Cell::new(U);
store(&v_bytes_126,arg(args,0));
store(&v_offset_127,arg(args,1));
store(&v_value_128,arg(args,2));
{

let _={let obj=v_bytes_126.get();let key=v_offset_127.get();c.set(obj,key,D((c.int(v_value_128.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_126.get();let key=c.add(v_offset_127.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_value_128.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 80
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouse_130=Cell::new(U);
store(&v_mouse_130,arg(args,0));
Ok(c.list(&[c.get(v_mouse_130.get(),S("productId"))?,v_mouse_130.get()]))
}
// callback @ 81
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_receiver_132=Cell::new(U);
store(&v_receiver_132,arg(args,0));
Ok(c.list(&[c.get(v_receiver_132.get(),S("productId"))?,v_receiver_132.get()]))
}
// callback @ 83
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_receiver_135=Cell::new(U);
store(&v_receiver_135,arg(args,0));
Ok(c.get(v_receiver_135.get(),S("productId"))?)
}
// callback @ 84
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouse_137=Cell::new(U);
store(&v_mouse_137,arg(args,0));
Ok(c.get(v_mouse_137.get(),S("productId"))?)
}
