// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// huawei/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_huawei_index","frame",c.func(v_frame_1,false,None,&[]));
c.define("m_huawei_index","byte",c.func(v_byte_9,false,None,&[]));
c.define("m_huawei_index","huaweiReadRequest",c.func(v_huaweiReadRequest_14,false,None,&[]));
c.define("m_huawei_index","huaweiWriteRequest",c.func(v_huaweiWriteRequest_19,false,None,&[]));
c.define("m_huawei_index","huaweiIsReplyTo",c.func(v_huaweiIsReplyTo_23,false,None,&[]));
c.define("m_huawei_index","huaweiCheckRead",c.func(v_huaweiCheckRead_26,false,None,&[]));
c.define("m_huawei_index","huaweiCheckWrite",c.func(v_huaweiCheckWrite_28,false,None,&[]));
c.define("m_huawei_index","huaweiDeviceInfoRequest",c.func(v_huaweiDeviceInfoRequest_30,false,None,&[]));
c.define("m_huawei_index","version",c.func(v_version_32,false,None,&[]));
c.define("m_huawei_index","huaweiDecodeDeviceInfo",c.func(v_huaweiDecodeDeviceInfo_39,false,None,&[]));
c.define("m_huawei_index","dpiByte",c.func(v_dpiByte_45,false,None,&[]));
c.define("m_huawei_index","huaweiWriteDpiRequest",c.func(v_huaweiWriteDpiRequest_47,false,None,&[]));
c.define("m_huawei_index","huaweiSelectDpiStageRequest",c.func(v_huaweiSelectDpiStageRequest_52,false,None,&[]));
c.define("m_huawei_index","huaweiWritePollingRequest",c.func(v_huaweiWritePollingRequest_55,false,None,&[]));
c.define("m_huawei_index","huaweiBatteryRequest",c.func(v_huaweiBatteryRequest_59,false,None,&[]));
c.define("m_huawei_index","huaweiDecodeBattery",c.func(v_huaweiDecodeBattery_61,false,None,&[]));
c.define("m_huawei_index","huaweiLightingRequest",c.func(v_huaweiLightingRequest_64,false,None,&[]));
c.define("m_huawei_index","huaweiDecodeLighting",c.func(v_huaweiDecodeLighting_66,false,None,&[]));
c.define("m_huawei_index","huaweiOutlineEnabled",c.func(v_huaweiOutlineEnabled_71,false,None,&[]));
c.define("m_huawei_index","huaweiWriteLightingRequest",c.func(v_huaweiWriteLightingRequest_74,false,None,&[]));
c.define("m_huawei_index","huaweiRgbToHex",c.func(v_huaweiRgbToHex_84,false,None,&[]));
c.define("m_huawei_index","huaweiHexToRgb",c.func(v_huaweiHexToRgb_88,false,None,&[]));
c.define("m_huawei_index","huaweiButtonsRequest",c.func(v_huaweiButtonsRequest_92,false,None,&[]));
c.define("m_huawei_index","huaweiButtonParametersRequest",c.func(v_huaweiButtonParametersRequest_94,false,None,&[]));
c.define("m_huawei_index","huaweiDecodeButtons",c.func(v_huaweiDecodeButtons_96,false,None,&[]));
c.define("m_huawei_index","huaweiAssignmentFunction",c.func(v_huaweiAssignmentFunction_103,false,None,&[]));
c.define("m_huawei_index","huaweiAssignmentLabel",c.func(v_huaweiAssignmentLabel_113,false,None,&[]));
c.define("m_huawei_index","buttonNumber",c.func(v_buttonNumber_117,false,None,&[]));
c.define("m_huawei_index","huaweiResetButtonRequest",c.func(v_huaweiResetButtonRequest_120,false,None,&[]));
c.define("m_huawei_index","huaweiWriteButtonRequest",c.func(v_huaweiWriteButtonRequest_123,false,None,&[]));
c.define("m_huawei_index","huaweiStoreRequest",c.func(v_huaweiStoreRequest_129,false,None,&[]));
c.define("m_huawei_index","huaweiFactoryResetRequest",c.func(v_huaweiFactoryResetRequest_133,false,None,&[]));
c.define("m_huawei_index","huaweiResetPartRequest",c.func(v_huaweiResetPartRequest_135,false,None,&[]));
c.define("m_huawei_index","HUAWEI_VENDOR_ID",D(4817.0));
c.define("m_huawei_index","HUAWEI_PACKET_SIZE",D(65.0));
c.define("m_huawei_index","HUAWEI_REPORT_DATA_SIZE",D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_PACKET_SIZE")?)-c.num(D(1.0))));
c.define("m_huawei_index","HUAWEI_READ",D(192.0));
c.define("m_huawei_index","HUAWEI_WRITE",D(64.0));
c.define("m_huawei_index","HUAWEI_COMMANDS",c.obj(&[(S("DEVICE_INFO"),D(0.0)),
(S("LIGHTING"),D(1.0)),
(S("BUTTONS"),D(2.0)),
(S("BUTTON_PARAMETERS"),D(4.0)),
(S("POLLING_RATE"),D(4.0)),
(S("DPI"),D(6.0)),
(S("BATTERY"),D(10.0)),
(S("LIGHTING_WRITE"),D(16.0)),
(S("BUTTON_WRITE"),D(26.0)),
(S("STORE"),D(96.0)),
(S("FACTORY_RESET"),D(98.0)),
(S("RESET_PART"),D(99.0))]));
c.define("m_huawei_index","HUAWEI_DEVICE_INFO_KEY",c.list(&[D(39.0),D(52.0),D(66.0),D(81.0)]));
c.define("m_huawei_index","HUAWEI_RESET_KEY",c.list(&[D(54.0),D(49.0),D(24.0),D(56.0),D(39.0),D(152.0),D(16.0),D(148.0)]));
c.define("m_huawei_index","HUAWEI_RESET_PARTS",c.obj(&[(S("LIGHTING"),D(0.0)),
(S("BUTTONS"),D(1.0)),
(S("DPI"),D(2.0)),
(S("POLLING_RATE"),D(3.0))]));
c.define("m_huawei_index","HUAWEI_ERRORS",c.obj(&[(S("0"),S("Command Content error")),
(S("1"),S("Key Content error")),
(S("2"),S("Index Content error")),
(S("3"),S("Length Content error")),
(S("4"),S("Data Content error"))]));
c.define("m_huawei_index","HUAWEI_DEVICES",c.new_(c.global("Map"),&[c.literal("[[4264,{\"name\":\"Wireless Mouse GT\",\"link\":\"cable\",\"connectionType\":0,\"reportId\":0,\"usagePage\":65280,\"usage\":1,\"verified\":true}],[4272,{\"name\":\"Wireless Mouse GT\",\"link\":\"cable\",\"connectionType\":1,\"reportId\":0,\"usagePage\":65280,\"usage\":1,\"verified\":false}],[4273,{\"name\":\"Wireless Mouse GT\",\"link\":\"bluetooth\",\"connectionType\":2,\"reportId\":4,\"usagePage\":65285,\"usage\":1,\"verified\":true}]]")?])?);
c.define("m_huawei_index","HUAWEI_PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEVICES")?,S("keys"),&[])?])?);
c.define("m_huawei_index","HUAWEI_BLUETOOTH_PRODUCT_ID",D(4273.0));
c.define("m_huawei_index","HUAWEI_BLUETOOTH_NAME",S("HUAWEI Wireless Mouse GT"));
c.define("m_huawei_index","HuaweiProtocolError",{let class=c.class("HuaweiProtocolError",c.global("Error"),c.func(v_HuaweiProtocolError_fields_142,false,None,&[]),c.func(v_HuaweiProtocolError_constructor_139,false,None,&[]),&[]);class});
c.define("m_huawei_index","HUAWEI_DPI_STEP",D(100.0));
c.define("m_huawei_index","HUAWEI_DPI_MIN",D(100.0));
c.define("m_huawei_index","HUAWEI_DPI_MAX",D(16000.0));
c.define("m_huawei_index","HUAWEI_DPI_STAGE_COUNT",D(5.0));
c.define("m_huawei_index","HUAWEI_POLLING_RATES",c.list(&[D(1000.0),D(500.0),D(250.0),D(125.0)]));
c.define("m_huawei_index","HUAWEI_EFFECTS",c.obj(&[(S("STATIC"),D(0.0)),
(S("BREATHING"),D(1.0)),
(S("COLORFUL"),D(2.0)),
(S("WAVE"),D(3.0)),
(S("COLORFUL_LOOP"),D(4.0)),
(S("TRIGGER"),D(5.0)),
(S("OFF"),D(6.0))]));
c.define("m_huawei_index","HUAWEI_SPEED_MAX",D(4.0));
c.define("m_huawei_index","HUAWEI_BRIGHTNESS_MAX",D(100.0));
c.define("m_huawei_index","HUAWEI_LIGHTING_ENABLED_BITS",D(17.0));
c.define("m_huawei_index","HUAWEI_OUTLINE_BITS",D(34.0));
c.define("m_huawei_index","HUAWEI_BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward"),S("DPI up"),S("DPI down")]));
c.define("m_huawei_index","HUAWEI_BUTTON_ACTIONS",c.obj(&[(S("MOUSE"),D(64.0)),
(S("DPI_UP"),D(66.0)),
(S("DPI_DOWN"),D(67.0)),
(S("DEFAULT"),D(255.0))]));
c.define("m_huawei_index","HUAWEI_MACRO_SLOT_MAX",D(13.0));
c.define("m_huawei_index","HUAWEI_MOUSE_FUNCTIONS",c.obj(&[(S("Left click"),D(1.0)),
(S("Right click"),D(2.0)),
(S("Middle click"),D(3.0)),
(S("Back"),D(4.0)),
(S("Forward"),D(5.0)),
(S("DPI up"),D(6.0)),
(S("DPI down"),D(7.0))]));
c.define("m_huawei_index","HUAWEI_DEFAULT_FUNCTIONS",c.obj(&[(S("Left"),S("Left click")),
(S("Right"),S("Right click")),
(S("Middle"),S("Middle click")),
(S("Back"),S("Back")),
(S("Forward"),S("Forward")),
(S("DPI up"),S("DPI up")),
(S("DPI down"),S("DPI down"))]));
c.define("m_huawei_index","HUAWEI_FACTORY_STATE",c.obj(&[(S("pollingRateHz"),D(1000.0)),
(S("activeDpiStage"),D(2.0)),
(S("dpiStages"),c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(7600.0)])),
(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("COLORFUL_LOOP"))?),
(S("brightness"),D(100.0)),
(S("speed"),D(2.0)),
(S("color"),c.list(&[D(0.0),D(90.0),D(255.0)])),
(S("outline"),B(true))]));
Ok(U)
}
// frame @ 55
fn v_frame_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_2=Cell::new(U);
let v_direction_3=Cell::new(U);
let v_command_4=Cell::new(U);
let v_payload_5=Cell::new(U);
store(&v_reportId_2,arg(args,0));
store(&v_direction_3,arg(args,1));
store(&v_command_4,arg(args,2));
let v_v_6=arg(args,3);store(&v_payload_5,if v_v_6.undef(){c.list(&[])}else{v_v_6});
{
let v_packet_7=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_5.get(),S("length"))?,D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_PACKET_SIZE")?)-c.num(D(5.0))))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("HUAWEI payload is too long.")])?);}
store(&v_packet_7,c.new_(c.global("Uint8Array"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_PACKET_SIZE")?])?);
let _=c.method(v_packet_7.get(),S("set"),&[c.list(&{let mut v_v_8=Vec::new();v_v_8.push(v_reportId_2.get());v_v_8.push(v_direction_3.get());v_v_8.push(v_command_4.get());v_v_8.push(D((c.int(c.get(v_payload_5.get(),S("length"))?)&c.int(D(255.0)))as f64));v_v_8.push(D((c.int(c.get(v_payload_5.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64));v_v_8.extend(c.items(v_payload_5.get())?);v_v_8})])?;
return Ok(v_packet_7.get());
}
Ok(U)
}
// byte @ 62
fn v_byte_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_10=Cell::new(U);
let v_name_11=Cell::new(U);
let v_max_12=Cell::new(U);
store(&v_value_10,arg(args,0));
store(&v_name_11,arg(args,1));
let v_v_13=arg(args,2);store(&v_max_12,if v_v_13.undef(){D(255.0)}else{v_v_13});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_10.get()])?));if !c.truth(left){B(c.cmp(v_value_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_10.get(),v_max_12.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_name_11.get(),S(" must be an integer from 0 to "),v_max_12.get(),S(", got "),v_value_10.get(),S(".")])])?);
}}
return Ok(v_value_10.get());
}
Ok(U)
}
// huaweiReadRequest @ 68
fn v_huaweiReadRequest_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_15=Cell::new(U);
let v_command_16=Cell::new(U);
let v_payload_17=Cell::new(U);
store(&v_reportId_15,arg(args,0));
store(&v_command_16,arg(args,1));
let v_v_18=arg(args,2);store(&v_payload_17,if v_v_18.undef(){c.list(&[])}else{v_v_18});
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"frame")?,U,&[v_reportId_15.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_READ")?,v_command_16.get(),v_payload_17.get()])?);
}
Ok(U)
}
// huaweiWriteRequest @ 71
fn v_huaweiWriteRequest_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_20=Cell::new(U);
let v_command_21=Cell::new(U);
let v_payload_22=Cell::new(U);
store(&v_reportId_20,arg(args,0));
store(&v_command_21,arg(args,1));
store(&v_payload_22,arg(args,2));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"frame")?,U,&[v_reportId_20.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_WRITE")?,v_command_21.get(),v_payload_22.get()])?);
}
Ok(U)
}
// huaweiIsReplyTo @ 74
fn v_huaweiIsReplyTo_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_24=Cell::new(U);
let v_reply_25=Cell::new(U);
store(&v_request_24,arg(args,0));
store(&v_reply_25,arg(args,1));
{

return Ok({let left={let left={let left=B(c.cmp(c.get(v_reply_25.get(),S("length"))?,D(8.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_25.get(),D(0.0))?,c.get(v_request_24.get(),D(0.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_25.get(),D(1.0))?,c.get(v_request_24.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_25.get(),D(2.0))?,c.get(v_request_24.get(),D(2.0))?))}else{left}});
}
Ok(U)
}
// huaweiCheckRead @ 77
fn v_huaweiCheckRead_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_27=Cell::new(U);
store(&v_reply_27,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_reply_27.get(),D(1.0))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_READ")?))){return Err(c.new_(c.global("Error"),&[S("Not a HUAWEI read reply.")])?);}
if c.truth({let left={let left={let left=B(c.eq(c.get(v_reply_27.get(),D(3.0))?,D(3.0)));if c.truth(left){B(c.eq(c.get(v_reply_27.get(),D(4.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_27.get(),D(5.0))?,D(236.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_27.get(),D(6.0))?,D(250.0)))}else{left}}){{

return Err(c.new_(c.load("m_huawei_index",super::m_huawei_index::init,"HuaweiProtocolError")?,&[c.get(v_reply_27.get(),D(2.0))?,c.get(v_reply_27.get(),D(7.0))?])?);
}}
return Ok(v_reply_27.get());
}
Ok(U)
}
// huaweiCheckWrite @ 85
fn v_huaweiCheckWrite_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_29=Cell::new(U);
store(&v_reply_29,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_reply_29.get(),D(1.0))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_WRITE")?))){return Err(c.new_(c.global("Error"),&[S("Not a HUAWEI write reply.")])?);}
if c.truth({let left=B(!c.eq(c.get(v_reply_29.get(),D(5.0))?,D(236.0)));if !c.truth(left){B(!c.eq(c.get(v_reply_29.get(),D(6.0))?,D(172.0)))}else{left}}){return Err(c.new_(c.load("m_huawei_index",super::m_huawei_index::init,"HuaweiProtocolError")?,&[c.get(v_reply_29.get(),D(2.0))?,c.get(v_reply_29.get(),D(7.0))?])?);}
}
Ok(U)
}
// huaweiDeviceInfoRequest @ 98
fn v_huaweiDeviceInfoRequest_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_31=Cell::new(U);
store(&v_reportId_31,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiReadRequest")?,U,&[v_reportId_31.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("DEVICE_INFO"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEVICE_INFO_KEY")?])?);
}
Ok(U)
}
// callback @ 103
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_digit_36=Cell::new(U);
let v_index_37=Cell::new(U);
store(&v_digit_36,arg(args,0));
store(&v_index_37,arg(args,1));
Ok({if c.truth({let left=B(c.eq(v_index_37.get(),D(0.0)));if c.truth(left){B(c.cmp(v_digit_36.get(),D(128.0))>=0.0)}else{left}}){D(8.0)}else{v_digit_36.get()}})
}
// version @ 102
fn v_version_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_33=Cell::new(U);
let v_offset_34=Cell::new(U);
store(&v_reply_33,arg(args,0));
store(&v_offset_34,arg(args,1));
{

return Ok(c.method(c.method(c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.method(v_reply_33.get(),S("subarray"),&[v_offset_34.get(),c.add(v_offset_34.get(),D(4.0))])?)?);v_v_38}),S("map"),&[c.func(v_callback_35,false,Some(this),&[])])?,S("join"),&[S(".")])?);
}
Ok(U)
}
// callback @ 115
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_43=Cell::new(U);
store(&v_raw_43,arg(args,0));
Ok(D(c.num(v_raw_43.get())*c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?)))
}
// huaweiDecodeDeviceInfo @ 105
fn v_huaweiDecodeDeviceInfo_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_40=Cell::new(U);
let v_connectionType_41=Cell::new(U);
store(&v_reply_40,arg(args,0));
store(&v_connectionType_41,arg(args,1));
{

let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckRead")?,U,&[v_reply_40.get()])?;
if c.truth({let left=B(!c.eq(c.get(v_reply_40.get(),D(2.0))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("DEVICE_INFO"))?));if !c.truth(left){B(c.cmp(c.get(v_reply_40.get(),S("length"))?,{if c.truth(B(c.eq(v_connectionType_41.get(),D(1.0)))){D(29.0)}else{D(20.0)}})<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Truncated HUAWEI device info reply.")])?);
}}
return Ok(c.obj(&[(S("productId"),D((c.int(c.get(v_reply_40.get(),D(9.0))?)|c.int(D((c.int(c.get(v_reply_40.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("firmware"),{if c.truth(B(c.eq(v_connectionType_41.get(),D(1.0)))){c.list(&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"version")?,U,&[v_reply_40.get(),D(21.0)])?,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"version")?,U,&[v_reply_40.get(),D(25.0)])?])}else{c.list(&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"version")?,U,&[v_reply_40.get(),D(5.0)])?])}}),
(S("pollingRateHz"),{let left=c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_POLLING_RATES")?,c.get(v_reply_40.get(),D(12.0))?)?;if left.nil(){Null}else{left}}),
(S("activeDpiStage"),c.get(v_reply_40.get(),D(14.0))?),
(S("dpiStages"),c.method(c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.method(v_reply_40.get(),S("subarray"),&[D(15.0),c.add(D(15.0),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)])?)?);v_v_44}),S("map"),&[c.func(v_callback_42,false,Some(this),&[])])?)]));
}
Ok(U)
}
// dpiByte @ 118
fn v_dpiByte_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_46=Cell::new(U);
store(&v_dpi_46,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_46.get()])?));if !c.truth(left){B(c.cmp(v_dpi_46.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_46.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_46.get())%c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("HUAWEI DPI must be a multiple of "),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?,S(" from "),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MIN")?,S(" to "),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MAX")?,S(", got "),v_dpi_46.get(),S(".")])])?);
}}
return Ok(D(c.num(v_dpi_46.get())/c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?)));
}
Ok(U)
}
// huaweiWriteDpiRequest @ 124
fn v_huaweiWriteDpiRequest_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_48=Cell::new(U);
let v_activeStage_49=Cell::new(U);
let v_stages_50=Cell::new(U);
store(&v_reportId_48,arg(args,0));
store(&v_activeStage_49,arg(args,1));
store(&v_stages_50,arg(args,2));
{

if c.truth(B(!c.eq(c.get(v_stages_50.get(),S("length"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("HUAWEI mice take exactly "),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);}
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_48.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("DPI"))?,c.list(&{let mut v_v_51=Vec::new();v_v_51.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[v_activeStage_49.get(),S("DPI stage"),D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?);v_v_51.push(D(1.0));v_v_51.extend(c.items(c.method(v_stages_50.get(),S("map"),&[c.load("m_huawei_index",super::m_huawei_index::init,"dpiByte")?])?)?);v_v_51})])?);
}
Ok(U)
}
// huaweiSelectDpiStageRequest @ 130
fn v_huaweiSelectDpiStageRequest_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_53=Cell::new(U);
let v_activeStage_54=Cell::new(U);
store(&v_reportId_53,arg(args,0));
store(&v_activeStage_54,arg(args,1));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_53.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("DPI"))?,c.list(&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[v_activeStage_54.get(),S("DPI stage"),D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?,D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// huaweiWritePollingRequest @ 133
fn v_huaweiWritePollingRequest_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_56=Cell::new(U);
let v_rateHz_57=Cell::new(U);
store(&v_reportId_56,arg(args,0));
store(&v_rateHz_57,arg(args,1));
{
let v_index_58=Cell::new(U);
store(&v_index_58,c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_POLLING_RATES")?,S("indexOf"),&[v_rateHz_57.get()])?);
if c.truth(B(c.cmp(v_index_58.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("HUAWEI mice do not support "),v_rateHz_57.get(),S(" Hz.")])])?);}
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_56.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("POLLING_RATE"))?,c.list(&[v_index_58.get()])])?);
}
Ok(U)
}
// huaweiBatteryRequest @ 140
fn v_huaweiBatteryRequest_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_60=Cell::new(U);
store(&v_reportId_60,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiReadRequest")?,U,&[v_reportId_60.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BATTERY"))?])?);
}
Ok(U)
}
// huaweiDecodeBattery @ 143
fn v_huaweiDecodeBattery_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_62=Cell::new(U);
store(&v_reply_62,arg(args,0));
{
let v_percent_63=Cell::new(U);
let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckRead")?,U,&[v_reply_62.get()])?;
if c.truth(B(!c.eq(c.get(v_reply_62.get(),D(2.0))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BATTERY"))?))){return Err(c.new_(c.global("Error"),&[S("Not a HUAWEI battery reply.")])?);}
store(&v_percent_63,c.get(v_reply_62.get(),D(11.0))?);
return Ok({if c.truth(B(c.cmp(v_percent_63.get(),D(100.0))<=0.0)){v_percent_63.get()}else{Null}});
}
Ok(U)
}
// huaweiLightingRequest @ 165
fn v_huaweiLightingRequest_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_65=Cell::new(U);
store(&v_reportId_65,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiReadRequest")?,U,&[v_reportId_65.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("LIGHTING"))?])?);
}
Ok(U)
}
// callback @ 172
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_67=caps[0];
let v_offset_70=Cell::new(U);
store(&v_offset_70,arg(args,0));
Ok(c.list(&[c.get(c.val(v_reply_67),v_offset_70.get())?,c.get(c.val(v_reply_67),c.add(v_offset_70.get(),D(1.0)))?,c.get(c.val(v_reply_67),c.add(v_offset_70.get(),D(2.0)))?]))
}
// huaweiDecodeLighting @ 168
fn v_huaweiDecodeLighting_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_67=c.slot(U);
c.assign(v_reply_67,arg(args,0));
{
let v_rgb_68=Cell::new(U);
let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckRead")?,U,&[c.val(v_reply_67)])?;
if c.truth({let left=B(!c.eq(c.get(c.val(v_reply_67),D(2.0))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("LIGHTING"))?));if !c.truth(left){B(c.cmp(c.get(c.val(v_reply_67),S("length"))?,D(20.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Truncated HUAWEI lighting reply.")])?);}
store(&v_rgb_68,c.func(v_callback_69,false,Some(this),&[v_reply_67]));
return Ok(c.obj(&[(S("effect"),c.get(c.val(v_reply_67),D(5.0))?),
(S("brightness"),c.get(c.val(v_reply_67),D(6.0))?),
(S("speed"),c.get(c.val(v_reply_67),D(7.0))?),
(S("color1"),c.call(v_rgb_68.get(),U,&[D(9.0)])?),
(S("color2"),c.call(v_rgb_68.get(),U,&[D(12.0)])?),
(S("color3"),c.call(v_rgb_68.get(),U,&[D(15.0)])?),
(S("flags"),c.get(c.val(v_reply_67),D(18.0))?),
(S("singleColor"),B(c.eq(c.get(c.val(v_reply_67),D(19.0))?,D(1.0))))]));
}
Ok(U)
}
// huaweiOutlineEnabled @ 184
fn v_huaweiOutlineEnabled_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flags_72=Cell::new(U);
let v_connectionType_73=Cell::new(U);
store(&v_flags_72,arg(args,0));
store(&v_connectionType_73,arg(args,1));
{

return Ok(B(!c.eq(D((c.int(v_flags_72.get())&c.int({if c.truth(B(c.eq(v_connectionType_73.get(),D(0.0)))){D(32.0)}else{D(2.0)}}))as f64),D(0.0))));
}
Ok(U)
}
// callback @ 188
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_80=caps[0];
let v_channel_82=Cell::new(U);
store(&v_channel_82,arg(args,0));
Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[v_channel_82.get(),c.val(v_name_80)])?)
}
// callback @ 188
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_79=Cell::new(U);
let v_name_80=c.slot(U);
store(&v_color_79,arg(args,0));
c.assign(v_name_80,arg(args,1));
Ok(c.method(v_color_79.get(),S("map"),&[c.func(v_callback_81,false,Some(this),&[v_name_80])])?)
}
// huaweiWriteLightingRequest @ 187
fn v_huaweiWriteLightingRequest_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_75=Cell::new(U);
let v_lighting_76=Cell::new(U);
store(&v_reportId_75,arg(args,0));
store(&v_lighting_76,arg(args,1));
{
let v_rgb_77=Cell::new(U);
store(&v_rgb_77,c.func(v_callback_78,false,Some(this),&[]));
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_75.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("LIGHTING_WRITE"))?,c.list(&{let mut v_v_83=Vec::new();v_v_83.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[c.get(v_lighting_76.get(),S("effect"))?,S("Lighting effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?])?);v_v_83.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[c.get(v_lighting_76.get(),S("brightness"))?,S("Brightness"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BRIGHTNESS_MAX")?])?);v_v_83.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[c.get(v_lighting_76.get(),S("speed"))?,S("Lighting speed"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_SPEED_MAX")?])?);v_v_83.push(D(0.0));v_v_83.extend(c.items(c.call(v_rgb_77.get(),U,&[c.get(v_lighting_76.get(),S("color1"))?,S("Colour 1")])?)?);v_v_83.extend(c.items(c.call(v_rgb_77.get(),U,&[c.get(v_lighting_76.get(),S("color2"))?,S("Colour 2")])?)?);v_v_83.extend(c.items(c.call(v_rgb_77.get(),U,&[c.get(v_lighting_76.get(),S("color3"))?,S("Colour 3")])?)?);v_v_83.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[c.get(v_lighting_76.get(),S("flags"))?,S("Lighting flags")])?);v_v_83.push({if c.truth(c.get(v_lighting_76.get(),S("singleColor"))?){D(1.0)}else{D(0.0)}});v_v_83})])?);
}
Ok(U)
}
// callback @ 202
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_87=Cell::new(U);
store(&v_channel_87,arg(args,0));
Ok(c.method(c.method(v_channel_87.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// huaweiRgbToHex @ 201
fn v_huaweiRgbToHex_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_85=Cell::new(U);
store(&v_color_85,arg(args,0));
{

return Ok(c.concat(&[S("#"),c.method(c.method(v_color_85.get(),S("map"),&[c.func(v_callback_86,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// huaweiHexToRgb @ 204
fn v_huaweiHexToRgb_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hex_89=Cell::new(U);
store(&v_hex_89,arg(args,0));
{
let v_match_90=Cell::new(U);
let v_value_91=Cell::new(U);
store(&v_match_90,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_hex_89.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_90.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Not a #rrggbb colour: "),v_hex_89.get(),S("")])])?);}
store(&v_value_91,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_90.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_91.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_91.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_91.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// huaweiButtonsRequest @ 239
fn v_huaweiButtonsRequest_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_93=Cell::new(U);
store(&v_reportId_93,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiReadRequest")?,U,&[v_reportId_93.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTONS"))?])?);
}
Ok(U)
}
// huaweiButtonParametersRequest @ 242
fn v_huaweiButtonParametersRequest_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_95=Cell::new(U);
store(&v_reportId_95,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiReadRequest")?,U,&[v_reportId_95.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTON_PARAMETERS"))?])?);
}
Ok(U)
}
// callback @ 254
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_97=caps[0];
let v_parameters_98=caps[1];
let v___100=Cell::new(U);
let v_index_101=Cell::new(U);
store(&v___100,arg(args,0));
store(&v_index_101,arg(args,1));
{
let v_at_102=Cell::new(U);
store(&v_at_102,c.add(D(5.0),D(c.num(v_index_101.get())*c.num(D(3.0)))));
return Ok(c.obj(&[(S("action"),c.get(c.val(v_buttons_97),c.add(D(5.0),v_index_101.get()))?),
(S("key"),c.get(c.val(v_buttons_97),c.add(D(12.0),v_index_101.get()))?),
(S("parameters"),{if c.truth({let left=c.val(v_parameters_98);if c.truth(left){B(c.cmp(c.get(c.val(v_parameters_98),S("length"))?,c.add(v_at_102.get(),D(3.0)))>=0.0)}else{left}}){c.list(&[c.get(c.val(v_parameters_98),v_at_102.get())?,c.get(c.val(v_parameters_98),c.add(v_at_102.get(),D(1.0)))?,c.get(c.val(v_parameters_98),c.add(v_at_102.get(),D(2.0)))?])}else{Null}})]));
}
Ok(U)
}
// huaweiDecodeButtons @ 245
fn v_huaweiDecodeButtons_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_97=c.slot(U);
let v_parameters_98=c.slot(U);
c.assign(v_buttons_97,arg(args,0));
c.assign(v_parameters_98,arg(args,1));
{

let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckRead")?,U,&[c.val(v_buttons_97)])?;
if c.truth({let left=B(!c.eq(c.get(c.val(v_buttons_97),D(2.0))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTONS"))?));if !c.truth(left){B(c.cmp(c.get(c.val(v_buttons_97),S("length"))?,D(19.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Truncated HUAWEI button reply.")])?);}
if c.truth(c.val(v_parameters_98)){{

let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckRead")?,U,&[c.val(v_parameters_98)])?;
if c.truth(B(!c.eq(c.get(c.val(v_parameters_98),D(2.0))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTON_PARAMETERS"))?))){return Err(c.new_(c.global("Error"),&[S("Not a HUAWEI button parameter reply.")])?);}
}}
return Ok(c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("map"),&[c.func(v_callback_99,false,Some(this),&[v_buttons_97,v_parameters_98])])?);
}
Ok(U)
}
// callback @ 273
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_107=caps[0];
let v_value_111=Cell::new(U);
let v_v_112=arg(args,0);store(&v_value_111,c.get(v_v_112,D(1.0))?);
Ok(B(c.eq(v_value_111.get(),c.val(v_code_107))))
}
// huaweiAssignmentFunction @ 263
fn v_huaweiAssignmentFunction_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_104=Cell::new(U);
let v_assignment_105=Cell::new(U);
store(&v_button_104,arg(args,0));
store(&v_assignment_105,arg(args,1));
{

'v_switch_106:{let disc=c.get(v_assignment_105.get(),S("action"))?;let start=if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DEFAULT"))?){0}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DPI_UP"))?){1}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DPI_DOWN"))?){2}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("MOUSE"))?){3}else {4};if start<=0 {return Ok(c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEFAULT_FUNCTIONS")?,v_button_104.get())?);}
if start<=1 {return Ok(S("DPI up"));}
if start<=2 {return Ok(S("DPI down"));}
if start<=3 {{
let v_code_107=c.slot(U);
c.assign(v_code_107,'v_opt_108: {c.get({let optional=c.get(v_assignment_105.get(),S("parameters"))?;if optional.nil(){break 'v_opt_108 U;}optional},D(1.0))?});
return Ok({let left='v_opt_109: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MOUSE_FUNCTIONS")?])?,S("find"),&[c.func(v_callback_110,false,Some(this),&[v_code_107])])?;if optional.nil(){break 'v_opt_109 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}}
if start<=4 {return Ok(Null);}}
}
Ok(U)
}
// huaweiAssignmentLabel @ 279
fn v_huaweiAssignmentLabel_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_114=Cell::new(U);
let v_assignment_115=Cell::new(U);
store(&v_button_114,arg(args,0));
store(&v_assignment_115,arg(args,1));
{
let v_fn_116=Cell::new(U);
store(&v_fn_116,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiAssignmentFunction")?,U,&[v_button_114.get(),v_assignment_115.get()])?);
if c.truth(v_fn_116.get()){return Ok(v_fn_116.get());}
if c.truth({let left=B(c.cmp(c.get(v_assignment_115.get(),S("action"))?,D(1.0))>=0.0);if c.truth(left){B(c.cmp(c.get(v_assignment_115.get(),S("action"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MACRO_SLOT_MAX")?)<=0.0)}else{left}}){return Ok(c.concat(&[S("Macro "),c.get(v_assignment_115.get(),S("action"))?,S("")]));}
return Ok(c.concat(&[S("Unknown (0x"),c.method(c.method(c.get(v_assignment_115.get(),S("action"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(")")]));
}
Ok(U)
}
// buttonNumber @ 287
fn v_buttonNumber_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_118=Cell::new(U);
store(&v_button_118,arg(args,0));
{
let v_index_119=Cell::new(U);
store(&v_index_119,c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("indexOf"),&[v_button_118.get()])?);
if c.truth(B(c.cmp(v_index_119.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown HUAWEI button: "),v_button_118.get(),S("")])])?);}
return Ok(c.add(v_index_119.get(),D(1.0)));
}
Ok(U)
}
// huaweiResetButtonRequest @ 293
fn v_huaweiResetButtonRequest_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_121=Cell::new(U);
let v_button_122=Cell::new(U);
store(&v_reportId_121,arg(args,0));
store(&v_button_122,arg(args,1));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_121.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTON_WRITE"))?,c.list(&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"buttonNumber")?,U,&[v_button_122.get()])?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DEFAULT"))?,D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// huaweiWriteButtonRequest @ 297
fn v_huaweiWriteButtonRequest_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_124=Cell::new(U);
let v_button_125=Cell::new(U);
let v_fn_126=Cell::new(U);
store(&v_reportId_124,arg(args,0));
store(&v_button_125,arg(args,1));
store(&v_fn_126,arg(args,2));
{
let v_code_127=Cell::new(U);
let v_action_128=Cell::new(U);
store(&v_code_127,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MOUSE_FUNCTIONS")?,v_fn_126.get())?);
if c.truth(B(c.eq(v_code_127.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unknown HUAWEI mouse function: "),v_fn_126.get(),S("")])])?);}
if c.truth(B(c.eq(c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEFAULT_FUNCTIONS")?,v_button_125.get())?,v_fn_126.get()))){return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiResetButtonRequest")?,U,&[v_reportId_124.get(),v_button_125.get()])?);}
store(&v_action_128,{if c.truth(B(c.eq(v_fn_126.get(),S("DPI up")))){c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DPI_UP"))?}else{{if c.truth(B(c.eq(v_fn_126.get(),S("DPI down")))){c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("DPI_DOWN"))?}else{c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("MOUSE"))?}}}});
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_124.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("BUTTON_WRITE"))?,c.list(&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"buttonNumber")?,U,&[v_button_125.get()])?,v_action_128.get(),D(0.0),D(0.0),D(0.0),v_code_127.get(),D(0.0)])])?);
}
Ok(U)
}
// huaweiStoreRequest @ 307
fn v_huaweiStoreRequest_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_130=Cell::new(U);
let v_productId_131=Cell::new(U);
let v_groups_132=Cell::new(U);
store(&v_reportId_130,arg(args,0));
store(&v_productId_131,arg(args,1));
store(&v_groups_132,arg(args,2));
{

let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[v_productId_131.get(),S("Product ID"),D(65535.0)])?;
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_130.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("STORE"))?,c.list(&[D((c.int(v_productId_131.get())&c.int(D(255.0)))as f64),D((c.int(v_productId_131.get())>>(c.int(D(8.0))&31))as f64),{if c.truth(c.get(v_groups_132.get(),S("settings"))?){D(1.0)}else{D(0.0)}},{if c.truth(c.get(v_groups_132.get(),S("lighting"))?){D(1.0)}else{D(0.0)}},{if c.truth(c.get(v_groups_132.get(),S("buttons"))?){D(1.0)}else{D(0.0)}},D(0.0),D(0.0)])])?);
}
Ok(U)
}
// huaweiFactoryResetRequest @ 330
fn v_huaweiFactoryResetRequest_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_134=Cell::new(U);
store(&v_reportId_134,arg(args,0));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_134.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("FACTORY_RESET"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_RESET_KEY")?])?);
}
Ok(U)
}
// huaweiResetPartRequest @ 333
fn v_huaweiResetPartRequest_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_136=Cell::new(U);
let v_part_137=Cell::new(U);
store(&v_reportId_136,arg(args,0));
store(&v_part_137,arg(args,1));
{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteRequest")?,U,&[v_reportId_136.get(),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_COMMANDS")?,S("RESET_PART"))?,c.list(&{let mut v_v_138=Vec::new();v_v_138.push(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"byte")?,U,&[v_part_137.get(),S("Reset part"),D(3.0)])?);v_v_138.extend(c.items(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_RESET_KEY")?)?);v_v_138})])?);
}
Ok(U)
}
// HuaweiProtocolError_constructor @ 49
fn v_HuaweiProtocolError_constructor_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_140=Cell::new(U);
let v_code_141=Cell::new(U);
store(&v_command_140,arg(args,0));
store(&v_code_141,arg(args,1));
{

let _=c.base(c.load("m_huawei_index",super::m_huawei_index::init,"HuaweiProtocolError")?,this,&[c.concat(&[S("HUAWEI mouse rejected command 0x"),c.method(c.method(v_command_140.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(": "),{let left=c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_ERRORS")?,v_code_141.get())?;if left.nil(){c.concat(&[S("error "),v_code_141.get(),S("")])}else{left}},S("")])])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("HuaweiProtocolError"))?};
let _={let obj=this;let key=S("code");c.set(obj,key,v_code_141.get())?};
}
Ok(U)
}
// HuaweiProtocolError_fields @ 0
fn v_HuaweiProtocolError_fields_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("code");c.set(obj,key,U)?};
}
Ok(U)
}
