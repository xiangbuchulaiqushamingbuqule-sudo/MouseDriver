// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/dareu/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_dareu_hid","RESPONSE_TIMEOUT_MS",D(800.0));
c.define("m_drivers_dareu_hid","MAX_DPI_STAGES",D(5.0));
c.define("m_drivers_dareu_hid","DareuHidClient",{let class=c.class("DareuHidClient",U,c.func(v_DareuHidClient_fields_246,false,None,&[]),c.func(v_DareuHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_DareuHidClient_isSupported_3,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_DareuHidClient_isWirelessPath_16,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_DareuHidClient_getSleepOptions_17,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_DareuHidClient_getDpiOptions_19,false,None,&[])),
(false,false,"open",c.func(v_DareuHidClient_open_23,true,None,&[])),
(false,false,"close",c.func(v_DareuHidClient_close_24,true,None,&[])),
(false,false,"readStatus",c.func(v_DareuHidClient_readStatus_25,true,None,&[])),
(false,false,"setPollingRate",c.func(v_DareuHidClient_setPollingRate_66,true,None,&[])),
(false,false,"setDpi",c.func(v_DareuHidClient_setDpi_71,true,None,&[])),
(false,false,"setDpiAxes",c.func(v_DareuHidClient_setDpiAxes_78,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_DareuHidClient_setDpiStageValue_84,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_DareuHidClient_setDpiStageCount_90,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_DareuHidClient_setActiveDpiStage_96,true,None,&[])),
(false,false,"setProfile",c.func(v_DareuHidClient_setProfile_101,true,None,&[])),
(false,false,"setDpiLighting",c.func(v_DareuHidClient_setDpiLighting_105,true,None,&[])),
(false,false,"setDpiLedSleepTimeout",c.func(v_DareuHidClient_setDpiLedSleepTimeout_112,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_DareuHidClient_setSleepTimeout_116,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_DareuHidClient_setButtonMapping_120,true,None,&[])),
(false,false,"readBattery",c.func(v_DareuHidClient_readBattery_130,true,None,&[])),
(false,false,"readActiveProfile",c.func(v_DareuHidClient_readActiveProfile_132,true,None,&[])),
(false,false,"readMouseFirmware",c.func(v_DareuHidClient_readMouseFirmware_134,true,None,&[])),
(false,false,"readReceiverFirmware",c.func(v_DareuHidClient_readReceiverFirmware_136,true,None,&[])),
(false,false,"readDpiConfig",c.func(v_DareuHidClient_readDpiConfig_138,true,None,&[])),
(false,false,"readPollingRate",c.func(v_DareuHidClient_readPollingRate_149,true,None,&[])),
(false,false,"readDpiLighting",c.func(v_DareuHidClient_readDpiLighting_152,true,None,&[])),
(false,false,"readDpiLedSleepTimeout",c.func(v_DareuHidClient_readDpiLedSleepTimeout_154,true,None,&[])),
(false,false,"readSleepTimeout",c.func(v_DareuHidClient_readSleepTimeout_157,true,None,&[])),
(false,false,"readButtons",c.func(v_DareuHidClient_readButtons_161,true,None,&[])),
(false,false,"writeDpiStage",c.func(v_DareuHidClient_writeDpiStage_170,true,None,&[])),
(false,false,"ensureActive",c.func(v_DareuHidClient_ensureActive_177,true,None,&[])),
(false,false,"readBuffer",c.func(v_DareuHidClient_readBuffer_182,true,None,&[])),
(false,false,"writeBuffer",c.func(v_DareuHidClient_writeBuffer_191,true,None,&[])),
(false,false,"exchange",c.func(v_DareuHidClient_exchange_196,true,None,&[])),
(false,false,"serialized",c.func(v_DareuHidClient_serialized_206,false,None,&[])),
(false,false,"failWaiter",c.func(v_DareuHidClient_failWaiter_211,false,None,&[])),
(false,false,"assertStage",c.func(v_DareuHidClient_assertStage_214,false,None,&[])),
(false,false,"product",c.func(v_DareuHidClient_product_217,false,None,&[])),
(false,false,"mouse",c.func(v_DareuHidClient_mouse_219,false,None,&[])),
(false,false,"pollingRates",c.func(v_DareuHidClient_pollingRates_220,false,None,&[])),
(false,false,"buttons",c.func(v_DareuHidClient_buttons_222,false,None,&[])),
(false,false,"assertDpiLed",c.func(v_DareuHidClient_assertDpiLed_223,false,None,&[])),
(false,false,"range",c.func(v_DareuHidClient_range_224,false,None,&[])),
(false,false,"formatFirmware",c.func(v_DareuHidClient_formatFirmware_231,false,None,&[])),
(false,false,"batteryState",c.func(v_DareuHidClient_batteryState_233,false,None,&[])),
(true,false,"flattenCollections",c.func(v_DareuHidClient_flattenCollections_236,false,None,&[])),
(true,false,"reportLength",c.func(v_DareuHidClient_reportLength_241,false,None,&[]))]);class});
Ok(U)
}
// DareuHidClient_constructor @ 25
fn v_DareuHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 32
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_RECEIVER_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_9.get(),S("usage"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_RECEIVER_USAGE")?))}else{left}})
}
// callback @ 35
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_13=Cell::new(U);
store(&v_report_13,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_13.get(),S("reportId"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_13.get()])?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?))}else{left}})
}
// callback @ 36
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_15=Cell::new(U);
store(&v_report_15,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_15.get(),S("reportId"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_15.get()])?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_SIZE")?))}else{left}})
}
// callback @ 33
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_11.get(),S("usagePage"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_COMMAND_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_11.get(),S("usage"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_COMMAND_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_11.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_12,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_11.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_14,false,Some(this),&[])])?}else{left}})
}
// DareuHidClient_isSupported @ 28
fn v_DareuHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_collections_5=Cell::new(U);
let v_hasReceiverService_6=Cell::new(U);
let v_hasCommandChannel_7=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_4.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
store(&v_collections_5,c.method(this,S("flattenCollections"),&[c.get(v_device_4.get(),S("collections"))?])?);
store(&v_hasReceiverService_6,c.method(v_collections_5.get(),S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?);
store(&v_hasCommandChannel_7,c.method(v_collections_5.get(),S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?);
return Ok({let left=v_hasReceiverService_6.get();if c.truth(left){v_hasCommandChannel_7.get()}else{left}});
}
Ok(U)
}
// DareuHidClient_isWirelessPath @ 39
fn v_DareuHidClient_isWirelessPath_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.method(this,S("product"),&[])?,S("transport"))?,S("receiver"))));
}
Ok(U)
}
// DareuHidClient_getSleepOptions @ 42
fn v_DareuHidClient_getSleepOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_SLEEP_TIMEOUT_SECONDS")?)?);v_v_18}));
}
Ok(U)
}
// DareuHidClient_getDpiOptions @ 45
fn v_DareuHidClient_getDpiOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_20=Cell::new(U);
store(&v_options_20,c.list(&[]));
{let v_dpi_22=Cell::new(U);store(&v_dpi_22,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MIN")?);'v_loop_21: while c.truth(B(c.cmp(v_dpi_22.get(),c.get(c.method(this,S("mouse"),&[])?,S("dpiMax"))?)<=0.0)){c.step()?;'v_loop_21_next: {let _=c.method(v_options_20.get(),S("push"),&[v_dpi_22.get()])?;}let _={let old=v_dpi_22.get();let new=c.add(old,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?);store(&v_dpi_22,new);new};}}
return Ok(v_options_20.get());
}
Ok(U)
}
// DareuHidClient_open @ 51
fn v_DareuHidClient_open_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// DareuHidClient_close @ 57
fn v_DareuHidClient_close_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("The Dareu device was closed.")])?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 68
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 69
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 70
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 71
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 73
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 74
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 75
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 76
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 77
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 78
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 114
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=Cell::new(U);
store(&v_stage_55,arg(args,0));
Ok(c.get(v_stage_55.get(),S("x"))?)
}
// callback @ 134
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_65=Cell::new(U);
store(&v_value_65,arg(args,0));
Ok(B(!c.eq(v_value_65.get(),Null)))
}
// callback @ 64
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mouse_27=Cell::new(U);
let v_name_28=Cell::new(U);
let v_battery_29=Cell::new(U);
let v_activeProfile_30=Cell::new(U);
let v_dpi_31=Cell::new(U);
let v_polling_32=Cell::new(U);
let v_lighting_33=Cell::new(U);
let v_dpiLedSleep_34=Cell::new(U);
let v_sleep_35=Cell::new(U);
let v_buttons_36=Cell::new(U);
let v_mouseFirmware_37=Cell::new(U);
let v_receiverFirmware_38=Cell::new(U);
let v_wireless_39=Cell::new(U);
let v_verified_40=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
store(&v_mouse_27,c.method(this,S("mouse"),&[])?);
store(&v_name_28,c.concat(&[S("Dareu "),c.get(v_mouse_27.get(),S("name"))?,S("")]));
store(&v_battery_29,c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_41,false,Some(this),&[])])?)?);
store(&v_activeProfile_30,c.wait(c.method(c.method(this,S("readActiveProfile"),&[])?,S("catch"),&[c.func(v_callback_42,false,Some(this),&[])])?)?);
store(&v_dpi_31,c.wait(c.method(c.method(this,S("readDpiConfig"),&[])?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?)?);
store(&v_polling_32,c.wait(c.method(c.method(this,S("readPollingRate"),&[])?,S("catch"),&[c.func(v_callback_44,false,Some(this),&[])])?)?);
store(&v_lighting_33,{if c.truth(c.get(v_mouse_27.get(),S("hasDpiLed"))?){c.wait(c.method(c.method(this,S("readDpiLighting"),&[])?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?}else{Null}});
store(&v_dpiLedSleep_34,{if c.truth(c.get(v_mouse_27.get(),S("hasDpiLed"))?){c.wait(c.method(c.method(this,S("readDpiLedSleepTimeout"),&[])?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?)?}else{Null}});
store(&v_sleep_35,c.wait(c.method(c.method(this,S("readSleepTimeout"),&[])?,S("catch"),&[c.func(v_callback_47,false,Some(this),&[])])?)?);
store(&v_buttons_36,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_48,false,Some(this),&[])])?)?);
store(&v_mouseFirmware_37,c.wait(c.method(c.method(this,S("readMouseFirmware"),&[])?,S("catch"),&[c.func(v_callback_49,false,Some(this),&[])])?)?);
store(&v_receiverFirmware_38,{if c.truth(c.method(this,S("isWirelessPath"),&[])?){c.wait(c.method(c.method(this,S("readReceiverFirmware"),&[])?,S("catch"),&[c.func(v_callback_50,false,Some(this),&[])])?)?}else{Null}});
store(&v_wireless_39,c.method(this,S("isWirelessPath"),&[])?);
store(&v_verified_40,{let left=B(!c.eq(v_dpi_31.get(),Null));if !c.truth(left){B(!c.eq(v_polling_32.get(),Null))}else{left}});
return Ok(c.obj(&[(S("brand"),S("Dareu")),
(S("name"),v_name_28.get()),
(S("ui"),c.obj(&[(S("family"),S("dareu")),
(S("settingsReady"),v_verified_40.get()),
(S("valuesVerified"),v_verified_40.get()),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSleepCard"),B(c.eq(v_sleep_35.get(),Null))),
(S("showAdvancedSection"),{let left=B(!c.eq(v_lighting_33.get(),Null));if !c.truth(left){B(!c.eq(v_sleep_35.get(),Null))}else{left}}),
(S("powerOverview"),{let left=B(!c.eq(v_lighting_33.get(),Null));if !c.truth(left){B(!c.eq(v_sleep_35.get(),Null))}else{left}}),
(S("defaultDisplayName"),v_name_28.get()),
(S("dpiStageEditor"),{if c.truth(v_dpi_31.get()){c.obj(&[(S("maxStages"),c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MIN")?),
(S("maxDpi"),c.get(v_mouse_27.get(),S("dpiMax"))?),
(S("stepDpi"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?)])}else{U}}),
(S("dpiLighting"),{if c.truth(v_lighting_33.get()){c.obj(&[(S("modes"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_EFFECTS")?),
(S("brightness"),c.method(this,S("range"),&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_BRIGHTNESS_RANGE")?])?),
(S("speed"),c.method(this,S("range"),&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_LED_SPEED_RANGE")?])?),
(S("sleepTimeouts"),{if c.truth(B(c.eq(v_dpiLedSleep_34.get(),Null))){U}else{c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_SLEEP_TIMEOUT_SECONDS")?}})])}else{U}})])),
(S("batteryPercent"),{let left='v_opt_51: {c.get({let optional=v_battery_29.get();if optional.nil(){break 'v_opt_51 U;}optional},S("percent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth(v_battery_29.get()){c.method(this,S("batteryState"),&[c.get(v_battery_29.get(),S("percent"))?,c.get(v_battery_29.get(),S("status"))?])?}else{S("Unknown")}}),
(S("dpi"),{let left='v_opt_52: {c.get({let optional=c.get(c.get({let optional=v_dpi_31.get();if optional.nil(){break 'v_opt_52 U;}optional},S("stages"))?,c.get(v_dpi_31.get(),S("activeStage"))?)?;if optional.nil(){break 'v_opt_52 U;}optional},S("x"))?};if left.nil(){D(0.0)}else{left}}),
(S("supportsSeparateDpiAxes"),B(false)),
(S("dpiStages"),'v_opt_53: {c.method(c.get({let optional=v_dpi_31.get();if optional.nil(){break 'v_opt_53 U;}optional},S("stages"))?,S("map"),&[c.func(v_callback_54,false,Some(this),&[])])?}),
(S("activeDpiStage"),'v_opt_56: {c.get({let optional=v_dpi_31.get();if optional.nil(){break 'v_opt_56 U;}optional},S("activeStage"))?}),
(S("pollingRateHz"),{let left=v_polling_32.get();if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_57=Vec::new();v_v_57.extend(c.items(c.method(this,S("pollingRates"),&[])?)?);v_v_57})),
(S("activeProfile"),v_activeProfile_30.get()),
(S("profileCount"),{if c.truth(B(c.eq(v_activeProfile_30.get(),Null))){U}else{c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PROFILE_COUNT")?}}),
(S("buttonMappings"),'v_opt_58: {c.get({let optional=v_buttons_36.get();if optional.nil(){break 'v_opt_58 U;}optional},S("mappings"))?}),
(S("buttonOptions"),{if c.truth(v_buttons_36.get()){c.list(&{let mut v_v_59=Vec::new();v_v_59.extend(c.items(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_BUTTON_ACTIONS")?)?);v_v_59})}else{U}}),
(S("fixedButtons"),'v_opt_60: {c.get({let optional=v_buttons_36.get();if optional.nil(){break 'v_opt_60 U;}optional},S("fixed"))?}),
(S("connectionType"),{if c.truth(v_wireless_39.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_39.get()){S("2.4 GHz receiver")}else{S("USB")}}),
(S("dpiLedMode"),{let left='v_opt_61: {c.get({let optional=v_lighting_33.get();if optional.nil(){break 'v_opt_61 U;}optional},S("mode"))?};if left.nil(){Null}else{left}}),
(S("dpiLedBrightness"),{let left='v_opt_62: {c.get({let optional=v_lighting_33.get();if optional.nil(){break 'v_opt_62 U;}optional},S("brightness"))?};if left.nil(){Null}else{left}}),
(S("dpiLedSpeed"),{let left='v_opt_63: {c.get({let optional=v_lighting_33.get();if optional.nil(){break 'v_opt_63 U;}optional},S("speed"))?};if left.nil(){Null}else{left}}),
(S("dpiLedSleepTimeout"),v_dpiLedSleep_34.get()),
(S("sleepTimeout"),v_sleep_35.get()),
(S("liftOffDistance"),Null),
(S("firmware"),c.method(c.list(&[{if c.truth(B(c.eq(v_mouseFirmware_37.get(),Null))){Null}else{c.concat(&[S("Mouse "),c.method(this,S("formatFirmware"),&[v_mouseFirmware_37.get()])?,S("")])}},{if c.truth(B(c.eq(v_receiverFirmware_38.get(),Null))){Null}else{c.concat(&[S("Receiver "),c.method(this,S("formatFirmware"),&[v_receiverFirmware_38.get()])?,S("")])}}]),S("filter"),&[c.func(v_callback_64,false,Some(this),&[])])?)]));
}
Ok(U)
}
// DareuHidClient_readStatus @ 63
fn v_DareuHidClient_readStatus_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_26,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 139
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_67=caps[0];


