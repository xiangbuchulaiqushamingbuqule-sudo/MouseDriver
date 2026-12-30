// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// roccat/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_roccat_index","roccatConfigUsagePage",c.func(v_roccatConfigUsagePage_1,false,None,&[]));
c.define("m_roccat_index","frame",c.func(v_frame_3,false,None,&[]));
c.define("m_roccat_index","request",c.func(v_request_6,false,None,&[]));
c.define("m_roccat_index","assertProfile",c.func(v_assertProfile_12,false,None,&[]));
c.define("m_roccat_index","roccatEncodeSync",c.func(v_roccatEncodeSync_14,false,None,&[]));
c.define("m_roccat_index","roccatEncodeInfoQuery",c.func(v_roccatEncodeInfoQuery_15,false,None,&[]));
c.define("m_roccat_index","roccatEncodeLightingQuery",c.func(v_roccatEncodeLightingQuery_16,false,None,&[]));
c.define("m_roccat_index","roccatEncodeProfileTableQuery",c.func(v_roccatEncodeProfileTableQuery_17,false,None,&[]));
c.define("m_roccat_index","roccatEncodeStatus",c.func(v_roccatEncodeStatus_18,false,None,&[]));
c.define("m_roccat_index","roccatEncodeSelectProfile",c.func(v_roccatEncodeSelectProfile_19,false,None,&[]));
c.define("m_roccat_index","roccatEncodeActivateProfile",c.func(v_roccatEncodeActivateProfile_21,false,None,&[]));
c.define("m_roccat_index","roccatEncodeProfileEntryWrite",c.func(v_roccatEncodeProfileEntryWrite_23,false,None,&[]));
c.define("m_roccat_index","roccatSensorWriteBytes",c.func(v_roccatSensorWriteBytes_27,false,None,&[]));
c.define("m_roccat_index","roccatEncodeSensorWrite",c.func(v_roccatEncodeSensorWrite_30,false,None,&[]));
c.define("m_roccat_index","roccatEncodeLightingWrite",c.func(v_roccatEncodeLightingWrite_32,false,None,&[]));
c.define("m_roccat_index","roccatIsReplyTo",c.func(v_roccatIsReplyTo_34,false,None,&[]));
c.define("m_roccat_index","roccatDecodeStatus",c.func(v_roccatDecodeStatus_37,false,None,&[]));
c.define("m_roccat_index","isDataReply",c.func(v_isDataReply_39,false,None,&[]));
c.define("m_roccat_index","roccatDecodeSensor",c.func(v_roccatDecodeSensor_43,false,None,&[]));
c.define("m_roccat_index","roccatValidateDpi",c.func(v_roccatValidateDpi_58,false,None,&[]));
c.define("m_roccat_index","roccatPatchSensor",c.func(v_roccatPatchSensor_60,false,None,&[]));
c.define("m_roccat_index","firmware",c.func(v_firmware_74,false,None,&[]));
c.define("m_roccat_index","roccatDecodeInfo",c.func(v_roccatDecodeInfo_77,false,None,&[]));
c.define("m_roccat_index","roccatIsAsleepInfo",c.func(v_roccatIsAsleepInfo_82,false,None,&[]));
c.define("m_roccat_index","hexColour",c.func(v_hexColour_84,false,None,&[]));
c.define("m_roccat_index","roccatDecodeLightingBlock",c.func(v_roccatDecodeLightingBlock_89,false,None,&[]));
c.define("m_roccat_index","roccatDecodeLighting",c.func(v_roccatDecodeLighting_92,false,None,&[]));
c.define("m_roccat_index","parseColour",c.func(v_parseColour_94,false,None,&[]));
c.define("m_roccat_index","roccatPatchLighting",c.func(v_roccatPatchLighting_98,false,None,&[]));
c.define("m_roccat_index","roccatLightingMatchesStored",c.func(v_roccatLightingMatchesStored_102,false,None,&[]));
c.define("m_roccat_index","roccatDecodeProfileTable",c.func(v_roccatDecodeProfileTable_109,false,None,&[]));
c.define("m_roccat_index","roccatProfileInUse",c.func(v_roccatProfileInUse_116,false,None,&[]));
c.define("m_roccat_index","roccatDecodeBattery",c.func(v_roccatDecodeBattery_118,false,None,&[]));
c.define("m_roccat_index","roccatIsStatusReply",c.func(v_roccatIsStatusReply_121,false,None,&[]));
c.define("m_roccat_index","ROCCAT_VENDOR_ID",D(7805.0));
c.define("m_roccat_index","ROCCAT_KONE_PRO_AIR_WIRELESS_PID",D(11406.0));
c.define("m_roccat_index","ROCCAT_KONE_PRO_AIR_WIRED_PID",D(11410.0));
c.define("m_roccat_index","ROCCAT_KONE_PRO_PID",D(11407.0));
c.define("m_roccat_index","ROCCAT_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRELESS_PID")?,S("ROCCAT Kone Pro Air")]),c.list(&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRED_PID")?,S("ROCCAT Kone Pro Air (Wired)")])])])?);
c.define("m_roccat_index","ROCCAT_PRODUCT_IDS",c.list(&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRELESS_PID")?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRED_PID")?]));
c.define("m_roccat_index","ROCCAT_CONFIG_USAGE_PAGE",D(65280.0));
c.define("m_roccat_index","ROCCAT_WIRED_CONFIG_USAGE_PAGE",D(65299.0));
c.define("m_roccat_index","ROCCAT_CONFIG_USAGE",D(1.0));
c.define("m_roccat_index","ROCCAT_PACKET_LENGTH",D(64.0));
c.define("m_roccat_index","ROCCAT_REPORT_ID",D(0.0));
c.define("m_roccat_index","ROCCAT_OP",c.obj(&[(S("read"),D(144.0)),
(S("write"),D(16.0))]));
c.define("m_roccat_index","ROCCAT_COMMAND",c.obj(&[(S("info"),D(0.0)),
(S("lighting"),D(1.0)),
(S("activateProfile"),D(3.0)),
(S("battery"),D(10.0)),
(S("profileTable"),D(17.0)),
(S("selectProfile"),D(19.0)),
(S("writeBlock"),D(80.0))]));
c.define("m_roccat_index","ROCCAT_BLOCK",c.obj(&[(S("sensor"),D(0.0)),
(S("lighting"),D(1.0))]));
c.define("m_roccat_index","ROCCAT_INFO_KEY",c.list(&[D(24.0),D(37.0),D(81.0),D(50.0)]));
c.define("m_roccat_index","ROCCAT_PROFILE_COUNT",D(5.0));
c.define("m_roccat_index","ROCCAT_PROFILE_ENTRY_LENGTH",D(5.0));
c.define("m_roccat_index","ROCCAT_SENSOR_LENGTH",D(20.0));
c.define("m_roccat_index","ROCCAT_LIGHTING_LENGTH",D(11.0));
c.define("m_roccat_index","ROCCAT_ERROR",c.obj(&[(S("sync"),D(3.0)),
(S("asleep"),D(13.0))]));
c.define("m_roccat_index","ROCCAT_POLLING_TABLE",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_roccat_index","ROCCAT_HZ_TO_POLLING_CODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_roccat_index","ROCCAT_DPI_MIN",D(50.0));
c.define("m_roccat_index","ROCCAT_DPI_MAX",D(19000.0));
c.define("m_roccat_index","ROCCAT_DPI_STEP",D(50.0));
c.define("m_roccat_index","ROCCAT_DPI_STAGE_COUNT",D(5.0));
c.define("m_roccat_index","ROCCAT_LOD",c.obj(&[(S("low"),D(6.0)),
(S("high"),D(7.0)),
(S("calibrated"),D(8.0))]));
c.define("m_roccat_index","ROCCAT_DEBOUNCE_MAX_MS",D(10.0));
c.define("m_roccat_index","ROCCAT_EFFECT",c.obj(&[(S("off"),D(0.0)),
(S("static"),D(1.0)),
(S("breathing"),D(2.0)),
(S("heartbeat"),D(5.0)),
(S("wave"),D(6.0)),
(S("blinking"),D(8.0)),
(S("aimo"),D(9.0)),
(S("battery"),D(10.0))]));
c.define("m_roccat_index","ROCCAT_BRIGHTNESS_MAX",D(100.0));
c.define("m_roccat_index","ROCCAT_SPEED_MIN",D(1.0));
c.define("m_roccat_index","ROCCAT_SPEED_MAX",D(11.0));
c.define("m_roccat_index","SENSOR",c.obj(&[(S("profile"),D(0.0)),
(S("polling"),D(1.0)),
(S("angleSnapping"),D(2.0)),
(S("activeStage"),D(3.0)),
(S("stages"),D(4.0)),
(S("liftOff"),D(14.0)),
(S("autoFlags"),D(15.0)),
(S("flags"),D(16.0)),
(S("debounce"),D(19.0))]));
c.define("m_roccat_index","LIGHTING",c.obj(&[(S("effect"),D(0.0)),
(S("brightness"),D(3.0)),
(S("speed"),D(4.0)),
(S("left"),D(5.0)),
(S("right"),D(8.0))]));
c.define("m_roccat_index","INFO",c.obj(&[(S("length"),D(38.0)),
(S("mouseFirmware"),D(5.0)),
(S("sensor"),D(10.0)),
(S("dongleFirmware"),D(30.0)),
(S("debounce"),D(41.0)),
(S("asleepLength"),D(57.0))]));
c.define("m_roccat_index","PAYLOAD_OFFSET",D(4.0));
c.define("m_roccat_index","STATUS_LENGTH",D(3.0));
c.define("m_roccat_index","STATUS_MARKER",D(236.0));
c.define("m_roccat_index","STATUS_ACCEPTED",D(172.0));
c.define("m_roccat_index","STATUS_REFUSED",D(250.0));
c.define("m_roccat_index","BATTERY",c.obj(&[(S("length"),D(4.0)),
(S("cablePower"),D(4.0)),
(S("charging"),D(6.0)),
(S("percent"),D(10.0))]));
Ok(U)
}
// roccatConfigUsagePage @ 44
fn v_roccatConfigUsagePage_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=Cell::new(U);
store(&v_productId_2,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_productId_2.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRED_PID")?))){c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_WIRED_CONFIG_USAGE_PAGE")?}else{c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_CONFIG_USAGE_PAGE")?}});
}
Ok(U)
}
// frame @ 146
fn v_frame_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_4=Cell::new(U);
store(&v_bytes_4,arg(args,0));
{
let v_view_5=Cell::new(U);
store(&v_view_5,c.new_(c.global("Uint8Array"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PACKET_LENGTH")?])?);
let _=c.method(v_view_5.get(),S("set"),&[v_bytes_4.get()])?;
return Ok(v_view_5.get());
}
Ok(U)
}
// request @ 151
fn v_request_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_op_7=Cell::new(U);
let v_command_8=Cell::new(U);
let v_block_9=Cell::new(U);
let v_payload_10=Cell::new(U);
store(&v_op_7,arg(args,0));
store(&v_command_8,arg(args,1));
store(&v_block_9,arg(args,2));
store(&v_payload_10,arg(args,3));
{
let v_view_11=Cell::new(U);
store(&v_view_11,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"frame")?,U,&[c.list(&[v_op_7.get(),v_command_8.get(),c.get(v_payload_10.get(),S("length"))?,v_block_9.get()])])?);
let _=c.method(v_view_11.get(),S("set"),&[c.method(c.global("Array"),S("from"),&[v_payload_10.get()])?,c.load("m_roccat_index",super::m_roccat_index::init,"PAYLOAD_OFFSET")?])?;
return Ok(v_view_11.get());
}
Ok(U)
}
// assertProfile @ 156
fn v_assertProfile_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_13=Cell::new(U);
store(&v_profile_13,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_13.get()])?));if !c.truth(left){B(c.cmp(v_profile_13.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_13.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: profile "),v_profile_13.get(),S(" is not 1-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?,S("")])])?);
}}
}
Ok(U)
}
// roccatEncodeSync @ 162
fn v_roccatEncodeSync_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"frame")?,U,&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("info"))?])])?);
}
Ok(U)
}
// roccatEncodeInfoQuery @ 166
fn v_roccatEncodeInfoQuery_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("info"))?,D(0.0),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_INFO_KEY")?])?);
}
Ok(U)
}
// roccatEncodeLightingQuery @ 170
fn v_roccatEncodeLightingQuery_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"frame")?,U,&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("lighting"))?])])?);
}
Ok(U)
}
// roccatEncodeProfileTableQuery @ 174
fn v_roccatEncodeProfileTableQuery_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"frame")?,U,&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("profileTable"))?])])?);
}
Ok(U)
}
// roccatEncodeStatus @ 178
fn v_roccatEncodeStatus_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"frame")?,U,&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("battery"))?])])?);
}
Ok(U)
}
// roccatEncodeSelectProfile @ 182
fn v_roccatEncodeSelectProfile_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_20=Cell::new(U);
store(&v_profile_20,arg(args,0));
{

let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"assertProfile")?,U,&[v_profile_20.get()])?;
return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("write"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("selectProfile"))?,D(0.0),c.list(&[v_profile_20.get()])])?);
}
Ok(U)
}
// roccatEncodeActivateProfile @ 187
fn v_roccatEncodeActivateProfile_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_22=Cell::new(U);
store(&v_profile_22,arg(args,0));
{

let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"assertProfile")?,U,&[v_profile_22.get()])?;
return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("write"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("activateProfile"))?,D(0.0),c.list(&[v_profile_22.get()])])?);
}
Ok(U)
}
// roccatEncodeProfileEntryWrite @ 192
fn v_roccatEncodeProfileEntryWrite_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_24=Cell::new(U);
let v_entry_25=Cell::new(U);
store(&v_profile_24,arg(args,0));
store(&v_entry_25,arg(args,1));
{

let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"assertProfile")?,U,&[v_profile_24.get()])?;
if c.truth(B(!c.eq(c.get(v_entry_25.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_ENTRY_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: a profile table entry is "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_ENTRY_LENGTH")?,S(" bytes, got "),c.get(v_entry_25.get(),S("length"))?,S("")])])?);
}}
return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("write"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("profileTable"))?,D(0.0),c.list(&{let mut v_v_26=Vec::new();v_v_26.push(v_profile_24.get());v_v_26.extend(c.items(v_entry_25.get())?);v_v_26})])?);
}
Ok(U)
}
// roccatSensorWriteBytes @ 200
fn v_roccatSensorWriteBytes_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_28=Cell::new(U);
store(&v_raw_28,arg(args,0));
{
let v_bytes_29=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_raw_28.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: block 0 is "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?,S(" bytes, got "),c.get(v_raw_28.get(),S("length"))?,S("")])])?);
}}
store(&v_bytes_29,c.new_(c.global("Uint8Array"),&[v_raw_28.get()])?);
let _={let obj=v_bytes_29.get();let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("flags"))?;c.set(obj,key,D((c.int(c.get(v_bytes_29.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("flags"))?)?)&c.int(D(127.0)))as f64))?};
return Ok(v_bytes_29.get());
}
Ok(U)
}
// roccatEncodeSensorWrite @ 209
fn v_roccatEncodeSensorWrite_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_31=Cell::new(U);
store(&v_raw_31,arg(args,0));
{

return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("write"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("writeBlock"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_BLOCK")?,S("sensor"))?,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatSensorWriteBytes")?,U,&[v_raw_31.get()])?])?);
}
Ok(U)
}
// roccatEncodeLightingWrite @ 213
fn v_roccatEncodeLightingWrite_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_33=Cell::new(U);
store(&v_raw_33,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_raw_33.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: block 1 is "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?,S(" bytes, got "),c.get(v_raw_33.get(),S("length"))?,S("")])])?);
}}
return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"request")?,U,&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("write"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("writeBlock"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_BLOCK")?,S("lighting"))?,v_raw_33.get()])?);
}
Ok(U)
}
// roccatIsReplyTo @ 220
fn v_roccatIsReplyTo_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_35=Cell::new(U);
let v_reply_36=Cell::new(U);
store(&v_request_35,arg(args,0));
store(&v_reply_36,arg(args,1));
{

return Ok({let left={let left=B(c.cmp(c.get(v_reply_36.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_36.get(),D(0.0))?,c.get(v_request_35.get(),D(0.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_36.get(),D(1.0))?,c.get(v_request_35.get(),D(1.0))?))}else{left}});
}
Ok(U)
}
// roccatDecodeStatus @ 224
fn v_roccatDecodeStatus_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_38=Cell::new(U);
store(&v_reply_38,arg(args,0));
{

if c.truth({let left={let left={let left=B(c.cmp(c.get(v_reply_38.get(),S("length"))?,D(7.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_38.get(),D(2.0))?,c.load("m_roccat_index",super::m_roccat_index::init,"STATUS_LENGTH")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_38.get(),D(3.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_38.get(),D(4.0))?,c.load("m_roccat_index",super::m_roccat_index::init,"STATUS_MARKER")?))}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_reply_38.get(),D(5.0))?,c.load("m_roccat_index",super::m_roccat_index::init,"STATUS_ACCEPTED")?))){return Ok(c.obj(&[(S("accepted"),B(true))]));}
if c.truth(B(c.eq(c.get(v_reply_38.get(),D(5.0))?,c.load("m_roccat_index",super::m_roccat_index::init,"STATUS_REFUSED")?))){return Ok(c.obj(&[(S("accepted"),B(false)),
(S("code"),c.get(v_reply_38.get(),D(6.0))?)]));}
return Ok(Null);
}
Ok(U)
}
// isDataReply @ 233
fn v_isDataReply_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_40=Cell::new(U);
let v_command_41=Cell::new(U);
let v_length_42=Cell::new(U);
store(&v_reply_40,arg(args,0));
store(&v_command_41,arg(args,1));
store(&v_length_42,arg(args,2));
{

return Ok({let left={let left={let left={let left=B(c.cmp(c.get(v_reply_40.get(),S("length"))?,c.add(c.load("m_roccat_index",super::m_roccat_index::init,"PAYLOAD_OFFSET")?,v_length_42.get()))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_40.get(),D(0.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_40.get(),D(1.0))?,v_command_41.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_40.get(),D(2.0))?,v_length_42.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_40.get(),D(3.0))?,D(0.0)))}else{left}});
}
Ok(U)
}
// callback @ 247
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingCode_46=caps[0];
let v_code_51=Cell::new(U);
let v_v_52=arg(args,0);store(&v_code_51,c.get(v_v_52,D(1.0))?);
Ok(B(c.eq(v_code_51.get(),c.val(v_pollingCode_46))))
}
// roccatDecodeSensor @ 241
fn v_roccatDecodeSensor_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_44=Cell::new(U);
store(&v_raw_44,arg(args,0));
{
let v_bytes_45=Cell::new(U);
let v_pollingCode_46=c.slot(U);
let v_pollingRateHz_47=Cell::new(U);
let v_stages_48=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_raw_44.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: block 0 is "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?,S(" bytes, got "),c.get(v_raw_44.get(),S("length"))?,S("")])])?);
}}
store(&v_bytes_45,c.new_(c.global("Uint8Array"),&[v_raw_44.get()])?);
c.assign(v_pollingCode_46,c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("polling"))?)?);
store(&v_pollingRateHz_47,{let left='v_opt_49: {c.get({let optional=c.method(c.list(&{let mut v_v_53=Vec::new();v_v_53.extend(c.items(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_HZ_TO_POLLING_CODE")?)?);v_v_53}),S("find"),&[c.func(v_callback_50,false,Some(this),&[v_pollingCode_46])])?;if optional.nil(){break 'v_opt_49 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
store(&v_stages_48,c.list(&[]));
{let v_stage_55=Cell::new(U);store(&v_stage_55,D(0.0));'v_loop_54: while c.truth(B(c.cmp(v_stage_55.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_54_next: {{
let v_offset_56=Cell::new(U);
let v_units_57=Cell::new(U);
store(&v_offset_56,c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("stages"))?,D(c.num(v_stage_55.get())*c.num(D(2.0)))));
store(&v_units_57,D((c.int(c.get(v_bytes_45.get(),v_offset_56.get())?)|c.int(D((c.int(c.get(v_bytes_45.get(),c.add(v_offset_56.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
let _=c.method(v_stages_48.get(),S("push"),&[{if c.truth(B(c.eq(v_units_57.get(),D(0.0)))){Null}else{D(c.num(v_units_57.get())*c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?))}}])?;
}}let _={let old=v_stage_55.get();let new=c.add(old,D(1.0));store(&v_stage_55,new);new};}}
return Ok(c.obj(&[(S("raw"),v_bytes_45.get()),
(S("profile"),c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("profile"))?)?),
(S("pollingRateHz"),v_pollingRateHz_47.get()),
(S("angleSnapping"),B(c.eq(c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("angleSnapping"))?)?,D(1.0)))),
(S("activeStage"),c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("activeStage"))?)?),
(S("stages"),v_stages_48.get()),
(S("liftOff"),c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("liftOff"))?)?),
(S("debounceMs"),c.get(v_bytes_45.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("debounce"))?)?)]));
}
Ok(U)
}
// roccatValidateDpi @ 266
fn v_roccatValidateDpi_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_59=Cell::new(U);
store(&v_dpi_59,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_59.get()])?));if !c.truth(left){B(c.cmp(v_dpi_59.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_59.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_59.get())%c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: "),v_dpi_59.get(),S(" DPI is not "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MIN")?,S("-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MAX")?,S(" in steps of "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?,S("")])])?);
}}
}
Ok(U)
}
// callback @ 294
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensor_61=caps[0];
let v_dpi_68=Cell::new(U);
let v_stage_69=Cell::new(U);
store(&v_dpi_68,arg(args,0));
store(&v_stage_69,arg(args,1));
{

if c.truth({let left=B(!c.eq(v_dpi_68.get(),Null));if c.truth(left){B(!c.eq(v_dpi_68.get(),c.get(c.get(c.val(v_sensor_61),S("stages"))?,v_stage_69.get())?))}else{left}}){let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatValidateDpi")?,U,&[v_dpi_68.get()])?;}
}
Ok(U)
}
// callback @ 305
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_63=caps[0];
let v_dpi_71=Cell::new(U);
let v_stage_72=Cell::new(U);
store(&v_dpi_71,arg(args,0));
store(&v_stage_72,arg(args,1));
{
let v_units_73=Cell::new(U);
store(&v_units_73,{if c.truth(B(c.eq(v_dpi_71.get(),Null))){D(0.0)}else{D(c.num(v_dpi_71.get())/c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?))}});
let _={let obj=c.val(v_bytes_63);let key=c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("stages"))?,D(c.num(v_stage_72.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_units_73.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_bytes_63);let key=c.add(c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("stages"))?,D(c.num(v_stage_72.get())*c.num(D(2.0)))),D(1.0));c.set(obj,key,D((c.int(v_units_73.get())>>(c.int(D(8.0))&31))as f64))?};
if c.truth(B(c.eq(v_dpi_71.get(),Null))){let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("autoFlags"))?;c.set(obj,key,D((c.int(c.get(c.val(v_bytes_63),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("autoFlags"))?)?)&c.int(D((!c.int(D((c.int(D(1.0))<<(c.int(v_stage_72.get())&31))as f64)))as f64)))as f64))?};}
}
Ok(U)
}
// roccatPatchSensor @ 277
fn v_roccatPatchSensor_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_61=c.slot(U);
let v_patch_62=Cell::new(U);
c.assign(v_sensor_61,arg(args,0));
store(&v_patch_62,arg(args,1));
{
let v_bytes_63=c.slot(U);
c.assign(v_bytes_63,c.new_(c.global("Uint8Array"),&[c.get(c.val(v_sensor_61),S("raw"))?])?);
if c.truth(B(!c.eq(c.get(v_patch_62.get(),S("pollingRateHz"))?,U))){{
let v_code_64=Cell::new(U);
store(&v_code_64,c.method(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_HZ_TO_POLLING_CODE")?,S("get"),&[c.get(v_patch_62.get(),S("pollingRateHz"))?])?);
if c.truth(B(c.eq(v_code_64.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: "),c.get(v_patch_62.get(),S("pollingRateHz"))?,S(" Hz is not a polling rate of this mouse")])])?);}
let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("polling"))?;c.set(obj,key,v_code_64.get())?};
}}
if c.truth(B(!c.eq(c.get(v_patch_62.get(),S("angleSnapping"))?,U))){let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("angleSnapping"))?;c.set(obj,key,{if c.truth(c.get(v_patch_62.get(),S("angleSnapping"))?){D(1.0)}else{D(0.0)}})?};}
if c.truth({let left=B(!c.eq(c.get(v_patch_62.get(),S("stages"))?,U));if !c.truth(left){B(!c.eq(c.get(v_patch_62.get(),S("activeStage"))?,U))}else{left}}){{
let v_stages_65=Cell::new(U);
let v_activeStage_66=Cell::new(U);
store(&v_stages_65,{let left=c.get(v_patch_62.get(),S("stages"))?;if left.nil(){c.get(c.val(v_sensor_61),S("stages"))?}else{left}});
if c.truth(B(!c.eq(c.get(v_stages_65.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: the mouse has "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?,S(" DPI stages, got "),c.get(v_stages_65.get(),S("length"))?,S("")])])?);
}}
let _=c.method(v_stages_65.get(),S("forEach"),&[c.func(v_callback_67,false,Some(this),&[v_sensor_61])])?;
store(&v_activeStage_66,{let left=c.get(v_patch_62.get(),S("activeStage"))?;if left.nil(){c.get(c.val(v_sensor_61),S("activeStage"))?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeStage_66.get()])?));if !c.truth(left){B(c.cmp(v_activeStage_66.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeStage_66.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: stage "),v_activeStage_66.get(),S(" is not 0-"),D(c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S("")])])?);
}}
if c.truth(B(c.eq(c.get(v_stages_65.get(),v_activeStage_66.get())?,Null))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: stage "),c.add(v_activeStage_66.get(),D(1.0)),S(" is switched off and cannot be the stage in use")])])?);}
if c.truth(B(!c.eq(c.get(v_patch_62.get(),S("stages"))?,U))){{

let _=c.method(v_stages_65.get(),S("forEach"),&[c.func(v_callback_70,false,Some(this),&[v_bytes_63])])?;
}}
let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("activeStage"))?;c.set(obj,key,v_activeStage_66.get())?};
}}
if c.truth(B(!c.eq(c.get(v_patch_62.get(),S("liftOff"))?,U))){{

if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LOD")?])?,S("includes"),&[c.get(v_patch_62.get(),S("liftOff"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: 0x"),c.method(c.get(v_patch_62.get(),S("liftOff"))?,S("toString"),&[D(16.0)])?,S(" is not a lift-off setting")])])?);
}}
let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("liftOff"))?;c.set(obj,key,c.get(v_patch_62.get(),S("liftOff"))?)?};
}}
if c.truth(B(!c.eq(c.get(v_patch_62.get(),S("debounceMs"))?,U))){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_patch_62.get(),S("debounceMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_patch_62.get(),S("debounceMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_patch_62.get(),S("debounceMs"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: a debounce time of "),c.get(v_patch_62.get(),S("debounceMs"))?,S(" ms is not 0-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DEBOUNCE_MAX_MS")?,S("")])])?);
}}
let _={let obj=c.val(v_bytes_63);let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("debounce"))?;c.set(obj,key,c.get(v_patch_62.get(),S("debounceMs"))?)?};
}}
return Ok(c.val(v_bytes_63));
}
Ok(U)
}
// firmware @ 329
fn v_firmware_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_major_75=Cell::new(U);
let v_minor_76=Cell::new(U);
store(&v_major_75,arg(args,0));
store(&v_minor_76,arg(args,1));
{

return Ok(c.concat(&[S(""),v_major_75.get(),S("."),c.method(c.call(c.global("String"),U,&[v_minor_76.get()])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// roccatDecodeInfo @ 333
fn v_roccatDecodeInfo_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_78=Cell::new(U);
store(&v_reply_78,arg(args,0));
{
let v_raw_79=Cell::new(U);
let v_dongleMajor_80=Cell::new(U);
let v_dongleMinor_81=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"isDataReply")?,U,&[v_reply_78.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("info"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("length"))?])?));if !c.truth(left){B(c.cmp(c.get(v_reply_78.get(),S("length"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("debounce"))?)<=0.0)}else{left}}){return Ok(Null);}
store(&v_raw_79,c.new_(c.global("Uint8Array"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?])?);
let _=c.method(v_raw_79.get(),S("set"),&[c.method(v_reply_78.get(),S("subarray"),&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("sensor"))?,D(c.num(c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("sensor"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SENSOR_LENGTH")?))-c.num(D(1.0)))])?])?;
let _={let obj=v_raw_79.get();let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"SENSOR")?,S("debounce"))?;c.set(obj,key,c.get(v_reply_78.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("debounce"))?)?)?};
store(&v_dongleMajor_80,c.get(v_reply_78.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("dongleFirmware"))?)?);
store(&v_dongleMinor_81,c.get(v_reply_78.get(),c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("dongleFirmware"))?,D(1.0)))?);
return Ok(c.obj(&[(S("mouseFirmware"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"firmware")?,U,&[c.get(v_reply_78.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("mouseFirmware"))?)?,c.get(v_reply_78.get(),c.add(c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("mouseFirmware"))?,D(1.0)))?])?),
(S("dongleFirmware"),{if c.truth({let left=B(c.eq(v_dongleMajor_80.get(),D(0.0)));if c.truth(left){B(c.eq(v_dongleMinor_81.get(),D(0.0)))}else{left}}){Null}else{c.call(c.load("m_roccat_index",super::m_roccat_index::init,"firmware")?,U,&[v_dongleMajor_80.get(),v_dongleMinor_81.get()])?}}),
(S("sensor"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeSensor")?,U,&[v_raw_79.get()])?)]));
}
Ok(U)
}
// roccatIsAsleepInfo @ 349
fn v_roccatIsAsleepInfo_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_83=Cell::new(U);
store(&v_reply_83,arg(args,0));
{

return Ok({let left={let left={let left={let left=B(c.cmp(c.get(v_reply_83.get(),S("length"))?,D(4.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_83.get(),D(0.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_83.get(),D(1.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("info"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_83.get(),D(2.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"INFO")?,S("asleepLength"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_83.get(),D(3.0))?,D(0.0)))}else{left}});
}
Ok(U)
}
// callback @ 357
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_88=Cell::new(U);
store(&v_byte_88,arg(args,0));
Ok(c.method(c.method(v_byte_88.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hexColour @ 356
fn v_hexColour_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_85=Cell::new(U);
let v_offset_86=Cell::new(U);
store(&v_bytes_85,arg(args,0));
store(&v_offset_86,arg(args,1));
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.global("Array"),S("from"),&[c.method(v_bytes_85.get(),S("subarray"),&[v_offset_86.get(),c.add(v_offset_86.get(),D(3.0))])?,c.func(v_callback_87,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// roccatDecodeLightingBlock @ 360
fn v_roccatDecodeLightingBlock_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_90=Cell::new(U);
store(&v_raw_90,arg(args,0));
{
let v_bytes_91=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_raw_90.get(),S("length"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: block 1 is "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?,S(" bytes, got "),c.get(v_raw_90.get(),S("length"))?,S("")])])?);
}}
store(&v_bytes_91,c.new_(c.global("Uint8Array"),&[v_raw_90.get()])?);
return Ok(c.obj(&[(S("raw"),v_bytes_91.get()),
(S("effect"),c.get(v_bytes_91.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("effect"))?)?),
(S("brightness"),c.get(v_bytes_91.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("brightness"))?)?),
(S("speed"),c.get(v_bytes_91.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("speed"))?)?),
(S("left"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"hexColour")?,U,&[v_bytes_91.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("left"))?])?),
(S("right"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"hexColour")?,U,&[v_bytes_91.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("right"))?])?)]));
}
Ok(U)
}
// roccatDecodeLighting @ 375
fn v_roccatDecodeLighting_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_93=Cell::new(U);
store(&v_reply_93,arg(args,0));
{

if c.truth(B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"isDataReply")?,U,&[v_reply_93.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("lighting"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?])?))){return Ok(Null);}
return Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeLightingBlock")?,U,&[c.method(v_reply_93.get(),S("subarray"),&[c.load("m_roccat_index",super::m_roccat_index::init,"PAYLOAD_OFFSET")?,c.add(c.load("m_roccat_index",super::m_roccat_index::init,"PAYLOAD_OFFSET")?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?)])?])?);
}
Ok(U)
}
// parseColour @ 380
fn v_parseColour_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colour_95=Cell::new(U);
store(&v_colour_95,arg(args,0));
{
let v_match_96=Cell::new(U);
let v_value_97=Cell::new(U);
store(&v_match_96,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_colour_95.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_96.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: \""),v_colour_95.get(),S("\" is not a #rrggbb colour")])])?);}
store(&v_value_97,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_96.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_97.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_97.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_97.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// roccatPatchLighting @ 388
fn v_roccatPatchLighting_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_99=Cell::new(U);
let v_patch_100=Cell::new(U);
store(&v_lighting_99,arg(args,0));
store(&v_patch_100,arg(args,1));
{
let v_bytes_101=Cell::new(U);
store(&v_bytes_101,c.new_(c.global("Uint8Array"),&[c.get(v_lighting_99.get(),S("raw"))?])?);
if c.truth(B(!c.eq(c.get(v_patch_100.get(),S("effect"))?,U))){{

if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?])?,S("includes"),&[c.get(v_patch_100.get(),S("effect"))?])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: 0x"),c.method(c.get(v_patch_100.get(),S("effect"))?,S("toString"),&[D(16.0)])?,S(" is not a lighting effect")])])?);
}}
let _={let obj=v_bytes_101.get();let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("effect"))?;c.set(obj,key,c.get(v_patch_100.get(),S("effect"))?)?};
}}
if c.truth(B(!c.eq(c.get(v_patch_100.get(),S("brightness"))?,U))){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_patch_100.get(),S("brightness"))?])?));if !c.truth(left){B(c.cmp(c.get(v_patch_100.get(),S("brightness"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_patch_100.get(),S("brightness"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_BRIGHTNESS_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: brightness "),c.get(v_patch_100.get(),S("brightness"))?,S(" is not 0-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_BRIGHTNESS_MAX")?,S("")])])?);
}}
let _={let obj=v_bytes_101.get();let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("brightness"))?;c.set(obj,key,c.get(v_patch_100.get(),S("brightness"))?)?};
}}
if c.truth(B(!c.eq(c.get(v_patch_100.get(),S("speed"))?,U))){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_patch_100.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_patch_100.get(),S("speed"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_patch_100.get(),S("speed"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: speed "),c.get(v_patch_100.get(),S("speed"))?,S(" is not "),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MIN")?,S("-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MAX")?,S("")])])?);
}}
let _={let obj=v_bytes_101.get();let key=c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("speed"))?;c.set(obj,key,c.get(v_patch_100.get(),S("speed"))?)?};
}}
if c.truth(B(!c.eq(c.get(v_patch_100.get(),S("left"))?,U))){let _=c.method(v_bytes_101.get(),S("set"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"parseColour")?,U,&[c.get(v_patch_100.get(),S("left"))?])?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("left"))?])?;}
if c.truth(B(!c.eq(c.get(v_patch_100.get(),S("right"))?,U))){let _=c.method(v_bytes_101.get(),S("set"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"parseColour")?,U,&[c.get(v_patch_100.get(),S("right"))?])?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("right"))?])?;}
return Ok(v_bytes_101.get());
}
Ok(U)
}
// callback @ 424
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stored_104=caps[0];
let v_byte_107=Cell::new(U);
let v_index_108=Cell::new(U);
store(&v_byte_107,arg(args,0));
store(&v_index_108,arg(args,1));
Ok(B(c.eq(v_byte_107.get(),c.get(c.val(v_stored_104),v_index_108.get())?)))
}
// roccatLightingMatchesStored @ 420
fn v_roccatLightingMatchesStored_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_written_103=Cell::new(U);
let v_stored_104=c.slot(U);
store(&v_written_103,arg(args,0));
c.assign(v_stored_104,arg(args,1));
{
let v_effect_105=Cell::new(U);
store(&v_effect_105,c.get(v_written_103.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("effect"))?)?);
if c.truth({let left=B(c.eq(v_effect_105.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("aimo"))?));if !c.truth(left){B(c.eq(v_effect_105.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("battery"))?))}else{left}}){return Ok(B(c.eq(c.get(c.val(v_stored_104),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"LIGHTING")?,S("effect"))?)?,v_effect_105.get())));}
return Ok({let left=B(c.eq(c.get(v_written_103.get(),S("length"))?,c.get(c.val(v_stored_104),S("length"))?));if c.truth(left){c.method(v_written_103.get(),S("every"),&[c.func(v_callback_106,false,Some(this),&[v_stored_104])])?}else{left}});
}
Ok(U)
}
// roccatDecodeProfileTable @ 427
fn v_roccatDecodeProfileTable_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_110=Cell::new(U);
store(&v_reply_110,arg(args,0));
{
let v_length_111=Cell::new(U);
let v_entries_112=Cell::new(U);
store(&v_length_111,D(c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_ENTRY_LENGTH")?)*c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?)));
if c.truth(B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"isDataReply")?,U,&[v_reply_110.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("profileTable"))?,v_length_111.get()])?))){return Ok(Null);}
store(&v_entries_112,c.list(&[]));
{let v_index_114=Cell::new(U);store(&v_index_114,D(0.0));'v_loop_113: while c.truth(B(c.cmp(v_index_114.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?)<0.0)){c.step()?;'v_loop_113_next: {{
let v_start_115=Cell::new(U);
store(&v_start_115,c.add(c.load("m_roccat_index",super::m_roccat_index::init,"PAYLOAD_OFFSET")?,D(c.num(v_index_114.get())*c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_ENTRY_LENGTH")?))));
let _=c.method(v_entries_112.get(),S("push"),&[c.new_(c.global("Uint8Array"),&[c.method(v_reply_110.get(),S("subarray"),&[v_start_115.get(),c.add(v_start_115.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_ENTRY_LENGTH")?)])?])?])?;
}}let _={let old=v_index_114.get();let new=c.add(old,D(1.0));store(&v_index_114,new);new};}}
return Ok(v_entries_112.get());
}
Ok(U)
}
// roccatProfileInUse @ 439
fn v_roccatProfileInUse_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_117=Cell::new(U);
store(&v_entry_117,arg(args,0));
{

return Ok(B(!c.eq(c.get(v_entry_117.get(),D(0.0))?,D(0.0))));
}
Ok(U)
}
// roccatDecodeBattery @ 443
fn v_roccatDecodeBattery_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_119=Cell::new(U);
store(&v_reply_119,arg(args,0));
{
let v_percent_120=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"isDataReply")?,U,&[v_reply_119.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("battery"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"BATTERY")?,S("length"))?])?));if !c.truth(left){B(c.cmp(c.get(v_reply_119.get(),S("length"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"BATTERY")?,S("percent"))?)<=0.0)}else{left}}){return Ok(Null);}
store(&v_percent_120,c.get(v_reply_119.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"BATTERY")?,S("percent"))?)?);
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percent_120.get(),D(100.0))<=0.0)){v_percent_120.get()}else{Null}}),
(S("cablePower"),B(c.eq(c.get(v_reply_119.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"BATTERY")?,S("cablePower"))?)?,D(1.0)))),
(S("charging"),B(c.eq(c.get(v_reply_119.get(),c.get(c.load("m_roccat_index",super::m_roccat_index::init,"BATTERY")?,S("charging"))?)?,D(1.0))))]));
}
Ok(U)
}
// roccatIsStatusReply @ 454
fn v_roccatIsStatusReply_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_122=Cell::new(U);
store(&v_reply_122,arg(args,0));
{

return Ok({let left={let left=B(c.cmp(c.get(v_reply_122.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_122.get(),D(0.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_OP")?,S("read"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_122.get(),D(1.0))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_COMMAND")?,S("battery"))?))}else{left}});
}
Ok(U)
}
