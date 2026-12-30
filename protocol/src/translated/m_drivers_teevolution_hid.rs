// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/teevolution/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_teevolution_hid","delay",c.func(v_delay_1,false,None,&[]));
c.define("m_drivers_teevolution_hid","PROFILE_SETTLE_MS",D(100.0));
c.define("m_drivers_teevolution_hid","TeevolutionHidClient",{let class=c.class("TeevolutionHidClient",U,c.func(v_TeevolutionHidClient_fields_262,false,None,&[]),c.func(v_TeevolutionHidClient_constructor_7,false,None,&[]),&[(true,false,"mouseOfflineMessage",c.func(v_TeevolutionHidClient_mouseOfflineMessage_5,false,None,&[])),
(true,false,"isSupported",c.func(v_TeevolutionHidClient_isSupported_9,false,None,&[])),
(false,false,"open",c.func(v_TeevolutionHidClient_open_15,true,None,&[])),
(false,false,"describeCollections",c.func(v_TeevolutionHidClient_describeCollections_16,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_TeevolutionHidClient_readDeviceInfo_28,true,None,&[])),
(false,false,"syncDongleClock",c.func(v_TeevolutionHidClient_syncDongleClock_35,true,None,&[])),
(false,false,"readStatus",c.func(v_TeevolutionHidClient_readStatus_41,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_TeevolutionHidClient_getDpiOptions_70,false,None,&[])),
(false,false,"getModelProfile",c.func(v_TeevolutionHidClient_getModelProfile_71,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_TeevolutionHidClient_getButtonOptions_72,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_TeevolutionHidClient_setButtonMapping_74,true,None,&[])),
(false,false,"setProfile",c.func(v_TeevolutionHidClient_setProfile_84,true,None,&[])),
(false,false,"setPollingRate",c.func(v_TeevolutionHidClient_setPollingRate_88,true,None,&[])),
(false,false,"setDpi",c.func(v_TeevolutionHidClient_setDpi_94,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_TeevolutionHidClient_setActiveDpiStage_100,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_TeevolutionHidClient_setDpiStageValue_107,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_TeevolutionHidClient_setDpiStageCount_114,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_TeevolutionHidClient_setLiftOffDistance_121,true,None,&[])),
(false,false,"setMotionSync",c.func(v_TeevolutionHidClient_setMotionSync_127,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_TeevolutionHidClient_setAngleSnapping_129,true,None,&[])),
(false,false,"setRippleControl",c.func(v_TeevolutionHidClient_setRippleControl_131,true,None,&[])),
(false,false,"getPerformanceDurationOptions",c.func(v_TeevolutionHidClient_getPerformanceDurationOptions_133,false,None,&[])),
(false,false,"setSensorMode",c.func(v_TeevolutionHidClient_setSensorMode_135,true,None,&[])),
(false,false,"setPerformanceDuration",c.func(v_TeevolutionHidClient_setPerformanceDuration_143,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_TeevolutionHidClient_setPerformanceMode_145,true,None,&[])),
(false,false,"setDpiLighting",c.func(v_TeevolutionHidClient_setDpiLighting_147,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_TeevolutionHidClient_setDebounceTime_159,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_TeevolutionHidClient_setSleepTimeout_164,true,None,&[])),
(false,false,"close",c.func(v_TeevolutionHidClient_close_168,true,None,&[])),
(false,false,"displayName",c.func(v_TeevolutionHidClient_displayName_171,false,None,&[])),
(false,false,"profile",c.func(v_TeevolutionHidClient_profile_173,false,None,&[])),
(true,false,"isLcdClockInterface",c.func(v_TeevolutionHidClient_isLcdClockInterface_174,false,None,&[])),
(false,false,"findLcdClockDevice",c.func(v_TeevolutionHidClient_findLcdClockDevice_180,true,None,&[])),
(false,false,"decodeDpiStageCount",c.func(v_TeevolutionHidClient_decodeDpiStageCount_184,false,None,&[])),
(false,false,"writeDpiStageValue",c.func(v_TeevolutionHidClient_writeDpiStageValue_187,true,None,&[])),
(false,false,"withDeviceControl",c.func(v_TeevolutionHidClient_withDeviceControl_192,true,None,&[])),
(false,false,"setDeviceOnline",c.func(v_TeevolutionHidClient_setDeviceOnline_195,true,None,&[])),
(false,false,"usesRapidSyncDongle",c.func(v_TeevolutionHidClient_usesRapidSyncDongle_202,false,None,&[])),
(false,false,"readFlash",c.func(v_TeevolutionHidClient_readFlash_204,true,None,&[])),
(false,false,"writeCheckedByte",c.func(v_TeevolutionHidClient_writeCheckedByte_213,true,None,&[])),
(false,false,"setVerifiedByte",c.func(v_TeevolutionHidClient_setVerifiedByte_216,true,None,&[])),
(false,false,"setVerifiedBoolean",c.func(v_TeevolutionHidClient_setVerifiedBoolean_222,true,None,&[])),
(false,false,"writeFlash",c.func(v_TeevolutionHidClient_writeFlash_226,true,None,&[])),
(false,false,"query",c.func(v_TeevolutionHidClient_query_233,true,None,&[])),
(false,false,"exchange",c.func(v_TeevolutionHidClient_exchange_238,true,None,&[])),
(false,false,"decodeVersionOptional",c.func(v_TeevolutionHidClient_decodeVersionOptional_256,false,None,&[])),
(false,false,"assertAccepted",c.func(v_TeevolutionHidClient_assertAccepted_259,false,None,&[]))]);c.set(class,S("RAPIDSYNC_OFFLINE_ERROR"),S("The RapidSync 8K dongle is connected, but the mouse is offline. Wake the mouse or pair it to this dongle, then retry."))?;c.set(class,S("MOUSE_OFFLINE_ERROR"),S("The Teevolution mouse is offline. Move it or click a button, then retry."))?;class});
Ok(U)
}
// callback @ 5
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// delay @ 4
fn v_delay_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// TeevolutionHidClient_mouseOfflineMessage @ 10
fn v_TeevolutionHidClient_mouseOfflineMessage_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rapidSyncDongle_6=Cell::new(U);
store(&v_rapidSyncDongle_6,arg(args,0));
{

return Ok({if c.truth(v_rapidSyncDongle_6.get()){c.get(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("RAPIDSYNC_OFFLINE_ERROR"))?}else{c.get(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("MOUSE_OFFLINE_ERROR"))?}});
}
Ok(U)
}
// TeevolutionHidClient_constructor @ 28
fn v_TeevolutionHidClient_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_8.get())?};
}
Ok(U)
}
// callback @ 35
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_12=Cell::new(U);
store(&v_collection_12,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(c.get(v_collection_12.get(),S("inputReports"))?,S("length"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(c.get(v_collection_12.get(),S("outputReports"))?,S("length"))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq('v_opt_13: {c.get({let optional=c.get(c.get(v_collection_12.get(),S("inputReports"))?,D(0.0))?;if optional.nil(){break 'v_opt_13 U;}optional},S("reportId"))?},c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq('v_opt_14: {c.get({let optional=c.get(c.get(v_collection_12.get(),S("outputReports"))?,D(0.0))?;if optional.nil(){break 'v_opt_14 U;}optional},S("reportId"))?},c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_REPORT_ID")?))}else{left}})
}
// TeevolutionHidClient_isSupported @ 31
fn v_TeevolutionHidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_device_10.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("teevolution"))?));if c.truth(left){c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PRODUCT_IDS")?,S("has"),&[c.get(v_device_10.get(),S("productId"))?])?}else{left}};if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"isFantechCompxReceiver")?,U,&[v_device_10.get()])?))}else{left}};if c.truth(left){c.method(c.get(v_device_10.get(),S("collections"))?,S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// TeevolutionHidClient_open @ 40
fn v_TeevolutionHidClient_open_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 47
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_23=Cell::new(U);
store(&v_report_23,arg(args,0));
Ok(c.get(v_report_23.get(),S("reportId"))?)
}
// callback @ 48
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_25=Cell::new(U);
store(&v_report_25,arg(args,0));
Ok(c.get(v_report_25.get(),S("reportId"))?)
}
// callback @ 49
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_27=Cell::new(U);
store(&v_report_27,arg(args,0));
Ok(c.get(v_report_27.get(),S("reportId"))?)
}
// callback @ 46
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_18=Cell::new(U);
store(&v_collection_18,arg(args,0));
{
let v_inputIds_19=Cell::new(U);
let v_outputIds_20=Cell::new(U);
let v_featureIds_21=Cell::new(U);
store(&v_inputIds_19,c.method(c.get(v_collection_18.get(),S("inputReports"))?,S("map"),&[c.func(v_callback_22,false,Some(this),&[])])?);
store(&v_outputIds_20,c.method(c.get(v_collection_18.get(),S("outputReports"))?,S("map"),&[c.func(v_callback_24,false,Some(this),&[])])?);
store(&v_featureIds_21,c.method(c.get(v_collection_18.get(),S("featureReports"))?,S("map"),&[c.func(v_callback_26,false,Some(this),&[])])?);
return Ok(c.method(c.list(&[c.concat(&[S("usage 0x"),c.method(c.get(v_collection_18.get(),S("usagePage"))?,S("toString"),&[D(16.0)])?,S(":"),c.method(c.get(v_collection_18.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("")]),c.concat(&[S("in ["),{let left=c.method(v_inputIds_19.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("out ["),{let left=c.method(v_outputIds_20.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")]),c.concat(&[S("feature ["),{let left=c.method(v_featureIds_21.get(),S("join"),&[S(", ")])?;if !c.truth(left){S("none")}else{left}},S("]")])]),S("join"),&[S(" · ")])?);
}
Ok(U)
}
// TeevolutionHidClient_describeCollections @ 45
fn v_TeevolutionHidClient_describeCollections_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("map"),&[c.func(v_callback_17,false,Some(this),&[])])?,S("join"),&[S(" | ")])?;if !c.truth(left){S("No HID collections reported")}else{left}});
}
Ok(U)
}
// callback @ 80
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// TeevolutionHidClient_readDeviceInfo @ 58
fn v_TeevolutionHidClient_readDeviceInfo_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_challenge_29=Cell::new(U);
let v_response_30=Cell::new(U);
let v_cid_31=Cell::new(U);
let v_profile_32=Cell::new(U);
let v_type_33=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_challenge_29,c.new_(c.global("Uint8Array"),&[D(8.0)])?);
let _=c.method(c.global("crypto"),S("getRandomValues"),&[v_challenge_29.get()])?;
let _=c.method(v_challenge_29.get(),S("fill"),&[D(0.0),D(4.0)])?;
store(&v_response_30,c.wait(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("encryptionData"))?,v_challenge_29.get()])?)?);
let _=c.method(this,S("assertAccepted"),&[v_response_30.get(),S("identification")])?;
store(&v_cid_31,{let left=c.get(v_response_30.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_profile_32,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionProfileForCid")?,U,&[v_cid_31.get()])?);
if c.truth(B(!c.truth(v_profile_32.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Teevolution model (CID 0x"),c.method(c.method(v_cid_31.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("). No flash settings were read or written.")])])?);
}}
store(&v_type_33,{let left=c.get(v_response_30.get(),D(11.0))?;if left.nil(){D(255.0)}else{left}});
let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,c.obj(&[(S("cid"),v_cid_31.get()),
(S("mid"),{let left=c.get(v_response_30.get(),D(10.0))?;if left.nil(){D(0.0)}else{left}}),
(S("type"),v_type_33.get()),
(S("dongleType"),{let left=c.get(v_response_30.get(),D(12.0))?;if left.nil(){D(0.0)}else{left}}),
(S("connection"),{if c.truth({let left=B(c.eq(v_type_33.get(),D(2.0)));if !c.truth(left){B(c.eq(v_type_33.get(),D(3.0)))}else{left}}){S("Wired")}else{S("Wireless")}}),
(S("maximumPollingRateHz"),{let left=c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_TYPE_MAX_POLL")?,v_type_33.get())?;if left.nil(){D(1000.0)}else{left}}),
(S("profile"),v_profile_32.get())]))?};
let _=c.wait(c.method(c.method(this,S("syncDongleClock"),&[])?,S("catch"),&[c.func(v_callback_34,false,Some(this),&[])])?)?;
return Ok(c.get(this,S("deviceInfo"))?);
}
Ok(U)
}
// TeevolutionHidClient_syncDongleClock @ 87
fn v_TeevolutionHidClient_syncDongleClock_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_now_36=Cell::new(U);
let v_v_37=arg(args,0);store(&v_now_36,if v_v_37.undef(){c.new_(c.global("Date"),&[])?}else{v_v_37});
{
let v_lcd_38=Cell::new(U);
let v_packet_39=Cell::new(U);
let v_alreadyOpen_40=Cell::new(U);
if c.truth(c.get(this,S("lcdClockSynced"))?){return Ok(B(true));}
store(&v_lcd_38,c.wait(c.method(this,S("findLcdClockDevice"),&[])?)?);
if c.truth(B(!c.truth(v_lcd_38.get()))){return Ok(B(false));}
store(&v_packet_39,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildLcdTimePacket")?,U,&[v_now_36.get()])?);
store(&v_alreadyOpen_40,c.get(v_lcd_38.get(),S("opened"))?);
if c.truth(B(!c.truth(v_alreadyOpen_40.get()))){let _=c.wait(c.method(v_lcd_38.get(),S("open"),&[])?)?;}
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,v_lcd_38.get())?};
let _=c.wait(c.method(v_lcd_38.get(),S("sendReport"),&[c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[c.method(v_packet_39.get(),S("subarray"),&[D(1.0)])?])?])?)?;
let _={let obj=this;let key=S("lcdClockSynced");c.set(obj,key,B(true))?};
return Ok(B(true));
}
Ok(U)
}
// callback @ 108
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 109
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 110
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 114
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_flash_44=caps[0];
let v___62=Cell::new(U);
let v_stage_63=Cell::new(U);
store(&v___62,arg(args,0));
store(&v_stage_63,arg(args,1));
{
let v_offset_64=Cell::new(U);
store(&v_offset_64,c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiValues"))?,D(c.num(v_stage_63.get())*c.num(D(4.0)))));
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpi")?,U,&[c.method(c.val(v_flash_44),S("slice"),&[v_offset_64.get(),c.add(v_offset_64.get(),D(4.0))])?])?);
}
Ok(U)
}
// callback @ 147
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_42=caps[0];
let v_rate_68=Cell::new(U);
store(&v_rate_68,arg(args,0));
Ok(B(c.cmp(v_rate_68.get(),c.get(c.val(v_info_42),S("maximumPollingRateHz"))?)<=0.0))
}
// callback @ 104
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_42=caps[0];