{
let v_id_69=Cell::new(U);
let v_confirmed_70=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
store(&v_id_69,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuPollingRateId")?,U,&[c.val(v_rate_67),c.method(this,S("pollingRates"),&[])?])?);
if c.truth(B(c.eq(v_id_69.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(c.val(v_rate_67),S("toLocaleString"),&[S("en-US")])?,S(" Hz is unavailable on this Dareu connection.")])])?);}
let _=c.wait(c.method(this,S("readPollingRate"),&[])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("pollingRate"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[v_id_69.get()])])?])?])?)?;
store(&v_confirmed_70,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_70.get(),c.val(v_rate_67)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmed_70.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(c.val(v_rate_67),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);}
return Ok(v_confirmed_70.get());
}
Ok(U)
}
// DareuHidClient_setPollingRate @ 138
fn v_DareuHidClient_setPollingRate_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_67=c.slot(U);
c.assign(v_rate_67,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_68,true,Some(this),&[v_rate_67])])?)?);
}
Ok(U)
}
// callback @ 153
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_76=Cell::new(U);
let v_v_77=arg(args,0);store(&v_x_76,c.get(v_v_77,S("x"))?);
Ok(v_x_76.get())
}
// DareuHidClient_setDpi @ 152
fn v_DareuHidClient_setDpi_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_72=Cell::new(U);
let v_dpiY_73=Cell::new(U);
store(&v_dpi_72,arg(args,0));
let v_v_74=arg(args,1);store(&v_dpiY_73,if v_v_74.undef(){v_dpi_72.get()}else{v_v_74});
{

return Ok(c.wait(c.method(c.method(this,S("setDpiAxes"),&[v_dpi_72.get(),v_dpiY_73.get()])?,S("then"),&[c.func(v_callback_75,false,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 156
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x_79=caps[0];
let v_y_80=caps[1];


{
let v_config_82=Cell::new(U);
let v_confirmed_83=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
if c.truth(B(!c.eq(c.val(v_x_79),c.val(v_y_80)))){return Err(c.new_(c.global("Error"),&[S("This Dareu model exposes one shared X/Y DPI value.")])?);}
store(&v_config_82,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
let _=c.wait(c.method(this,S("writeDpiStage"),&[v_config_82.get(),c.get(v_config_82.get(),S("activeStage"))?,c.val(v_x_79)])?)?;
store(&v_confirmed_83,c.get(c.get(c.wait(c.method(this,S("readDpiConfig"),&[])?)?,S("stages"))?,c.get(v_config_82.get(),S("activeStage"))?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_83.get(),S("x"))?,c.val(v_x_79)));if !c.truth(left){B(!c.eq(c.get(v_confirmed_83.get(),S("y"))?,c.val(v_y_80)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested X/Y DPI values.")])?);}
return Ok(c.obj(&[(S("x"),c.get(v_confirmed_83.get(),S("x"))?),
(S("y"),c.get(v_confirmed_83.get(),S("y"))?)]));
}
Ok(U)
}
// DareuHidClient_setDpiAxes @ 155
fn v_DareuHidClient_setDpiAxes_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_79=c.slot(U);
let v_y_80=c.slot(U);
c.assign(v_x_79,arg(args,0));
c.assign(v_y_80,arg(args,1));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_81,true,Some(this),&[v_x_79,v_y_80])])?)?);
}
Ok(U)
}
// callback @ 169
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_85=caps[0];
let v_dpi_86=caps[1];


{
let v_config_88=Cell::new(U);
let v_confirmed_89=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
store(&v_config_88,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
let _=c.method(this,S("assertStage"),&[v_config_88.get(),c.val(v_stage_85)])?;
let _=c.wait(c.method(this,S("writeDpiStage"),&[v_config_88.get(),c.val(v_stage_85),c.val(v_dpi_86)])?)?;
store(&v_confirmed_89,c.get(c.get(c.wait(c.method(this,S("readDpiConfig"),&[])?)?,S("stages"))?,c.val(v_stage_85))?);
if c.truth(B(!c.eq(c.get(v_confirmed_89.get(),S("x"))?,c.val(v_dpi_86)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_89.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.val(v_dpi_86),S("toLocaleString"),&[S("en-US")])?,S(" DPI.")])])?);}
return Ok(c.get(v_confirmed_89.get(),S("x"))?);
}
Ok(U)
}
// DareuHidClient_setDpiStageValue @ 168
fn v_DareuHidClient_setDpiStageValue_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_85=c.slot(U);
let v_dpi_86=c.slot(U);
c.assign(v_stage_85,arg(args,0));
c.assign(v_dpi_86,arg(args,1));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_87,true,Some(this),&[v_stage_85,v_dpi_86])])?)?);
}
Ok(U)
}
// callback @ 181
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_91=caps[0];


