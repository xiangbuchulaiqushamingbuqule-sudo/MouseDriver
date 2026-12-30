// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/pulsar/pulsar-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_pulsar_pulsar_pro_hid","PulsarProHidClient",{let class=c.class("PulsarProHidClient",U,c.func(v_PulsarProHidClient_fields_199,false,None,&[]),c.func(v_PulsarProHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_PulsarProHidClient_isSupported_3,false,None,&[])),
(false,true,"wired",c.func(v_PulsarProHidClient_wired_11,false,None,&[])),
(false,false,"open",c.func(v_PulsarProHidClient_open_12,true,None,&[])),
(false,false,"describeCollections",c.func(v_PulsarProHidClient_describeCollections_13,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_PulsarProHidClient_readDeviceInfo_14,true,None,&[])),
(false,false,"readStatus",c.func(v_PulsarProHidClient_readStatus_15,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_PulsarProHidClient_getDpiOptions_53,false,None,&[])),
(false,false,"setDpi",c.func(v_PulsarProHidClient_setDpi_57,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_PulsarProHidClient_setDpiStageValue_61,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_PulsarProHidClient_setActiveDpiStage_66,true,None,&[])),
(false,false,"withDpiUpdate",c.func(v_PulsarProHidClient_withDpiUpdate_73,false,None,&[])),
(false,false,"validateDpiStage",c.func(v_PulsarProHidClient_validateDpiStage_78,false,None,&[])),
(false,false,"readDpiConfiguration",c.func(v_PulsarProHidClient_readDpiConfiguration_80,true,None,&[])),
(false,false,"writeDpiStageValue",c.func(v_PulsarProHidClient_writeDpiStageValue_83,true,None,&[])),
(false,false,"setPollingRate",c.func(v_PulsarProHidClient_setPollingRate_95,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_PulsarProHidClient_setLiftOffDistance_98,true,None,&[])),
(false,false,"setMotionSync",c.func(v_PulsarProHidClient_setMotionSync_101,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_PulsarProHidClient_setAngleSnapping_103,true,None,&[])),
(false,false,"setRippleControl",c.func(v_PulsarProHidClient_setRippleControl_105,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_PulsarProHidClient_setPerformanceMode_107,true,None,&[])),
(false,false,"setWheelAcceleration",c.func(v_PulsarProHidClient_setWheelAcceleration_109,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_PulsarProHidClient_setAngleTuning_111,true,None,&[])),
(false,false,"setProfile",c.func(v_PulsarProHidClient_setProfile_114,true,None,&[])),
(false,false,"setLowBatteryWarning",c.func(v_PulsarProHidClient_setLowBatteryWarning_119,true,None,&[])),
(false,false,"setRemoteLedMode",c.func(v_PulsarProHidClient_setRemoteLedMode_122,true,None,&[])),
(false,false,"setDpiLed",c.func(v_PulsarProHidClient_setDpiLed_126,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_PulsarProHidClient_setDebounceTime_131,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_PulsarProHidClient_setSleepTimeout_133,true,None,&[])),
(false,false,"setDongleLed",c.func(v_PulsarProHidClient_setDongleLed_136,true,None,&[])),
(false,false,"close",c.func(v_PulsarProHidClient_close_137,true,None,&[])),
(false,false,"setBoolean",c.func(v_PulsarProHidClient_setBoolean_139,true,None,&[])),
(false,false,"setValue",c.func(v_PulsarProHidClient_setValue_142,true,None,&[])),
(false,false,"query",c.func(v_PulsarProHidClient_query_146,true,None,&[])),
(false,false,"queryOptional",c.func(v_PulsarProHidClient_queryOptional_148,true,None,&[])),
(false,false,"queryParametersOptional",c.func(v_PulsarProHidClient_queryParametersOptional_152,true,None,&[])),
(false,false,"applySettings",c.func(v_PulsarProHidClient_applySettings_159,true,None,&[])),
(false,false,"command",c.func(v_PulsarProHidClient_command_160,true,None,&[])),
(false,false,"exchange",c.func(v_PulsarProHidClient_exchange_175,true,None,&[])),
(false,false,"sleepCode",c.func(v_PulsarProHidClient_sleepCode_191,false,None,&[])),
(false,false,"signalLevel",c.func(v_PulsarProHidClient_signalLevel_193,false,None,&[])),
(false,false,"formatVersion",c.func(v_PulsarProHidClient_formatVersion_196,false,None,&[]))]);class});
c.define("m_drivers_pulsar_pulsar_pro_hid","PulsarProRejectedCommandError",{let class=c.class("PulsarProRejectedCommandError",c.global("Error"),U,c.func(v_PulsarProRejectedCommandError_constructor_204,false,None,&[]),&[]);class});
Ok(U)
}
// PulsarProHidClient_constructor @ 24
fn v_PulsarProHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 35
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_8=Cell::new(U);
store(&v_report_8,arg(args,0));
Ok(B(c.eq(c.get(v_report_8.get(),S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_REPORT_ID")?)))
}
// callback @ 36
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_REPORT_ID")?)))
}
// callback @ 30
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_4=caps[0];
let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left={let left={let left=c.method(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_WIRED_PRODUCT_IDS")?,S("has"),&[c.get(c.val(v_device_4),S("productId"))?])?;if !c.truth(left){{let left=B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_collection_6.get(),S("usage"))?,D(0.0)))}else{left}}}else{left}};if c.truth(left){c.method(c.get(v_collection_6.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_6.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}})
}
// PulsarProHidClient_isSupported @ 27
fn v_PulsarProHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=c.slot(U);
c.assign(v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(c.val(v_device_4),S("vendorId"))?,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_PRODUCT_IDS")?,S("has"),&[c.get(c.val(v_device_4),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(c.val(v_device_4),S("collections"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[v_device_4])])?}else{left}});
}
Ok(U)
}
// PulsarProHidClient_wired @ 38
fn v_PulsarProHidClient_wired_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_WIRED_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// PulsarProHidClient_open @ 41
fn v_PulsarProHidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _={let obj=this;let key=S("explicitlyClosed");c.set(obj,key,B(false))?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// PulsarProHidClient_describeCollections @ 48
fn v_PulsarProHidClient_describeCollections_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Pulsar Pro 64-byte report-0 interface"));
}
Ok(U)
}
// PulsarProHidClient_readDeviceInfo @ 51
fn v_PulsarProHidClient_readDeviceInfo_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.obj(&[(S("cid"),D(0.0)),
(S("mid"),D(0.0)),
(S("type"),{if c.truth(c.get(this,S("wired"))?){D(2.0)}else{D(3.0)}}),
(S("dongleType"),{if c.truth(c.get(this,S("wired"))?){D(255.0)}else{D(5.0)}}),
(S("connection"),{if c.truth(c.get(this,S("wired"))?){S("Wired")}else{S("Wireless")}}),
(S("maximumPollingRateHz"),D(8000.0))]));
}
Ok(U)
}
// callback @ 93
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_17=caps[0];
let v___41=Cell::new(U);
let v_stage_42=Cell::new(U);
store(&v___41,arg(args,0));
store(&v_stage_42,arg(args,1));
Ok(c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[c.val(v_dpi_17),c.add(D(4.0),D(c.num(v_stage_42.get())*c.num(D(4.0))))])?)
}
// PulsarProHidClient_readStatus @ 62
fn v_PulsarProHidClient_readStatus_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_16=Cell::new(U);
let v_dpi_17=c.slot(U);
let v_polling_18=Cell::new(U);
let v_lod_19=Cell::new(U);
let v_motion_20=Cell::new(U);
let v_ripple_21=Cell::new(U);
let v_angle_22=Cell::new(U);
let v_angleTune_23=Cell::new(U);
let v_wheelAcceleration_24=Cell::new(U);
let v_lowBattery_25=Cell::new(U);
let v_remoteLed1_26=Cell::new(U);
let v_remoteLed2_27=Cell::new(U);
let v_dpiLed_28=Cell::new(U);
let v_turbo_29=Cell::new(U);
let v_debounce_30=Cell::new(U);
let v_sleep_31=Cell::new(U);
let v_profile_32=Cell::new(U);
let v_mouseVersion_33=Cell::new(U);
let v_dongleVersion_34=Cell::new(U);
let v_rssi_35=Cell::new(U);
let v_dpiIndex_36=Cell::new(U);
let v_dpiOffset_37=Cell::new(U);
let v_sleepMs_38=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_16,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("battery"))?])?)?);
c.assign(v_dpi_17,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
store(&v_polling_18,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("polling"))?])?)?);
store(&v_lod_19,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lod"))?])?)?);
store(&v_motion_20,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("motionSync"))?])?)?);
store(&v_ripple_21,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("ripple"))?])?)?);
store(&v_angle_22,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("angleSnap"))?])?)?);
store(&v_angleTune_23,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("angleTune"))?])?)?);
store(&v_wheelAcceleration_24,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("wheelAcceleration"))?])?)?);
store(&v_lowBattery_25,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lowBattery"))?])?)?);
store(&v_remoteLed1_26,c.wait(c.method(this,S("queryParametersOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("remoteLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(0.0)])])?])?)?);
store(&v_remoteLed2_27,c.wait(c.method(this,S("queryParametersOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("remoteLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0),D(0.0)])])?])?)?);
store(&v_dpiLed_28,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpiLed"))?])?)?);
store(&v_turbo_29,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("turboMode"))?,D(1500.0)])?)?);
store(&v_debounce_30,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("debounce"))?,D(1500.0)])?)?);
store(&v_sleep_31,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("powerSaving"))?,D(1500.0)])?)?);
store(&v_profile_32,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("profile"))?,D(1500.0)])?)?);
store(&v_mouseVersion_33,c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("mouseVersion"))?])?)?);
store(&v_dongleVersion_34,{if c.truth(c.get(this,S("wired"))?){Null}else{c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dongleVersion"))?])?)?}});
store(&v_rssi_35,{if c.truth(c.get(this,S("wired"))?){Null}else{c.wait(c.method(this,S("queryOptional"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("rssi"))?])?)?}});
store(&v_dpiIndex_36,c.get(c.val(v_dpi_17),D(3.0))?);
store(&v_dpiOffset_37,c.add(D(4.0),D(c.num(v_dpiIndex_36.get())*c.num(D(4.0)))));
store(&v_sleepMs_38,{if c.truth(v_sleep_31.get()){c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint32LE")?,U,&[v_sleep_31.get(),D(2.0)])?}else{D(0.0)}});
return Ok({let v_obj_39=c.obj(&[]);c.set(v_obj_39,S("brand"),S("Pulsar"))?;
c.set(v_obj_39,S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Pulsar Pro Mouse")}else{left}})?;
c.set(v_obj_39,S("batteryPercent"),{if c.truth(B(c.eq(c.get(v_battery_16.get(),D(0.0))?,c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("battery"))?))){c.method(c.global("Math"),S("min"),&[{let left=c.get(v_battery_16.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(100.0)])?}else{Null}})?;
c.set(v_obj_39,S("batteryState"),{if c.truth(B(c.eq(c.get(v_battery_16.get(),D(6.0))?,D(1.0)))){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_39,S("dpi"),c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[c.val(v_dpi_17),v_dpiOffset_37.get()])?)?;
c.set(v_obj_39,S("dpiStages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(c.val(v_dpi_17),D(2.0))?)]),c.func(v_callback_40,false,Some(this),&[v_dpi_17])])?)?;
c.set(v_obj_39,S("activeDpiStage"),v_dpiIndex_36.get())?;
c.set(v_obj_39,S("pollingRateHz"),c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_polling_18.get(),D(2.0)])?)?;
c.set(v_obj_39,S("activeProfile"),{if c.truth(v_profile_32.get()){c.add({let left=c.get(v_profile_32.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(1.0))}else{Null}})?;
c.set(v_obj_39,S("connectionType"),{if c.truth(c.get(this,S("wired"))?){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_39,S("connectionDetail"),c.concat(&[S("PID 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S(" · Pulsar Pro protocol · "),{if c.truth(c.get(this,S("wired"))?){S("Wired")}else{S("Wireless")}},S("")]))?;
c.copy(v_obj_39,{if c.truth(c.get(this,S("wired"))?){c.obj(&[(S("supportedPollingRates"),c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]))])}else{c.obj(&[])}})?;
c.set(v_obj_39,S("ui"),{let v_obj_43=c.obj(&[]);c.copy(v_obj_43,{if c.truth(c.get(this,S("wired"))?){c.obj(&[(S("family"),S("pulsar")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSignalCard"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_43,S("dpiStageEditor"),c.obj(&[(S("maxStages"),D(6.0)),
(S("countEditable"),B(false)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(32000.0)),
(S("stepDpi"),D(50.0))]))?;v_obj_43})?;
c.set(v_obj_39,S("signalStrength"),c.method(this,S("signalLevel"),&['v_opt_44: {c.get({let optional=v_rssi_35.get();if optional.nil(){break 'v_opt_44 U;}optional},D(1.0))?}])?)?;
c.set(v_obj_39,S("debounceMs"),{let left='v_opt_45: {c.get({let optional=v_debounce_30.get();if optional.nil(){break 'v_opt_45 U;}optional},D(2.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("motionSync"),{if c.truth(v_motion_20.get()){B(c.eq(c.get(v_motion_20.get(),D(2.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_39,S("sleepTimeout"),{if c.truth(v_sleep_31.get()){c.method(this,S("sleepCode"),&[v_sleepMs_38.get()])?}else{Null}})?;
c.set(v_obj_39,S("angleSnapping"),{if c.truth(v_angle_22.get()){B(c.eq(c.get(v_angle_22.get(),D(2.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_39,S("angleTuning"),{if c.truth(v_angleTune_23.get()){c.get(c.new_(c.global("Int8Array"),&[c.list(&[c.get(v_angleTune_23.get(),D(2.0))?])])?,D(0.0))?}else{Null}})?;
c.set(v_obj_39,S("wheelAcceleration"),{if c.truth(v_wheelAcceleration_24.get()){B(c.eq(c.get(v_wheelAcceleration_24.get(),D(2.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_39,S("lowBatteryWarning"),{let left='v_opt_46: {c.get({let optional=v_lowBattery_25.get();if optional.nil(){break 'v_opt_46 U;}optional},D(2.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("remoteLedMode1"),{let left='v_opt_47: {c.get({let optional=v_remoteLed1_26.get();if optional.nil(){break 'v_opt_47 U;}optional},D(3.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("remoteLedMode2"),{let left='v_opt_48: {c.get({let optional=v_remoteLed2_27.get();if optional.nil(){break 'v_opt_48 U;}optional},D(3.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("dpiLedMode"),{let left='v_opt_49: {c.get({let optional=v_dpiLed_28.get();if optional.nil(){break 'v_opt_49 U;}optional},D(2.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("dpiLedBrightness"),{let left='v_opt_50: {c.get({let optional=v_dpiLed_28.get();if optional.nil(){break 'v_opt_50 U;}optional},D(3.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("dpiLedSpeed"),{let left='v_opt_51: {c.get({let optional=v_dpiLed_28.get();if optional.nil(){break 'v_opt_51 U;}optional},D(4.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_39,S("rippleControl"),{if c.truth(v_ripple_21.get()){B(c.eq(c.get(v_ripple_21.get(),D(2.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_39,S("performanceMode"),{if c.truth(v_turbo_29.get()){B(c.eq(c.get(v_turbo_29.get(),D(2.0))?,D(1.0)))}else{Null}})?;
c.set(v_obj_39,S("liftOffDistance"),{if c.truth(B(c.eq(c.get(v_lod_19.get(),D(2.0))?,D(1.0)))){S("Low")}else{{if c.truth(B(c.eq(c.get(v_lod_19.get(),D(2.0))?,D(2.0)))){S("Medium")}else{{if c.truth(B(c.eq(c.get(v_lod_19.get(),D(2.0))?,D(3.0)))){S("High")}else{Null}}}}}})?;
c.set(v_obj_39,S("firmware"),c.list(&{let mut v_v_52=Vec::new();v_v_52.push({if c.truth(v_mouseVersion_33.get()){c.method(this,S("formatVersion"),&[S("Mouse"),v_mouseVersion_33.get()])?}else{S("Mouse firmware unavailable")}});v_v_52.extend(c.items({if c.truth(c.get(this,S("wired"))?){c.list(&[])}else{c.list(&[{if c.truth(v_dongleVersion_34.get()){c.method(this,S("formatVersion"),&[S("Dongle"),v_dongleVersion_34.get()])?}else{S("Dongle firmware unavailable")}}])}})?);v_v_52}))?;v_obj_39});
}
Ok(U)
}
// PulsarProHidClient_getDpiOptions @ 128
fn v_PulsarProHidClient_getDpiOptions_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_54=Cell::new(U);
store(&v_values_54,c.list(&[]));
{let v_dpi_56=Cell::new(U);store(&v_dpi_56,D(50.0));'v_loop_55: while c.truth(B(c.cmp(v_dpi_56.get(),D(32000.0))<=0.0)){c.step()?;'v_loop_55_next: {let _=c.method(v_values_54.get(),S("push"),&[v_dpi_56.get()])?;}let _={let old=v_dpi_56.get();let new=c.add(old,D(50.0));store(&v_dpi_56,new);new};}}
return Ok(v_values_54.get());
}
Ok(U)
}
// callback @ 137
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_58=caps[0];


{
let v_current_60=Cell::new(U);
store(&v_current_60,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[v_current_60.get(),c.get(v_current_60.get(),D(3.0))?,c.val(v_value_58)])?)?);
}
Ok(U)
}
// PulsarProHidClient_setDpi @ 134
fn v_PulsarProHidClient_setDpi_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_58=c.slot(U);
c.assign(v_value_58,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[c.val(v_value_58)])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Pulsar Pro DPI value.")])?);}
return Ok(c.wait(c.method(this,S("withDpiUpdate"),&[c.func(v_callback_59,true,Some(this),&[v_value_58])])?)?);
}
Ok(U)
}
// callback @ 147
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_62=caps[0];
let v_value_63=caps[1];


{
let v_current_65=Cell::new(U);
store(&v_current_65,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
if c.truth(B(c.cmp(c.val(v_stage_62),c.get(v_current_65.get(),D(2.0))?)>=0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),c.val(v_stage_62),S(" is outside this mouse's "),c.get(v_current_65.get(),D(2.0))?,S("-stage cycle.")])])?);}
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[v_current_65.get(),c.val(v_stage_62),c.val(v_value_63)])?)?);
}
Ok(U)
}
// PulsarProHidClient_setDpiStageValue @ 143
fn v_PulsarProHidClient_setDpiStageValue_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_62=c.slot(U);
let v_value_63=c.slot(U);
c.assign(v_stage_62,arg(args,0));
c.assign(v_value_63,arg(args,1));
{

let _=c.method(this,S("validateDpiStage"),&[c.val(v_stage_62)])?;
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[c.val(v_value_63)])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Pulsar Pro DPI value.")])?);}
return Ok(c.wait(c.method(this,S("withDpiUpdate"),&[c.func(v_callback_64,true,Some(this),&[v_stage_62,v_value_63])])?)?);
}
Ok(U)
}
// callback @ 157
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_67=caps[0];


{
let v_current_69=Cell::new(U);
let v_stageCount_70=Cell::new(U);
let v_confirmed_71=Cell::new(U);
store(&v_current_69,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
store(&v_stageCount_70,c.get(v_current_69.get(),D(2.0))?);
if c.truth(B(c.cmp(c.val(v_stage_67),v_stageCount_70.get())>=0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),c.val(v_stage_67),S(" is outside this mouse's "),v_stageCount_70.get(),S("-stage cycle.")])])?);}
let _=c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpi"))?,c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_72=Vec::new();v_v_72.push(D(1.0));v_v_72.push(v_stageCount_70.get());v_v_72.push(c.val(v_stage_67));v_v_72.extend(c.items(c.method(v_current_69.get(),S("slice"),&[D(4.0),c.add(D(4.0),D(c.num(v_stageCount_70.get())*c.num(D(4.0))))])?)?);v_v_72})])?])?)?;
let _=c.wait(c.method(this,S("applySettings"),&[])?)?;
store(&v_confirmed_71,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_71.get(),D(3.0))?,c.val(v_stage_67)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.get(v_confirmed_71.get(),D(3.0))?,S(" instead of "),c.val(v_stage_67),S(".")])])?);}
return Ok(c.val(v_stage_67));
}
Ok(U)
}
// PulsarProHidClient_setActiveDpiStage @ 155
fn v_PulsarProHidClient_setActiveDpiStage_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_67=c.slot(U);
c.assign(v_stage_67,arg(args,0));
{

let _=c.method(this,S("validateDpiStage"),&[c.val(v_stage_67)])?;
return Ok(c.wait(c.method(this,S("withDpiUpdate"),&[c.func(v_callback_68,true,Some(this),&[v_stage_67])])?)?);
}
Ok(U)
}
// callback @ 173
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 173
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// PulsarProHidClient_withDpiUpdate @ 170
fn v_PulsarProHidClient_withDpiUpdate_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_update_74=Cell::new(U);
store(&v_update_74,arg(args,0));
{
let v_result_75=Cell::new(U);
store(&v_result_75,c.method(c.get(this,S("dpiUpdateQueue"))?,S("then"),&[v_update_74.get()])?);
let _={let obj=this;let key=S("dpiUpdateQueue");c.set(obj,key,c.method(v_result_75.get(),S("then"),&[c.func(v_callback_76,false,Some(this),&[]),c.func(v_callback_77,false,Some(this),&[])])?)?};
return Ok(v_result_75.get());
}
Ok(U)
}
// PulsarProHidClient_validateDpiStage @ 176
fn v_PulsarProHidClient_validateDpiStage_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_79=Cell::new(U);
store(&v_stage_79,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_79.get()])?));if !c.truth(left){B(c.cmp(v_stage_79.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_79.get(),D(6.0))>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("DPI stage must be an index from 0 to 5.")])?);}
}
Ok(U)
}
// PulsarProHidClient_readDpiConfiguration @ 180
fn v_PulsarProHidClient_readDpiConfiguration_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_current_81=Cell::new(U);
let v_stageCount_82=Cell::new(U);
store(&v_current_81,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpi"))?])?)?);
store(&v_stageCount_82,{let left=c.get(v_current_81.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left={let left={let left=B(c.cmp(v_stageCount_82.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_stageCount_82.get(),D(6.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_current_81.get(),S("length"))?,c.add(D(4.0),D(c.num(v_stageCount_82.get())*c.num(D(4.0)))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_current_81.get(),D(3.0))?,v_stageCount_82.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Pulsar Pro mouse reported an invalid DPI stage configuration.")])?);
}}
return Ok(v_current_81.get());
}
Ok(U)
}
// PulsarProHidClient_writeDpiStageValue @ 188
fn v_PulsarProHidClient_writeDpiStageValue_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_84=Cell::new(U);
let v_stage_85=Cell::new(U);
let v_value_86=Cell::new(U);
store(&v_current_84,arg(args,0));
store(&v_stage_85,arg(args,1));
store(&v_value_86,arg(args,2));
{
let v_stageCount_87=Cell::new(U);
let v_activeStage_88=Cell::new(U);
let v_stages_89=Cell::new(U);
let v_offset_90=Cell::new(U);
let v_confirmed_91=Cell::new(U);
let v_confirmedOffset_92=Cell::new(U);
let v_confirmedValue_93=Cell::new(U);
store(&v_stageCount_87,c.get(v_current_84.get(),D(2.0))?);
store(&v_activeStage_88,c.get(v_current_84.get(),D(3.0))?);
store(&v_stages_89,c.method(v_current_84.get(),S("slice"),&[D(4.0),c.add(D(4.0),D(c.num(v_stageCount_87.get())*c.num(D(4.0))))])?);
store(&v_offset_90,D(c.num(v_stage_85.get())*c.num(D(4.0))));
let _={let obj=v_stages_89.get();let key=v_offset_90.get();c.set(obj,key,D((c.int(v_value_86.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_stages_89.get();let key=c.add(v_offset_90.get(),D(1.0));c.set(obj,key,D((c.int(v_value_86.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_stages_89.get();let key=c.add(v_offset_90.get(),D(2.0));c.set(obj,key,D((c.int(v_value_86.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_stages_89.get();let key=c.add(v_offset_90.get(),D(3.0));c.set(obj,key,D((c.int(v_value_86.get())>>(c.int(D(8.0))&31))as f64))?};
let _=c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpi"))?,c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_94=Vec::new();v_v_94.push(D(1.0));v_v_94.push(v_stageCount_87.get());v_v_94.push(v_activeStage_88.get());v_v_94.extend(c.items(v_stages_89.get())?);v_v_94})])?])?)?;
let _=c.wait(c.method(this,S("applySettings"),&[])?)?;
store(&v_confirmed_91,c.wait(c.method(this,S("readDpiConfiguration"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_91.get(),D(3.0))?,v_activeStage_88.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse changed the active DPI stage while editing its value.")])?);}
store(&v_confirmedOffset_92,c.add(D(4.0),D(c.num(v_stage_85.get())*c.num(D(4.0)))));
store(&v_confirmedValue_93,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_confirmed_91.get(),v_confirmedOffset_92.get()])?);
if c.truth({let left=B(!c.eq(v_confirmedValue_93.get(),v_value_86.get()));if !c.truth(left){B(!c.eq(c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[v_confirmed_91.get(),c.add(v_confirmedOffset_92.get(),D(2.0))])?,v_value_86.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep "),v_value_86.get(),S(" DPI on both axes of stage "),v_stage_85.get(),S(".")])])?);
}}
return Ok(v_confirmedValue_93.get());
}
Ok(U)
}
// PulsarProHidClient_setPollingRate @ 209
fn v_PulsarProHidClient_setPollingRate_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_96=Cell::new(U);
store(&v_value_96,arg(args,0));
{
let v_confirmed_97=Cell::new(U);
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("polling"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_value_96.get())&c.int(D(255.0)))as f64),D((c.int(v_value_96.get())>>(c.int(D(8.0))&31))as f64)])])?])?)?;
store(&v_confirmed_97,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint16LE")?,U,&[c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("polling"))?])?)?,D(2.0)])?);
if c.truth(B(!c.eq(v_confirmed_97.get(),v_value_96.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_97.get(),S(" Hz instead of "),v_value_96.get(),S(" Hz.")])])?);}
return Ok(v_confirmed_97.get());
}
Ok(U)
}
// PulsarProHidClient_setLiftOffDistance @ 216
fn v_PulsarProHidClient_setLiftOffDistance_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_99=Cell::new(U);
store(&v_value_99,arg(args,0));
{
let v_encoded_100=Cell::new(U);
store(&v_encoded_100,c.get(c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(2.0)),
(S("High"),D(3.0))]),v_value_99.get())?);
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lod"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_encoded_100.get()])])?])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lod"))?])?)?,D(2.0))?,v_encoded_100.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested lift-off distance.")])?);}
return Ok(v_value_99.get());
}
Ok(U)
}
// PulsarProHidClient_setMotionSync @ 223
fn v_PulsarProHidClient_setMotionSync_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_102=Cell::new(U);
store(&v_enabled_102,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("motionSync"))?,v_enabled_102.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_setAngleSnapping @ 224
fn v_PulsarProHidClient_setAngleSnapping_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_104=Cell::new(U);
store(&v_enabled_104,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("angleSnap"))?,v_enabled_104.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_setRippleControl @ 225
fn v_PulsarProHidClient_setRippleControl_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_106=Cell::new(U);
store(&v_enabled_106,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("ripple"))?,v_enabled_106.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_setPerformanceMode @ 226
fn v_PulsarProHidClient_setPerformanceMode_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_108=Cell::new(U);
store(&v_enabled_108,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("turboMode"))?,v_enabled_108.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_setWheelAcceleration @ 227
fn v_PulsarProHidClient_setWheelAcceleration_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_110=Cell::new(U);
store(&v_enabled_110,arg(args,0));
{

return Ok(c.wait(c.method(this,S("setBoolean"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("wheelAcceleration"))?,v_enabled_110.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_setAngleTuning @ 228
fn v_PulsarProHidClient_setAngleTuning_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_112=Cell::new(U);
store(&v_value_112,arg(args,0));
{
let v_confirmed_113=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_112.get()])?));if !c.truth(left){B(c.cmp(v_value_112.get(),D(-c.num(D(30.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_112.get(),D(30.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Angle tuning must be between -30° and 30°.")])?);}
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("angleTune"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_value_112.get())&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_113,c.get(c.new_(c.global("Int8Array"),&[c.list(&[c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("angleTune"))?])?)?,D(2.0))?])])?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_113.get(),v_value_112.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_113.get(),S("° instead of "),v_value_112.get(),S("°.")])])?);}
return Ok(v_confirmed_113.get());
}
Ok(U)
}
// callback @ 241
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_118=Cell::new(U);
store(&v_resolve_118,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_118.get(),D(1000.0)])?)
}
// PulsarProHidClient_setProfile @ 237
fn v_PulsarProHidClient_setProfile_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_115=Cell::new(U);
store(&v_profile_115,arg(args,0));
{
let v_confirmed_116=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_115.get()])?));if !c.truth(left){B(c.cmp(v_profile_115.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_115.get(),D(6.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Choose a profile from 1 to 6.")])?);}
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("profile"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(c.num(v_profile_115.get())-c.num(D(1.0)))])])?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_117,false,Some(this),&[])])?)?;
store(&v_confirmed_116,c.add(c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("profile"))?])?)?,D(2.0))?,D(1.0)));
if c.truth(B(!c.eq(v_confirmed_116.get(),v_profile_115.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on profile "),v_confirmed_116.get(),S(".")])])?);}
return Ok(v_confirmed_116.get());
}
Ok(U)
}
// PulsarProHidClient_setLowBatteryWarning @ 247
fn v_PulsarProHidClient_setLowBatteryWarning_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_120=Cell::new(U);
store(&v_value_120,arg(args,0));
{
let v_confirmed_121=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_120.get()])?));if !c.truth(left){B(c.cmp(v_value_120.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_120.get(),D(30.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Low-battery warning must be between 0% and 30%.")])?);}
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lowBattery"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_value_120.get()])])?])?)?;
store(&v_confirmed_121,c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("lowBattery"))?])?)?,D(2.0))?);
if c.truth(B(!c.eq(v_confirmed_121.get(),v_value_120.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The receiver kept its warning at "),v_confirmed_121.get(),S("%.")])])?);}
return Ok(v_confirmed_121.get());
}
Ok(U)
}
// PulsarProHidClient_setRemoteLedMode @ 256
fn v_PulsarProHidClient_setRemoteLedMode_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_123=Cell::new(U);
let v_mode_124=Cell::new(U);
store(&v_channel_123,arg(args,0));
store(&v_mode_124,arg(args,1));
{
let v_confirmed_125=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_mode_124.get()])?));if !c.truth(left){B(c.cmp(v_mode_124.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_124.get(),D(4.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unsupported remote LED mode.")])?);}
let _=c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("remoteLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_channel_123.get(),D(1.0),v_mode_124.get()])])?])?)?;
let _=c.wait(c.method(this,S("applySettings"),&[])?)?;
store(&v_confirmed_125,c.get(c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("remoteLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_channel_123.get(),D(0.0)])])?])?)?,D(3.0))?);
if c.truth(B(!c.eq(v_confirmed_125.get(),v_mode_124.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Remote LED "),c.add(v_channel_123.get(),D(1.0)),S(" kept mode "),v_confirmed_125.get(),S(".")])])?);}
return Ok(v_confirmed_125.get());
}
Ok(U)
}
// PulsarProHidClient_setDpiLed @ 266
fn v_PulsarProHidClient_setDpiLed_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_127=Cell::new(U);
let v_brightness_128=Cell::new(U);
let v_speed_129=Cell::new(U);
store(&v_mode_127,arg(args,0));
store(&v_brightness_128,arg(args,1));
store(&v_speed_129,arg(args,2));
{
let v_confirmed_130=Cell::new(U);
if c.truth({let left={let left={let left={let left={let left={let left=B(!c.truth(c.method(c.list(&[v_mode_127.get(),v_brightness_128.get(),v_speed_129.get()]),S("every"),&[c.get(c.global("Number"),S("isInteger"))?])?));if !c.truth(left){B(c.cmp(v_mode_127.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_mode_127.get(),D(4.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_brightness_128.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_brightness_128.get(),D(255.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_speed_129.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_speed_129.get(),D(20.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid DPI LED setting.")])?);
}}
let _=c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpiLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0),v_mode_127.get(),v_brightness_128.get(),v_speed_129.get()])])?])?)?;
let _=c.wait(c.method(this,S("applySettings"),&[])?)?;
store(&v_confirmed_130,c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("dpiLed"))?])?)?);
if c.truth({let left={let left=B(!c.eq(c.get(v_confirmed_130.get(),D(2.0))?,v_mode_127.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_130.get(),D(3.0))?,v_brightness_128.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_130.get(),D(4.0))?,v_speed_129.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The receiver did not confirm the DPI LED settings.")])?);
}}
}
Ok(U)
}
// PulsarProHidClient_setDebounceTime @ 277
fn v_PulsarProHidClient_setDebounceTime_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_132=Cell::new(U);
store(&v_value_132,arg(args,0));
{

let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("debounce"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_value_132.get()])])?])?)?;
return Ok(c.get(c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("debounce"))?])?)?,D(2.0))?);
}
Ok(U)
}
// PulsarProHidClient_setSleepTimeout @ 281
fn v_PulsarProHidClient_setSleepTimeout_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_134=Cell::new(U);
store(&v_code_134,arg(args,0));
{
let v_milliseconds_135=Cell::new(U);
store(&v_milliseconds_135,c.get(c.obj(&[(S("1"),D(10000.0)),
(S("3"),D(30000.0)),
(S("6"),D(60000.0)),
(S("12"),D(120000.0)),
(S("30"),D(300000.0)),
(S("60"),D(600000.0)),
(S("180"),D(1800000.0))]),v_code_134.get())?);
if c.truth(B(!c.truth(v_milliseconds_135.get()))){return Err(c.new_(c.global("Error"),&[S("Unsupported Pulsar Pro sleep timeout.")])?);}
let _=c.wait(c.method(this,S("setValue"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("powerSaving"))?,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"uint32LE")?,U,&[v_milliseconds_135.get()])?])?)?;
return Ok({let left=c.method(this,S("sleepCode"),&[c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"readUint32LE")?,U,&[c.wait(c.method(this,S("query"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("powerSaving"))?])?)?,D(2.0)])?])?;if left.nil(){v_code_134.get()}else{left}});
}
Ok(U)
}
// PulsarProHidClient_setDongleLed @ 288
fn v_PulsarProHidClient_setDongleLed_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Err(c.new_(c.global("Error"),&[S("This Pro receiver uses separate remote LED modes.")])?);
}
Ok(U)
}
// PulsarProHidClient_close @ 291
fn v_PulsarProHidClient_close_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("explicitlyClosed");c.set(obj,key,B(true))?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _='v_opt_138: {{let recv=c.get(this,S("waiter"))?;if recv.nil(){break 'v_opt_138 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The Pulsar Pro receiver was closed.")])?])?}};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// PulsarProHidClient_setBoolean @ 299
fn v_PulsarProHidClient_setBoolean_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_140=Cell::new(U);
let v_enabled_141=Cell::new(U);
store(&v_command_140,arg(args,0));
store(&v_enabled_141,arg(args,1));
{

let _=c.wait(c.method(this,S("setValue"),&[v_command_140.get(),c.new_(c.global("Uint8Array"),&[c.list(&[{if c.truth(v_enabled_141.get()){D(1.0)}else{D(0.0)}}])])?])?)?;
return Ok(B(c.eq(c.get(c.wait(c.method(this,S("query"),&[v_command_140.get()])?)?,D(2.0))?,D(1.0))));
}
Ok(U)
}
// PulsarProHidClient_setValue @ 303
fn v_PulsarProHidClient_setValue_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_143=Cell::new(U);
let v_value_144=Cell::new(U);
store(&v_command_143,arg(args,0));
store(&v_value_144,arg(args,1));
{

let _=c.wait(c.method(this,S("command"),&[v_command_143.get(),c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_145=Vec::new();v_v_145.push(D(1.0));v_v_145.extend(c.items(v_value_144.get())?);v_v_145})])?])?)?;
let _=c.wait(c.method(this,S("applySettings"),&[])?)?;
}
Ok(U)
}
// PulsarProHidClient_query @ 307
fn v_PulsarProHidClient_query_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_147=Cell::new(U);
store(&v_command_147,arg(args,0));
{

return Ok(c.wait(c.method(this,S("command"),&[v_command_147.get(),c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0)])])?])?)?);
}
Ok(U)
}
// PulsarProHidClient_queryOptional @ 310
fn v_PulsarProHidClient_queryOptional_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_149=Cell::new(U);
let v_timeoutMs_150=Cell::new(U);
store(&v_command_149,arg(args,0));
let v_v_151=arg(args,1);store(&v_timeoutMs_150,if v_v_151.undef(){D(500.0)}else{v_v_151});
{

return Ok(c.wait(c.method(this,S("queryParametersOptional"),&[v_command_149.get(),c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0)])])?,v_timeoutMs_150.get()])?)?);
}
Ok(U)
}
// PulsarProHidClient_queryParametersOptional @ 313
fn v_PulsarProHidClient_queryParametersOptional_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_153=Cell::new(U);
let v_parameters_154=Cell::new(U);
let v_timeoutMs_155=Cell::new(U);
store(&v_command_153,arg(args,0));
store(&v_parameters_154,arg(args,1));
let v_v_156=arg(args,2);store(&v_timeoutMs_155,if v_v_156.undef(){D(500.0)}else{v_v_156});
{
let v_key_157=Cell::new(U);
store(&v_key_157,c.concat(&[S(""),v_command_153.get(),S(":"),c.method(c.method(c.global("Array"),S("from"),&[v_parameters_154.get()])?,S("join"),&[S(",")])?,S("")]));
if c.truth(c.method(c.get(this,S("unsupportedQueries"))?,S("has"),&[v_key_157.get()])?){return Ok(Null);}
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("command"),&[v_command_153.get(),v_parameters_154.get(),v_timeoutMs_155.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_158=Cell::new(U);store(&v_error_158,caught);{

if c.truth(B(c.is_a(v_error_158.get(),c.load("m_drivers_pulsar_pulsar_pro_hid",super::m_drivers_pulsar_pulsar_pro_hid::init,"PulsarProRejectedCommandError")?))){let _=c.method(c.get(this,S("unsupportedQueries"))?,S("add"),&[v_key_157.get()])?;}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// PulsarProHidClient_applySettings @ 326
fn v_PulsarProHidClient_applySettings_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("wired"))?))){let _=c.wait(c.method(this,S("command"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_COMMAND")?,S("saveAllow"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0)])])?])?)?;}
}
Ok(U)
}
// callback @ 333
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 334
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_releaseQueue_166=caps[0];
let v_resolve_169=Cell::new(U);
store(&v_resolve_169,arg(args,0));
{

let _={c.assign(v_releaseQueue_166,v_resolve_169.get())};
}
Ok(U)
}
// callback @ 343
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_174=Cell::new(U);
store(&v_resolve_174,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_174.get(),D(50.0)])?)
}
// PulsarProHidClient_command @ 331
fn v_PulsarProHidClient_command_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_161=Cell::new(U);
let v_parameters_162=Cell::new(U);
let v_timeoutMs_163=Cell::new(U);
store(&v_command_161,arg(args,0));
store(&v_parameters_162,arg(args,1));
let v_v_164=arg(args,2);store(&v_timeoutMs_163,if v_v_164.undef(){D(1500.0)}else{v_v_164});
{
let v_previous_165=Cell::new(U);
let v_releaseQueue_166=c.slot(U);
store(&v_previous_165,c.get(this,S("commandQueue"))?);
c.assign(v_releaseQueue_166,c.func(v_callback_167,false,Some(this),&[]));
let _={let obj=this;let key=S("commandQueue");c.set(obj,key,c.new_(c.global("Promise"),&[c.func(v_callback_168,false,Some(this),&[v_releaseQueue_166])])?)?};
let _=c.wait(v_previous_165.get())?;
{let result=(||->Result<Flow,V>{{

{let v_attempt_171=Cell::new(U);store(&v_attempt_171,D(0.0));'v_loop_170: while c.truth(B(c.cmp(v_attempt_171.get(),D(8.0))<0.0)){c.step()?;'v_loop_170_next: {{
let v_response_172=Cell::new(U);
store(&v_response_172,c.wait(c.method(this,S("exchange"),&[v_command_161.get(),v_parameters_162.get(),v_timeoutMs_163.get()])?)?);
if c.truth(B(!c.eq(c.get(v_response_172.get(),D(0.0))?,D(167.0)))){return Ok(Flow::Return(v_response_172.get()));}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_173,false,Some(this),&[])])?)?;
}}let _={let old=v_attempt_171.get();let new=c.add(old,D(1.0));store(&v_attempt_171,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar Pro receiver stayed busy on command 0x"),c.method(v_command_161.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}Ok(Flow::Next)})();{

let _=c.call(c.val(v_releaseQueue_166),U,&[])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 362
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_176=caps[0];
let v_reject_183=caps[1];


{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_183),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Pulsar Pro receiver did not answer command 0x"),c.method(c.val(v_command_176),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 368
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_184=caps[0];
let v_resolve_182=caps[1];
let v_data_187=Cell::new(U);
store(&v_data_187,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_184)])?;
let _=c.call(c.val(v_resolve_182),U,&[v_data_187.get()])?;
}
Ok(U)
}
// callback @ 372
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_184=caps[0];
let v_reject_183=caps[1];
let v_error_189=Cell::new(U);
store(&v_error_189,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_184)])?;
let _=c.call(c.val(v_reject_183),U,&[v_error_189.get()])?;
}
Ok(U)
}
// callback @ 361
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_176=caps[0];
let v_timeoutMs_178=caps[1];
let v_resolve_182=c.slot(U);
let v_reject_183=c.slot(U);
c.assign(v_resolve_182,arg(args,0));
c.assign(v_reject_183,arg(args,1));
{
let v_timeout_184=c.slot(U);
c.assign(v_timeout_184,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_185,false,Some(this),&[v_command_176,v_reject_183]),c.val(v_timeoutMs_178)])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_176)),
(S("resolve"),c.func(v_callback_186,false,Some(this),&[v_timeout_184,v_resolve_182])),
(S("reject"),c.func(v_callback_188,false,Some(this),&[v_timeout_184,v_reject_183]))]))?};
}
Ok(U)
}
// PulsarProHidClient_exchange @ 351
fn v_PulsarProHidClient_exchange_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_176=c.slot(U);
let v_parameters_177=Cell::new(U);
let v_timeoutMs_178=c.slot(U);
c.assign(v_command_176,arg(args,0));
store(&v_parameters_177,arg(args,1));
c.assign(v_timeoutMs_178,arg(args,2));
{
let v_packet_179=Cell::new(U);
let v_response_180=Cell::new(U);
if c.truth(c.get(this,S("waiter"))?){return Err(c.new_(c.global("Error"),&[S("Another Pulsar Pro request is already in progress.")])?);}
if c.truth(c.get(this,S("explicitlyClosed"))?){return Err(c.new_(c.global("Error"),&[S("The Pulsar Pro receiver was closed.")])?);}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(this,S("open"),&[])?)?;}
store(&v_packet_179,c.new_(c.global("Uint8Array"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_REPORT_LENGTH")?])?);
let _={let obj=v_packet_179.get();let key=D(0.0);c.set(obj,key,c.val(v_command_176))?};
let _=c.method(v_packet_179.get(),S("set"),&[c.method(v_parameters_177.get(),S("slice"),&[D(0.0),D(c.num(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_REPORT_LENGTH")?)-c.num(D(1.0)))])?,D(1.0)])?;
store(&v_response_180,c.new_(c.global("Promise"),&[c.func(v_callback_181,false,Some(this),&[v_command_176,v_timeoutMs_178])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_REPORT_ID")?,v_packet_179.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_190=Cell::new(U);store(&v_error_190,caught);{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
return Err(v_error_190.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_180.get())?);
}
Ok(U)
}
// PulsarProHidClient_sleepCode @ 387
fn v_PulsarProHidClient_sleepCode_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_192=Cell::new(U);
store(&v_milliseconds_192,arg(args,0));
{

return Ok({let left=c.get(c.obj(&[(S("10000"),D(1.0)),
(S("30000"),D(3.0)),
(S("60000"),D(6.0)),
(S("120000"),D(12.0)),
(S("300000"),D(30.0)),
(S("600000"),D(60.0)),
(S("1800000"),D(180.0))]),v_milliseconds_192.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// PulsarProHidClient_signalLevel @ 390
fn v_PulsarProHidClient_signalLevel_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_194=Cell::new(U);
store(&v_raw_194,arg(args,0));
{
let v_signed_195=Cell::new(U);
if c.truth(B(c.eq(v_raw_194.get(),U))){return Ok(Null);}
store(&v_signed_195,{if c.truth(B(c.cmp(v_raw_194.get(),D(127.0))>0.0)){D(c.num(v_raw_194.get())-c.num(D(256.0)))}else{v_raw_194.get()}});
if c.truth(B(c.cmp(v_signed_195.get(),D(-c.num(D(45.0))))>=0.0)){return Ok(D(4.0));}
if c.truth(B(c.cmp(v_signed_195.get(),D(-c.num(D(60.0))))>=0.0)){return Ok(D(3.0));}
if c.truth(B(c.cmp(v_signed_195.get(),D(-c.num(D(75.0))))>=0.0)){return Ok(D(2.0));}
if c.truth(B(c.cmp(v_signed_195.get(),D(-c.num(D(90.0))))>=0.0)){return Ok(D(1.0));}
return Ok(D(0.0));
}
Ok(U)
}
// PulsarProHidClient_formatVersion @ 404
fn v_PulsarProHidClient_formatVersion_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_197=Cell::new(U);
let v_response_198=Cell::new(U);
store(&v_label_197,arg(args,0));
store(&v_response_198,arg(args,1));
{

return Ok(c.concat(&[S(""),v_label_197.get(),S(" v"),{let left=c.get(v_response_198.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},S("."),{let left=c.get(v_response_198.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},S("."),{let left=c.get(v_response_198.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},S("")]));
}
Ok(U)
}
// callback @ 8
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_201=Cell::new(U);
store(&v_event_201,arg(args,0));
{
let v_data_202=Cell::new(U);
let v_waiter_203=Cell::new(U);
store(&v_data_202,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_201.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_201.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_201.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_201.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_waiter_203,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_203.get()))){return Ok(U);}
if c.truth(B(c.eq(c.get(v_data_202.get(),D(0.0))?,D(166.0)))){{

let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_203.get(),S("reject"),&[c.new_(c.load("m_drivers_pulsar_pulsar_pro_hid",super::m_drivers_pulsar_pulsar_pro_hid::init,"PulsarProRejectedCommandError")?,&[c.get(v_waiter_203.get(),S("command"))?])?])?;
return Ok(U);
}}
if c.truth(B(!c.eq(c.get(v_data_202.get(),D(0.0))?,c.get(v_waiter_203.get(),S("command"))?))){return Ok(U);}
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_203.get(),S("resolve"),&[v_data_202.get()])?;
}
Ok(U)
}
// PulsarProHidClient_fields @ 0
fn v_PulsarProHidClient_fields_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("commandQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("dpiUpdateQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("unsupportedQueries");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("explicitlyClosed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_200,false,Some(this),&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
// PulsarProRejectedCommandError_constructor @ 409
fn v_PulsarProRejectedCommandError_constructor_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_205=Cell::new(U);
store(&v_command_205,arg(args,0));
{

let _=c.base(c.load("m_drivers_pulsar_pulsar_pro_hid",super::m_drivers_pulsar_pulsar_pro_hid::init,"PulsarProRejectedCommandError")?,this,&[c.concat(&[S("The Pulsar Pro receiver rejected command 0x"),c.method(v_command_205.get(),S("toString"),&[D(16.0)])?,S(".")])])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("PulsarProRejectedCommandError"))?};
}
Ok(U)
}