{
let v_flash_44=c.slot(U);
let v_batteryResponse_45=Cell::new(U);
let v_deviceVersion_46=Cell::new(U);
let v_dongleVersion_47=Cell::new(U);
let v_profile_48=Cell::new(U);
let v_rssi_49=Cell::new(U);
let v_currentBank_50=Cell::new(U);
let v_stageCount_51=Cell::new(U);
let v_activeDpiStage_52=Cell::new(U);
let v_dpiStages_53=Cell::new(U);
let v_dpi_54=Cell::new(U);
let v_battery_55=Cell::new(U);
let v_pollingRateHz_56=Cell::new(U);
let v_sensorModeUi_57=Cell::new(U);
c.assign(v_flash_44,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("reportRate"))?,c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sensorMode"))?,D(2.0))])?)?);
store(&v_batteryResponse_45,c.wait(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("batteryLevel"))?])?)?);
store(&v_deviceVersion_46,c.wait(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("readVersionId"))?])?)?);
store(&v_dongleVersion_47,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("getDongleVersion"))?])?,S("catch"),&[c.func(v_callback_58,false,Some(this),&[])])?)?);
store(&v_profile_48,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("getCurrentConfig"))?])?,S("catch"),&[c.func(v_callback_59,false,Some(this),&[])])?)?);
store(&v_rssi_49,c.wait(c.method(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("getRssi"))?])?,S("catch"),&[c.func(v_callback_60,false,Some(this),&[])])?)?);
store(&v_currentBank_50,{if c.truth(v_profile_48.get()){c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeCurrentProfile")?,U,&[v_profile_48.get()])?}else{Null}});
store(&v_stageCount_51,c.method(this,S("decodeDpiStageCount"),&[c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?)?,c.get(c.val(v_info_42),S("profile"))?])?);
store(&v_activeDpiStage_52,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?)?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_51.get())-c.num(D(1.0)))])?);
store(&v_dpiStages_53,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_stageCount_51.get())]),c.func(v_callback_61,false,Some(this),&[v_flash_44])])?);
store(&v_dpi_54,{let left={let left=c.get(v_dpiStages_53.get(),v_activeDpiStage_52.get())?;if left.nil(){c.get(v_dpiStages_53.get(),D(0.0))?}else{left}};if left.nil(){D(0.0)}else{left}});
store(&v_battery_55,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionParseBattery")?,U,&[v_batteryResponse_45.get()])?);
store(&v_pollingRateHz_56,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodePollingRate")?,U,&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("reportRate"))?)?;if left.nil(){D(1.0)}else{left}}])?);
store(&v_sensorModeUi_57,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionSensorModeUi")?,U,&[c.obj(&[(S("storedMode"),{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sensorMode"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("pollingRateHz"),v_pollingRateHz_56.get()),
(S("connection"),c.get(c.val(v_info_42),S("connection"))?)])])?);
return Ok(c.obj(&[(S("brand"),S("Teevolution")),
(S("name"),c.method(this,S("displayName"),&[c.val(v_info_42)])?),
(S("ui"),c.obj(&[(S("defaultDisplayName"),c.get(c.get(c.val(v_info_42),S("profile"))?,S("name"))?),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSignalCard"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(c.val(v_info_42),S("profile"))?,S("dpiStageCount"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(c.get(c.get(c.val(v_info_42),S("profile"))?,S("dpi"))?,S("min"))?),
(S("maxDpi"),c.get(c.get(c.get(c.val(v_info_42),S("profile"))?,S("dpi"))?,S("max"))?),
(S("stepDpi"),c.get(c.get(c.get(c.val(v_info_42),S("profile"))?,S("dpi"))?,S("standardStep"))?)]))])),
(S("batteryPercent"),{let left='v_opt_65: {c.get({let optional=v_battery_55.get();if optional.nil(){break 'v_opt_65 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth('v_opt_66: {c.get({let optional=v_battery_55.get();if optional.nil(){break 'v_opt_66 U;}optional},S("charging"))?}){S("Charging")}else{S("Discharging")}}),
(S("dpi"),v_dpi_54.get()),
(S("dpiStages"),v_dpiStages_53.get()),
(S("activeDpiStage"),v_activeDpiStage_52.get()),
(S("pollingRateHz"),v_pollingRateHz_56.get()),
(S("supportedPollingRates"),c.method(c.get(c.get(c.val(v_info_42),S("profile"))?,S("pollingRates"))?,S("filter"),&[c.func(v_callback_67,false,Some(this),&[v_info_42])])?),
(S("activeProfile"),{if c.truth(B(!c.eq(v_currentBank_50.get(),Null))){c.add(v_currentBank_50.get(),D(1.0))}else{Null}}),
(S("profileCount"),{if c.truth(B(!c.eq(v_currentBank_50.get(),Null))){c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?}else{U}}),
(S("connectionType"),c.get(c.val(v_info_42),S("connection"))?),
(S("connectionDetail"),c.concat(&[S("CID "),c.get(c.val(v_info_42),S("cid"))?,S(" · MID "),c.get(c.val(v_info_42),S("mid"))?,S(" · Type "),c.get(c.val(v_info_42),S("type"))?,S("")])),
(S("signalStrength"),{if c.truth({let left=v_rssi_49.get();if c.truth(left){B(c.eq(c.get(v_rssi_49.get(),D(1.0))?,D(0.0)))}else{left}}){c.method(c.global("Math"),S("min"),&[{let left=c.get(v_rssi_49.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},D(4.0)])?}else{Null}}),
(S("dpiLedMode"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightMode")?,U,&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightMode"))?)?;if left.nil(){D(1.0)}else{left}},{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightState"))?)?;if left.nil(){D(0.0)}else{left}}])?),
(S("dpiLedBrightness"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightBrightness")?,U,&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightBrightness"))?)?;if left.nil(){D(128.0)}else{left}}])?),
(S("dpiLedSpeed"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightSpeed"))?)?;if left.nil(){D(3.0)}else{left}},D(1.0)])?,D(5.0)])?),
(S("debounceMs"),{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("debounceTime"))?)?;if left.nil(){Null}else{left}}),
(S("motionSync"),B(c.eq(c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("motionSync"))?)?,D(1.0)))),
(S("sleepTimeout"),{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sleepTime"))?)?;if left.nil(){Null}else{left}}),
(S("angleSnapping"),B(c.eq(c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("angleSnapping"))?)?,D(1.0)))),
(S("rippleControl"),B(c.eq(c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("rippleControl"))?)?,D(1.0)))),
(S("performanceMode"),B(c.eq(c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("performanceState"))?)?,D(1.0)))),
(S("performanceDuration"),{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("performanceTime"))?)?;if left.nil(){Null}else{left}}),
(S("sensorMode"),c.get(v_sensorModeUi_57.get(),S("mode"))?),
(S("sensorModeStored"),c.get(v_sensorModeUi_57.get(),S("storedValue"))?),
(S("sensorModeEditable"),c.get(v_sensorModeUi_57.get(),S("editable"))?),
(S("liftOffDistance"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeLiftOff")?,U,&[{let left=c.get(c.val(v_flash_44),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("liftOffDistance"))?)?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_69=Vec::new();v_v_69.extend(c.items(c.get(c.get(c.val(v_info_42),S("profile"))?,S("liftOffDistances"))?)?);v_v_69})),
(S("buttonMappings"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeButtonMappings")?,U,&[c.val(v_flash_44)])?),
(S("buttonOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_OPTIONS")?),
(S("firmware"),c.list(&[{let left=c.method(this,S("decodeVersionOptional"),&[S("Mouse"),v_deviceVersion_46.get()])?;if left.nil(){S("Mouse firmware unavailable")}else{left}},{let left=c.method(this,S("decodeVersionOptional"),&[S("Dongle"),v_dongleVersion_47.get()])?;if left.nil(){S("Dongle firmware unavailable")}else{left}}]))]));
}
Ok(U)
}
// TeevolutionHidClient_readStatus @ 102
fn v_TeevolutionHidClient_readStatus_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_42=c.slot(U);
c.assign(v_info_42,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_43,true,Some(this),&[v_info_42])])?)?);
}
Ok(U)
}
// TeevolutionHidClient_getDpiOptions @ 177
fn v_TeevolutionHidClient_getDpiOptions_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDpiOptions")?,U,&[c.method(this,S("profile"),&[])?])?);
}
Ok(U)
}
// TeevolutionHidClient_getModelProfile @ 180
fn v_TeevolutionHidClient_getModelProfile_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("profile"),&[])?);
}
Ok(U)
}
// TeevolutionHidClient_getButtonOptions @ 183
fn v_TeevolutionHidClient_getButtonOptions_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_73=Vec::new();v_v_73.extend(c.items(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTON_OPTIONS")?)?);v_v_73}));
}
Ok(U)
}
// callback @ 188
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_79=Cell::new(U);
let v_length_80=Cell::new(U);
store(&v_address_79,arg(args,0));
store(&v_length_80,arg(args,1));
Ok(c.method(this,S("readFlash"),&[v_address_79.get(),v_length_80.get()])?)
}
// callback @ 188
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_82=Cell::new(U);
let v_data_83=Cell::new(U);
store(&v_address_82,arg(args,0));
store(&v_data_83,arg(args,1));
Ok(c.method(this,S("writeFlash"),&[v_address_82.get(),v_data_83.get()])?)
}
// callback @ 188
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_75=caps[0];
let v_action_76=caps[1];


Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionRemapButton")?,U,&[c.func(v_callback_78,false,Some(this),&[]),c.func(v_callback_81,false,Some(this),&[]),c.val(v_button_75),c.val(v_action_76)])?)
}
// TeevolutionHidClient_setButtonMapping @ 186
fn v_TeevolutionHidClient_setButtonMapping_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_75=c.slot(U);
let v_action_76=c.slot(U);
c.assign(v_button_75,arg(args,0));
c.assign(v_action_76,arg(args,1));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_77,false,Some(this),&[v_button_75,v_action_76])])?)?;
}
Ok(U)
}
// callback @ 200
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_85=caps[0];