{
let v_config_93=Cell::new(U);
let v_active_94=Cell::new(U);
let v_confirmed_95=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_91)])?));if !c.truth(left){B(c.cmp(c.val(v_count_91),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_91),c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"MAX_DPI_STAGES")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dareu supports 1–"),c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"MAX_DPI_STAGES")?,S(" DPI stages.")])])?);}
store(&v_config_93,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
store(&v_active_94,c.method(c.global("Math"),S("min"),&[c.get(v_config_93.get(),S("activeStage"))?,D(c.num(c.val(v_count_91))-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiHeader"))?,c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_count_91),c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_count_91),D(0.0)])])?])?,v_active_94.get(),c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[v_active_94.get(),D(0.0)])])?])?])])?])?)?;
store(&v_confirmed_95,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_95.get(),S("stageCount"))?,c.val(v_count_91)));if !c.truth(left){B(!c.eq(c.get(v_confirmed_95.get(),S("activeStage"))?,v_active_94.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm its DPI stage count.")])?);}
return Ok(c.get(v_confirmed_95.get(),S("stageCount"))?);
}
Ok(U)
}
// DareuHidClient_setDpiStageCount @ 180
fn v_DareuHidClient_setDpiStageCount_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_91=c.slot(U);
c.assign(v_count_91,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_92,true,Some(this),&[v_count_91])])?)?);
}
Ok(U)
}
// callback @ 197
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_97=caps[0];


