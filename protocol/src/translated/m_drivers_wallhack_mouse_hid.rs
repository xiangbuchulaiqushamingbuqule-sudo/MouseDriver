// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/wallhack/mouse-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_wallhack_mouse_hid","RESPONSE_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_wallhack_mouse_hid","WallhackMouseHidClient",{let class=c.class("WallhackMouseHidClient",U,c.func(v_WallhackMouseHidClient_fields_245,false,None,&[]),c.func(v_WallhackMouseHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_WallhackMouseHidClient_isSupported_3,false,None,&[])),
(true,false,"commandCollection",c.func(v_WallhackMouseHidClient_commandCollection_5,false,None,&[])),
(false,false,"open",c.func(v_WallhackMouseHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_WallhackMouseHidClient_close_11,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_WallhackMouseHidClient_getDpiOptions_13,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_WallhackMouseHidClient_getPollingRateOptions_14,false,None,&[])),
(false,false,"readStatus",c.func(v_WallhackMouseHidClient_readStatus_16,true,None,&[])),
(false,false,"setDpi",c.func(v_WallhackMouseHidClient_setDpi_48,true,None,&[])),
(false,false,"setPollingRate",c.func(v_WallhackMouseHidClient_setPollingRate_51,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_WallhackMouseHidClient_setLiftOffDistance_55,true,None,&[])),
(false,false,"setMotionSync",c.func(v_WallhackMouseHidClient_setMotionSync_60,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_WallhackMouseHidClient_setAngleSnapping_62,true,None,&[])),
(false,false,"setRippleControl",c.func(v_WallhackMouseHidClient_setRippleControl_64,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_WallhackMouseHidClient_setDebounceTime_66,true,None,&[])),
(false,false,"readDebounceTime",c.func(v_WallhackMouseHidClient_readDebounceTime_71,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_WallhackMouseHidClient_setSleepTimeout_72,true,None,&[])),
(false,false,"readBattery",c.func(v_WallhackMouseHidClient_readBattery_76,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_WallhackMouseHidClient_setAngleTuning_79,true,None,&[])),
(false,false,"setSensorScanningMode",c.func(v_WallhackMouseHidClient_setSensorScanningMode_84,true,None,&[])),
(false,false,"setGameMode",c.func(v_WallhackMouseHidClient_setGameMode_88,true,None,&[])),
(false,false,"setDynamicSensitivityEnabled",c.func(v_WallhackMouseHidClient_setDynamicSensitivityEnabled_90,true,None,&[])),
(false,false,"setDynamicSensitivityMode",c.func(v_WallhackMouseHidClient_setDynamicSensitivityMode_92,true,None,&[])),
(false,false,"setDynamicSensitivitySpeedReporting",c.func(v_WallhackMouseHidClient_setDynamicSensitivitySpeedReporting_97,true,None,&[])),
(false,false,"getDynamicSensitivityCurves",c.func(v_WallhackMouseHidClient_getDynamicSensitivityCurves_99,true,None,&[])),
(false,false,"setCustomCurve",c.func(v_WallhackMouseHidClient_setCustomCurve_103,true,None,&[])),
(false,false,"readCurve",c.func(v_WallhackMouseHidClient_readCurve_114,true,None,&[])),
(false,false,"readButtonBindings",c.func(v_WallhackMouseHidClient_readButtonBindings_122,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_WallhackMouseHidClient_setButtonMapping_129,true,None,&[])),
(false,false,"resetButtonMappings",c.func(v_WallhackMouseHidClient_resetButtonMappings_137,true,None,&[])),
(false,false,"readKeySlots",c.func(v_WallhackMouseHidClient_readKeySlots_148,true,None,&[])),
(true,false,"buttonLabel",c.func(v_WallhackMouseHidClient_buttonLabel_151,false,None,&[])),
(false,false,"getMacros",c.func(v_WallhackMouseHidClient_getMacros_153,true,None,&[])),
(false,false,"setMacroSlot",c.func(v_WallhackMouseHidClient_setMacroSlot_163,true,None,&[])),
(false,false,"clearMacroSlot",c.func(v_WallhackMouseHidClient_clearMacroSlot_172,true,None,&[])),
(false,false,"readMacroIndex",c.func(v_WallhackMouseHidClient_readMacroIndex_178,true,None,&[])),
(false,false,"setActiveProfile",c.func(v_WallhackMouseHidClient_setActiveProfile_184,true,None,&[])),
(false,false,"pair",c.func(v_WallhackMouseHidClient_pair_188,true,None,&[])),
(false,false,"clearPairing",c.func(v_WallhackMouseHidClient_clearPairing_189,true,None,&[])),
(false,false,"factoryReset",c.func(v_WallhackMouseHidClient_factoryReset_190,true,None,&[])),
(false,false,"readByte",c.func(v_WallhackMouseHidClient_readByte_191,true,None,&[])),
(false,false,"readSleepSeconds",c.func(v_WallhackMouseHidClient_readSleepSeconds_195,true,None,&[])),
(false,false,"readDpi",c.func(v_WallhackMouseHidClient_readDpi_200,true,None,&[])),
(false,false,"writeByte",c.func(v_WallhackMouseHidClient_writeByte_203,true,None,&[])),
(false,false,"writeVerifiedByte",c.func(v_WallhackMouseHidClient_writeVerifiedByte_206,true,None,&[])),
(false,false,"writeVerifiedBoolean",c.func(v_WallhackMouseHidClient_writeVerifiedBoolean_212,true,None,&[])),
(false,false,"command",c.func(v_WallhackMouseHidClient_command_219,true,None,&[])),
(false,false,"exchange",c.func(v_WallhackMouseHidClient_exchange_222,true,None,&[])),
(false,false,"send",c.func(v_WallhackMouseHidClient_send_240,true,None,&[])),
(false,false,"firmwareLines",c.func(v_WallhackMouseHidClient_firmwareLines_242,false,None,&[]))]);class});
Ok(U)
}
// WallhackMouseHidClient_constructor @ 35
fn v_WallhackMouseHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// WallhackMouseHidClient_isSupported @ 39
fn v_WallhackMouseHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MOUSE_PRODUCT_IDS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(B(!c.eq(c.method(c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"WallhackMouseHidClient")?,S("commandCollection"),&[c.get(v_device_4.get(),S("collections"))?])?,Null)));
}
Ok(U)
}
// WallhackMouseHidClient_commandCollection @ 46
fn v_WallhackMouseHidClient_commandCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_6=Cell::new(U);
store(&v_collections_6,arg(args,0));
{

{'v_loop_7: for elem in c.items(v_collections_6.get())?{c.step()?;let v_collection_8=Cell::new(U);store(&v_collection_8,elem);'v_loop_7_next: {{
let v_nested_9=Cell::new(U);
if c.truth(B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MOUSE_USAGE_PAGE")?))){{

return Ok(v_collection_8.get());
}}
store(&v_nested_9,c.method(c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"WallhackMouseHidClient")?,S("commandCollection"),&[c.get(v_collection_8.get(),S("children"))?])?);
if c.truth(v_nested_9.get()){return Ok(v_nested_9.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// WallhackMouseHidClient_open @ 59
fn v_WallhackMouseHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// WallhackMouseHidClient_close @ 67
fn v_WallhackMouseHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _='v_opt_12: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_12 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The WALLHACK mouse was closed.")])?])?}};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// WallhackMouseHidClient_getDpiOptions @ 78
fn v_WallhackMouseHidClient_getDpiOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// WallhackMouseHidClient_getPollingRateOptions @ 84
fn v_WallhackMouseHidClient_getPollingRateOptions_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_15=Vec::new();v_v_15.extend(c.items(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_RATES")?)?);v_v_15}));
}
Ok(U)
}
// callback @ 89
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 90
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 110
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_readStatus @ 87
fn v_WallhackMouseHidClient_readStatus_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_version_17=Cell::new(U);
let v_battery_18=Cell::new(U);
let v_dpiStageReply_19=Cell::new(U);
let v_activeDpiStage_20=Cell::new(U);
let v_dpi_21=Cell::new(U);
let v_pollRank_22=Cell::new(U);
let v_wirelessRank_23=Cell::new(U);
let v_lodCode_24=Cell::new(U);
let v_motionSync_25=Cell::new(U);
let v_angleSnap_26=Cell::new(U);
let v_ripple_27=Cell::new(U);
let v_debounce_28=Cell::new(U);
let v_sleepSeconds_29=Cell::new(U);
let v_autoSleepOff_30=Cell::new(U);
let v_gameMode_31=Cell::new(U);
let v_angleTune_32=Cell::new(U);
let v_profileIndex_33=Cell::new(U);
let v_dynEnabled_34=Cell::new(U);
let v_dynMode_35=Cell::new(U);
let v_dynReporting_36=Cell::new(U);
let v_buttons_37=Cell::new(U);
let v_batteryInfo_38=Cell::new(U);
let v_pollingRateHz_39=Cell::new(U);
let v_sensorAngle_40=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_version_17,c.wait(c.method(c.method(this,S("command"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readVersion"))?])?,S("catch"),&[c.func(v_callback_41,false,Some(this),&[])])?)?);
store(&v_battery_18,c.wait(c.method(c.method(this,S("command"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("battery"))?])?,S("catch"),&[c.func(v_callback_42,false,Some(this),&[])])?)?);
store(&v_dpiStageReply_19,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dpiRank"))?])?)?);
store(&v_activeDpiStage_20,{let left=v_dpiStageReply_19.get();if left.nil(){D(0.0)}else{left}});
store(&v_dpi_21,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_pollRank_22,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("reportUser"))?])?)?);
store(&v_wirelessRank_23,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("reportEsb"))?])?)?);
store(&v_lodCode_24,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("silentHeight"))?])?)?);
store(&v_motionSync_25,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("motionSyncEnable"))?])?)?);
store(&v_angleSnap_26,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("angleSnapEnable"))?])?)?);
store(&v_ripple_27,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("rippleControlEnable"))?])?)?);
store(&v_debounce_28,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("keyDebounceTime"))?])?)?);
store(&v_sleepSeconds_29,c.wait(c.method(this,S("readSleepSeconds"),&[])?)?);
store(&v_autoSleepOff_30,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("turnOffAutomaticSleep"))?])?)?);
store(&v_gameMode_31,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("gameMode"))?])?)?);
store(&v_angleTune_32,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("angleTuneValue"))?])?)?);
store(&v_profileIndex_33,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("profileIndex"))?])?)?);
store(&v_dynEnabled_34,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiEnable"))?])?)?);
store(&v_dynMode_35,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiMode"))?])?)?);
store(&v_dynReporting_36,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiCoordinateReportEnable"))?])?)?);
store(&v_buttons_37,c.wait(c.method(c.method(this,S("readButtonBindings"),&[])?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?)?);
store(&v_batteryInfo_38,{if c.truth(v_battery_18.get()){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeBattery")?,U,&[v_battery_18.get()])?}else{Null}});
store(&v_pollingRateHz_39,{if c.truth(B(!c.eq(v_pollRank_22.get(),Null))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackPollingRankToHz")?,U,&[v_pollRank_22.get()])?}else{Null}});
store(&v_sensorAngle_40,{if c.truth(B(!c.eq(v_angleTune_32.get(),Null))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackRawToSensorAngle")?,U,&[v_angleTune_32.get()])?}else{Null}});
return Ok({let v_obj_44=c.obj(&[]);c.set(v_obj_44,S("brand"),S("WALLHACK"))?;
c.set(v_obj_44,S("name"),c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMouseName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?)?;
c.set(v_obj_44,S("ui"),c.obj(&[(S("family"),S("wallhack-mouse")),
(S("defaultDisplayName"),c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMouseName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?),
(S("showAdvancedSection"),B(true)),
(S("forceShowBattery"),B(true)),
(S("hideUnsupportedPollingRates"),B(true))]))?;
c.set(v_obj_44,S("batteryPercent"),{let left='v_opt_45: {c.get({let optional=v_batteryInfo_38.get();if optional.nil(){break 'v_opt_45 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_44,S("batteryState"),{if c.truth('v_opt_46: {c.get({let optional=v_batteryInfo_38.get();if optional.nil(){break 'v_opt_46 U;}optional},S("charging"))?}){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_44,S("dpi"),{let left=v_dpi_21.get();if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_44,S("activeDpiStage"),v_activeDpiStage_20.get())?;
c.set(v_obj_44,S("pollingRateHz"),{let left=v_pollingRateHz_39.get();if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_44,S("supportedPollingRates"),c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_POLLING_RATES")?)?);v_v_47}))?;
c.set(v_obj_44,S("activeProfile"),{if c.truth(B(!c.eq(v_profileIndex_33.get(),Null))){c.add(v_profileIndex_33.get(),D(1.0))}else{Null}})?;
c.set(v_obj_44,S("connectionType"),S("Wireless"))?;
c.set(v_obj_44,S("connectionDetail"),{if c.truth(B(!c.eq(v_wirelessRank_23.get(),Null))){S("2.4 GHz")}else{S("USB")}})?;
c.set(v_obj_44,S("motionSync"),{if c.truth(B(c.eq(v_motionSync_25.get(),Null))){Null}else{B(c.eq(v_motionSync_25.get(),D(1.0)))}})?;
c.set(v_obj_44,S("angleSnapping"),{if c.truth(B(c.eq(v_angleSnap_26.get(),Null))){Null}else{B(c.eq(v_angleSnap_26.get(),D(1.0)))}})?;
c.set(v_obj_44,S("rippleControl"),{if c.truth(B(c.eq(v_ripple_27.get(),Null))){Null}else{B(c.eq(v_ripple_27.get(),D(1.0)))}})?;
c.set(v_obj_44,S("angleTuning"),v_sensorAngle_40.get())?;
c.set(v_obj_44,S("sensorScanningMode"),{if c.truth(B(!c.eq(v_gameMode_31.get(),Null))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackScanningModeFromByte")?,U,&[v_gameMode_31.get()])?}else{Null}})?;
c.set(v_obj_44,S("dynamicSensitivityEnabled"),{if c.truth(B(c.eq(v_dynEnabled_34.get(),Null))){Null}else{B(!c.eq(v_dynEnabled_34.get(),D(0.0)))}})?;
c.set(v_obj_44,S("dynamicSensitivityMode"),{if c.truth(B(!c.eq(v_dynMode_35.get(),Null))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackCurveModeFromIndex")?,U,&[v_dynMode_35.get()])?}else{Null}})?;
c.set(v_obj_44,S("dynamicSensitivitySpeedReporting"),{if c.truth(B(c.eq(v_dynReporting_36.get(),Null))){Null}else{B(!c.eq(v_dynReporting_36.get(),D(0.0)))}})?;
c.set(v_obj_44,S("debounceMs"),v_debounce_28.get())?;
c.set(v_obj_44,S("sleepTimeout"),{if c.truth(B(c.eq(v_autoSleepOff_30.get(),D(1.0)))){Null}else{{if c.truth(B(!c.eq(v_sleepSeconds_29.get(),Null))){c.method(c.global("Math"),S("round"),&[D(c.num(v_sleepSeconds_29.get())/c.num(D(60.0)))])?}else{Null}}}})?;
c.set(v_obj_44,S("liftOffDistance"),{if c.truth(B(!c.eq(v_lodCode_24.get(),Null))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLodFromCode")?,U,&[v_lodCode_24.get()])?}else{Null}})?;
c.set(v_obj_44,S("supportedLiftOffDistances"),c.list(&[S("Low"),S("Medium"),S("High")]))?;
c.copy(v_obj_44,{if c.truth(B(!c.eq(v_buttons_37.get(),Null))){c.obj(&[(S("buttonMappings"),c.get(v_buttons_37.get(),S("mappings"))?),
(S("buttonOptions"),c.get(v_buttons_37.get(),S("options"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_44,S("firmware"),c.method(this,S("firmwareLines"),&[v_version_17.get()])?)?;v_obj_44});
}
Ok(U)
}
// WallhackMouseHidClient_setDpi @ 152
fn v_WallhackMouseHidClient_setDpi_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_49=Cell::new(U);
store(&v_dpi_49,arg(args,0));
{
let v_confirmed_50=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_49.get()])?));if !c.truth(left){B(c.cmp(v_dpi_49.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_49.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("WALLHACK DPI must be between "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_MIN")?,S(" and "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DPI_MAX")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSetDpiStage")?,U,&[v_dpi_49.get()])?])?)?;
store(&v_confirmed_50,c.wait(c.method(this,S("readDpi"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_50.get(),v_dpi_49.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_50.get();if left.nil(){S("an unknown")}else{left}},S(" DPI instead of "),v_dpi_49.get(),S(".")])])?);}
return Ok(v_confirmed_50.get());
}
Ok(U)
}
// WallhackMouseHidClient_setPollingRate @ 162
fn v_WallhackMouseHidClient_setPollingRate_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_52=Cell::new(U);
store(&v_hz_52,arg(args,0));
{
let v_rank_53=Cell::new(U);
let v_confirmed_54=Cell::new(U);
store(&v_rank_53,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackPollingHzToRank")?,U,&[v_hz_52.get()])?);
if c.truth(B(c.eq(v_rank_53.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_hz_52.get(),S(" Hz is not a supported WALLHACK polling rate.")])])?);}
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildPollRateWrite")?,U,&[v_hz_52.get()])?])?)?;
store(&v_confirmed_54,c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("reportUser"))?])?)?);
if c.truth(B(!c.eq(v_confirmed_54.get(),v_rank_53.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm "),v_hz_52.get(),S(" Hz.")])])?);}
return Ok(v_hz_52.get());
}
Ok(U)
}
// callback @ 174
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_56=caps[0];


Ok(c.val(v_lod_56))
}
// callback @ 174
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_56=caps[0];
let v_code_59=Cell::new(U);
store(&v_code_59,arg(args,0));
Ok(B(c.eq(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLodFromCode")?,U,&[v_code_59.get()])?,c.val(v_lod_56))))
}
// WallhackMouseHidClient_setLiftOffDistance @ 173
fn v_WallhackMouseHidClient_setLiftOffDistance_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_56=c.slot(U);
c.assign(v_lod_56,arg(args,0));
{

return Ok(c.wait(c.method(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("silentHeight"))?,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackLodToCode")?,U,&[c.val(v_lod_56)])?,S("lift-off distance"),c.func(v_callback_58,false,Some(this),&[v_lod_56])])?,S("then"),&[c.func(v_callback_57,false,Some(this),&[v_lod_56])])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_setMotionSync @ 176
fn v_WallhackMouseHidClient_setMotionSync_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_61=Cell::new(U);
store(&v_enabled_61,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("motionSyncEnable"))?,v_enabled_61.get(),S("Motion Sync")])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_setAngleSnapping @ 179
fn v_WallhackMouseHidClient_setAngleSnapping_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_63=Cell::new(U);
store(&v_enabled_63,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("angleSnapEnable"))?,v_enabled_63.get(),S("angle snapping")])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_setRippleControl @ 182
fn v_WallhackMouseHidClient_setRippleControl_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_65=Cell::new(U);
store(&v_enabled_65,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("rippleControlEnable"))?,v_enabled_65.get(),S("ripple control")])?)?);
}
Ok(U)
}
// callback @ 194
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_debounceMs_67=caps[0];


Ok(c.val(v_debounceMs_67))
}
// callback @ 194
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_debounceMs_67=caps[0];
let v_value_70=Cell::new(U);
store(&v_value_70,arg(args,0));
Ok(B(c.eq(v_value_70.get(),c.val(v_debounceMs_67))))
}
// WallhackMouseHidClient_setDebounceTime @ 185
fn v_WallhackMouseHidClient_setDebounceTime_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_67=c.slot(U);
c.assign(v_debounceMs_67,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_debounceMs_67)])?));if !c.truth(left){B(c.cmp(c.val(v_debounceMs_67),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DEBOUNCE_MIN_MS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_debounceMs_67),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("WALLHACK debounce time must be between "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DEBOUNCE_MIN_MS")?,S(" and "),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
return Ok(c.wait(c.method(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("keyDebounceTime"))?,c.val(v_debounceMs_67),S("debounce time"),c.func(v_callback_69,false,Some(this),&[v_debounceMs_67])])?,S("then"),&[c.func(v_callback_68,false,Some(this),&[v_debounceMs_67])])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_readDebounceTime @ 201
fn v_WallhackMouseHidClient_readDebounceTime_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("readByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("keyDebounceTime"))?])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_setSleepTimeout @ 204
fn v_WallhackMouseHidClient_setSleepTimeout_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_73=Cell::new(U);
store(&v_minutes_73,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_73.get()])?));if !c.truth(left){B(c.cmp(v_minutes_73.get(),D(0.0))<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("WALLHACK sleep timeout must be a whole number of minutes.")])?);
}}
let _=c.wait(c.method(this,S("writeByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("turnOffAutomaticSleep"))?,{if c.truth(B(c.eq(v_minutes_73.get(),D(0.0)))){D(1.0)}else{D(0.0)}}])?)?;
if c.truth(B(c.cmp(v_minutes_73.get(),D(0.0))>0.0)){{
let v_seconds_74=Cell::new(U);
let v_confirmed_75=Cell::new(U);
if c.truth({let left=B(c.cmp(v_minutes_73.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_minutes_73.get(),D(30.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("WALLHACK sleep timeout must be between 1 and 30 minutes.")])?);}
store(&v_seconds_74,D(c.num(v_minutes_73.get())*c.num(D(60.0))));
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildWrite")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("sleepTime"))?,c.list(&[D((c.int(v_seconds_74.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_seconds_74.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_75,c.wait(c.method(this,S("readSleepSeconds"),&[])?)?);
if c.truth({let left=B(c.eq(v_confirmed_75.get(),Null));if !c.truth(left){B(!c.eq(c.method(c.global("Math"),S("round"),&[D(c.num(v_confirmed_75.get())/c.num(D(60.0)))])?,v_minutes_73.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested sleep timeout.")])?);
}}
}}
return Ok(v_minutes_73.get());
}
Ok(U)
}
// callback @ 229
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_readBattery @ 228
fn v_WallhackMouseHidClient_readBattery_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_77=Cell::new(U);
store(&v_reply_77,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildBatteryRead")?,U,&[])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("battery"))?])?,S("catch"),&[c.func(v_callback_78,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_77.get()){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeBattery")?,U,&[v_reply_77.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 238
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_81=caps[0];
let v_value_83=Cell::new(U);
store(&v_value_83,arg(args,0));
Ok(B(c.eq(v_value_83.get(),c.val(v_raw_81))))
}
// WallhackMouseHidClient_setAngleTuning @ 236
fn v_WallhackMouseHidClient_setAngleTuning_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_80=Cell::new(U);
store(&v_degrees_80,arg(args,0));
{
let v_raw_81=c.slot(U);
c.assign(v_raw_81,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackSensorAngleToRaw")?,U,&[v_degrees_80.get()])?);
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("angleTuneValue"))?,c.val(v_raw_81),S("sensor angle"),c.func(v_callback_82,false,Some(this),&[v_raw_81])])?)?;
return Ok(v_degrees_80.get());
}
Ok(U)
}
// callback @ 247
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_85=caps[0];
let v_value_87=Cell::new(U);
store(&v_value_87,arg(args,0));
Ok(B(c.eq(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackScanningModeFromByte")?,U,&[v_value_87.get()])?,c.val(v_mode_85))))
}
// WallhackMouseHidClient_setSensorScanningMode @ 246
fn v_WallhackMouseHidClient_setSensorScanningMode_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_85=c.slot(U);
c.assign(v_mode_85,arg(args,0));
{

let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("gameMode"))?,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackScanningModeToByte")?,U,&[c.val(v_mode_85)])?,S("sensor scanning mode"),c.func(v_callback_86,false,Some(this),&[v_mode_85])])?)?;
return Ok(c.val(v_mode_85));
}
Ok(U)
}
// WallhackMouseHidClient_setGameMode @ 250
fn v_WallhackMouseHidClient_setGameMode_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_89=Cell::new(U);
store(&v_enabled_89,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("gameMode"))?,v_enabled_89.get(),S("game mode")])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_setDynamicSensitivityEnabled @ 256
fn v_WallhackMouseHidClient_setDynamicSensitivityEnabled_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_91=Cell::new(U);
store(&v_enabled_91,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiEnable"))?,v_enabled_91.get(),S("dynamic sensitivity")])?)?);
}
Ok(U)
}
// callback @ 263
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_94=caps[0];
let v_value_96=Cell::new(U);
store(&v_value_96,arg(args,0));
Ok(B(c.eq(v_value_96.get(),c.val(v_index_94))))
}
// WallhackMouseHidClient_setDynamicSensitivityMode @ 259
fn v_WallhackMouseHidClient_setDynamicSensitivityMode_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_93=Cell::new(U);
store(&v_mode_93,arg(args,0));
{
let v_index_94=c.slot(U);
c.assign(v_index_94,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_MODE_INDEX")?,v_mode_93.get())?);
if c.truth(B(c.eq(c.val(v_index_94),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown WALLHACK curve mode \""),v_mode_93.get(),S("\".")])])?);}
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiMode"))?,c.val(v_index_94),S("dynamic sensitivity mode"),c.func(v_callback_95,false,Some(this),&[v_index_94])])?)?;
return Ok(v_mode_93.get());
}
Ok(U)
}
// WallhackMouseHidClient_setDynamicSensitivitySpeedReporting @ 266
fn v_WallhackMouseHidClient_setDynamicSensitivitySpeedReporting_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_98=Cell::new(U);
store(&v_enabled_98,arg(args,0));
{

return Ok(c.wait(c.method(this,S("writeVerifiedBoolean"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dynamicDpiCoordinateReportEnable"))?,v_enabled_98.get(),S("dynamic sensitivity speed reporting")])?)?);
}
Ok(U)
}
// WallhackMouseHidClient_getDynamicSensitivityCurves @ 270
fn v_WallhackMouseHidClient_getDynamicSensitivityCurves_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_curves_100=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_curves_100,c.obj(&[]));
{'v_loop_101: for elem in c.items(c.list(&[S("classic"),S("natural"),S("jump"),S("custom")]))?{c.step()?;let v_mode_102=Cell::new(U);store(&v_mode_102,elem);'v_loop_101_next: {{

let _={let obj=v_curves_100.get();let key=v_mode_102.get();c.set(obj,key,c.wait(c.method(this,S("readCurve"),&[v_mode_102.get()])?)?)?};
}}}}
return Ok(v_curves_100.get());
}
Ok(U)
}
// callback @ 286
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_109=Cell::new(U);
store(&v_point_109,arg(args,0));
Ok(c.obj(&[(S("speed"),c.get(v_point_109.get(),S("speed"))?),
(S("gain"),D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.get(v_point_109.get(),S("gain"))?)*c.num(D(100.0)))])?)/c.num(D(100.0))))]))
}
// callback @ 288
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_106=caps[0];
let v_point_112=Cell::new(U);
let v_index_113=Cell::new(U);
store(&v_point_112,arg(args,0));
store(&v_index_113,arg(args,1));
Ok({let left=B(c.eq(c.get(v_point_112.get(),S("speed"))?,c.get(c.get(c.val(v_wanted_106),v_index_113.get())?,S("speed"))?));if c.truth(left){B(c.eq(c.get(v_point_112.get(),S("gain"))?,c.get(c.get(c.val(v_wanted_106),v_index_113.get())?,S("gain"))?))}else{left}})
}
// WallhackMouseHidClient_setCustomCurve @ 282
fn v_WallhackMouseHidClient_setCustomCurve_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_points_104=Cell::new(U);
store(&v_points_104,arg(args,0));
{
let v_confirmed_105=Cell::new(U);
let v_wanted_106=c.slot(U);
let v_same_107=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildCustomCurveWrite")?,U,&[v_points_104.get()])?])?)?;
store(&v_confirmed_105,c.wait(c.method(this,S("readCurve"),&[S("custom")])?)?);
c.assign(v_wanted_106,c.method(c.list(&{let mut v_v_110=Vec::new();v_v_110.extend(c.items(v_points_104.get())?);v_v_110}),S("map"),&[c.func(v_callback_108,false,Some(this),&[])])?);
store(&v_same_107,{let left=B(c.eq(c.get(v_confirmed_105.get(),S("length"))?,c.get(c.val(v_wanted_106),S("length"))?));if c.truth(left){c.method(v_confirmed_105.get(),S("every"),&[c.func(v_callback_111,false,Some(this),&[v_wanted_106])])?}else{left}});
if c.truth(B(!c.truth(v_same_107.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the custom curve.")])?);}
return Ok(v_confirmed_105.get());
}
Ok(U)
}
// WallhackMouseHidClient_readCurve @ 293
fn v_WallhackMouseHidClient_readCurve_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_115=Cell::new(U);
store(&v_mode_115,arg(args,0));
{
let v_reply_116=Cell::new(U);
let v_status_117=Cell::new(U);
let v_address_118=Cell::new(U);
let v_length_119=Cell::new(U);
let v_payload_120=Cell::new(U);
let v_points_121=Cell::new(U);
store(&v_reply_116,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildCurveRead")?,U,&[v_mode_115.get()])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readFunctionArea"))?])?)?);
store(&v_status_117,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackCurveStatusText")?,U,&[v_reply_116.get()])?);
if c.truth(B(!c.eq(v_status_117.get(),S("ok")))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse refused the "),v_mode_115.get(),S(" curve read: "),v_status_117.get(),S(".")])])?);}
store(&v_address_118,D((c.int(D((c.int(c.get(v_reply_116.get(),D(4.0))?)|c.int(D((c.int(c.get(v_reply_116.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
if c.truth(B(!c.eq(v_address_118.get(),c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_CURVE_ADDRESS")?,v_mode_115.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse answered the "),v_mode_115.get(),S(" curve read with address "),v_address_118.get(),S(".")])])?);
}}
store(&v_length_119,c.get(v_reply_116.get(),D(3.0))?);
store(&v_payload_120,c.method(v_reply_116.get(),S("subarray"),&[D(7.0),c.add(D(7.0),c.method(c.global("Math"),S("min"),&[v_length_119.get(),D(c.num(c.get(v_reply_116.get(),S("length"))?)-c.num(D(7.0)))])?)])?);
store(&v_points_121,{if c.truth(B(c.eq(v_mode_115.get(),S("custom")))){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeCustomCurve")?,U,&[v_payload_120.get()])?}else{c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodePresetCurve")?,U,&[v_payload_120.get()])?}});
if c.truth(B(!c.truth(v_points_121.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned a malformed "),v_mode_115.get(),S(" curve.")])])?);}
return Ok(v_points_121.get());
}
Ok(U)
}
// callback @ 321
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_triplets_123=caps[0];
let v_mappings_124=caps[1];
let v_button_126=Cell::new(U);
let v_slot_127=Cell::new(U);
store(&v_button_126,arg(args,0));
store(&v_slot_127,arg(args,1));
{

let _={let obj=c.val(v_mappings_124);let key=c.method(c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"WallhackMouseHidClient")?,S("buttonLabel"),&[v_button_126.get()])?;c.set(obj,key,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBindingLabel")?,U,&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeTriplet")?,U,&[{let left=c.get(c.val(v_triplets_123),v_slot_127.get())?;if left.nil(){c.obj(&[(S("keyType"),D(0.0)),
(S("codeL"),D(0.0)),
(S("codeH"),D(0.0))])}else{left}}])?])?)?};
}
Ok(U)
}
// WallhackMouseHidClient_readButtonBindings @ 318
fn v_WallhackMouseHidClient_readButtonBindings_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_triplets_123=c.slot(U);
let v_mappings_124=c.slot(U);
c.assign(v_triplets_123,c.wait(c.method(this,S("readKeySlots"),&[])?)?);
c.assign(v_mappings_124,c.obj(&[]));
let _=c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_ORDER")?,S("forEach"),&[c.func(v_callback_125,false,Some(this),&[v_triplets_123,v_mappings_124])])?;
return Ok(c.obj(&[(S("mappings"),c.val(v_mappings_124)),
(S("options"),c.list(&{let mut v_v_128=Vec::new();v_v_128.extend(c.items(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_OPTIONS")?)?);v_v_128}))]));
}
Ok(U)
}
// WallhackMouseHidClient_setButtonMapping @ 331
fn v_WallhackMouseHidClient_setButtonMapping_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_130=Cell::new(U);
let v_action_131=Cell::new(U);
store(&v_button_130,arg(args,0));
store(&v_action_131,arg(args,1));
{
let v_slot_132=Cell::new(U);
let v_binding_133=Cell::new(U);
let v_triplet_134=Cell::new(U);
let v_triplets_135=Cell::new(U);
let v_confirmed_136=Cell::new(U);
store(&v_slot_132,c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_ORDER")?,S("indexOf"),&[c.method(v_button_130.get(),S("toLowerCase"),&[])?])?);
if c.truth(B(c.cmp(v_slot_132.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_130.get(),S("\" button.")])])?);}
store(&v_binding_133,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBindingFromLabel")?,U,&[v_action_131.get()])?);
store(&v_triplet_134,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackEncodeBinding")?,U,&[v_binding_133.get()])?);
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSetKeys")?,U,&[c.list(&[v_triplet_134.get()]),D(c.num(v_slot_132.get())*c.num(D(3.0)))])?])?)?;
store(&v_triplets_135,c.wait(c.method(this,S("readKeySlots"),&[])?)?);
store(&v_confirmed_136,c.get(v_triplets_135.get(),v_slot_132.get())?);
if c.truth({let left=B(!c.truth(v_confirmed_136.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackTripletsEqual")?,U,&[v_confirmed_136.get(),v_triplet_134.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept another binding on "),v_button_130.get(),S(" instead of "),v_action_131.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 347
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_triplets_138=caps[0];
let v_button_142=Cell::new(U);
let v_slot_143=Cell::new(U);
store(&v_button_142,arg(args,0));
store(&v_slot_143,arg(args,1));
{

let _={let obj=c.val(v_triplets_138);let key=v_slot_143.get();c.set(obj,key,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackEncodeBinding")?,U,&[c.obj(&[(S("kind"),S("mouseButton")),
(S("button"),v_button_142.get())])])?)?};
}
Ok(U)
}
// callback @ 352
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_139=caps[0];
let v_triplet_145=Cell::new(U);
let v_index_146=Cell::new(U);
store(&v_triplet_145,arg(args,0));
store(&v_index_146,arg(args,1));
{
let v_other_147=Cell::new(U);
store(&v_other_147,c.get(c.val(v_confirmed_139),v_index_146.get())?);
return Ok({let left=B(!c.eq(v_other_147.get(),U));if c.truth(left){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackTripletsEqual")?,U,&[v_triplet_145.get(),v_other_147.get()])?}else{left}});
}
Ok(U)
}
// WallhackMouseHidClient_resetButtonMappings @ 345
fn v_WallhackMouseHidClient_resetButtonMappings_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_triplets_138=c.slot(U);
let v_confirmed_139=c.slot(U);
let v_same_140=Cell::new(U);
c.assign(v_triplets_138,c.wait(c.method(this,S("readKeySlots"),&[])?)?);
let _=c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_BUTTON_ORDER")?,S("forEach"),&[c.func(v_callback_141,false,Some(this),&[v_triplets_138])])?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSetKeys")?,U,&[c.val(v_triplets_138),D(0.0)])?])?)?;
c.assign(v_confirmed_139,c.wait(c.method(this,S("readKeySlots"),&[])?)?);
store(&v_same_140,c.method(c.val(v_triplets_138),S("every"),&[c.func(v_callback_144,false,Some(this),&[v_confirmed_139])])?);
if c.truth(B(!c.truth(v_same_140.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the button reset.")])?);}
}
Ok(U)
}
// WallhackMouseHidClient_readKeySlots @ 359
fn v_WallhackMouseHidClient_readKeySlots_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_149=Cell::new(U);
let v_triplets_150=Cell::new(U);
store(&v_reply_149,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildGetKeys")?,U,&[])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getKeys"))?])?)?);
store(&v_triplets_150,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeKeysReply")?,U,&[v_reply_149.get()])?);
if c.truth({let left=B(!c.truth(v_triplets_150.get()));if !c.truth(left){B(c.cmp(c.get(v_triplets_150.get(),S("length"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEY_SLOTS")?)<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned a malformed button table.")])?);
}}
return Ok(v_triplets_150.get());
}
Ok(U)
}
// WallhackMouseHidClient_buttonLabel @ 367
fn v_WallhackMouseHidClient_buttonLabel_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_152=Cell::new(U);
store(&v_button_152,arg(args,0));
{

return Ok(c.add(c.method(c.method(v_button_152.get(),S("charAt"),&[D(0.0)])?,S("toUpperCase"),&[])?,c.method(v_button_152.get(),S("slice"),&[D(1.0)])?));
}
Ok(U)
}
// WallhackMouseHidClient_getMacros @ 374
fn v_WallhackMouseHidClient_getMacros_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_indexBytes_154=Cell::new(U);
let v_indexPayload_155=Cell::new(U);
let v_slots_156=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_indexBytes_154,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildGetMacro")?,U,&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroIndexAddress")?,U,&[D(0.0)])?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(D(2.0)))])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getMacro"))?])?)?);
store(&v_indexPayload_155,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroReplyBytes")?,U,&[v_indexBytes_154.get()])?);
if c.truth({let left=B(!c.truth(v_indexPayload_155.get()));if !c.truth(left){B(c.cmp(c.get(v_indexPayload_155.get(),S("length"))?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(D(2.0))))<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned a malformed macro index.")])?);
}}
store(&v_slots_156,c.list(&[]));
{let v_slot_158=Cell::new(U);store(&v_slot_158,D(0.0));'v_loop_157: while c.truth(B(c.cmp(v_slot_158.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)<0.0)){c.step()?;'v_loop_157_next: {{
let v_address_159=Cell::new(U);
let v_content_160=Cell::new(U);
let v_bytes_161=Cell::new(U);
let v_steps_162=Cell::new(U);
store(&v_address_159,D((c.int(D((c.int(c.get(v_indexPayload_155.get(),D(c.num(v_slot_158.get())*c.num(D(2.0))))?)|c.int(D((c.int(c.get(v_indexPayload_155.get(),c.add(D(c.num(v_slot_158.get())*c.num(D(2.0))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
if c.truth({let left=B(c.eq(v_address_159.get(),D(0.0)));if !c.truth(left){B(c.eq(v_address_159.get(),D(65535.0)))}else{left}}){{

let _=c.method(v_slots_156.get(),S("push"),&[Null])?;
break 'v_loop_157_next;
}}
store(&v_content_160,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildGetMacro")?,U,&[v_address_159.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOT_BYTES")?])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getMacro"))?])?)?);
store(&v_bytes_161,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroReplyBytes")?,U,&[v_content_160.get()])?);
store(&v_steps_162,{if c.truth(v_bytes_161.get()){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeMacro")?,U,&[v_bytes_161.get()])?}else{Null}});
let _=c.method(v_slots_156.get(),S("push"),&[v_steps_162.get()])?;
}}let _={let old=v_slot_158.get();let new=c.add(old,D(1.0));store(&v_slot_158,new);old};}}
return Ok(v_slots_156.get());
}
Ok(U)
}
// WallhackMouseHidClient_setMacroSlot @ 400
fn v_WallhackMouseHidClient_setMacroSlot_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_164=Cell::new(U);
let v_steps_165=Cell::new(U);
store(&v_slot_164,arg(args,0));
store(&v_steps_165,arg(args,1));
{
let v_record_166=Cell::new(U);
let v_index_167=Cell::new(U);
let v_slots_168=Cell::new(U);
let v_confirmed_169=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_record_166,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackEncodeMacro")?,U,&[v_steps_165.get()])?);
store(&v_index_167,c.wait(c.method(this,S("readMacroIndex"),&[])?)?);
{'v_loop_170: for elem in c.items(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroWriteBlocks")?,U,&[v_slot_164.get(),v_record_166.get(),v_index_167.get()])?)?{c.step()?;let v_block_171=Cell::new(U);store(&v_block_171,elem);'v_loop_170_next: {{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSetMacro")?,U,&[c.get(v_block_171.get(),S("offset"))?,c.get(v_block_171.get(),S("bytes"))?])?])?)?;
}}}}
store(&v_slots_168,c.wait(c.method(this,S("getMacros"),&[])?)?);
store(&v_confirmed_169,c.get(v_slots_168.get(),v_slot_164.get())?);
if c.truth({let left=B(!c.truth(v_confirmed_169.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_169.get(),S("length"))?,c.get(v_steps_165.get(),S("length"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm macro slot "),c.add(v_slot_164.get(),D(1.0)),S(".")])])?);
}}
return Ok(v_confirmed_169.get());
}
Ok(U)
}
// WallhackMouseHidClient_clearMacroSlot @ 415
fn v_WallhackMouseHidClient_clearMacroSlot_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_173=Cell::new(U);
store(&v_slot_173,arg(args,0));
{
let v_index_174=Cell::new(U);
let v_slots_175=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_index_174,c.wait(c.method(this,S("readMacroIndex"),&[])?)?);
{'v_loop_176: for elem in c.items(c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroWriteBlocks")?,U,&[v_slot_173.get(),c.new_(c.global("Uint8Array"),&[D(0.0)])?,v_index_174.get()])?)?{c.step()?;let v_block_177=Cell::new(U);store(&v_block_177,elem);'v_loop_176_next: {{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSetMacro")?,U,&[c.get(v_block_177.get(),S("offset"))?,c.get(v_block_177.get(),S("bytes"))?])?])?)?;
}}}}
store(&v_slots_175,c.wait(c.method(this,S("getMacros"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(v_slots_175.get(),v_slot_173.get())?,Null));if c.truth(left){B(!c.eq(c.get(c.get(v_slots_175.get(),v_slot_173.get())?,S("length"))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not clear macro slot "),c.add(v_slot_173.get(),D(1.0)),S(".")])])?);
}}
}
Ok(U)
}
// WallhackMouseHidClient_readMacroIndex @ 426
fn v_WallhackMouseHidClient_readMacroIndex_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_179=Cell::new(U);
let v_payload_180=Cell::new(U);
let v_index_181=Cell::new(U);
store(&v_reply_179,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildGetMacro")?,U,&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroIndexAddress")?,U,&[D(0.0)])?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(D(2.0)))])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("getMacro"))?])?)?);
store(&v_payload_180,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackMacroReplyBytes")?,U,&[v_reply_179.get()])?);
if c.truth({let left=B(!c.truth(v_payload_180.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_180.get(),S("length"))?,D(c.num(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)*c.num(D(2.0))))<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse returned a malformed macro index.")])?);
}}
store(&v_index_181,c.new_(c.global("Map"),&[])?);
{let v_slot_183=Cell::new(U);store(&v_slot_183,D(0.0));'v_loop_182: while c.truth(B(c.cmp(v_slot_183.get(),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_MACRO_SLOTS")?)<0.0)){c.step()?;'v_loop_182_next: {{

let _=c.method(v_index_181.get(),S("set"),&[v_slot_183.get(),D((c.int(D((c.int(c.get(v_payload_180.get(),D(c.num(v_slot_183.get())*c.num(D(2.0))))?)|c.int(D((c.int(c.get(v_payload_180.get(),c.add(D(c.num(v_slot_183.get())*c.num(D(2.0))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64)])?;
}}let _={let old=v_slot_183.get();let new=c.add(old,D(1.0));store(&v_slot_183,new);old};}}
return Ok(v_index_181.get());
}
Ok(U)
}
// callback @ 441
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_185=caps[0];
let v_value_187=Cell::new(U);
store(&v_value_187,arg(args,0));
Ok(B(c.eq(v_value_187.get(),D(c.num(c.val(v_profile_185))-c.num(D(1.0))))))
}
// WallhackMouseHidClient_setActiveProfile @ 438
fn v_WallhackMouseHidClient_setActiveProfile_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_185=c.slot(U);
c.assign(v_profile_185,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_185)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_185),D(1.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("WALLHACK profile must be 1 or higher.")])?);}
let _=c.wait(c.method(this,S("writeVerifiedByte"),&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("profileIndex"))?,D(c.num(c.val(v_profile_185))-c.num(D(1.0))),S("profile"),c.func(v_callback_186,false,Some(this),&[v_profile_185])])?)?;
return Ok(c.val(v_profile_185));
}
Ok(U)
}
// WallhackMouseHidClient_pair @ 445
fn v_WallhackMouseHidClient_pair_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSimple")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("pair"))?])?])?)?;
}
Ok(U)
}
// WallhackMouseHidClient_clearPairing @ 448
fn v_WallhackMouseHidClient_clearPairing_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSimple")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("clearPairing"))?])?])?)?;
}
Ok(U)
}
// WallhackMouseHidClient_factoryReset @ 451
fn v_WallhackMouseHidClient_factoryReset_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSimple")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("factoryReset"))?])?])?)?;
}
Ok(U)
}
// callback @ 459
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_readByte @ 458
fn v_WallhackMouseHidClient_readByte_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_192=Cell::new(U);
store(&v_address_192,arg(args,0));
{
let v_reply_193=Cell::new(U);
store(&v_reply_193,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildRead")?,U,&[v_address_192.get()])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readFunctionArea"))?])?,S("catch"),&[c.func(v_callback_194,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_193.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_193.get(),S("length"))?,D(8.0))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.get(v_reply_193.get(),D(7.0))?);
}
Ok(U)
}
// callback @ 467
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_readSleepSeconds @ 465
fn v_WallhackMouseHidClient_readSleepSeconds_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_196=Cell::new(U);
let v_seconds_197=Cell::new(U);
let v_minutes_198=Cell::new(U);
store(&v_reply_196,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildRead")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("sleepTime"))?,D(2.0)])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readFunctionArea"))?])?,S("catch"),&[c.func(v_callback_199,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_196.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_196.get(),S("length"))?,D(9.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_seconds_197,D((c.int(D((c.int(c.get(v_reply_196.get(),D(7.0))?)|c.int(D((c.int(c.get(v_reply_196.get(),D(8.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
store(&v_minutes_198,c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_197.get())/c.num(D(60.0)))])?);
return Ok({if c.truth({let left=B(c.cmp(v_minutes_198.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_minutes_198.get(),D(30.0))<=0.0)}else{left}}){v_seconds_197.get()}else{Null}});
}
Ok(U)
}
// callback @ 476
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_readDpi @ 475
fn v_WallhackMouseHidClient_readDpi_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_201=Cell::new(U);
store(&v_reply_201,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildRead")?,U,&[c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_FLASH")?,S("dpi8Block"))?,D(9.0)])?,c.get(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_COMMAND")?,S("readFunctionArea"))?])?,S("catch"),&[c.func(v_callback_202,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.truth(v_reply_201.get()));if !c.truth(left){B(c.cmp(c.get(v_reply_201.get(),S("length"))?,D(11.0))<0.0)}else{left}}){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_reply_201.get(),D(9.0))?)|c.int(D((c.int(c.get(v_reply_201.get(),D(10.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// WallhackMouseHidClient_writeByte @ 481
fn v_WallhackMouseHidClient_writeByte_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_204=Cell::new(U);
let v_value_205=Cell::new(U);
store(&v_address_204,arg(args,0));
store(&v_value_205,arg(args,1));
{

let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildWrite")?,U,&[v_address_204.get(),c.list(&[D((c.int(v_value_205.get())&c.int(D(255.0)))as f64)])])?])?)?;
}
Ok(U)
}
// WallhackMouseHidClient_writeVerifiedByte @ 484
fn v_WallhackMouseHidClient_writeVerifiedByte_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_207=Cell::new(U);
let v_value_208=Cell::new(U);
let v_label_209=Cell::new(U);
let v_accept_210=Cell::new(U);
store(&v_address_207,arg(args,0));
store(&v_value_208,arg(args,1));
store(&v_label_209,arg(args,2));
store(&v_accept_210,arg(args,3));
{
let v_confirmed_211=Cell::new(U);
let _=c.wait(c.method(this,S("writeByte"),&[v_address_207.get(),v_value_208.get()])?)?;
store(&v_confirmed_211,c.wait(c.method(this,S("readByte"),&[v_address_207.get()])?)?);
if c.truth({let left=B(c.eq(v_confirmed_211.get(),Null));if !c.truth(left){B(!c.truth(c.call(v_accept_210.get(),U,&[v_confirmed_211.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the requested "),v_label_209.get(),S(".")])])?);
}}
return Ok(v_confirmed_211.get());
}
Ok(U)
}
// callback @ 493
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_214=caps[0];
let v_value_218=Cell::new(U);
store(&v_value_218,arg(args,0));
Ok(B(c.eq(v_value_218.get(),{if c.truth(c.val(v_enabled_214)){D(1.0)}else{D(0.0)}})))
}
// WallhackMouseHidClient_writeVerifiedBoolean @ 492
fn v_WallhackMouseHidClient_writeVerifiedBoolean_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_213=Cell::new(U);
let v_enabled_214=c.slot(U);
let v_label_215=Cell::new(U);
store(&v_address_213,arg(args,0));
c.assign(v_enabled_214,arg(args,1));
store(&v_label_215,arg(args,2));
{
let v_confirmed_216=Cell::new(U);
store(&v_confirmed_216,c.wait(c.method(this,S("writeVerifiedByte"),&[v_address_213.get(),{if c.truth(c.val(v_enabled_214)){D(1.0)}else{D(0.0)}},v_label_215.get(),c.func(v_callback_217,false,Some(this),&[v_enabled_214])])?)?);
return Ok(B(c.eq(v_confirmed_216.get(),D(1.0))));
}
Ok(U)
}
// callback @ 498
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WallhackMouseHidClient_command @ 497
fn v_WallhackMouseHidClient_command_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_220=Cell::new(U);
store(&v_command_220,arg(args,0));
{

return Ok(c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackBuildSimple")?,U,&[v_command_220.get()])?,v_command_220.get()])?,S("catch"),&[c.func(v_callback_221,false,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 508
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expectCommand_224=caps[0];
let v_reject_230=caps[1];


{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_230),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The WALLHACK mouse did not answer command 0x"),c.method(c.val(v_expectCommand_224),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 514
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_225=caps[0];
let v_resolve_229=caps[1];
let v_bytes_233=Cell::new(U);
store(&v_bytes_233,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_225)])?;
let _=c.call(c.val(v_resolve_229),U,&[v_bytes_233.get()])?;
}
Ok(U)
}
// callback @ 515
fn v_callback_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_225=caps[0];
let v_reject_230=caps[1];
let v_reason_235=Cell::new(U);
store(&v_reason_235,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_225)])?;
let _=c.call(c.val(v_reject_230),U,&[v_reason_235.get()])?;
}
Ok(U)
}
// callback @ 506
fn v_callback_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rejectResponse_226=caps[0];
let v_expectCommand_224=caps[1];
let v_timer_225=caps[2];
let v_resolve_229=c.slot(U);
let v_reject_230=c.slot(U);
c.assign(v_resolve_229,arg(args,0));
c.assign(v_reject_230,arg(args,1));
{

let _={c.assign(v_rejectResponse_226,c.val(v_reject_230))};
let _={c.assign(v_timer_225,c.call(c.global("setTimeout"),U,&[c.func(v_callback_231,false,Some(this),&[v_expectCommand_224,v_reject_230]),c.load("m_drivers_wallhack_mouse_hid",super::m_drivers_wallhack_mouse_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_expectCommand_224)),
(S("resolve"),c.func(v_callback_232,false,Some(this),&[v_timer_225,v_resolve_229])),
(S("reject"),c.func(v_callback_234,false,Some(this),&[v_timer_225,v_reject_230]))]))?};
}
Ok(U)
}
// callback @ 518
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WallhackMouseHidClient_exchange @ 501
fn v_WallhackMouseHidClient_exchange_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_223=Cell::new(U);
let v_expectCommand_224=c.slot(U);
store(&v_packet_223,arg(args,0));
c.assign(v_expectCommand_224,arg(args,1));
{
let v_timer_225=c.slot(U);
let v_rejectResponse_226=c.slot(U);
let v_response_227=Cell::new(U);
if c.truth(c.get(this,S("responseWaiter"))?){return Err(c.new_(c.global("Error"),&[S("Another WALLHACK request is already in progress.")])?);}
c.assign(v_timer_225,U);
c.assign(v_rejectResponse_226,Null);
store(&v_response_227,c.new_(c.global("Promise"),&[c.func(v_callback_228,false,Some(this),&[v_rejectResponse_226,v_expectCommand_224,v_timer_225])])?);
let _={let _=c.method(v_response_227.get(),S("catch"),&[c.func(v_callback_236,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[v_packet_223.get()])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_237=Cell::new(U);store(&v_error_237,caught);{
let v_detail_238=Cell::new(U);
store(&v_detail_238,{if c.truth(B(c.is_a(v_error_237.get(),c.global("Error")))){c.get(v_error_237.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_237.get()])?}});
let _='v_opt_239: {c.call({let optional=c.val(v_rejectResponse_226);if optional.nil(){break 'v_opt_239 U;}optional},U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the WALLHACK report. "),v_detail_238.get(),S("")])])?])?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_227.get())?);
}
Ok(U)
}
// WallhackMouseHidClient_send @ 529
fn v_WallhackMouseHidClient_send_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_241=Cell::new(U);
store(&v_packet_241,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[v_packet_241.get()])?])?)?;
}
Ok(U)
}
// WallhackMouseHidClient_firmwareLines @ 532
fn v_WallhackMouseHidClient_firmwareLines_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_243=Cell::new(U);
store(&v_version_243,arg(args,0));
{
let v_decoded_244=Cell::new(U);
if c.truth(B(!c.truth(v_version_243.get()))){return Ok(c.list(&[S("Firmware unavailable")]));}
store(&v_decoded_244,c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackDecodeVersions")?,U,&[v_version_243.get()])?);
if c.truth(B(!c.truth(v_decoded_244.get()))){return Ok(c.list(&[S("Firmware unavailable")]));}
return Ok(c.list(&[c.concat(&[S("Mouse firmware: "),c.get(v_decoded_244.get(),S("mouse"))?,S("")]),c.concat(&[S("Receiver firmware: "),c.get(v_decoded_244.get(),S("dongle"))?,S("")]),c.concat(&[S("Receiver (NXP): "),c.get(v_decoded_244.get(),S("nxp"))?,S("")])]));
}
Ok(U)
}
// callback @ 26
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_247=Cell::new(U);
store(&v_event_247,arg(args,0));
{
let v_bytes_248=Cell::new(U);
let v_waiter_249=Cell::new(U);
store(&v_bytes_248,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_247.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_247.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_247.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_247.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_waiter_249,c.get(this,S("responseWaiter"))?);
if c.truth({let left=v_waiter_249.get();if c.truth(left){c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackIsReplyFor")?,U,&[v_bytes_248.get(),c.get(v_waiter_249.get(),S("command"))?])?}else{left}}){{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_249.get(),S("resolve"),&[v_bytes_248.get()])?;
}}
}
Ok(U)
}
// WallhackMouseHidClient_fields @ 0
fn v_WallhackMouseHidClient_fields_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_246,false,Some(this),&[]))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}
Ok(U)
}