{
let v_confirmed_87=Cell::new(U);
let _=c.method(this,S("assertAccepted"),&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSetCurrentProfile")?,U,&[D(c.num(c.val(v_profile_85))-c.num(D(1.0)))])?])?)?,S("profile switch")])?;
let _=c.wait(c.call(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"delay")?,U,&[c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"PROFILE_SETTLE_MS")?])?)?;
store(&v_confirmed_87,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeCurrentProfile")?,U,&[c.wait(c.method(this,S("query"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_COMMAND")?,S("getCurrentConfig"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_87.get(),D(c.num(c.val(v_profile_85))-c.num(D(1.0)))))){{

return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(v_confirmed_87.get(),Null))){S("The mouse did not confirm the profile change.")}else{c.concat(&[S("The mouse kept profile "),c.add(v_confirmed_87.get(),D(1.0)),S(" instead of "),c.val(v_profile_85),S(".")])}}])?);
}}
}
Ok(U)
}
// TeevolutionHidClient_setProfile @ 195
fn v_TeevolutionHidClient_setProfile_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_85=c.slot(U);
c.assign(v_profile_85,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_85)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_85),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_85),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile must be 1-"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PROFILE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_86,true,Some(this),&[v_profile_85])])?)?;
}
Ok(U)
}
// callback @ 220
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_91=caps[0];
let v_pollingRateHz_89=caps[1];