{
let v_config_99=Cell::new(U);
let v_confirmed_100=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
store(&v_config_99,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
let _=c.method(this,S("assertStage"),&[v_config_99.get(),c.val(v_stage_97)])?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiHeader"))?,D(2.0)),c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_stage_97)])])?])?])?)?;
store(&v_confirmed_100,c.wait(c.method(this,S("readDpiConfig"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_100.get(),S("activeStage"))?,c.val(v_stage_97)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(c.get(v_confirmed_100.get(),S("activeStage"))?,D(1.0)),S(".")])])?);}
return Ok(c.get(v_confirmed_100.get(),S("activeStage"))?);
}
Ok(U)
}
// DareuHidClient_setActiveDpiStage @ 196
fn v_DareuHidClient_setActiveDpiStage_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_97=c.slot(U);
c.assign(v_stage_97,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_98,true,Some(this),&[v_stage_97])])?)?);
}
Ok(U)
}
// callback @ 209
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_102=caps[0];


{
let v_confirmed_104=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuSetActiveProfileRequest")?,U,&[c.val(v_profile_102),c.get(c.method(this,S("mouse"),&[])?,S("profileTarget"))?])?])?)?;
store(&v_confirmed_104,c.wait(c.method(this,S("readActiveProfile"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_104.get(),c.val(v_profile_102)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept profile "),v_confirmed_104.get(),S(" instead of "),c.val(v_profile_102),S(".")])])?);}
}
Ok(U)
}
// DareuHidClient_setProfile @ 208
fn v_DareuHidClient_setProfile_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_102=c.slot(U);
c.assign(v_profile_102,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_103,true,Some(this),&[v_profile_102])])?)?);
}
Ok(U)
}
// callback @ 218
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_106=caps[0];
let v_brightness_107=caps[1];
let v_speed_108=caps[2];


{
let v_confirmed_110=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
let _=c.method(this,S("assertDpiLed"),&[])?;
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidDpiLedSetting")?,U,&[c.val(v_mode_106),c.val(v_brightness_107),c.val(v_speed_108)])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Dareu DPI indicator setting.")])?);}
let _=c.wait(c.method(this,S("readDpiLighting"),&[])?)?;
if c.truth(B(c.eq(c.val(v_mode_106),D(0.0)))){{

let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLedEnabled"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0)])])?])?])?)?;
}}else{{
let v_brightnessData_111=Cell::new(U);
store(&v_brightnessData_111,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuEncodeDpiLedBrightness")?,U,&[c.val(v_brightness_107)])?);
if c.truth(B(!c.truth(v_brightnessData_111.get()))){return Err(c.new_(c.global("Error"),&[S("Unsupported Dareu DPI indicator brightness.")])?);}
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLedEnabled"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0)])])?])?])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLed"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_mode_106)])])?])?])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLed"))?,D(2.0)),v_brightnessData_111.get()])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLed"))?,D(4.0)),c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_speed_108)])])?])?])?)?;
}}
store(&v_confirmed_110,c.wait(c.method(this,S("readDpiLighting"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_110.get(),S("mode"))?,c.val(v_mode_106)));if !c.truth(left){{let left=B(!c.eq(c.val(v_mode_106),D(0.0)));if c.truth(left){{let left=B(!c.eq(c.get(v_confirmed_110.get(),S("brightness"))?,c.val(v_brightness_107)));if !c.truth(left){B(!c.eq(c.get(v_confirmed_110.get(),S("speed"))?,c.val(v_speed_108)))}else{left}}}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested DPI indicator settings.")])?);
}}
}
Ok(U)
}
// DareuHidClient_setDpiLighting @ 217
fn v_DareuHidClient_setDpiLighting_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_106=c.slot(U);
let v_brightness_107=c.slot(U);
let v_speed_108=c.slot(U);
c.assign(v_mode_106,arg(args,0));
c.assign(v_brightness_107,arg(args,1));
c.assign(v_speed_108,arg(args,2));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_109,true,Some(this),&[v_mode_106,v_brightness_107,v_speed_108])])?)?);
}
Ok(U)
}
// callback @ 243
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_113=caps[0];


{
let v_confirmed_115=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
let _=c.method(this,S("assertDpiLed"),&[])?;
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidSleepTimeout")?,U,&[c.val(v_seconds_113)])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Dareu DPI indicator sleep timeout.")])?);}
let _=c.wait(c.method(this,S("readDpiLedSleepTimeout"),&[])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLedSleep"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(c.num(c.val(v_seconds_113))/c.num(D(10.0)))])])?])?])?)?;
store(&v_confirmed_115,c.wait(c.method(this,S("readDpiLedSleepTimeout"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_115.get(),c.val(v_seconds_113)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the DPI indicator sleep timeout.")])?);}
return Ok(v_confirmed_115.get());
}
Ok(U)
}
// DareuHidClient_setDpiLedSleepTimeout @ 242
fn v_DareuHidClient_setDpiLedSleepTimeout_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_113=c.slot(U);
c.assign(v_seconds_113,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_114,true,Some(this),&[v_seconds_113])])?)?);
}
Ok(U)
}
// callback @ 257
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_117=caps[0];


