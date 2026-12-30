// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_index","claimSecondarySoftwareId",c.func(v_claimSecondarySoftwareId_1,false,None,&[]));
c.define("m_logitech_index","secondarySoftwareIdClaimed",c.func(v_secondarySoftwareIdClaimed_2,false,None,&[]));
c.define("m_logitech_index","withSoftwareId",c.func(v_withSoftwareId_3,false,None,&[]));
c.define("m_logitech_index","isDirectConnectProduct",c.func(v_isDirectConnectProduct_5,false,None,&[]));
c.define("m_logitech_index","isBoltReceiverProduct",c.func(v_isBoltReceiverProduct_7,false,None,&[]));
c.define("m_logitech_index","isDirectConnection",c.func(v_isDirectConnection_9,false,None,&[]));
c.define("m_logitech_index","hidppDeviceIndexCandidates",c.func(v_hidppDeviceIndexCandidates_11,false,None,&[]));
c.define("m_logitech_index","hidppErrorMessage",c.func(v_hidppErrorMessage_13,false,None,&[]));
c.define("m_logitech_index","hidpp10ErrorMessage",c.func(v_hidpp10ErrorMessage_16,false,None,&[]));
c.define("m_logitech_index","hidppErrorForRequest",c.func(v_hidppErrorForRequest_19,false,None,&[]));
c.define("m_logitech_index","decodeReportRateBitmap",c.func(v_decodeReportRateBitmap_23,false,None,&[]));
c.define("m_logitech_index","decodeUnifiedBatteryState",c.func(v_decodeUnifiedBatteryState_31,false,None,&[]));
c.define("m_logitech_index","decodeBatteryLevelState",c.func(v_decodeBatteryLevelState_34,false,None,&[]));
c.define("m_logitech_index","SOFTWARE_ID",D(5.0));
c.define("m_logitech_index","SECONDARY_SOFTWARE_ID",D(15.0));
c.define("m_logitech_index","softwareId",c.load("m_logitech_index",super::m_logitech_index::init,"SOFTWARE_ID")?);
c.define("m_logitech_index","HIDPP_USAGE_PAGE",D(65280.0));
c.define("m_logitech_index","HIDPP_BLUETOOTH_USAGE_PAGE",D(65347.0));
c.define("m_logitech_index","DEVICE_INDEX_RECEIVER",D(1.0));
c.define("m_logitech_index","DEVICE_INDEX_DIRECT",D(255.0));
c.define("m_logitech_index","BOLT_PAIRING_SLOTS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0)]));
c.define("m_logitech_index","LOGITECH_DIRECT_PRODUCT_IDS",c.literal("[49284,49289,49298,49277,49278,49279,49280,49303,49970,49281,49282,49283,49285,49286,49287,49288,49291,49292,49293,49294,49295,49296,49297,49302,49300,49307,49312,49306,49301,49304,49305]")?);
c.define("m_logitech_index","LOGITECH_BOLT_PRODUCT_IDS",c.list(&[D(50504.0)]));
c.define("m_logitech_index","LOGITECH_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[49284,{\"name\":\"G203 PRODIGY\",\"wireless\":false,\"status\":\"supported\"}],[49289,{\"name\":\"G102 LIGHTSYNC\",\"wireless\":false,\"status\":\"supported\"}],[49298,{\"name\":\"G203 LIGHTSYNC\",\"wireless\":false,\"status\":\"supported\"}],[49277,{\"name\":\"G502 (all variants)\",\"wireless\":false,\"status\":\"supported\"}],[49278,{\"name\":\"G402 Hyperion Fury\",\"wireless\":false,\"status\":\"supported\"}],[49279,{\"name\":\"G302 Daedalus Prime\",\"wireless\":false,\"status\":\"supported\"}],[49280,{\"name\":\"G303 Daedalus Apex\",\"wireless\":false,\"status\":\"supported\"}],[49303,{\"name\":\"G303 Shroud Edition\",\"wireless\":false,\"status\":\"supported\"}],[49970,{\"name\":\"G502 Proteus Spectrum\",\"wireless\":false,\"status\":\"supported\"}],[49281,{\"name\":\"G900 Chaos Spectrum\",\"wireless\":false,\"status\":\"supported\"}],[49282,{\"name\":\"G403 Wireless\",\"wireless\":false,\"status\":\"supported\"}],[49283,{\"name\":\"G403\",\"wireless\":false,\"status\":\"supported\"}],[49285,{\"name\":\"G Pro (2017)\",\"wireless\":false,\"status\":\"supported\"}],[49286,{\"name\":\"G903 Lightspeed\",\"wireless\":false,\"status\":\"supported\"}],[49287,{\"name\":\"G703 (wired)\",\"wireless\":false,\"status\":\"supported\"}],[49288,{\"name\":\"G Pro Wireless\",\"wireless\":false,\"status\":\"supported\"}],[49291,{\"name\":\"G502 HERO\",\"wireless\":false,\"status\":\"supported\"}],[49292,{\"name\":\"G Pro Hero\",\"wireless\":false,\"status\":\"supported\"}],[49293,{\"name\":\"G502 Lightspeed\",\"wireless\":false,\"status\":\"supported\"}],[49294,{\"name\":\"MX518 (Legendary)\",\"wireless\":false,\"status\":\"supported\"}],[49295,{\"name\":\"G403 HERO\",\"wireless\":false,\"status\":\"supported\"}],[49296,{\"name\":\"G703 HERO\",\"wireless\":false,\"status\":\"supported\"}],[49297,{\"name\":\"G903 HERO\",\"wireless\":false,\"status\":\"supported\"}],[49302,{\"name\":\"G705\",\"wireless\":false,\"status\":\"supported\"}],[49300,{\"name\":\"G Pro X Superlight\",\"wireless\":false,\"status\":\"supported\"}],[49307,{\"name\":\"PRO X SUPERLIGHT 2\",\"wireless\":false,\"status\":\"supported\"}],[49312,{\"name\":\"PRO X SUPERLIGHT 2 DEX\",\"wireless\":false,\"status\":\"supported\"}],[49306,{\"name\":\"G PRO 2 LIGHTSPEED\",\"wireless\":false,\"status\":\"supported\"}],[49301,{\"name\":\"G502 X PLUS\",\"wireless\":false,\"status\":\"supported\"}],[49304,{\"name\":\"G502 X LIGHTSPEED\",\"wireless\":false,\"status\":\"supported\"}],[49305,{\"name\":\"G502 X\",\"wireless\":false,\"status\":\"supported\"}]]")?])?);
c.define("m_logitech_index","DIRECT_PRODUCT_ID_SET",c.new_(c.global("Set"),&[c.load("m_logitech_index",super::m_logitech_index::init,"LOGITECH_DIRECT_PRODUCT_IDS")?])?);
c.define("m_logitech_index","BOLT_PRODUCT_ID_SET",c.new_(c.global("Set"),&[c.load("m_logitech_index",super::m_logitech_index::init,"LOGITECH_BOLT_PRODUCT_IDS")?])?);
c.define("m_logitech_index","HIDPP20_ERRORS",c.obj(&[(S("1"),S("unknown request")),
(S("2"),S("invalid argument")),
(S("3"),S("value out of range")),
(S("4"),S("hardware error")),
(S("5"),S("Logitech internal error")),
(S("6"),S("invalid feature index")),
(S("7"),S("invalid function")),
(S("8"),S("device busy")),
(S("9"),S("unsupported"))]));
c.define("m_logitech_index","HIDPP10_ERRORS",c.literal("{\"1\":\"invalid command\",\"2\":\"invalid address\",\"3\":\"invalid value\",\"4\":\"connection request failed\",\"5\":\"too many devices\",\"6\":\"already exists\",\"7\":\"device busy\",\"8\":\"unknown device\",\"9\":\"resource error\",\"10\":\"request unavailable\",\"11\":\"unsupported parameter value\",\"12\":\"wrong PIN code\"}")?);
c.define("m_logitech_index","OnboardOnlyError",{let class=c.class("OnboardOnlyError",c.global("Error"),c.func(v_OnboardOnlyError_fields_39,false,None,&[]),c.func(v_OnboardOnlyError_constructor_37,false,None,&[]),&[]);class});
Ok(U)
}
// claimSecondarySoftwareId @ 14
fn v_claimSecondarySoftwareId_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={c.define("m_logitech_index","softwareId",c.load("m_logitech_index",super::m_logitech_index::init,"SECONDARY_SOFTWARE_ID")?)};
}
Ok(U)
}
// secondarySoftwareIdClaimed @ 17
fn v_secondarySoftwareIdClaimed_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.load("m_logitech_index",super::m_logitech_index::init,"softwareId")?,c.load("m_logitech_index",super::m_logitech_index::init,"SECONDARY_SOFTWARE_ID")?)));
}
Ok(U)
}
// withSoftwareId @ 21
fn v_withSoftwareId_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_functionId_4=Cell::new(U);
store(&v_functionId_4,arg(args,0));
{

return Ok(D((c.int(D((c.int(v_functionId_4.get())&c.int(D(240.0)))as f64))|c.int(c.load("m_logitech_index",super::m_logitech_index::init,"softwareId")?))as f64));
}
Ok(U)
}
// isDirectConnectProduct @ 194
fn v_isDirectConnectProduct_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_6=Cell::new(U);
store(&v_productId_6,arg(args,0));
{

return Ok(c.method(c.load("m_logitech_index",super::m_logitech_index::init,"DIRECT_PRODUCT_ID_SET")?,S("has"),&[v_productId_6.get()])?);
}
Ok(U)
}
// isBoltReceiverProduct @ 197
fn v_isBoltReceiverProduct_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_8=Cell::new(U);
store(&v_productId_8,arg(args,0));
{

return Ok(c.method(c.load("m_logitech_index",super::m_logitech_index::init,"BOLT_PRODUCT_ID_SET")?,S("has"),&[v_productId_8.get()])?);
}
Ok(U)
}
// isDirectConnection @ 204
fn v_isDirectConnection_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolvedDeviceIndex_10=Cell::new(U);
store(&v_resolvedDeviceIndex_10,arg(args,0));
{

return Ok(B(c.eq(v_resolvedDeviceIndex_10.get(),c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?)));
}
Ok(U)
}
// hidppDeviceIndexCandidates @ 216
fn v_hidppDeviceIndexCandidates_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_isKnownReceiver_12=Cell::new(U);
store(&v_isKnownReceiver_12,arg(args,0));
{

return Ok({if c.truth(v_isKnownReceiver_12.get()){c.list(&[c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_RECEIVER")?,D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?])}else{c.list(&[c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_DIRECT")?,c.load("m_logitech_index",super::m_logitech_index::init,"DEVICE_INDEX_RECEIVER")?])}});
}
Ok(U)
}
// hidppErrorMessage @ 248
fn v_hidppErrorMessage_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_14=Cell::new(U);
store(&v_code_14,arg(args,0));
{
let v_reason_15=Cell::new(U);
store(&v_reason_15,c.get(c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP20_ERRORS")?,v_code_14.get())?);
return Ok({if c.truth(v_reason_15.get()){c.concat(&[S("The mouse rejected that setting ("),v_reason_15.get(),S(").")])}else{c.concat(&[S("The mouse rejected that setting (HID++ 2.0 error 0x"),c.method(c.method(v_code_14.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(").")])}});
}
Ok(U)
}
// hidpp10ErrorMessage @ 254
fn v_hidpp10ErrorMessage_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_17=Cell::new(U);
store(&v_code_17,arg(args,0));
{
let v_reason_18=Cell::new(U);
store(&v_reason_18,c.get(c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP10_ERRORS")?,v_code_17.get())?);
return Ok({if c.truth(v_reason_18.get()){c.concat(&[S("The mouse rejected that setting (HID++ 1.0: "),v_reason_18.get(),S(").")])}else{c.concat(&[S("The mouse rejected that setting (HID++ 1.0 error 0x"),c.method(c.method(v_code_17.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(").")])}});
}
Ok(U)
}
// hidppErrorForRequest @ 266
fn v_hidppErrorForRequest_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_20=Cell::new(U);
let v_requestFirstByte_21=Cell::new(U);
let v_requestSecondByte_22=Cell::new(U);
store(&v_report_20,arg(args,0));
store(&v_requestFirstByte_21,arg(args,1));
store(&v_requestSecondByte_22,arg(args,2));
{

if c.truth({let left=B(!c.eq(c.get(v_report_20.get(),D(2.0))?,v_requestFirstByte_21.get()));if !c.truth(left){B(!c.eq(c.get(v_report_20.get(),D(3.0))?,c.call(c.load("m_logitech_index",super::m_logitech_index::init,"withSoftwareId")?,U,&[v_requestSecondByte_22.get()])?))}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_report_20.get(),D(1.0))?,D(143.0)))){return Ok(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidpp10ErrorMessage")?,U,&[{let left=c.get(v_report_20.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?);}
if c.truth(B(c.eq(c.get(v_report_20.get(),D(1.0))?,D(255.0)))){return Ok(c.call(c.load("m_logitech_index",super::m_logitech_index::init,"hidppErrorMessage")?,U,&[{let left=c.get(v_report_20.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}])?);}
return Ok(Null);
}
Ok(U)
}
// callback @ 286
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_29=Cell::new(U);
let v_right_30=Cell::new(U);
store(&v_left_29,arg(args,0));
store(&v_right_30,arg(args,1));
Ok(D(c.num(v_left_29.get())-c.num(v_right_30.get())))
}
// decodeReportRateBitmap @ 280
fn v_decodeReportRateBitmap_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bitflags_24=Cell::new(U);
store(&v_bitflags_24,arg(args,0));
{
let v_rates_25=Cell::new(U);
store(&v_rates_25,c.list(&[]));
{let v_bit_27=Cell::new(U);store(&v_bit_27,D(0.0));'v_loop_26: while c.truth(B(c.cmp(v_bit_27.get(),D(8.0))<0.0)){c.step()?;'v_loop_26_next: {{

if c.truth(B(!c.eq(D((c.int(v_bitflags_24.get())&c.int(D((c.int(D(1.0))<<(c.int(v_bit_27.get())&31))as f64)))as f64),D(0.0)))){let _=c.method(v_rates_25.get(),S("push"),&[c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(c.add(v_bit_27.get(),D(1.0))))])?])?;}
}}let _={let old=v_bit_27.get();let new=c.add(old,D(1.0));store(&v_bit_27,new);new};}}
return Ok(c.method(v_rates_25.get(),S("sort"),&[c.func(v_callback_28,false,Some(this),&[])])?);
}
Ok(U)
}
// decodeUnifiedBatteryState @ 295
fn v_decodeUnifiedBatteryState_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_chargingStatus_32=Cell::new(U);
store(&v_chargingStatus_32,arg(args,0));
{

'v_switch_33:{let disc=v_chargingStatus_32.get();let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else if c.eq(disc,D(3.0)){3}else {4};if start<=0 {return Ok(S("Discharging"));}
if start<=1 {return Ok(S("Charging"));}
if start<=2 {return Ok(S("Charging slowly"));}
if start<=3 {return Ok(S("Full"));}
if start<=4 {return Ok(S("Unknown"));}}
}
Ok(U)
}
// decodeBatteryLevelState @ 307
fn v_decodeBatteryLevelState_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_batteryStatus_35=Cell::new(U);
store(&v_batteryStatus_35,arg(args,0));
{

'v_switch_36:{let disc=v_batteryStatus_35.get();let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else if c.eq(disc,D(3.0)){3}else if c.eq(disc,D(4.0)){4}else {5};if start<=0 {return Ok(S("Discharging"));}
if start<=1 {return Ok(S("Charging"));}
if start<=2 {return Ok(S("Almost full"));}
if start<=3 {return Ok(S("Full"));}
if start<=4 {return Ok(S("Charging slowly"));}
if start<=5 {return Ok(S("Unknown"));}}
}
Ok(U)
}
// OnboardOnlyError_constructor @ 328
fn v_OnboardOnlyError_constructor_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileFormatId_38=Cell::new(U);
store(&v_profileFormatId_38,arg(args,0));
{

let _=c.base(c.load("m_logitech_index",super::m_logitech_index::init,"OnboardOnlyError")?,this,&[c.add(c.add(c.add(S("This mouse keeps its settings in onboard memory and will not hand control to software. "),c.concat(&[S("Writing "),{if c.truth(B(c.eq(v_profileFormatId_38.get(),Null))){S("its profile format")}else{c.concat(&[S("profile format "),v_profileFormatId_38.get(),S("")])}},S(" ")])),S("is not supported yet. Open Diagnostics, then HID++ capture, and use \"Copy verification data\" — ")),S("sending that is what lets the layout be added."))])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("OnboardOnlyError"))?};
let _={let obj=this;let key=S("profileFormatId");c.set(obj,key,v_profileFormatId_38.get())?};
}
Ok(U)
}
// OnboardOnlyError_fields @ 0
fn v_OnboardOnlyError_fields_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("profileFormatId");c.set(obj,key,U)?};
}
Ok(U)
}