{
let v_confirmed_93=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("reportRate"))?,c.val(v_encoded_91)])?)?;
store(&v_confirmed_93,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodePollingRate")?,U,&[{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("reportRate"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(1.0)}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_93.get(),c.val(v_pollingRateHz_89)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_93.get(),S(" Hz instead of "),c.val(v_pollingRateHz_89),S(" Hz.")])])?);}
return Ok(v_confirmed_93.get());
}
Ok(U)
}
// TeevolutionHidClient_setPollingRate @ 211
fn v_TeevolutionHidClient_setPollingRate_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_89=c.slot(U);
c.assign(v_pollingRateHz_89,arg(args,0));
{
let v_info_90=Cell::new(U);
let v_encoded_91=c.slot(U);
store(&v_info_90,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth(B(!c.truth(c.method(c.get(c.get(v_info_90.get(),S("profile"))?,S("pollingRates"))?,S("includes"),&[c.val(v_pollingRateHz_89)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_pollingRateHz_89),S(" Hz is not supported by the "),c.get(c.get(v_info_90.get(),S("profile"))?,S("name"))?,S(".")])])?);
}}
c.assign(v_encoded_91,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodePollingRate")?,U,&[c.val(v_pollingRateHz_89)])?);
if c.truth(B(c.cmp(c.val(v_pollingRateHz_89),c.get(v_info_90.get(),S("maximumPollingRateHz"))?)>0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This connection supports at most "),c.get(v_info_90.get(),S("maximumPollingRateHz"))?,S(" Hz.")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_92,true,Some(this),&[v_encoded_91,v_pollingRateHz_89])])?)?);
}
Ok(U)
}
// callback @ 233
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_96=caps[0];
let v_dpi_95=caps[1];


{
let v_stageCount_98=Cell::new(U);
let v_currentDpi_99=Cell::new(U);
store(&v_stageCount_98,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_96),S("profile"))?])?);
store(&v_currentDpi_99,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(v_stageCount_98.get())-c.num(D(1.0)))])?);
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[v_currentDpi_99.get(),c.val(v_dpi_95)])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setDpi @ 228
fn v_TeevolutionHidClient_setDpi_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_95=c.slot(U);
c.assign(v_dpi_95,arg(args,0));
{
let v_info_96=c.slot(U);
c.assign(v_info_96,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth(B(!c.truth(c.method(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDpiOptions")?,U,&[c.get(c.val(v_info_96),S("profile"))?])?,S("includes"),&[c.val(v_dpi_95)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_dpi_95),S(" DPI is not supported by the "),c.get(c.get(c.val(v_info_96),S("profile"))?,S("name"))?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_97,true,Some(this),&[v_info_96,v_dpi_95])])?)?);
}
Ok(U)
}
// callback @ 245
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_102=caps[0];
let v_stage_101=caps[1];


{
let v_stageCount_104=Cell::new(U);
let v_confirmed_105=Cell::new(U);
store(&v_stageCount_104,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_102),S("profile"))?])?);
if c.truth(B(c.cmp(c.val(v_stage_101),v_stageCount_104.get())>=0.0)){{
let v_enabled_106=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,c.add(c.val(v_stage_101),D(1.0))])?)?;
store(&v_enabled_106,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_102),S("profile"))?])?);
if c.truth(B(c.cmp(v_enabled_106.get(),c.val(v_stage_101))<=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_enabled_106.get(),S(" DPI stages; stage "),c.add(c.val(v_stage_101),D(1.0)),S(" is unavailable.")])])?);
}}
}}
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?,c.val(v_stage_101)])?)?;
store(&v_confirmed_105,{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(v_confirmed_105.get(),c.val(v_stage_101)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmed_105.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_105.get());
}
Ok(U)
}
// TeevolutionHidClient_setActiveDpiStage @ 240
fn v_TeevolutionHidClient_setActiveDpiStage_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_101=c.slot(U);
c.assign(v_stage_101,arg(args,0));
{
let v_info_102=c.slot(U);
c.assign(v_info_102,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_101)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_101),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_101),c.get(c.get(c.val(v_info_102),S("profile"))?,S("dpiStageCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(c.get(c.val(v_info_102),S("profile"))?,S("dpiStageCount"))?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_103,true,Some(this),&[v_info_102,v_stage_101])])?)?);
}
Ok(U)
}
// callback @ 270
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_110=caps[0];
let v_stage_108=caps[1];
let v_dpi_109=caps[2];


{
let v_stageCount_112=Cell::new(U);
store(&v_stageCount_112,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_110),S("profile"))?])?);
if c.truth(B(c.cmp(c.val(v_stage_108),v_stageCount_112.get())>=0.0)){{
let v_enabled_113=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,c.add(c.val(v_stage_108),D(1.0))])?)?;
store(&v_enabled_113,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_110),S("profile"))?])?);
if c.truth(B(c.cmp(v_enabled_113.get(),c.val(v_stage_108))<=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_enabled_113.get(),S(" DPI stages; stage "),c.add(c.val(v_stage_108),D(1.0)),S(" is unavailable.")])])?);
}}
}}
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[c.val(v_stage_108),c.val(v_dpi_109)])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setDpiStageValue @ 262
fn v_TeevolutionHidClient_setDpiStageValue_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_108=c.slot(U);
let v_dpi_109=c.slot(U);
c.assign(v_stage_108,arg(args,0));
c.assign(v_dpi_109,arg(args,1));
{
let v_info_110=c.slot(U);
c.assign(v_info_110,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth(B(!c.truth(c.method(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDpiOptions")?,U,&[c.get(c.val(v_info_110),S("profile"))?])?,S("includes"),&[c.val(v_dpi_109)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_dpi_109),S(" DPI is not supported by the "),c.get(c.get(c.val(v_info_110),S("profile"))?,S("name"))?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_108)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_108),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_108),c.get(c.get(c.val(v_info_110),S("profile"))?,S("dpiStageCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(c.get(c.val(v_info_110),S("profile"))?,S("dpiStageCount"))?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_111,true,Some(this),&[v_info_110,v_stage_108,v_dpi_109])])?)?);
}
Ok(U)
}
// callback @ 291
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_115=caps[0];
let v_info_116=caps[1];