{
let v_confirmed_119=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidSleepTimeout")?,U,&[c.val(v_seconds_117)])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Dareu mouse sleep timeout.")])?);}
let _=c.wait(c.method(this,S("readSleepTimeout"),&[])?)?;
if c.truth(B(c.eq(c.val(v_seconds_117),D(0.0)))){{

let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("sleepEnabled"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0)])])?])?])?)?;
}}else{{

let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("sleepEnabled"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(1.0)])])?])?])?)?;
let _=c.wait(c.method(this,S("writeBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("sleepTimeout"))?,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWithMemoryChecksum")?,U,&[c.new_(c.global("Uint8Array"),&[c.list(&[D(c.num(c.val(v_seconds_117))/c.num(D(10.0)))])])?])?])?)?;
}}
store(&v_confirmed_119,c.wait(c.method(this,S("readSleepTimeout"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_119.get(),c.val(v_seconds_117)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm its sleep timeout.")])?);}
return Ok(v_confirmed_119.get());
}
Ok(U)
}
// DareuHidClient_setSleepTimeout @ 256
fn v_DareuHidClient_setSleepTimeout_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_117=c.slot(U);
c.assign(v_seconds_117,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_118,true,Some(this),&[v_seconds_117])])?)?);
}
Ok(U)
}
// callback @ 278
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_121=caps[0];
let v_candidate_129=Cell::new(U);
store(&v_candidate_129,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_129.get(),S("name"))?,c.val(v_button_121))))
}
// callback @ 276
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_121=caps[0];
let v_action_122=caps[1];