{
let v_confirmed_119=Cell::new(U);
let v_active_120=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,c.val(v_count_115)])?)?;
store(&v_confirmed_119,c.method(this,S("decodeDpiStageCount"),&[c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("maxDpiStage"))?,D(2.0)])?)?,D(0.0))?,c.get(c.val(v_info_116),S("profile"))?])?);
if c.truth(B(!c.eq(v_confirmed_119.get(),c.val(v_count_115)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_119.get(),S(" DPI stages instead of "),c.val(v_count_115),S(".")])])?);}
store(&v_active_120,{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(v_active_120.get(),v_confirmed_119.get())>=0.0)){{

let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("currentDpi"))?,D(c.num(v_confirmed_119.get())-c.num(D(1.0)))])?)?;
}}
return Ok(v_confirmed_119.get());
}
Ok(U)
}
// TeevolutionHidClient_setDpiStageCount @ 285
fn v_TeevolutionHidClient_setDpiStageCount_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_115=c.slot(U);
c.assign(v_count_115,arg(args,0));
{
let v_info_116=c.slot(U);
let v_max_117=Cell::new(U);
c.assign(v_info_116,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
store(&v_max_117,c.get(c.get(c.val(v_info_116),S("profile"))?,S("dpiStageCount"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_115)])?));if !c.truth(left){B(c.cmp(c.val(v_count_115),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_115),v_max_117.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Teevolution model supports 1–"),v_max_117.get(),S(" DPI stages.")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_118,true,Some(this),&[v_count_115,v_info_116])])?)?);
}
Ok(U)
}
// callback @ 309
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_124=caps[0];
let v_liftOffDistance_122=caps[1];


{
let v_confirmed_126=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("liftOffDistance"))?,c.val(v_encoded_124)])?)?;
store(&v_confirmed_126,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeLiftOff")?,U,&[{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("liftOffDistance"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_126.get(),c.val(v_liftOffDistance_122)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_126.get();if left.nil(){S("an unknown LOD")}else{left}},S(" instead of "),c.val(v_liftOffDistance_122),S(".")])])?);}
return Ok(v_confirmed_126.get());
}
Ok(U)
}
// TeevolutionHidClient_setLiftOffDistance @ 303
fn v_TeevolutionHidClient_setLiftOffDistance_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_122=c.slot(U);
c.assign(v_liftOffDistance_122,arg(args,0));
{
let v_profile_123=Cell::new(U);
let v_encoded_124=c.slot(U);
store(&v_profile_123,c.method(this,S("profile"),&[])?);
if c.truth(B(!c.truth(c.method(c.get(v_profile_123.get(),S("liftOffDistances"))?,S("includes"),&[c.val(v_liftOffDistance_122)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_liftOffDistance_122),S(" lift-off distance is not supported by the "),c.get(v_profile_123.get(),S("name"))?,S(".")])])?);
}}
c.assign(v_encoded_124,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeLiftOff")?,U,&[c.val(v_liftOffDistance_122)])?);
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_125,true,Some(this),&[v_encoded_124,v_liftOffDistance_122])])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setMotionSync @ 317
fn v_TeevolutionHidClient_setMotionSync_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_128=Cell::new(U);
store(&v_enabled_128,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("motionSync"))?,v_enabled_128.get(),S("Motion Sync")])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setAngleSnapping @ 320
fn v_TeevolutionHidClient_setAngleSnapping_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_130=Cell::new(U);
store(&v_enabled_130,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("angleSnapping"))?,v_enabled_130.get(),S("angle snapping")])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setRippleControl @ 323
fn v_TeevolutionHidClient_setRippleControl_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_132=Cell::new(U);
store(&v_enabled_132,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("rippleControl"))?,v_enabled_132.get(),S("ripple control")])?)?);
}
Ok(U)
}
// TeevolutionHidClient_getPerformanceDurationOptions @ 326
fn v_TeevolutionHidClient_getPerformanceDurationOptions_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_134=Vec::new();v_v_134.extend(c.items(c.get(c.method(this,S("profile"),&[])?,S("performanceTimeOptions"))?)?);v_v_134}));
}
Ok(U)
}
// callback @ 343
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_136=caps[0];


{
let v_encoded_141=Cell::new(U);
let v_confirmed_142=Cell::new(U);
store(&v_encoded_141,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeSensorMode")?,U,&[c.val(v_mode_136)])?);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sensorMode"))?,v_encoded_141.get()])?)?;
store(&v_confirmed_142,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeSensorModeStored")?,U,&[{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sensorMode"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_142.get(),c.val(v_mode_136)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_142.get(),S(" sensor mode instead of "),c.val(v_mode_136),S(".")])])?);}
return Ok(v_confirmed_142.get());
}
Ok(U)
}
// TeevolutionHidClient_setSensorMode @ 329
fn v_TeevolutionHidClient_setSensorMode_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_136=c.slot(U);
c.assign(v_mode_136,arg(args,0));
{
let v_info_137=Cell::new(U);
let v_pollingRateHz_138=Cell::new(U);
let v_ui_139=Cell::new(U);
store(&v_info_137,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
if c.truth({let left=B(c.eq(c.val(v_mode_136),S("Ultra")));if !c.truth(left){B(!c.truth(c.method(c.get(c.get(v_info_137.get(),S("profile"))?,S("sensorModes"))?,S("includes"),&[c.val(v_mode_136)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_mode_136),S(" sensor mode cannot be written on the "),c.get(c.get(v_info_137.get(),S("profile"))?,S("name"))?,S(".")])])?);
}}
store(&v_pollingRateHz_138,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodePollingRate")?,U,&[{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("reportRate"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(1.0)}else{left}}])?);
store(&v_ui_139,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionSensorModeUi")?,U,&[c.obj(&[(S("storedMode"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeSensorMode")?,U,&[c.val(v_mode_136)])?),
(S("pollingRateHz"),v_pollingRateHz_138.get()),
(S("connection"),c.get(v_info_137.get(),S("connection"))?)])])?);
if c.truth(B(!c.truth(c.get(v_ui_139.get(),S("editable"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Sensor mode cannot be changed at "),c.method(v_pollingRateHz_138.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz over "),c.method(c.get(v_info_137.get(),S("connection"))?,S("toLowerCase"),&[])?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_140,true,Some(this),&[v_mode_136])])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setPerformanceDuration @ 352
fn v_TeevolutionHidClient_setPerformanceDuration_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_duration_144=Cell::new(U);
store(&v_duration_144,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.get(c.method(this,S("profile"),&[])?,S("performanceTimeOptions"))?,S("includes"),&[v_duration_144.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Teevolution highest-performance duration.")])?);
}}
return Ok(c.wait(c.method(this,S("setVerifiedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("performanceTime"))?,v_duration_144.get(),S("highest-performance duration")])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setPerformanceMode @ 358
fn v_TeevolutionHidClient_setPerformanceMode_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_146=Cell::new(U);
store(&v_enabled_146,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setVerifiedBoolean"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("performanceState"))?,v_enabled_146.get(),S("performance mode")])?)?);
}
Ok(U)
}
// callback @ 373
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_148=caps[0];
let v_encodedBrightness_152=caps[1];
let v_speed_150=caps[2];
let v_brightness_149=caps[3];


{
let v_current_154=Cell::new(U);
let v_state_155=Cell::new(U);
let v_confirmed_156=Cell::new(U);
let v_confirmedMode_157=Cell::new(U);
let v_confirmedBrightness_158=Cell::new(U);
store(&v_current_154,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightMode"))?,D(8.0)])?)?);
if c.truth({let left=B(!c.eq(c.val(v_mode_148),D(0.0)));if c.truth(left){B(!c.eq(c.get(v_current_154.get(),D(0.0))?,c.val(v_mode_148)))}else{left}}){{

let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightMode"))?,c.val(v_mode_148)])?)?;
}}
if c.truth(B(!c.eq(c.get(v_current_154.get(),D(2.0))?,c.val(v_encodedBrightness_152)))){{

let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightBrightness"))?,c.val(v_encodedBrightness_152)])?)?;
}}
if c.truth(B(!c.eq(c.get(v_current_154.get(),D(4.0))?,c.val(v_speed_150)))){{

let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightSpeed"))?,c.val(v_speed_150)])?)?;
}}
store(&v_state_155,{if c.truth(B(c.eq(c.val(v_mode_148),D(0.0)))){D(0.0)}else{D(1.0)}});
if c.truth(B(!c.eq(c.get(v_current_154.get(),D(6.0))?,v_state_155.get()))){{

let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightState"))?,v_state_155.get()])?)?;
}}
store(&v_confirmed_156,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiLightMode"))?,D(8.0)])?)?);
store(&v_confirmedMode_157,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightMode")?,U,&[{let left=c.get(v_confirmed_156.get(),D(0.0))?;if left.nil(){D(1.0)}else{left}},{let left=c.get(v_confirmed_156.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}])?);
store(&v_confirmedBrightness_158,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpiLightBrightness")?,U,&[{let left=c.get(v_confirmed_156.get(),D(2.0))?;if left.nil(){D(128.0)}else{left}}])?);
if c.truth({let left={let left=B(!c.eq(v_confirmedMode_157.get(),c.val(v_mode_148)));if !c.truth(left){B(!c.eq(v_confirmedBrightness_158.get(),c.val(v_brightness_149)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_156.get(),D(4.0))?,c.val(v_speed_150)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested DPI lighting settings.")])?);
}}
}
Ok(U)
}
// TeevolutionHidClient_setDpiLighting @ 361
fn v_TeevolutionHidClient_setDpiLighting_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_148=c.slot(U);
let v_brightness_149=c.slot(U);
let v_speed_150=c.slot(U);
c.assign(v_mode_148,arg(args,0));
c.assign(v_brightness_149,arg(args,1));
c.assign(v_speed_150,arg(args,2));
{
let v_lighting_151=Cell::new(U);
let v_encodedBrightness_152=c.slot(U);
store(&v_lighting_151,c.get(c.method(this,S("profile"),&[])?,S("dpiLighting"))?);
if c.truth(B(!c.truth(c.method(c.get(v_lighting_151.get(),S("modes"))?,S("includes"),&[c.val(v_mode_148)])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Teevolution DPI light effect.")])?);
}}
if c.truth({let left=B(c.cmp(c.val(v_brightness_149),c.get(c.get(v_lighting_151.get(),S("brightness"))?,S("min"))?)<0.0);if !c.truth(left){B(c.cmp(c.val(v_brightness_149),c.get(c.get(v_lighting_151.get(),S("brightness"))?,S("max"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Teevolution DPI light brightness must be from "),c.get(c.get(v_lighting_151.get(),S("brightness"))?,S("min"))?,S(" to "),c.get(c.get(v_lighting_151.get(),S("brightness"))?,S("max"))?,S(".")])])?);
}}
c.assign(v_encodedBrightness_152,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeDpiLightBrightness")?,U,&[c.val(v_brightness_149)])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_speed_150)])?));if !c.truth(left){B(c.cmp(c.val(v_speed_150),c.get(c.get(v_lighting_151.get(),S("speed"))?,S("min"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_speed_150),c.get(c.get(v_lighting_151.get(),S("speed"))?,S("max"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Teevolution DPI light speed must be from "),c.get(c.get(v_lighting_151.get(),S("speed"))?,S("min"))?,S(" to "),c.get(c.get(v_lighting_151.get(),S("speed"))?,S("max"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_153,true,Some(this),&[v_mode_148,v_encodedBrightness_152,v_speed_150,v_brightness_149])])?)?;
}
Ok(U)
}
// TeevolutionHidClient_setDebounceTime @ 396
fn v_TeevolutionHidClient_setDebounceTime_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_160=Cell::new(U);
store(&v_debounceMs_160,arg(args,0));
{
let v_min_161=Cell::new(U);
let v_max_162=Cell::new(U);
let v_v_163=c.get(c.method(this,S("profile"),&[])?,S("debounce"))?;store(&v_min_161,c.get(v_v_163,S("min"))?);store(&v_max_162,c.get(v_v_163,S("max"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_160.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_160.get(),v_min_161.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_160.get(),v_max_162.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Teevolution model supports a debounce time from "),v_min_161.get(),S(" to "),v_max_162.get(),S(" ms.")])])?);
}}
return Ok(c.wait(c.method(this,S("setVerifiedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("debounceTime"))?,v_debounceMs_160.get(),S("debounce time")])?)?);
}
Ok(U)
}
// callback @ 407
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_165=caps[0];


{
let v_sleepConfirmed_167=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sleepTime"))?,c.val(v_timeout_165)])?)?;
store(&v_sleepConfirmed_167,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("sleepTime"))?,D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_sleepConfirmed_167.get(),c.val(v_timeout_165)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested sleep timeout.")])?);
}}
return Ok(v_sleepConfirmed_167.get());
}
Ok(U)
}
// TeevolutionHidClient_setSleepTimeout @ 403
fn v_TeevolutionHidClient_setSleepTimeout_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timeout_165=c.slot(U);
c.assign(v_timeout_165,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.get(c.method(this,S("profile"),&[])?,S("sleepOptions"))?,S("includes"),&[c.val(v_timeout_165)])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Teevolution sleep timeout.")])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_166,true,Some(this),&[v_timeout_165])])?)?);
}
Ok(U)
}
// callback @ 422
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// TeevolutionHidClient_close @ 416
fn v_TeevolutionHidClient_close_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _='v_opt_169: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_169 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The Teevolution device was closed.")])?])?}};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lcdClockSynced");c.set(obj,key,B(false))?};
if c.truth({let left={let left=c.get(this,S("lcdDevice"))?;if c.truth(left){B(!c.eq(c.get(this,S("lcdDevice"))?,c.get(this,S("device"))?))}else{left}};if c.truth(left){c.get(c.get(this,S("lcdDevice"))?,S("opened"))?}else{left}}){{

let _=c.wait(c.method(c.method(c.get(this,S("lcdDevice"))?,S("close"),&[])?,S("catch"),&[c.func(v_callback_170,false,Some(this),&[])])?)?;
}}
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// TeevolutionHidClient_displayName @ 428
fn v_TeevolutionHidClient_displayName_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_info_172=Cell::new(U);
store(&v_info_172,arg(args,0));
{

return Ok(c.get(c.get(v_info_172.get(),S("profile"))?,S("name"))?);
}
Ok(U)
}
// TeevolutionHidClient_profile @ 431
fn v_TeevolutionHidClient_profile_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("deviceInfo"))?))){{

return Err(c.new_(c.global("Error"),&[S("Read the Teevolution device identity before requesting model capabilities.")])?);
}}
return Ok(c.get(c.get(this,S("deviceInfo"))?,S("profile"))?);
}
Ok(U)
}
// callback @ 442
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_179=Cell::new(U);
store(&v_report_179,arg(args,0));
Ok(B(c.eq(c.get(v_report_179.get(),S("reportId"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_REPORT_ID")?)))
}
// callback @ 440
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_177=Cell::new(U);
store(&v_collection_177,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_177.get(),S("usagePage"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_177.get(),S("usage"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_LCD_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_177.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_178,false,Some(this),&[])])?}else{left}})
}
// TeevolutionHidClient_isLcdClockInterface @ 437
fn v_TeevolutionHidClient_isLcdClockInterface_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_175=Cell::new(U);
store(&v_device_175,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_175.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("teevolution"))?));if c.truth(left){c.method(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_PRODUCT_IDS")?,S("has"),&[c.get(v_device_175.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_175.get(),S("collections"))?,S("some"),&[c.func(v_callback_176,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// callback @ 450
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_183=Cell::new(U);
store(&v_candidate_183,arg(args,0));
Ok({let left={let left={let left=B(!c.eq(v_candidate_183.get(),c.get(this,S("device"))?));if c.truth(left){B(c.eq(c.get(v_candidate_183.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_candidate_183.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("isLcdClockInterface"),&[v_candidate_183.get()])?}else{left}})
}
// TeevolutionHidClient_findLcdClockDevice @ 444
fn v_TeevolutionHidClient_findLcdClockDevice_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_granted_181=Cell::new(U);
if c.truth(c.method(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("isLcdClockInterface"),&[c.get(this,S("device"))?])?){return Ok(c.get(this,S("device"))?);}
store(&v_granted_181,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.get(c.global("navigator"),S("hid"))?}else{left}}){c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?}else{c.list(&[])}});
return Ok({let left=c.method(v_granted_181.get(),S("find"),&[c.func(v_callback_182,false,Some(this),&[])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// TeevolutionHidClient_decodeDpiStageCount @ 455
fn v_TeevolutionHidClient_decodeDpiStageCount_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_185=Cell::new(U);
let v_profile_186=Cell::new(U);
store(&v_raw_185,arg(args,0));
store(&v_profile_186,arg(args,1));
{

return Ok(c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=v_raw_185.get();if left.nil(){c.get(v_profile_186.get(),S("dpiStageCount"))?}else{left}},D(1.0)])?,c.get(v_profile_186.get(),S("dpiStageCount"))?])?);
}
Ok(U)
}
// TeevolutionHidClient_writeDpiStageValue @ 458
fn v_TeevolutionHidClient_writeDpiStageValue_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_188=Cell::new(U);
let v_dpi_189=Cell::new(U);
store(&v_stage_188,arg(args,0));
store(&v_dpi_189,arg(args,1));
{
let v_address_190=Cell::new(U);
let v_confirmed_191=Cell::new(U);
store(&v_address_190,c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("dpiValues"))?,D(c.num(v_stage_188.get())*c.num(D(4.0)))));
let _=c.wait(c.method(this,S("writeFlash"),&[v_address_190.get(),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionEncodeDpi")?,U,&[v_dpi_189.get()])?])?)?;
store(&v_confirmed_191,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeDpi")?,U,&[c.wait(c.method(this,S("readFlash"),&[v_address_190.get(),D(4.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_191.get(),v_dpi_189.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_191.get(),S(" DPI instead of "),v_dpi_189.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_191.get());
}
Ok(U)
}
// callback @ 472
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// TeevolutionHidClient_withDeviceControl @ 466
fn v_TeevolutionHidClient_withDeviceControl_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_193=Cell::new(U);
store(&v_operation_193,arg(args,0));
{

let _=c.wait(c.method(this,S("setDeviceOnline"),&[B(true)])?)?;
{let result=(||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_operation_193.get(),U,&[])?)?));
}Ok(Flow::Next)})();{

let _=c.wait(c.method(c.method(this,S("setDeviceOnline"),&[B(false)])?,S("catch"),&[c.func(v_callback_194,false,Some(this),&[])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 482
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_201=Cell::new(U);
store(&v_resolve_201,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_201.get(),D(10.0)])?)
}
// TeevolutionHidClient_setDeviceOnline @ 475
fn v_TeevolutionHidClient_setDeviceOnline_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_196=Cell::new(U);
store(&v_enabled_196,arg(args,0));
{
let v_response_197=Cell::new(U);
store(&v_response_197,Null);
{let v_attempt_199=Cell::new(U);store(&v_attempt_199,D(0.0));'v_loop_198: while c.truth(B(c.cmp(v_attempt_199.get(),D(20.0))<0.0)){c.step()?;'v_loop_198_next: {{

let _={store(&v_response_197,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildOnlinePayload")?,U,&[v_enabled_196.get()])?])?)?)};
let _=c.method(this,S("assertAccepted"),&[v_response_197.get(),{if c.truth(v_enabled_196.get()){S("host-control entry")}else{S("host-control exit")}}])?;
if c.truth(B(!c.eq(c.get(v_response_197.get(),D(9.0))?,D(1.0)))){break 'v_loop_198;}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_200,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_199.get();let new=c.add(old,D(1.0));store(&v_attempt_199,new);new};}}
if c.truth({let left=B(!c.truth(v_response_197.get()));if !c.truth(left){B(c.eq(c.get(v_response_197.get(),D(9.0))?,D(1.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Teevolution receiver stayed busy.")])?);}
if c.truth({let left=v_enabled_196.get();if c.truth(left){B(!c.eq(c.get(v_response_197.get(),D(5.0))?,D(1.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.method(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("mouseOfflineMessage"),&[c.method(this,S("usesRapidSyncDongle"),&[])?])?])?);
}}
}
Ok(U)
}
// TeevolutionHidClient_usesRapidSyncDongle @ 490
fn v_TeevolutionHidClient_usesRapidSyncDongle_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(62755.0)))){return Ok(B(true));}
if c.truth({let left=c.get(this,S("lcdDevice"))?;if !c.truth(left){c.method(c.load("m_drivers_teevolution_hid",super::m_drivers_teevolution_hid::init,"TeevolutionHidClient")?,S("isLcdClockInterface"),&[c.get(this,S("device"))?])?}else{left}}){return Ok(B(true));}
return Ok({let left=B(c.eq('v_opt_203: {c.get({let optional=c.get(this,S("deviceInfo"))?;if optional.nil(){break 'v_opt_203 U;}optional},S("connection"))?},S("Wireless")));if c.truth(left){B(c.eq(c.get(c.get(this,S("deviceInfo"))?,S("maximumPollingRateHz"))?,D(8000.0)))}else{left}});
}
Ok(U)
}
// TeevolutionHidClient_readFlash @ 498
fn v_TeevolutionHidClient_readFlash_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_205=Cell::new(U);
let v_length_206=Cell::new(U);
store(&v_address_205,arg(args,0));
store(&v_length_206,arg(args,1));
{
let v_result_207=Cell::new(U);
store(&v_result_207,c.new_(c.global("Uint8Array"),&[v_length_206.get()])?);
{let v_offset_209=Cell::new(U);store(&v_offset_209,D(0.0));'v_loop_208: while c.truth(B(c.cmp(v_offset_209.get(),v_length_206.get())<0.0)){c.step()?;'v_loop_208_next: {{
let v_count_210=Cell::new(U);
let v_response_211=Cell::new(U);
let v_chunk_212=Cell::new(U);
store(&v_count_210,c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_length_206.get())-c.num(v_offset_209.get()))])?);
store(&v_response_211,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildReadPayload")?,U,&[c.add(v_address_205.get(),v_offset_209.get()),v_count_210.get()])?])?)?);
store(&v_chunk_212,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionParseReadResponse")?,U,&[v_response_211.get(),c.add(v_address_205.get(),v_offset_209.get()),v_count_210.get()])?);
if c.truth(B(!c.truth(v_chunk_212.get()))){{

let _=c.method(this,S("assertAccepted"),&[v_response_211.get(),S("configuration read")])?;
return Err(c.new_(c.global("Error"),&[S("The Teevolution configuration read response was corrupt.")])?);
}}
let _=c.method(v_result_207.get(),S("set"),&[v_chunk_212.get(),v_offset_209.get()])?;
}}let _={let old=v_offset_209.get();let new=c.add(old,D(10.0));store(&v_offset_209,new);new};}}
return Ok(v_result_207.get());
}
Ok(U)
}
// TeevolutionHidClient_writeCheckedByte @ 512
fn v_TeevolutionHidClient_writeCheckedByte_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_214=Cell::new(U);
let v_value_215=Cell::new(U);
store(&v_address_214,arg(args,0));
store(&v_value_215,arg(args,1));
{

let _=c.wait(c.method(this,S("writeFlash"),&[v_address_214.get(),c.new_(c.global("Uint8Array"),&[c.list(&[v_value_215.get(),D((c.int(D(c.num(D(85.0))-c.num(v_value_215.get())))&c.int(D(255.0)))as f64)])])?])?)?;
}
Ok(U)
}
// callback @ 516
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_217=caps[0];
let v_value_218=caps[1];
let v_label_219=caps[2];