{
let v_index_124=Cell::new(U);
let v_encoded_125=Cell::new(U);
let v_current_126=Cell::new(U);
let v_confirmed_127=Cell::new(U);
let _=c.wait(c.method(this,S("ensureActive"),&[])?)?;
store(&v_index_124,c.method(c.method(this,S("buttons"),&[])?,S("findIndex"),&[c.func(v_callback_128,false,Some(this),&[v_button_121])])?);
store(&v_encoded_125,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuEncodeButtonAssignment")?,U,&[c.val(v_action_122)])?);
if c.truth({let left=B(c.cmp(v_index_124.get(),D(0.0))<0.0);if !c.truth(left){B(!c.truth(v_encoded_125.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("This Dareu button mapping is read-only.")])?);}
store(&v_current_126,c.wait(c.method(this,S("readBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("buttonAssignments"))?,D(c.num(v_index_124.get())*c.num(D(4.0)))),D(4.0)])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeButtonAssignment")?,U,&[v_current_126.get()])?))){return Err(c.new_(c.global("Error"),&[S("This Dareu button has an unknown or macro assignment and is read-only.")])?);}
let _=c.wait(c.method(this,S("writeBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("buttonAssignments"))?,D(c.num(v_index_124.get())*c.num(D(4.0)))),v_encoded_125.get()])?)?;
store(&v_confirmed_127,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeButtonAssignment")?,U,&[c.wait(c.method(this,S("readBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("buttonAssignments"))?,D(c.num(v_index_124.get())*c.num(D(4.0)))),D(4.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_127.get(),c.val(v_action_122)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested button mapping.")])?);}
}
Ok(U)
}
// DareuHidClient_setButtonMapping @ 275
fn v_DareuHidClient_setButtonMapping_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_121=c.slot(U);
let v_action_122=c.slot(U);
c.assign(v_button_121,arg(args,0));
c.assign(v_action_122,arg(args,1));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_123,true,Some(this),&[v_button_121,v_action_122])])?)?);
}
Ok(U)
}
// DareuHidClient_readBattery @ 291
fn v_DareuHidClient_readBattery_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_131=Cell::new(U);
store(&v_battery_131,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeBattery")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuGetBatteryRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.truth(v_battery_131.get()))){return Err(c.new_(c.global("Error"),&[S("The Dareu battery reply was invalid.")])?);}
return Ok(v_battery_131.get());
}
Ok(U)
}
// DareuHidClient_readActiveProfile @ 297
fn v_DareuHidClient_readActiveProfile_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_133=Cell::new(U);
store(&v_profile_133,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeActiveProfile")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuGetActiveProfileRequest")?,U,&[])?])?)?])?);
if c.truth(B(c.eq(v_profile_133.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The Dareu active-profile reply was invalid.")])?);}
return Ok(v_profile_133.get());
}
Ok(U)
}
// DareuHidClient_readMouseFirmware @ 303
fn v_DareuHidClient_readMouseFirmware_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_version_135=Cell::new(U);
store(&v_version_135,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeFirmwareVersion")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuGetMouseFirmwareRequest")?,U,&[])?])?)?,D(18.0)])?);
if c.truth(B(c.eq(v_version_135.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The Dareu mouse firmware reply was invalid.")])?);}
return Ok(v_version_135.get());
}
Ok(U)
}
// DareuHidClient_readReceiverFirmware @ 309
fn v_DareuHidClient_readReceiverFirmware_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_version_137=Cell::new(U);
store(&v_version_137,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeFirmwareVersion")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuGetReceiverFirmwareRequest")?,U,&[])?])?)?,D(29.0)])?);
if c.truth(B(c.eq(v_version_137.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The Dareu receiver firmware reply was invalid.")])?);}
return Ok(v_version_137.get());
}
Ok(U)
}
// DareuHidClient_readDpiConfig @ 315
fn v_DareuHidClient_readDpiConfig_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_header_139=Cell::new(U);
let v_stageCount_140=Cell::new(U);
let v_activeStage_141=Cell::new(U);
let v_data_142=Cell::new(U);
let v_stages_143=Cell::new(U);
store(&v_header_139,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiHeader"))?,D(4.0)])?)?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[c.method(v_header_139.get(),S("slice"),&[D(0.0),D(2.0)])?])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[c.method(v_header_139.get(),S("slice"),&[D(2.0),D(4.0)])?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Dareu DPI header checksum is invalid.")])?);
}}
store(&v_stageCount_140,c.get(v_header_139.get(),D(0.0))?);
store(&v_activeStage_141,c.get(v_header_139.get(),D(2.0))?);
if c.truth({let left={let left=B(c.cmp(v_stageCount_140.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_stageCount_140.get(),c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"MAX_DPI_STAGES")?)>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeStage_141.get(),v_stageCount_140.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Dareu DPI stage header is invalid.")])?);}
store(&v_data_142,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLegacyStages"))?,D(c.num(v_stageCount_140.get())*c.num(D(4.0)))])?)?);
store(&v_stages_143,c.list(&[]));
{let v_stage_145=Cell::new(U);store(&v_stage_145,D(0.0));'v_loop_144: while c.truth(B(c.cmp(v_stage_145.get(),v_stageCount_140.get())<0.0)){c.step()?;'v_loop_144_next: {{
let v_raw_146=Cell::new(U);
let v_x_147=Cell::new(U);
let v_y_148=Cell::new(U);
store(&v_raw_146,c.method(v_data_142.get(),S("slice"),&[D(c.num(v_stage_145.get())*c.num(D(4.0))),c.add(D(c.num(v_stage_145.get())*c.num(D(4.0))),D(4.0))])?);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_raw_146.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dareu DPI stage "),c.add(v_stage_145.get(),D(1.0)),S(" has an invalid checksum.")])])?);}
store(&v_x_147,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDpiFromId")?,U,&[D((c.int(c.get(v_raw_146.get(),D(0.0))?)|c.int(D((c.int(c.get(v_raw_146.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),c.get(c.method(this,S("mouse"),&[])?,S("dpiMax"))?])?);
store(&v_y_148,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDpiFromId")?,U,&[D((c.int(c.get(v_raw_146.get(),D(1.0))?)|c.int(D((c.int(c.get(v_raw_146.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),c.get(c.method(this,S("mouse"),&[])?,S("dpiMax"))?])?);
if c.truth({let left=B(c.eq(v_x_147.get(),Null));if !c.truth(left){B(c.eq(v_y_148.get(),Null))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dareu DPI stage "),c.add(v_stage_145.get(),D(1.0)),S(" is invalid.")])])?);}
let _=c.method(v_stages_143.get(),S("push"),&[c.obj(&[(S("x"),v_x_147.get()),
(S("y"),v_y_148.get())])])?;
}}let _={let old=v_stage_145.get();let new=c.add(old,D(1.0));store(&v_stage_145,new);new};}}
return Ok(c.obj(&[(S("stageCount"),v_stageCount_140.get()),
(S("activeStage"),v_activeStage_141.get()),
(S("stages"),v_stages_143.get())]));
}
Ok(U)
}
// DareuHidClient_readPollingRate @ 338
fn v_DareuHidClient_readPollingRate_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_150=Cell::new(U);
let v_rate_151=Cell::new(U);
store(&v_data_150,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("pollingRate"))?,D(2.0)])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_data_150.get()])?))){return Err(c.new_(c.global("Error"),&[S("The Dareu polling-rate checksum is invalid.")])?);}
store(&v_rate_151,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuPollingRateHz")?,U,&[c.get(v_data_150.get(),D(0.0))?,c.method(this,S("pollingRates"),&[])?])?);
if c.truth(B(c.eq(v_rate_151.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The Dareu polling-rate value is unsupported on this connection.")])?);}
return Ok(v_rate_151.get());
}
Ok(U)
}
// DareuHidClient_readDpiLighting @ 347
fn v_DareuHidClient_readDpiLighting_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_lighting_153=Cell::new(U);
store(&v_lighting_153,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeDpiLedState")?,U,&[c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLed"))?,D(8.0)])?)?])?);
if c.truth(B(!c.truth(v_lighting_153.get()))){return Err(c.new_(c.global("Error"),&[S("The Dareu DPI indicator data is invalid.")])?);}
return Ok(v_lighting_153.get());
}
Ok(U)
}
// DareuHidClient_readDpiLedSleepTimeout @ 353
fn v_DareuHidClient_readDpiLedSleepTimeout_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_155=Cell::new(U);
let v_seconds_156=Cell::new(U);
store(&v_data_155,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLedSleep"))?,D(2.0)])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_data_155.get()])?))){return Err(c.new_(c.global("Error"),&[S("The Dareu DPI indicator sleep checksum is invalid.")])?);}
store(&v_seconds_156,D(c.num(c.get(v_data_155.get(),D(0.0))?)*c.num(D(10.0))));
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidSleepTimeout")?,U,&[v_seconds_156.get()])?))){return Err(c.new_(c.global("Error"),&[S("The Dareu DPI indicator sleep value is unsupported.")])?);}
return Ok(v_seconds_156.get());
}
Ok(U)
}
// DareuHidClient_readSleepTimeout @ 362
fn v_DareuHidClient_readSleepTimeout_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_enabled_158=Cell::new(U);
let v_value_159=Cell::new(U);
let v_seconds_160=Cell::new(U);
store(&v_enabled_158,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("sleepEnabled"))?,D(2.0)])?)?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_enabled_158.get()])?));if !c.truth(left){{let left=B(!c.eq(c.get(v_enabled_158.get(),D(0.0))?,D(0.0)));if c.truth(left){B(!c.eq(c.get(v_enabled_158.get(),D(0.0))?,D(1.0)))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Dareu sleep enable value is invalid.")])?);
}}
if c.truth(B(c.eq(c.get(v_enabled_158.get(),D(0.0))?,D(0.0)))){return Ok(D(0.0));}
store(&v_value_159,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("sleepTimeout"))?,D(2.0)])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuHasValidMemoryChecksum")?,U,&[v_value_159.get()])?))){return Err(c.new_(c.global("Error"),&[S("The Dareu sleep timeout checksum is invalid.")])?);}
store(&v_seconds_160,D(c.num(c.get(v_value_159.get(),D(0.0))?)*c.num(D(10.0))));
if c.truth({let left=B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuIsValidSleepTimeout")?,U,&[v_seconds_160.get()])?));if !c.truth(left){B(c.eq(v_seconds_160.get(),D(0.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Dareu sleep timeout is invalid.")])?);}
return Ok(v_seconds_160.get());
}
Ok(U)
}
// callback @ 382
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_163=caps[0];
let v_mappings_164=caps[1];
let v_fixed_165=caps[2];
let v_button_167=Cell::new(U);
let v_index_168=Cell::new(U);
store(&v_button_167,arg(args,0));
store(&v_index_168,arg(args,1));
{
let v_action_169=Cell::new(U);
store(&v_action_169,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeButtonAssignment")?,U,&[c.method(c.val(v_data_163),S("slice"),&[D(c.num(v_index_168.get())*c.num(D(4.0))),c.add(D(c.num(v_index_168.get())*c.num(D(4.0))),D(4.0))])?])?);
let _={let obj=c.val(v_mappings_164);let key=c.get(v_button_167.get(),S("name"))?;c.set(obj,key,{let left=v_action_169.get();if left.nil(){S("Custom (read-only)")}else{left}})?};
if c.truth(B(!c.truth(v_action_169.get()))){let _=c.method(c.val(v_fixed_165),S("push"),&[c.get(v_button_167.get(),S("name"))?])?;}
}
Ok(U)
}
// DareuHidClient_readButtons @ 377
fn v_DareuHidClient_readButtons_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buttons_162=Cell::new(U);
let v_data_163=c.slot(U);
let v_mappings_164=c.slot(U);
let v_fixed_165=c.slot(U);
store(&v_buttons_162,c.method(this,S("buttons"),&[])?);
c.assign(v_data_163,c.wait(c.method(this,S("readBuffer"),&[c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("buttonAssignments"))?,D(c.num(c.get(v_buttons_162.get(),S("length"))?)*c.num(D(4.0)))])?)?);
c.assign(v_mappings_164,c.obj(&[]));
c.assign(v_fixed_165,c.list(&[]));
let _=c.method(v_buttons_162.get(),S("forEach"),&[c.func(v_callback_166,false,Some(this),&[v_data_163,v_mappings_164,v_fixed_165])])?;
return Ok(c.obj(&[(S("mappings"),c.val(v_mappings_164)),
(S("fixed"),c.val(v_fixed_165))]));
}
Ok(U)
}
// DareuHidClient_writeDpiStage @ 390
fn v_DareuHidClient_writeDpiStage_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_171=Cell::new(U);
let v_stage_172=Cell::new(U);
let v_dpi_173=Cell::new(U);
store(&v_config_171,arg(args,0));
store(&v_stage_172,arg(args,1));
store(&v_dpi_173,arg(args,2));
{
let v_maxDpi_174=Cell::new(U);
let v_id_175=Cell::new(U);
let v_data_176=Cell::new(U);
let _=c.method(this,S("assertStage"),&[v_config_171.get(),v_stage_172.get()])?;
store(&v_maxDpi_174,c.get(c.method(this,S("mouse"),&[])?,S("dpiMax"))?);
store(&v_id_175,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDpiId")?,U,&[v_dpi_173.get(),v_maxDpi_174.get()])?);
if c.truth(B(c.eq(v_id_175.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dareu DPI must be "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_MIN")?,S("–"),c.method(v_maxDpi_174.get(),S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_DPI_STEP")?,S("-DPI steps.")])])?);}
store(&v_data_176,c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_id_175.get())&c.int(D(255.0)))as f64),D((c.int(v_id_175.get())&c.int(D(255.0)))as f64),D((c.int(v_id_175.get())>>(c.int(D(8.0))&31))as f64),D(0.0)])])?);
let _={let obj=v_data_176.get();let key=D(3.0);c.set(obj,key,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuChecksum")?,U,&[v_data_176.get()])?)?};
let _=c.wait(c.method(this,S("writeBuffer"),&[c.add(c.get(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MEMORY_ADDRESS")?,S("dpiLegacyStages"))?,D(c.num(v_stage_172.get())*c.num(D(4.0)))),v_data_176.get()])?)?;
}
Ok(U)
}
// DareuHidClient_ensureActive @ 400
fn v_DareuHidClient_ensureActive_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_178=Cell::new(U);
let v_pairing_179=Cell::new(U);
let v_info_180=Cell::new(U);
store(&v_response_178,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuCheckActiveRequest")?,U,&[])?])?)?);
if c.truth(B(!c.eq(c.get(v_response_178.get(),D(5.0))?,D(1.0)))){return Err(c.new_(c.global("Error"),&[S("The Dareu mouse is offline. Wake it or pair it to this receiver, then retry.")])?);}
store(&v_pairing_179,c.get(c.method(this,S("product"),&[])?,S("pairing"))?);
if c.truth(B(!c.truth(v_pairing_179.get()))){return Ok(U);}
store(&v_info_180,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeDeviceInfo")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuGetDeviceInfoRequest")?,U,&[])?])?)?])?);
if c.truth({let left=B(!c.eq('v_opt_181: {c.get({let optional=v_info_180.get();if optional.nil(){break 'v_opt_181 U;}optional},S("cid"))?},c.get(v_pairing_179.get(),S("cid"))?));if !c.truth(left){B(!c.eq(c.get(v_info_180.get(),S("mid"))?,c.get(v_pairing_179.get(),S("mid"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Dareu receiver is paired with a mouse other than the "),c.get(c.method(this,S("mouse"),&[])?,S("name"))?,S(", which is not supported yet.")])])?);
}}
}
Ok(U)
}
// DareuHidClient_readBuffer @ 414
fn v_DareuHidClient_readBuffer_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_183=Cell::new(U);
let v_length_184=Cell::new(U);
store(&v_address_183,arg(args,0));
store(&v_length_184,arg(args,1));
{
let v_bytes_185=Cell::new(U);
let v_requests_186=Cell::new(U);
store(&v_bytes_185,c.new_(c.global("Uint8Array"),&[v_length_184.get()])?);
store(&v_requests_186,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuReadBufferRequests")?,U,&[v_address_183.get(),v_length_184.get()])?);
{let v_index_188=Cell::new(U);store(&v_index_188,D(0.0));'v_loop_187: while c.truth(B(c.cmp(v_index_188.get(),c.get(v_requests_186.get(),S("length"))?)<0.0)){c.step()?;'v_loop_187_next: {{
let v_request_189=Cell::new(U);
let v_chunk_190=Cell::new(U);
store(&v_request_189,c.get(v_requests_186.get(),v_index_188.get())?);
store(&v_chunk_190,c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuDecodeReadBufferReply")?,U,&[v_request_189.get(),c.wait(c.method(this,S("exchange"),&[v_request_189.get()])?)?])?);
if c.truth(B(!c.truth(v_chunk_190.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Dareu memory read failed at 0x"),c.method(c.add(v_address_183.get(),D(c.num(v_index_188.get())*c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?))),S("toString"),&[D(16.0)])?,S(".")])])?);}
let _=c.method(v_bytes_185.get(),S("set"),&[v_chunk_190.get(),D(c.num(v_index_188.get())*c.num(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_MAX_BUFFER_CHUNK")?))])?;
}}let _={let old=v_index_188.get();let new=c.add(old,D(1.0));store(&v_index_188,new);new};}}
return Ok(v_bytes_185.get());
}
Ok(U)
}
// DareuHidClient_writeBuffer @ 426
fn v_DareuHidClient_writeBuffer_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_192=Cell::new(U);
let v_data_193=Cell::new(U);
store(&v_address_192,arg(args,0));
store(&v_data_193,arg(args,1));
{

{'v_loop_194: for elem in c.items(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuWriteBufferRequests")?,U,&[v_address_192.get(),v_data_193.get()])?)?{c.step()?;let v_request_195=Cell::new(U);store(&v_request_195,elem);'v_loop_194_next: {{

let _=c.wait(c.method(this,S("exchange"),&[v_request_195.get()])?)?;
}}}}
}
Ok(U)
}
// callback @ 438
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_200=caps[0];
let v_request_197=caps[1];
let v_reject_201=caps[2];


{

if c.truth(B(c.eq('v_opt_204: {c.get({let optional=c.get(this,S("waiter"))?;if optional.nil(){break 'v_opt_204 U;}optional},S("resolve"))?},c.val(v_resolve_200)))){let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};}
let _=c.call(c.val(v_reject_201),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Dareu mouse did not answer command 0x"),c.method(c.get(c.val(v_request_197),D(0.0))?,S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 437
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_197=caps[0];
let v_resolve_200=c.slot(U);
let v_reject_201=c.slot(U);
c.assign(v_resolve_200,arg(args,0));
c.assign(v_reject_201,arg(args,1));
{
let v_timer_202=Cell::new(U);
store(&v_timer_202,c.call(c.global("setTimeout"),U,&[c.func(v_callback_203,false,Some(this),&[v_resolve_200,v_request_197,v_reject_201]),c.load("m_drivers_dareu_hid",super::m_drivers_dareu_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("request"),c.val(v_request_197)),
(S("resolve"),c.val(v_resolve_200)),
(S("reject"),c.val(v_reject_201)),
(S("timer"),v_timer_202.get())]))?};
}
Ok(U)
}
// DareuHidClient_exchange @ 433
fn v_DareuHidClient_exchange_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_197=c.slot(U);
c.assign(v_request_197,arg(args,0));
{
let v_response_198=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("waiter"))?){return Err(c.new_(c.global("Error"),&[S("Another Dareu request is already in progress.")])?);}
store(&v_response_198,c.new_(c.global("Promise"),&[c.func(v_callback_199,false,Some(this),&[v_request_197])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[c.val(v_request_197)])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_205=Cell::new(U);store(&v_error_205,caught);{

let _=c.method(this,S("failWaiter"),&[{if c.truth(B(c.is_a(v_error_205.get(),c.global("Error")))){v_error_205.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_205.get()])?])?}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_198.get())?);
}
Ok(U)
}
// callback @ 455
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 455
fn v_callback_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// DareuHidClient_serialized @ 453
fn v_DareuHidClient_serialized_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_207=Cell::new(U);
store(&v_operation_207,arg(args,0));
{
let v_run_208=Cell::new(U);
store(&v_run_208,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_207.get(),v_operation_207.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_208.get(),S("then"),&[c.func(v_callback_209,false,Some(this),&[]),c.func(v_callback_210,false,Some(this),&[])])?)?};
return Ok(v_run_208.get());
}
Ok(U)
}
// DareuHidClient_failWaiter @ 458
fn v_DareuHidClient_failWaiter_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_212=Cell::new(U);
store(&v_error_212,arg(args,0));
{
let v_waiter_213=Cell::new(U);
store(&v_waiter_213,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_213.get()))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_213.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_213.get(),S("reject"),&[v_error_212.get()])?;
}
Ok(U)
}
// DareuHidClient_assertStage @ 466
fn v_DareuHidClient_assertStage_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_215=Cell::new(U);
let v_stage_216=Cell::new(U);
store(&v_config_215,arg(args,0));
store(&v_stage_216,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_216.get()])?));if !c.truth(left){B(c.cmp(v_stage_216.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_216.get(),c.get(v_config_215.get(),S("stageCount"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(v_config_215.get(),S("stageCount"))?,S(".")])])?);}
}
Ok(U)
}
// DareuHidClient_product @ 470
fn v_DareuHidClient_product_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_218=Cell::new(U);
store(&v_product_218,c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_product_218.get()))){return Err(c.new_(c.global("Error"),&[S("This Dareu product is not supported.")])?);}
return Ok(v_product_218.get());
}
Ok(U)
}
// DareuHidClient_mouse @ 476
fn v_DareuHidClient_mouse_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.method(this,S("product"),&[])?,S("mouse"))?);
}
Ok(U)
}
// DareuHidClient_pollingRates @ 479
fn v_DareuHidClient_pollingRates_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mouse_221=Cell::new(U);
store(&v_mouse_221,c.method(this,S("mouse"),&[])?);
return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){c.get(v_mouse_221.get(),S("wirelessPollingRates"))?}else{c.get(v_mouse_221.get(),S("wiredPollingRates"))?}});
}
Ok(U)
}
// DareuHidClient_buttons @ 483
fn v_DareuHidClient_buttons_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_BUTTONS")?,S("slice"),&[D(0.0),c.get(c.method(this,S("mouse"),&[])?,S("buttonCount"))?])?);
}
Ok(U)
}
// DareuHidClient_assertDpiLed @ 486
fn v_DareuHidClient_assertDpiLed_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.method(this,S("mouse"),&[])?,S("hasDpiLed"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.method(this,S("mouse"),&[])?,S("name"))?,S(" has no DPI indicator.")])])?);}
}
Ok(U)
}
// callback @ 491
fn v_callback_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minimum_225=caps[0];
let v___229=Cell::new(U);
let v_index_230=Cell::new(U);
store(&v___229,arg(args,0));
store(&v_index_230,arg(args,1));
Ok(c.add(c.val(v_minimum_225),v_index_230.get()))
}
// DareuHidClient_range @ 490
fn v_DareuHidClient_range_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minimum_225=c.slot(U);
let v_maximum_226=Cell::new(U);
let v_v_227=arg(args,0);c.assign(v_minimum_225,c.get(v_v_227,D(0.0))?);store(&v_maximum_226,c.get(v_v_227,D(1.0))?);
{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(v_maximum_226.get())-c.num(c.val(v_minimum_225))),D(1.0)))]),c.func(v_callback_228,false,Some(this),&[v_minimum_225])])?);
}
Ok(U)
}
// DareuHidClient_formatFirmware @ 493
fn v_DareuHidClient_formatFirmware_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_232=Cell::new(U);
store(&v_version_232,arg(args,0));
{

return Ok(c.concat(&[S(""),c.method(c.method(D(((c.int(v_version_232.get())as u32)>>(c.int(D(8.0))&31))as f64),S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S("."),c.method(c.method(c.method(D((c.int(v_version_232.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("toUpperCase"),&[])?,S("")]));
}
Ok(U)
}
// DareuHidClient_batteryState @ 496
fn v_DareuHidClient_batteryState_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_234=Cell::new(U);
let v_status_235=Cell::new(U);
store(&v_percent_234,arg(args,0));
store(&v_status_235,arg(args,1));
{

if c.truth({let left=B(c.eq(v_status_235.get(),D(1.0)));if !c.truth(left){B(c.eq(v_status_235.get(),D(2.0)))}else{left}}){return Ok(S("Charging"));}
if c.truth(B(c.eq(v_status_235.get(),D(0.0)))){return Ok({if c.truth(B(c.eq(v_percent_234.get(),D(100.0)))){S("Full")}else{S("Discharging")}});}
return Ok(S("Unknown"));
}
Ok(U)
}
// callback @ 506
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_239=Cell::new(U);
store(&v_collection_239,arg(args,0));
Ok(c.list(&{let mut v_v_240=Vec::new();v_v_240.push(v_collection_239.get());v_v_240.extend(c.items(c.method(this,S("flattenCollections"),&[c.get(v_collection_239.get(),S("children"))?])?)?);v_v_240}))
}
// DareuHidClient_flattenCollections @ 505
fn v_DareuHidClient_flattenCollections_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_237=Cell::new(U);
store(&v_collections_237,arg(args,0));
{

return Ok(c.method(v_collections_237.get(),S("flatMap"),&[c.func(v_callback_238,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 509
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_244=Cell::new(U);
let v_item_245=Cell::new(U);
store(&v_sum_244,arg(args,0));
store(&v_item_245,arg(args,1));
Ok(c.add(v_sum_244.get(),D(c.num(c.get(v_item_245.get(),S("reportSize"))?)*c.num(c.get(v_item_245.get(),S("reportCount"))?))))
}
// DareuHidClient_reportLength @ 508
fn v_DareuHidClient_reportLength_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_242=Cell::new(U);
store(&v_report_242,arg(args,0));
{

return Ok(D(c.num(c.method(c.get(v_report_242.get(),S("items"))?,S("reduce"),&[c.func(v_callback_243,false,Some(this),&[]),D(0.0)])?)/c.num(D(8.0))));
}
Ok(U)
}
// callback @ 14
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_248=Cell::new(U);
store(&v_event_248,arg(args,0));
{
let v_reply_249=Cell::new(U);
let v_waiter_250=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_248.get(),S("reportId"))?,c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_REPORT_ID")?))){return Ok(U);}
store(&v_reply_249,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_248.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_248.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_248.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_248.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_waiter_250,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_250.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_dareu_index",super::m_dareu_index::init,"dareuMatchesReply")?,U,&[c.get(v_waiter_250.get(),S("request"))?,v_reply_249.get()])?))}else{left}}){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_250.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_250.get(),S("resolve"),&[v_reply_249.get()])?;
}
Ok(U)
}
// DareuHidClient_fields @ 0
fn v_DareuHidClient_fields_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_247,false,Some(this),&[]))?};
}
Ok(U)
}