{
let v_confirmed_221=Cell::new(U);
let _=c.wait(c.method(this,S("writeCheckedByte"),&[c.val(v_address_217),c.val(v_value_218)])?)?;
store(&v_confirmed_221,c.get(c.wait(c.method(this,S("readFlash"),&[c.val(v_address_217),D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_221.get(),c.val(v_value_218)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the requested "),c.val(v_label_219),S(".")])])?);}
return Ok(v_confirmed_221.get());
}
Ok(U)
}
// TeevolutionHidClient_setVerifiedByte @ 515
fn v_TeevolutionHidClient_setVerifiedByte_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_217=c.slot(U);
let v_value_218=c.slot(U);
let v_label_219=c.slot(U);
c.assign(v_address_217,arg(args,0));
c.assign(v_value_218,arg(args,1));
c.assign(v_label_219,arg(args,2));
{

return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_220,true,Some(this),&[v_address_217,v_value_218,v_label_219])])?)?);
}
Ok(U)
}
// TeevolutionHidClient_setVerifiedBoolean @ 524
fn v_TeevolutionHidClient_setVerifiedBoolean_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_223=Cell::new(U);
let v_enabled_224=Cell::new(U);
let v_label_225=Cell::new(U);
store(&v_address_223,arg(args,0));
store(&v_enabled_224,arg(args,1));
store(&v_label_225,arg(args,2));
{

return Ok(B(c.eq(c.wait(c.method(this,S("setVerifiedByte"),&[v_address_223.get(),{if c.truth(v_enabled_224.get()){D(1.0)}else{D(0.0)}},v_label_225.get()])?)?,D(1.0))));
}
Ok(U)
}
// TeevolutionHidClient_writeFlash @ 527
fn v_TeevolutionHidClient_writeFlash_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_227=Cell::new(U);
let v_data_228=Cell::new(U);
store(&v_address_227,arg(args,0));
store(&v_data_228,arg(args,1));
{

{let v_offset_230=Cell::new(U);store(&v_offset_230,D(0.0));'v_loop_229: while c.truth(B(c.cmp(v_offset_230.get(),c.get(v_data_228.get(),S("length"))?)<0.0)){c.step()?;'v_loop_229_next: {{
let v_chunk_231=Cell::new(U);
store(&v_chunk_231,c.list(&{let mut v_v_232=Vec::new();v_v_232.extend(c.items(c.method(v_data_228.get(),S("slice"),&[v_offset_230.get(),c.add(v_offset_230.get(),D(10.0))])?)?);v_v_232}));
let _=c.method(this,S("assertAccepted"),&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildWritePayload")?,U,&[c.add(v_address_227.get(),v_offset_230.get()),v_chunk_231.get()])?])?)?,S("configuration write")])?;
}}let _={let old=v_offset_230.get();let new=c.add(old,D(10.0));store(&v_offset_230,new);new};}}
}
Ok(U)
}
// TeevolutionHidClient_query @ 533
fn v_TeevolutionHidClient_query_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_234=Cell::new(U);
let v_parameters_235=Cell::new(U);
store(&v_command_234,arg(args,0));
let v_v_236=arg(args,1);store(&v_parameters_235,if v_v_236.undef(){c.new_(c.global("Uint8Array"),&[])?}else{v_v_236});
{
let v_packet_237=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_parameters_235.get(),S("length"))?,D(10.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("Teevolution queries support at most 10 parameter bytes.")])?);}
store(&v_packet_237,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionBuildSimplePayload")?,U,&[v_command_234.get()])?);
let _={let obj=v_packet_237.get();let key=D(4.0);c.set(obj,key,c.get(v_parameters_235.get(),S("length"))?)?};
let _=c.method(v_packet_237.get(),S("set"),&[v_parameters_235.get(),D(5.0)])?;
let _={let obj=v_packet_237.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionPacketChecksum")?,U,&[v_packet_237.get()])?)?};
return Ok(c.wait(c.method(this,S("exchange"),&[v_packet_237.get()])?)?);
}
Ok(U)
}
// callback @ 550
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_240=caps[0];
let v_reject_246=caps[1];


{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_246),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Teevolution mouse did not answer command 0x"),c.method(c.method(c.val(v_command_240),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 556
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_241=caps[0];
let v_resolve_245=caps[1];
let v_bytes_249=Cell::new(U);
store(&v_bytes_249,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_241)])?;
let _=c.call(c.val(v_resolve_245),U,&[v_bytes_249.get()])?;
}
Ok(U)
}
// callback @ 560
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_241=caps[0];
let v_reject_246=caps[1];
let v_reason_251=Cell::new(U);
store(&v_reason_251,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_241)])?;
let _=c.call(c.val(v_reject_246),U,&[v_reason_251.get()])?;
}
Ok(U)
}
// callback @ 548
fn v_callback_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rejectResponse_242=caps[0];
let v_command_240=caps[1];
let v_timeout_241=caps[2];
let v_resolve_245=c.slot(U);
let v_reject_246=c.slot(U);
c.assign(v_resolve_245,arg(args,0));
c.assign(v_reject_246,arg(args,1));
{

let _={c.assign(v_rejectResponse_242,c.val(v_reject_246))};
let _={c.assign(v_timeout_241,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_247,false,Some(this),&[v_command_240,v_reject_246]),D(1200.0)])?)};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_240)),
(S("resolve"),c.func(v_callback_248,false,Some(this),&[v_timeout_241,v_resolve_245])),
(S("reject"),c.func(v_callback_250,false,Some(this),&[v_timeout_241,v_reject_246]))]))?};
}
Ok(U)
}
// callback @ 566
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// TeevolutionHidClient_exchange @ 542
fn v_TeevolutionHidClient_exchange_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_239=Cell::new(U);
store(&v_packet_239,arg(args,0));
{
let v_command_240=c.slot(U);
let v_timeout_241=c.slot(U);
let v_rejectResponse_242=c.slot(U);
let v_response_243=Cell::new(U);
if c.truth(c.get(this,S("responseWaiter"))?){return Err(c.new_(c.global("Error"),&[S("Another Teevolution request is already in progress.")])?);}
c.assign(v_command_240,c.get(v_packet_239.get(),D(0.0))?);
c.assign(v_timeout_241,D(0.0));
c.assign(v_rejectResponse_242,Null);
store(&v_response_243,c.new_(c.global("Promise"),&[c.func(v_callback_244,false,Some(this),&[v_rejectResponse_242,v_command_240,v_timeout_241])])?);
let _={let _=c.method(v_response_243.get(),S("catch"),&[c.func(v_callback_252,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[v_packet_239.get()])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_253=Cell::new(U);store(&v_error_253,caught);{
let v_detail_254=Cell::new(U);
store(&v_detail_254,{if c.truth(B(c.is_a(v_error_253.get(),c.global("Error")))){c.get(v_error_253.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_253.get()])?}});
let _='v_opt_255: {c.call({let optional=c.val(v_rejectResponse_242);if optional.nil(){break 'v_opt_255 U;}optional},U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write Teevolution report 8. "),v_detail_254.get(),S("")])])?])?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_243.get())?);
}
Ok(U)
}
// TeevolutionHidClient_decodeVersionOptional @ 577
fn v_TeevolutionHidClient_decodeVersionOptional_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_257=Cell::new(U);
let v_response_258=Cell::new(U);
store(&v_label_257,arg(args,0));
store(&v_response_258,arg(args,1));
{

if c.truth({let left=B(!c.truth(v_response_258.get()));if !c.truth(left){B(!c.eq(c.get(v_response_258.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
let _=c.method(this,S("assertAccepted"),&[v_response_258.get(),c.concat(&[S(""),c.method(v_label_257.get(),S("toLowerCase"),&[])?,S(" firmware read")])])?;
return Ok(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeFirmwareVersion")?,U,&[v_label_257.get(),v_response_258.get()])?);
}
Ok(U)
}
// TeevolutionHidClient_assertAccepted @ 583
fn v_TeevolutionHidClient_assertAccepted_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_260=Cell::new(U);
let v_operation_261=Cell::new(U);
store(&v_response_260,arg(args,0));
store(&v_operation_261,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_response_260.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Teevolution receiver rejected the "),v_operation_261.get(),S(" (status "),c.get(v_response_260.get(),D(1.0))?,S(").")])])?);}
}
Ok(U)
}
// callback @ 19
fn v_callback_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_264=Cell::new(U);
store(&v_event_264,arg(args,0));
{
let v_bytes_265=Cell::new(U);
store(&v_bytes_265,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_264.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_264.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_264.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_264.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth({let left=B(c.eq(c.get(v_event_264.get(),S("reportId"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_bytes_265.get(),D(0.0))?,'v_opt_266: {c.get({let optional=c.get(this,S("responseWaiter"))?;if optional.nil(){break 'v_opt_266 U;}optional},S("command"))?}))}else{left}}){{
let v_waiter_267=Cell::new(U);
store(&v_waiter_267,c.get(this,S("responseWaiter"))?);
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_267.get(),S("resolve"),&[v_bytes_265.get()])?;
}}
}
Ok(U)
}
// TeevolutionHidClient_fields @ 0
fn v_TeevolutionHidClient_fields_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lcdClockSynced");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lcdDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_263,false,Some(this),&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
