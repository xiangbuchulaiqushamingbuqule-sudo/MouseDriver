// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/coolermaster/mm712-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_coolermaster_mm712_hid","visibleSlot",c.func(v_visibleSlot_1,false,None,&[]));
c.define("m_drivers_coolermaster_mm712_hid","brightnessPercent",c.func(v_brightnessPercent_5,false,None,&[]));
c.define("m_drivers_coolermaster_mm712_hid","lightingTarget",c.func(v_lightingTarget_7,false,None,&[]));
c.define("m_drivers_coolermaster_mm712_hid","fixedButtons",c.func(v_fixedButtons_12,false,None,&[]));
c.define("m_drivers_coolermaster_mm712_hid","RESPONSE_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_coolermaster_mm712_hid","STATUS_ATTEMPTS",D(3.0));
c.define("m_drivers_coolermaster_mm712_hid","NAME",S("Cooler Master MM712"));
c.define("m_drivers_coolermaster_mm712_hid","SLEEP_OFF",D(65535.0));
c.define("m_drivers_coolermaster_mm712_hid","LIGHTING_MODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Static"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_STATIC")?]),c.list(&[S("Breathing single"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_BREATHING")?]),c.list(&[S("Cycling"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_CYCLE")?]),c.list(&[S("Off"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_OFF")?])])])?);
c.define("m_drivers_coolermaster_mm712_hid","CoolerMasterMm712HidClient",{let class=c.class("CoolerMasterMm712HidClient",U,c.func(v_CoolerMasterMm712HidClient_fields_268,false,None,&[]),c.func(v_CoolerMasterMm712HidClient_constructor_16,false,None,&[]),&[(true,false,"isSupported",c.func(v_CoolerMasterMm712HidClient_isSupported_18,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_CoolerMasterMm712HidClient_pollIntervalMs_24,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_CoolerMasterMm712HidClient_getDpiOptions_25,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_CoolerMasterMm712HidClient_getSupportedPollingRates_29,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_CoolerMasterMm712HidClient_getDebounceOptions_31,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_CoolerMasterMm712HidClient_getDebounceMaxMs_33,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_CoolerMasterMm712HidClient_getSleepOptions_34,false,None,&[])),
(false,false,"open",c.func(v_CoolerMasterMm712HidClient_open_36,true,None,&[])),
(false,false,"close",c.func(v_CoolerMasterMm712HidClient_close_38,true,None,&[])),
(false,false,"startNotifications",c.func(v_CoolerMasterMm712HidClient_startNotifications_40,true,None,&[])),
(false,false,"readStatus",c.func(v_CoolerMasterMm712HidClient_readStatus_42,false,None,&[])),
(false,false,"setDpi",c.func(v_CoolerMasterMm712HidClient_setDpi_64,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_CoolerMasterMm712HidClient_setActiveDpiStage_71,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_CoolerMasterMm712HidClient_setDpiStageValue_76,true,None,&[])),
(false,false,"setDpiStageAxes",c.func(v_CoolerMasterMm712HidClient_setDpiStageAxes_79,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_CoolerMasterMm712HidClient_setDpiStageCount_86,true,None,&[])),
(false,false,"setPollingRate",c.func(v_CoolerMasterMm712HidClient_setPollingRate_91,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_CoolerMasterMm712HidClient_setLiftOffDistance_94,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_CoolerMasterMm712HidClient_setAngleSnapping_97,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_CoolerMasterMm712HidClient_setSleepTimeout_100,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_CoolerMasterMm712HidClient_setDebounceTime_104,true,None,&[])),
(false,false,"setProfile",c.func(v_CoolerMasterMm712HidClient_setProfile_113,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_CoolerMasterMm712HidClient_setButtonMapping_116,true,None,&[])),
(false,false,"setLighting",c.func(v_CoolerMasterMm712HidClient_setLighting_130,true,None,&[])),
(false,false,"readSnapshot",c.func(v_CoolerMasterMm712HidClient_readSnapshot_147,true,None,&[])),
(false,false,"readProfile",c.func(v_CoolerMasterMm712HidClient_readProfile_157,true,None,&[])),
(false,false,"switchProfile",c.func(v_CoolerMasterMm712HidClient_switchProfile_158,true,None,&[])),
(false,false,"readDebounce",c.func(v_CoolerMasterMm712HidClient_readDebounce_160,true,None,&[])),
(false,false,"readLightingMode",c.func(v_CoolerMasterMm712HidClient_readLightingMode_161,true,None,&[])),
(false,false,"readLightingEffect",c.func(v_CoolerMasterMm712HidClient_readLightingEffect_162,true,None,&[])),
(false,false,"readLighting",c.func(v_CoolerMasterMm712HidClient_readLighting_164,true,None,&[])),
(false,false,"readButtons",c.func(v_CoolerMasterMm712HidClient_readButtons_174,true,None,&[])),
(false,false,"updatePerformance",c.func(v_CoolerMasterMm712HidClient_updatePerformance_175,false,None,&[])),
(false,false,"transaction",c.func(v_CoolerMasterMm712HidClient_transaction_189,false,None,&[])),
(false,false,"recover",c.func(v_CoolerMasterMm712HidClient_recover_200,true,None,&[])),
(false,false,"expectProfile",c.func(v_CoolerMasterMm712HidClient_expectProfile_203,true,None,&[])),
(false,false,"readBlock",c.func(v_CoolerMasterMm712HidClient_readBlock_205,true,None,&[])),
(false,false,"writeBlock",c.func(v_CoolerMasterMm712HidClient_writeBlock_214,true,None,&[])),
(false,false,"commit",c.func(v_CoolerMasterMm712HidClient_commit_219,true,None,&[])),
(false,false,"request",c.func(v_CoolerMasterMm712HidClient_request_220,false,None,&[])),
(false,false,"reportSize",c.func(v_CoolerMasterMm712HidClient_reportSize_225,false,None,&[])),
(false,false,"candidates",c.func(v_CoolerMasterMm712HidClient_candidates_226,true,None,&[])),
(false,false,"connect",c.func(v_CoolerMasterMm712HidClient_connect_234,true,None,&[])),
(false,false,"expectGeneration",c.func(v_CoolerMasterMm712HidClient_expectGeneration_240,false,None,&[])),
(false,false,"attach",c.func(v_CoolerMasterMm712HidClient_attach_242,true,None,&[])),
(false,false,"read",c.func(v_CoolerMasterMm712HidClient_read_246,true,None,&[])),
(false,false,"exchange",c.func(v_CoolerMasterMm712HidClient_exchange_249,false,None,&[])),
(false,false,"serialized",c.func(v_CoolerMasterMm712HidClient_serialized_259,false,None,&[])),
(false,false,"failWaiter",c.func(v_CoolerMasterMm712HidClient_failWaiter_265,false,None,&[]))]);class});
Ok(U)
}
// visibleSlot @ 517
fn v_visibleSlot_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_performance_2=Cell::new(U);
let v_stage_3=Cell::new(U);
store(&v_performance_2,arg(args,0));
store(&v_stage_3,arg(args,1));
{
let v_slot_4=Cell::new(U);
store(&v_slot_4,c.get(c.get(v_performance_2.get(),S("enabledStages"))?,v_stage_3.get())?);
if c.truth(B(c.eq(v_slot_4.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The MM712 has no DPI stage "),c.add(v_stage_3.get(),D(1.0)),S(".")])])?);}
return Ok(v_slot_4.get());
}
Ok(U)
}
// brightnessPercent @ 523
fn v_brightnessPercent_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_6=Cell::new(U);
store(&v_effect_6,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_effect_6.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?);
}
Ok(U)
}
// lightingTarget @ 527
fn v_lightingTarget_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stored_8=Cell::new(U);
let v_lighting_9=Cell::new(U);
store(&v_stored_8,arg(args,0));
store(&v_lighting_9,arg(args,1));
{
let v_color_10=Cell::new(U);
let v_recolored_11=Cell::new(U);
store(&v_color_10,{if c.truth(c.get(v_lighting_9.get(),S("color"))?){c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterParseHexColor")?,U,&[c.get(v_lighting_9.get(),S("color"))?])?}else{c.get(v_stored_8.get(),S("color"))?}});
store(&v_recolored_11,{let left={let left=B(!c.eq(c.get(v_color_10.get(),S("r"))?,c.get(c.get(v_stored_8.get(),S("color"))?,S("r"))?));if !c.truth(left){B(!c.eq(c.get(v_color_10.get(),S("g"))?,c.get(c.get(v_stored_8.get(),S("color"))?,S("g"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_color_10.get(),S("b"))?,c.get(c.get(v_stored_8.get(),S("color"))?,S("b"))?))}else{left}});
return Ok(c.obj(&[(S("preset"),{if c.truth(v_recolored_11.get()){c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_CUSTOM_COLOR")?}else{c.get(v_stored_8.get(),S("preset"))?}}),
(S("brightness"),{if c.truth({let left=B(c.loose(c.get(v_lighting_9.get(),S("brightness"))?,Null));if !c.truth(left){B(c.eq(c.get(v_lighting_9.get(),S("brightness"))?,c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"brightnessPercent")?,U,&[v_stored_8.get()])?))}else{left}}){c.get(v_stored_8.get(),S("brightness"))?}else{D(c.num(D(c.num(c.get(v_lighting_9.get(),S("brightness"))?)*c.num(D(255.0))))/c.num(D(100.0)))}}),
(S("speed"),{if c.truth(B(c.loose(c.get(v_lighting_9.get(),S("speed"))?,Null))){c.get(v_stored_8.get(),S("speed"))?}else{D(c.num(c.get(v_lighting_9.get(),S("speed"))?)-c.num(D(1.0)))}}),
(S("color"),v_color_10.get())]));
}
Ok(U)
}
// fixedButtons @ 545
fn v_fixedButtons_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_13=Cell::new(U);
store(&v_buttons_13,arg(args,0));
{

return Ok(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.new_(c.global("Set"),&[c.list(&{let mut v_v_15=Vec::new();v_v_15.push(S("Left"));v_v_15.extend(c.items(c.get(v_buttons_13.get(),S("unknown"))?)?);v_v_15.extend(c.items({if c.truth(c.get(v_buttons_13.get(),S("comboButton"))?){c.list(&[c.get(v_buttons_13.get(),S("comboButton"))?])}else{c.list(&[])}})?);v_v_15})])?)?);v_v_14}));
}
Ok(U)
}
// CoolerMasterMm712HidClient_constructor @ 46
fn v_CoolerMasterMm712HidClient_constructor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_17.get())?};
}
Ok(U)
}
// callback @ 52
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usagePage_21=Cell::new(U);
let v_usage_22=Cell::new(U);
let v_v_23=arg(args,0);store(&v_usagePage_21,c.get(v_v_23,S("usagePage"))?);store(&v_usage_22,c.get(v_v_23,S("usage"))?);
Ok({let left=B(c.eq(v_usagePage_21.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_USAGE_PAGE")?));if c.truth(left){B(c.eq(v_usage_22.get(),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_USAGE")?))}else{left}})
}
// CoolerMasterMm712HidClient_isSupported @ 49
fn v_CoolerMasterMm712HidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_19.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_19.get(),S("collections"))?,S("some"),&[c.func(v_callback_20,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// CoolerMasterMm712HidClient_pollIntervalMs @ 54
fn v_CoolerMasterMm712HidClient_pollIntervalMs_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// callback @ 58
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___27=Cell::new(U);
let v_index_28=Cell::new(U);
store(&v___27,arg(args,0));
store(&v_index_28,arg(args,1));
Ok(c.add(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MIN")?,D(c.num(v_index_28.get())*c.num(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STEP")?))))
}
// CoolerMasterMm712HidClient_getDpiOptions @ 57
fn v_CoolerMasterMm712HidClient_getDpiOptions_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MAX")?)-c.num(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MIN")?)))/c.num(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STEP")?)),D(1.0)))]),c.func(v_callback_26,false,Some(this),&[])])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_getSupportedPollingRates @ 60
fn v_CoolerMasterMm712HidClient_getSupportedPollingRates_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_30=Vec::new();v_v_30.extend(c.items(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_POLLING_RATES")?)?);v_v_30}));
}
Ok(U)
}
// CoolerMasterMm712HidClient_getDebounceOptions @ 63
fn v_CoolerMasterMm712HidClient_getDebounceOptions_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_32=Vec::new();v_v_32.extend(c.items(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DEBOUNCE_OPTIONS")?)?);v_v_32}));
}
Ok(U)
}
// CoolerMasterMm712HidClient_getDebounceMaxMs @ 66
fn v_CoolerMasterMm712HidClient_getDebounceMaxMs_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DEBOUNCE_OPTIONS")?,S("at"),&[D(-c.num(D(1.0)))])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_getSleepOptions @ 69
fn v_CoolerMasterMm712HidClient_getSleepOptions_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_SLEEP_OPTIONS")?)?);v_v_35}));
}
Ok(U)
}
// callback @ 73
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CoolerMasterMm712HidClient_open @ 72
fn v_CoolerMasterMm712HidClient_open_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("serialized"),&[c.func(v_callback_37,true,Some(this),&[])])?)?;
}
Ok(U)
}
// CoolerMasterMm712HidClient_close @ 75
fn v_CoolerMasterMm712HidClient_close_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_link_39=Cell::new(U);
let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("The MM712 was closed.")])?])?;
store(&v_link_39,c.get(this,S("link"))?);
let _={let obj=this;let key=S("link");c.set(obj,key,Null)?};
if c.truth(B(!c.truth(v_link_39.get()))){return Ok(U);}
let _=c.method(v_link_39.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(v_link_39.get(),S("opened"))?){let _=c.wait(c.method(v_link_39.get(),S("close"),&[])?)?;}
}
Ok(U)
}
// CoolerMasterMm712HidClient_startNotifications @ 86
fn v_CoolerMasterMm712HidClient_startNotifications_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_41=Cell::new(U);
store(&v__onChange_41,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 120
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_45=caps[0];
let v_slot_54=Cell::new(U);
store(&v_slot_54,arg(args,0));
Ok(c.get(c.get(c.get(c.val(v_performance_45),S("stages"))?,v_slot_54.get())?,S("x"))?)
}
// callback @ 121
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_45=caps[0];
let v_slot_56=Cell::new(U);
store(&v_slot_56,arg(args,0));
Ok(c.get(c.get(c.get(c.val(v_performance_45),S("stages"))?,v_slot_56.get())?,S("y"))?)
}
// callback @ 122
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_45=caps[0];
let v_slot_58=Cell::new(U);
store(&v_slot_58,arg(args,0));
Ok(c.get(c.get(c.get(c.val(v_performance_45),S("stages"))?,v_slot_58.get())?,S("x"))?)
}
// callback @ 123
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_performance_45=caps[0];
let v_slot_60=Cell::new(U);
store(&v_slot_60,arg(args,0));
Ok(c.get(c.get(c.get(c.val(v_performance_45),S("stages"))?,v_slot_60.get())?,S("y"))?)
}
// callback @ 90
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_44=Cell::new(U);
let v_performance_45=c.slot(U);
let v_debounceMs_46=Cell::new(U);
let v_lighting_47=Cell::new(U);
let v_buttons_48=Cell::new(U);
let v_order_49=Cell::new(U);
let v_active_50=Cell::new(U);
let _=c.wait(c.method(this,S("recover"),&[])?)?;
let v_v_51=c.wait(c.method(this,S("readSnapshot"),&[])?)?;store(&v_status_44,c.get(v_v_51,S("status"))?);c.assign(v_performance_45,c.get(v_v_51,S("performance"))?);store(&v_debounceMs_46,c.get(v_v_51,S("debounceMs"))?);store(&v_lighting_47,c.get(v_v_51,S("lighting"))?);store(&v_buttons_48,c.get(v_v_51,S("buttons"))?);
store(&v_order_49,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712StageOrder")?,U,&[c.val(v_performance_45)])?);
store(&v_active_50,c.get(c.get(c.val(v_performance_45),S("stages"))?,c.get(c.val(v_performance_45),S("activeStage"))?)?);
return Ok({let v_obj_52=c.obj(&[]);c.set(v_obj_52,S("brand"),S("Cooler Master"))?;
c.set(v_obj_52,S("name"),c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"NAME")?)?;
c.set(v_obj_52,S("ui"),c.obj(&[(S("family"),S("coolermaster-mm712")),
(S("defaultDisplayName"),c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"NAME")?),
(S("valuesVerified"),B(true)),
(S("settingsReady"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideMotionSync"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MIN")?),
(S("maxDpi"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_MAX")?),
(S("stepDpi"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DPI_STEP")?)]))]))?;
c.set(v_obj_52,S("batteryPercent"),c.get(v_status_44.get(),S("batteryPercent"))?)?;
c.set(v_obj_52,S("batteryState"),{if c.truth(c.get(v_status_44.get(),S("charging"))?){S("Charging")}else{{if c.truth(c.get(v_status_44.get(),S("wireless"))?){S("Discharging")}else{S("Unknown")}}}})?;
c.set(v_obj_52,S("dpi"),c.get(v_active_50.get(),S("x"))?)?;
c.set(v_obj_52,S("dpiY"),c.get(v_active_50.get(),S("y"))?)?;
c.set(v_obj_52,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_52,S("dpiStages"),c.method(c.get(c.val(v_performance_45),S("enabledStages"))?,S("map"),&[c.func(v_callback_53,false,Some(this),&[v_performance_45])])?)?;
c.set(v_obj_52,S("dpiStagesY"),c.method(c.get(c.val(v_performance_45),S("enabledStages"))?,S("map"),&[c.func(v_callback_55,false,Some(this),&[v_performance_45])])?)?;
c.set(v_obj_52,S("dpiStoredStages"),c.method(v_order_49.get(),S("map"),&[c.func(v_callback_57,false,Some(this),&[v_performance_45])])?)?;
c.set(v_obj_52,S("dpiStoredStagesY"),c.method(v_order_49.get(),S("map"),&[c.func(v_callback_59,false,Some(this),&[v_performance_45])])?)?;
c.set(v_obj_52,S("activeDpiStage"),c.method(c.get(c.val(v_performance_45),S("enabledStages"))?,S("indexOf"),&[c.get(c.val(v_performance_45),S("activeStage"))?])?)?;
c.set(v_obj_52,S("pollingRateHz"),c.get(c.val(v_performance_45),S("pollingRateHz"))?)?;
c.set(v_obj_52,S("supportedPollingRates"),c.list(&{let mut v_v_61=Vec::new();v_v_61.extend(c.items(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_POLLING_RATES")?)?);v_v_61}))?;
c.set(v_obj_52,S("debounceMs"),v_debounceMs_46.get())?;
c.set(v_obj_52,S("sleepTimeout"),c.get(c.val(v_performance_45),S("sleepTimeout"))?)?;
c.set(v_obj_52,S("liftOffDistance"),c.get(c.val(v_performance_45),S("liftOffDistance"))?)?;
c.set(v_obj_52,S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")]))?;
c.set(v_obj_52,S("angleSnapping"),c.get(c.val(v_performance_45),S("angleSnapping"))?)?;
c.set(v_obj_52,S("activeProfile"),c.add(c.get(v_status_44.get(),S("profile"))?,D(1.0)))?;
c.set(v_obj_52,S("profileCount"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PROFILE_COUNT")?)?;
c.set(v_obj_52,S("connectionType"),{if c.truth(c.get(v_status_44.get(),S("wireless"))?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_52,S("firmware"),c.list(&[]))?;
c.copy(v_obj_52,{if c.truth(v_lighting_47.get()){c.obj(&[(S("lighting"),v_lighting_47.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_52,{if c.truth(v_buttons_48.get()){c.obj(&[(S("buttonMappings"),{let v_obj_62=c.obj(&[]);c.copy(v_obj_62,c.get(v_buttons_48.get(),S("mappings"))?)?;v_obj_62}),
(S("buttonOptions"),c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTON_ACTIONS")?,S("keys"),&[])?)?);v_v_63})),
(S("fixedButtons"),c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"fixedButtons")?,U,&[v_buttons_48.get()])?)])}else{c.obj(&[])}})?;v_obj_52});
}
Ok(U)
}
// CoolerMasterMm712HidClient_readStatus @ 89
fn v_CoolerMasterMm712HidClient_readStatus_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_43,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 146
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_65=caps[0];
let v_dpiY_66=caps[1];
let v_current_70=Cell::new(U);
store(&v_current_70,arg(args,0));
Ok(c.obj(&[(S("stages"),c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712ReplaceStage")?,U,&[c.get(v_current_70.get(),S("stages"))?,c.get(v_current_70.get(),S("activeStage"))?,c.val(v_dpi_65),c.val(v_dpiY_66)])?)]))
}
// CoolerMasterMm712HidClient_setDpi @ 145
fn v_CoolerMasterMm712HidClient_setDpi_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_65=c.slot(U);
let v_dpiY_66=c.slot(U);
c.assign(v_dpi_65,arg(args,0));
let v_v_67=arg(args,1);c.assign(v_dpiY_66,if v_v_67.undef(){c.val(v_dpi_65)}else{v_v_67});
{
let v_result_68=Cell::new(U);
store(&v_result_68,c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_69,false,Some(this),&[v_dpi_65,v_dpiY_66])])?)?);
return Ok(c.get(c.get(c.get(v_result_68.get(),S("stages"))?,c.get(v_result_68.get(),S("activeStage"))?)?,S("x"))?);
}
Ok(U)
}
// callback @ 152
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_72=caps[0];
let v_current_75=Cell::new(U);
store(&v_current_75,arg(args,0));
Ok(c.obj(&[(S("activeStage"),c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"visibleSlot")?,U,&[v_current_75.get(),c.val(v_stage_72)])?)]))
}
// CoolerMasterMm712HidClient_setActiveDpiStage @ 151
fn v_CoolerMasterMm712HidClient_setActiveDpiStage_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_72=c.slot(U);
c.assign(v_stage_72,arg(args,0));
{
let v_result_73=Cell::new(U);
store(&v_result_73,c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_74,false,Some(this),&[v_stage_72])])?)?);
return Ok(c.method(c.get(v_result_73.get(),S("enabledStages"))?,S("indexOf"),&[c.get(v_result_73.get(),S("activeStage"))?])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_setDpiStageValue @ 155
fn v_CoolerMasterMm712HidClient_setDpiStageValue_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_77=Cell::new(U);
let v_dpi_78=Cell::new(U);
store(&v_stage_77,arg(args,0));
store(&v_dpi_78,arg(args,1));
{

return Ok(c.get(c.wait(c.method(this,S("setDpiStageAxes"),&[v_stage_77.get(),v_dpi_78.get(),v_dpi_78.get()])?)?,S("x"))?);
}
Ok(U)
}
// callback @ 159
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_80=caps[0];
let v_x_81=caps[1];
let v_y_82=caps[2];
let v_current_85=Cell::new(U);
store(&v_current_85,arg(args,0));
Ok(c.obj(&[(S("stages"),c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712ReplaceStage")?,U,&[c.get(v_current_85.get(),S("stages"))?,c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"visibleSlot")?,U,&[v_current_85.get(),c.val(v_stage_80)])?,c.val(v_x_81),c.val(v_y_82)])?)]))
}
// CoolerMasterMm712HidClient_setDpiStageAxes @ 158
fn v_CoolerMasterMm712HidClient_setDpiStageAxes_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_80=c.slot(U);
let v_x_81=c.slot(U);
let v_y_82=c.slot(U);
c.assign(v_stage_80,arg(args,0));
c.assign(v_x_81,arg(args,1));
c.assign(v_y_82,arg(args,2));
{
let v_result_83=Cell::new(U);
store(&v_result_83,c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_84,false,Some(this),&[v_stage_80,v_x_81,v_y_82])])?)?);
return Ok(c.get(c.get(v_result_83.get(),S("stages"))?,c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"visibleSlot")?,U,&[v_result_83.get(),c.val(v_stage_80)])?)?);
}
Ok(U)
}
// callback @ 165
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_87=caps[0];
let v_current_90=Cell::new(U);
store(&v_current_90,arg(args,0));
Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712StageCountUpdate")?,U,&[v_current_90.get(),c.val(v_count_87)])?)
}
// CoolerMasterMm712HidClient_setDpiStageCount @ 164
fn v_CoolerMasterMm712HidClient_setDpiStageCount_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_87=c.slot(U);
c.assign(v_count_87,arg(args,0));
{
let v_result_88=Cell::new(U);
store(&v_result_88,c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_89,false,Some(this),&[v_count_87])])?)?);
return Ok(c.get(c.get(v_result_88.get(),S("enabledStages"))?,S("length"))?);
}
Ok(U)
}
// callback @ 169
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_92=caps[0];


Ok(c.obj(&[(S("pollingRateHz"),c.val(v_pollingRateHz_92))]))
}
// CoolerMasterMm712HidClient_setPollingRate @ 168
fn v_CoolerMasterMm712HidClient_setPollingRate_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_92=c.slot(U);
c.assign(v_pollingRateHz_92,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_93,false,Some(this),&[v_pollingRateHz_92])])?)?,S("pollingRateHz"))?);
}
Ok(U)
}
// callback @ 174
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liftOffDistance_95=caps[0];


Ok(c.obj(&[(S("liftOffDistance"),c.val(v_liftOffDistance_95))]))
}
// CoolerMasterMm712HidClient_setLiftOffDistance @ 171
fn v_CoolerMasterMm712HidClient_setLiftOffDistance_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_95=c.slot(U);
c.assign(v_liftOffDistance_95,arg(args,0));
{

if c.truth(B(c.eq(c.val(v_liftOffDistance_95),S("Medium")))){return Err(c.new_(c.global("RangeError"),&[S("The MM712 lift-off distance is 'Low' or 'High'.")])?);}
return Ok(c.get(c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_96,false,Some(this),&[v_liftOffDistance_95])])?)?,S("liftOffDistance"))?);
}
Ok(U)
}
// callback @ 177
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_angleSnapping_98=caps[0];


Ok(c.obj(&[(S("angleSnapping"),c.val(v_angleSnapping_98))]))
}
// CoolerMasterMm712HidClient_setAngleSnapping @ 176
fn v_CoolerMasterMm712HidClient_setAngleSnapping_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_angleSnapping_98=c.slot(U);
c.assign(v_angleSnapping_98,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_99,false,Some(this),&[v_angleSnapping_98])])?)?,S("angleSnapping"))?);
}
Ok(U)
}
// callback @ 181
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sleepTimeout_102=caps[0];


Ok(c.obj(&[(S("sleepTimeout"),c.val(v_sleepTimeout_102))]))
}
// CoolerMasterMm712HidClient_setSleepTimeout @ 179
fn v_CoolerMasterMm712HidClient_setSleepTimeout_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_101=Cell::new(U);
store(&v_seconds_101,arg(args,0));
{
let v_sleepTimeout_102=c.slot(U);
c.assign(v_sleepTimeout_102,{if c.truth(B(c.eq(v_seconds_101.get(),c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"SLEEP_OFF")?))){Null}else{v_seconds_101.get()}});
return Ok(c.get(c.wait(c.method(this,S("updatePerformance"),&[c.func(v_callback_103,false,Some(this),&[v_sleepTimeout_102])])?)?,S("sleepTimeout"))?);
}
Ok(U)
}
// callback @ 188
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_110=Cell::new(U);
store(&v_value_110,arg(args,0));
{

let _=c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_DEBOUNCE")?,D(2.0),c.list(&[v_value_110.get()])])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readDebounce"),&[])?)?,v_value_110.get()))){return Err(c.new_(c.global("Error"),&[S("The MM712 did not keep the debounce time.")])?);}
return Ok(v_value_110.get());
}
Ok(U)
}
// callback @ 194
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_105=caps[0];
let v_write_108=caps[1];


Ok(c.call(c.val(v_write_108),U,&[c.val(v_ms_105)])?)
}
// callback @ 194
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_107=caps[0];
let v_write_108=caps[1];


{

let _=c.wait(c.call(c.val(v_write_108),U,&[c.val(v_before_107)])?)?;
}
Ok(U)
}
// callback @ 186
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_105=caps[0];


{
let v_before_107=c.slot(U);
let v_write_108=c.slot(U);
c.assign(v_before_107,c.wait(c.method(this,S("readDebounce"),&[])?)?);
c.assign(v_write_108,c.func(v_callback_109,true,Some(this),&[]));
return Ok(c.obj(&[(S("apply"),c.func(v_callback_111,false,Some(this),&[v_ms_105,v_write_108])),
(S("undo"),c.func(v_callback_112,true,Some(this),&[v_before_107,v_write_108]))]));
}
Ok(U)
}
// CoolerMasterMm712HidClient_setDebounceTime @ 183
fn v_CoolerMasterMm712HidClient_setDebounceTime_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_105=c.slot(U);
c.assign(v_ms_105,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DEBOUNCE_OPTIONS")?,S("includes"),&[c.val(v_ms_105)])?))){return Err(c.new_(c.global("RangeError"),&[S("The MM712 debounce time is 1-6 ms.")])?);}
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_106,true,Some(this),&[v_ms_105])])?);
}
Ok(U)
}
// callback @ 202
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_114=caps[0];


{

let _=c.wait(c.method(this,S("recover"),&[])?)?;
let _=c.wait(c.method(this,S("switchProfile"),&[D(c.num(c.val(v_profile_114))-c.num(D(1.0)))])?)?;
return Ok(c.val(v_profile_114));
}
Ok(U)
}
// CoolerMasterMm712HidClient_setProfile @ 198
fn v_CoolerMasterMm712HidClient_setProfile_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_114=c.slot(U);
c.assign(v_profile_114,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_114)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_114),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_114),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The MM712 profile must be 1-"),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PROFILE_COUNT")?,S(".")])])?);
}}
return Ok(c.method(this,S("serialized"),&[c.func(v_callback_115,true,Some(this),&[v_profile_114])])?);
}
Ok(U)
}
// callback @ 216
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_121=caps[0];
let v_offset_122=caps[1];
let v_type_125=Cell::new(U);
let v_value_126=Cell::new(U);
store(&v_type_125,arg(args,0));
store(&v_value_126,arg(args,1));
{
let v_after_127=Cell::new(U);
let _=c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?,D(4.0),c.list(&[c.get(c.val(v_request_121),D(3.0))?,v_type_125.get(),v_value_126.get()])])?])?)?;
store(&v_after_127,c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS_SIZE")?])?)?);
if c.truth({let left=B(!c.eq(c.get(v_after_127.get(),c.val(v_offset_122))?,v_type_125.get()));if !c.truth(left){B(!c.eq(c.get(v_after_127.get(),c.add(c.val(v_offset_122),D(1.0)))?,v_value_126.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The MM712 did not keep the button assignment.")])?);
}}
}
Ok(U)
}
// callback @ 224
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_121=caps[0];
let v_write_123=caps[1];
let v_action_118=caps[2];


{

let _=c.wait(c.call(c.val(v_write_123),U,&[c.get(c.val(v_request_121),D(4.0))?,c.get(c.val(v_request_121),D(5.0))?])?)?;
return Ok(c.val(v_action_118));
}
Ok(U)
}
// callback @ 228
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_120=caps[0];
let v_offset_122=caps[1];
let v_write_123=caps[2];


Ok(c.call(c.val(v_write_123),U,&[c.get(c.val(v_before_120),c.val(v_offset_122))?,c.get(c.val(v_before_120),c.add(c.val(v_offset_122),D(1.0)))?])?)
}
// callback @ 209
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_117=caps[0];
let v_action_118=caps[1];


{
let v_before_120=c.slot(U);
let v_request_121=c.slot(U);
let v_offset_122=c.slot(U);
let v_write_123=c.slot(U);
c.assign(v_before_120,c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS_SIZE")?])?)?);
if c.truth(c.method(c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"fixedButtons")?,U,&[c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodeButtons")?,U,&[c.val(v_before_120)])?])?,S("includes"),&[c.val(v_button_117)])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The MM712 "),c.val(v_button_117),S(" button cannot be remapped here.")])])?);
}}
c.assign(v_request_121,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712SetButtonRequest")?,U,&[c.method(this,S("reportSize"),&[])?,c.val(v_button_117),c.val(v_action_118)])?);
c.assign(v_offset_122,c.add(D(1.0),D(c.num(c.method(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS")?,S("indexOf"),&[c.val(v_button_117)])?)*c.num(D(2.0)))));
c.assign(v_write_123,c.func(v_callback_124,true,Some(this),&[v_request_121,v_offset_122]));
return Ok(c.obj(&[(S("apply"),c.func(v_callback_128,true,Some(this),&[v_request_121,v_write_123,v_action_118])),
(S("undo"),c.func(v_callback_129,false,Some(this),&[v_before_120,v_offset_122,v_write_123]))]));
}
Ok(U)
}
// CoolerMasterMm712HidClient_setButtonMapping @ 208
fn v_CoolerMasterMm712HidClient_setButtonMapping_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_117=c.slot(U);
let v_action_118=c.slot(U);
c.assign(v_button_117,arg(args,0));
c.assign(v_action_118,arg(args,1));
{

return Ok(c.method(this,S("transaction"),&[c.func(v_callback_119,true,Some(this),&[v_button_117,v_action_118])])?);
}
Ok(U)
}
// callback @ 245
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_140=caps[0];
let v_byte_143=Cell::new(U);
let v_index_144=Cell::new(U);
store(&v_byte_143,arg(args,0));
store(&v_index_144,arg(args,1));
Ok(B(!c.eq(v_byte_143.get(),c.get(c.val(v_request_140),v_index_144.get())?)))
}
// callback @ 239
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_132=caps[0];
let v_effect_138=Cell::new(U);
let v_activeMode_139=Cell::new(U);
store(&v_effect_138,arg(args,0));
store(&v_activeMode_139,arg(args,1));
{

if c.truth(v_effect_138.get()){{
let v_request_140=c.slot(U);
let v_after_141=Cell::new(U);
c.assign(v_request_140,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712LightingEffectRequest")?,U,&[c.method(this,S("reportSize"),&[])?,c.val(v_mode_132),v_effect_138.get()])?);
let _=c.wait(c.method(this,S("exchange"),&[c.val(v_request_140)])?)?;
store(&v_after_141,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712LightingEffectRequest")?,U,&[c.method(this,S("reportSize"),&[])?,c.val(v_mode_132),c.wait(c.method(this,S("readLightingEffect"),&[c.val(v_mode_132)])?)?])?);
if c.truth(c.method(v_after_141.get(),S("some"),&[c.func(v_callback_142,false,Some(this),&[v_request_140])])?){return Err(c.new_(c.global("Error"),&[S("The MM712 did not keep the lighting settings.")])?);}
}}
let _=c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_LIGHTING")?,D(8.0),c.list(&[v_activeMode_139.get()])])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readLightingMode"),&[])?)?,v_activeMode_139.get()))){return Err(c.new_(c.global("Error"),&[S("The MM712 did not change its lighting.")])?);}
}
Ok(U)
}
// callback @ 253
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stored_135=caps[0];
let v_lighting_131=caps[1];
let v_mode_132=caps[2];
let v_write_136=caps[3];


{

let _=c.wait(c.call(c.val(v_write_136),U,&[{let left=c.val(v_stored_135);if c.truth(left){c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"lightingTarget")?,U,&[c.val(v_stored_135),c.val(v_lighting_131)])?}else{left}},c.val(v_mode_132)])?)?;
return Ok(c.method(this,S("readLighting"),&[])?);
}
Ok(U)
}
// callback @ 257
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stored_135=caps[0];
let v_modeBefore_134=caps[1];
let v_write_136=caps[2];


Ok(c.call(c.val(v_write_136),U,&[c.val(v_stored_135),c.val(v_modeBefore_134)])?)
}
// callback @ 236
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_132=caps[0];
let v_lighting_131=caps[1];


{
let v_modeBefore_134=c.slot(U);
let v_stored_135=c.slot(U);
let v_write_136=c.slot(U);
c.assign(v_modeBefore_134,c.wait(c.method(this,S("readLightingMode"),&[])?)?);
c.assign(v_stored_135,{if c.truth(B(c.eq(c.val(v_mode_132),c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_LIGHTING_OFF")?))){Null}else{c.wait(c.method(this,S("readLightingEffect"),&[c.val(v_mode_132)])?)?}});
c.assign(v_write_136,c.func(v_callback_137,true,Some(this),&[v_mode_132]));
return Ok(c.obj(&[(S("apply"),c.func(v_callback_145,true,Some(this),&[v_stored_135,v_lighting_131,v_mode_132,v_write_136])),
(S("undo"),c.func(v_callback_146,false,Some(this),&[v_stored_135,v_modeBefore_134,v_write_136]))]));
}
Ok(U)
}
// CoolerMasterMm712HidClient_setLighting @ 232
fn v_CoolerMasterMm712HidClient_setLighting_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_131=c.slot(U);
c.assign(v_lighting_131,arg(args,0));
{
let v_mode_132=c.slot(U);
c.assign(v_mode_132,{if c.truth(B(c.eq(c.get(c.val(v_lighting_131),S("mode"))?,Null))){U}else{c.method(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"LIGHTING_MODES")?,S("get"),&[c.get(c.val(v_lighting_131),S("mode"))?])?}});
if c.truth(B(c.eq(c.val(v_mode_132),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported MM712 lighting mode: "),c.get(c.val(v_lighting_131),S("mode"))?,S("")])])?);}
return Ok(c.method(this,S("transaction"),&[c.func(v_callback_133,true,Some(this),&[v_mode_132,v_lighting_131])])?);
}
Ok(U)
}
// callback @ 267
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 268
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// CoolerMasterMm712HidClient_readSnapshot @ 262
fn v_CoolerMasterMm712HidClient_readSnapshot_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_attempt_149=Cell::new(U);store(&v_attempt_149,D(0.0));'v_loop_148: while c.truth(B(c.cmp(v_attempt_149.get(),c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"STATUS_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_148_next: {{
let v_status_150=Cell::new(U);
let v_performance_151=Cell::new(U);
let v_debounceMs_152=Cell::new(U);
let v_lighting_153=Cell::new(U);
let v_buttons_154=Cell::new(U);
store(&v_status_150,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodeStatus")?,U,&[c.wait(c.method(this,S("read"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_STATUS")?,D(0.0)])?])?)?])?);
store(&v_performance_151,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodePerformance")?,U,&[c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PERFORMANCE")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PERFORMANCE_SIZE")?])?)?])?);
store(&v_debounceMs_152,c.wait(c.method(this,S("readDebounce"),&[])?)?);
store(&v_lighting_153,c.wait(c.method(c.method(this,S("readLighting"),&[])?,S("catch"),&[c.func(v_callback_155,false,Some(this),&[])])?)?);
store(&v_buttons_154,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_156,false,Some(this),&[])])?)?);
if c.truth(B(c.eq(c.wait(c.method(this,S("readProfile"),&[])?)?,c.get(v_status_150.get(),S("profile"))?))){return Ok(c.obj(&[(S("status"),v_status_150.get()),
(S("performance"),v_performance_151.get()),
(S("debounceMs"),v_debounceMs_152.get()),
(S("lighting"),v_lighting_153.get()),
(S("buttons"),v_buttons_154.get())]));}
}}let _={let old=v_attempt_149.get();let new=c.add(old,D(1.0));store(&v_attempt_149,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The MM712 kept changing profile while it was being read.")])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_readProfile @ 274
fn v_CoolerMasterMm712HidClient_readProfile_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.wait(c.method(this,S("read"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PROFILE")?,D(2.0)])?])?)?,D(3.0))?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_switchProfile @ 278
fn v_CoolerMasterMm712HidClient_switchProfile_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_159=Cell::new(U);
store(&v_profile_159,arg(args,0));
{

let _=c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PROFILE")?,D(1.0),c.list(&[v_profile_159.get()])])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readProfile"),&[])?)?,v_profile_159.get()))){return Err(c.new_(c.global("Error"),&[S("The MM712 did not switch profile.")])?);}
}
Ok(U)
}
// CoolerMasterMm712HidClient_readDebounce @ 283
fn v_CoolerMasterMm712HidClient_readDebounce_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.wait(c.method(this,S("read"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_DEBOUNCE")?,D(1.0)])?])?)?,D(3.0))?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_readLightingMode @ 286
fn v_CoolerMasterMm712HidClient_readLightingMode_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.wait(c.method(this,S("read"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_LIGHTING")?,D(7.0)])?])?)?,D(3.0))?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_readLightingEffect @ 289
fn v_CoolerMasterMm712HidClient_readLightingEffect_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_163=Cell::new(U);
store(&v_mode_163,arg(args,0));
{

return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodeLightingEffect")?,U,&[c.wait(c.method(this,S("read"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_LIGHTING")?,D(3.0),c.list(&[v_mode_163.get()])])?])?)?])?);
}
Ok(U)
}
// callback @ 294
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_modeId_165=caps[0];
let v_id_170=Cell::new(U);
let v_v_171=arg(args,0);store(&v_id_170,c.get(v_v_171,D(1.0))?);
Ok(B(c.eq(v_id_170.get(),c.val(v_modeId_165))))
}
// CoolerMasterMm712HidClient_readLighting @ 292
fn v_CoolerMasterMm712HidClient_readLighting_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_modeId_165=c.slot(U);
let v_mode_166=Cell::new(U);
let v_effect_167=Cell::new(U);
c.assign(v_modeId_165,c.wait(c.method(this,S("readLightingMode"),&[])?)?);
store(&v_mode_166,{let left='v_opt_168: {c.get({let optional=c.method(c.list(&{let mut v_v_172=Vec::new();v_v_172.extend(c.items(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"LIGHTING_MODES")?)?);v_v_172}),S("find"),&[c.func(v_callback_169,false,Some(this),&[v_modeId_165])])?;if optional.nil(){break 'v_opt_168 U;}optional},D(0.0))?};if left.nil(){S("Off")}else{left}});
store(&v_effect_167,{if c.truth(B(c.eq(v_mode_166.get(),S("Off")))){Null}else{c.wait(c.method(this,S("readLightingEffect"),&[c.val(v_modeId_165)])?)?}});
return Ok(c.obj(&[(S("zone"),S("Logo")),
(S("modes"),c.list(&{let mut v_v_173=Vec::new();v_v_173.extend(c.items(c.method(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"LIGHTING_MODES")?,S("keys"),&[])?)?);v_v_173})),
(S("mode"),v_mode_166.get()),
(S("color"),{if c.truth({let left=v_effect_167.get();if c.truth(left){B(!c.eq(v_mode_166.get(),S("Cycling")))}else{left}}){c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterToHexColor")?,U,&[c.get(v_effect_167.get(),S("color"))?])?}else{Null}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static"),S("Breathing single")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single"),S("Cycling")])),
(S("speeds"),c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)])),
(S("speed"),{if c.truth({let left=v_effect_167.get();if c.truth(left){B(!c.eq(v_mode_166.get(),S("Static")))}else{left}}){c.add(c.get(v_effect_167.get(),S("speed"))?,D(1.0))}else{Null}}),
(S("brightness"),{if c.truth(v_effect_167.get()){c.call(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"brightnessPercent")?,U,&[v_effect_167.get()])?}else{Null}}),
(S("brightnessLevels"),c.list(&[D(0.0),D(25.0),D(50.0),D(75.0),D(100.0)])),
(S("brightnessModes"),c.list(&[S("Static"),S("Breathing single"),S("Cycling")]))]));
}
Ok(U)
}
// CoolerMasterMm712HidClient_readButtons @ 312
fn v_CoolerMasterMm712HidClient_readButtons_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodeButtons")?,U,&[c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_BUTTONS")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_BUTTONS_SIZE")?])?)?])?);
}
Ok(U)
}
// callback @ 324
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_182=caps[0];
let v_byte_185=Cell::new(U);
let v_index_186=Cell::new(U);
store(&v_byte_185,arg(args,0));
store(&v_index_186,arg(args,1));
Ok(B(!c.eq(v_byte_185.get(),c.get(c.val(v_block_182),v_index_186.get())?)))
}
// callback @ 321
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_182=c.slot(U);
c.assign(v_block_182,arg(args,0));
{
let v_after_183=Cell::new(U);
let _=c.wait(c.method(this,S("writeBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PERFORMANCE")?,c.val(v_block_182)])?)?;
store(&v_after_183,c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PERFORMANCE")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PERFORMANCE_SIZE")?])?)?);
if c.truth(c.method(v_after_183.get(),S("some"),&[c.func(v_callback_184,false,Some(this),&[v_block_182])])?){return Err(c.new_(c.global("Error"),&[S("The MM712 did not keep the new settings.")])?);}
}
Ok(U)
}
// callback @ 328
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_179=caps[0];
let v_write_180=caps[1];


{

let _=c.wait(c.call(c.val(v_write_180),U,&[c.val(v_next_179)])?)?;
return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodePerformance")?,U,&[c.val(v_next_179)])?);
}
Ok(U)
}
// callback @ 332
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_178=caps[0];
let v_write_180=caps[1];


Ok(c.call(c.val(v_write_180),U,&[c.val(v_before_178)])?)
}
// callback @ 316
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_176=caps[0];


{
let v_before_178=c.slot(U);
let v_next_179=c.slot(U);
let v_write_180=c.slot(U);
c.assign(v_before_178,c.wait(c.method(this,S("readBlock"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_PERFORMANCE")?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_PERFORMANCE_SIZE")?])?)?);
c.assign(v_next_179,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712UpdatePerformance")?,U,&[c.val(v_before_178),c.call(c.val(v_change_176),U,&[c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodePerformance")?,U,&[c.val(v_before_178)])?])?])?);
c.assign(v_write_180,c.func(v_callback_181,true,Some(this),&[]));
return Ok(c.obj(&[(S("apply"),c.func(v_callback_187,true,Some(this),&[v_next_179,v_write_180])),
(S("undo"),c.func(v_callback_188,false,Some(this),&[v_before_178,v_write_180]))]));
}
Ok(U)
}
// CoolerMasterMm712HidClient_updatePerformance @ 315
fn v_CoolerMasterMm712HidClient_updatePerformance_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_176=c.slot(U);
c.assign(v_change_176,arg(args,0));
{

return Ok(c.method(this,S("transaction"),&[c.func(v_callback_177,true,Some(this),&[v_change_176])])?);
}
Ok(U)
}
// callback @ 361
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 341
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_prepare_190=caps[0];


{
let v_profile_192=Cell::new(U);
let v_apply_193=Cell::new(U);
let v_undo_194=Cell::new(U);
let v_unfinished_195=Cell::new(U);
let _=c.wait(c.method(this,S("recover"),&[])?)?;
store(&v_profile_192,c.wait(c.method(this,S("readProfile"),&[])?)?);
let v_v_196=c.wait(c.call(c.val(v_prepare_190),U,&[])?)?;store(&v_apply_193,c.get(v_v_196,S("apply"))?);store(&v_undo_194,c.get(v_v_196,S("undo"))?);
let _=c.wait(c.method(this,S("expectProfile"),&[v_profile_192.get()])?)?;
store(&v_unfinished_195,c.obj(&[(S("profile"),v_profile_192.get()),
(S("returnTo"),Null),
(S("generation"),c.get(this,S("generation"))?),
(S("committed"),B(false)),
(S("undo"),v_undo_194.get())]));
let _={let obj=this;let key=S("unfinished");c.set(obj,key,v_unfinished_195.get())?};
{let result=match (||->Result<Flow,V>{{
let v_result_197=Cell::new(U);
store(&v_result_197,c.wait(c.call(v_apply_193.get(),U,&[])?)?);
let _=c.wait(c.method(this,S("expectProfile"),&[v_profile_192.get()])?)?;
let _={let obj=v_unfinished_195.get();let key=S("committed");c.set(obj,key,B(true))?};
let _=c.wait(c.method(this,S("commit"),&[])?)?;
let _=c.wait(c.method(this,S("expectProfile"),&[v_profile_192.get()])?)?;
let _={let obj=this;let key=S("unfinished");c.set(obj,key,Null)?};
return Ok(Flow::Return(v_result_197.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_198=Cell::new(U);store(&v_error_198,caught);{

let _=c.wait(c.method(c.method(this,S("recover"),&[])?,S("catch"),&[c.func(v_callback_199,false,Some(this),&[])])?)?;
return Err(v_error_198.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// CoolerMasterMm712HidClient_transaction @ 340
fn v_CoolerMasterMm712HidClient_transaction_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_prepare_190=c.slot(U);
c.assign(v_prepare_190,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_191,true,Some(this),&[v_prepare_190])])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_recover @ 367
fn v_CoolerMasterMm712HidClient_recover_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_unfinished_201=Cell::new(U);
let v_active_202=Cell::new(U);
store(&v_unfinished_201,c.get(this,S("unfinished"))?);
if c.truth(B(!c.truth(v_unfinished_201.get()))){return Ok(U);}
if c.truth(B(!c.eq(c.get(v_unfinished_201.get(),S("generation"))?,c.get(this,S("generation"))?))){{

let _={let obj=this;let key=S("unfinished");c.set(obj,key,Null)?};
return Ok(U);
}}
store(&v_active_202,c.wait(c.method(this,S("readProfile"),&[])?)?);
if c.truth(B(!c.eq(v_active_202.get(),c.get(v_unfinished_201.get(),S("profile"))?))){{

let _={let obj=v_unfinished_201.get();let key=S("returnTo");c.set(obj,key,v_active_202.get())?};
let _=c.wait(c.method(this,S("switchProfile"),&[c.get(v_unfinished_201.get(),S("profile"))?])?)?;
}}
let _=c.wait(c.method(v_unfinished_201.get(),S("undo"),&[])?)?;
let _=c.wait(c.method(this,S("expectProfile"),&[c.get(v_unfinished_201.get(),S("profile"))?])?)?;
if c.truth(c.get(v_unfinished_201.get(),S("committed"))?){{

let _=c.wait(c.method(this,S("commit"),&[])?)?;
let _=c.wait(c.method(this,S("expectProfile"),&[c.get(v_unfinished_201.get(),S("profile"))?])?)?;
}}
if c.truth(B(!c.eq(c.get(v_unfinished_201.get(),S("returnTo"))?,Null))){let _=c.wait(c.method(this,S("switchProfile"),&[c.get(v_unfinished_201.get(),S("returnTo"))?])?)?;}
let _={let obj=this;let key=S("unfinished");c.set(obj,key,Null)?};
}
Ok(U)
}
// CoolerMasterMm712HidClient_expectProfile @ 394
fn v_CoolerMasterMm712HidClient_expectProfile_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_204=Cell::new(U);
store(&v_profile_204,arg(args,0));
{

if c.truth(B(!c.eq(c.wait(c.method(this,S("readProfile"),&[])?)?,v_profile_204.get()))){{

return Err(c.new_(c.global("Error"),&[S("The MM712 switched profile during the change, so the change was not kept. Try again.")])?);
}}
}
Ok(U)
}
// CoolerMasterMm712HidClient_readBlock @ 399
fn v_CoolerMasterMm712HidClient_readBlock_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_206=Cell::new(U);
let v_size_207=Cell::new(U);
store(&v_command_206,arg(args,0));
store(&v_size_207,arg(args,1));
{
let v_bytes_208=Cell::new(U);
let v_pages_209=Cell::new(U);
store(&v_bytes_208,c.list(&[]));
store(&v_pages_209,D(1.0));
{let v_page_211=Cell::new(U);store(&v_page_211,D(0.0));'v_loop_210: while c.truth(B(c.cmp(v_page_211.get(),v_pages_209.get())<0.0)){c.step()?;'v_loop_210_next: {{
let v_reply_212=Cell::new(U);
store(&v_reply_212,c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodePage")?,U,&[c.wait(c.method(this,S("read"),&[c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712ReadPageRequest")?,U,&[c.method(this,S("reportSize"),&[])?,v_command_206.get(),v_page_211.get()])?])?)?])?);
if c.truth(B(!c.eq(c.get(v_reply_212.get(),S("pageCount"))?,Null))){let _={store(&v_pages_209,c.get(v_reply_212.get(),S("pageCount"))?)};}
let _=c.method(v_bytes_208.get(),S("push"),&{let mut v_v_213=Vec::new();v_v_213.extend(c.items(c.get(v_reply_212.get(),S("data"))?)?);v_v_213})?;
}}let _={let old=v_page_211.get();let new=c.add(old,D(1.0));store(&v_page_211,new);new};}}
if c.truth(B(c.cmp(c.get(v_bytes_208.get(),S("length"))?,v_size_207.get())<0.0)){return Err(c.new_(c.global("Error"),&[S("The MM712 sent an incomplete settings block.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(v_bytes_208.get(),S("slice"),&[D(0.0),v_size_207.get()])?])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_writeBlock @ 412
fn v_CoolerMasterMm712HidClient_writeBlock_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_215=Cell::new(U);
let v_block_216=Cell::new(U);
store(&v_command_215,arg(args,0));
store(&v_block_216,arg(args,1));
{

{'v_loop_217: for elem in c.items(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712WriteBlockRequests")?,U,&[c.method(this,S("reportSize"),&[])?,v_command_215.get(),v_block_216.get()])?)?{c.step()?;let v_report_218=Cell::new(U);store(&v_report_218,elem);'v_loop_217_next: {let _=c.wait(c.method(this,S("exchange"),&[v_report_218.get()])?)?;}}}
}
Ok(U)
}
// CoolerMasterMm712HidClient_commit @ 416
fn v_CoolerMasterMm712HidClient_commit_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_COMMIT")?,D(1.0)])?])?)?;
}
Ok(U)
}
// CoolerMasterMm712HidClient_request @ 419
fn v_CoolerMasterMm712HidClient_request_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_221=Cell::new(U);
let v_sub_222=Cell::new(U);
let v_args_223=Cell::new(U);
store(&v_command_221,arg(args,0));
store(&v_sub_222,arg(args,1));
let v_v_224=arg(args,2);store(&v_args_223,if v_v_224.undef(){c.list(&[])}else{v_v_224});
{

return Ok(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712Request")?,U,&[c.method(this,S("reportSize"),&[])?,v_command_221.get(),v_sub_222.get(),v_args_223.get()])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_reportSize @ 422
fn v_CoolerMasterMm712HidClient_reportSize_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DONGLE_PRODUCT_ID")?))){c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DONGLE_REPORT_SIZE")?}else{c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_WIRED_REPORT_SIZE")?}});
}
Ok(U)
}
// callback @ 434
fn v_callback_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&[]))
}
// callback @ 436
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_other_232=Cell::new(U);
store(&v_other_232,arg(args,0));
Ok({let left={let left=B(!c.eq(v_other_232.get(),c.get(this,S("device"))?));if c.truth(left){B(c.eq(c.get(v_other_232.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"CoolerMasterMm712HidClient")?,S("isSupported"),&[v_other_232.get()])?}else{left}})
}
// CoolerMasterMm712HidClient_candidates @ 430
fn v_CoolerMasterMm712HidClient_candidates_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_authorized_227=Cell::new(U);
let v_siblings_228=Cell::new(U);
if c.truth(B(!c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_DONGLE_PRODUCT_ID")?))){return Ok(c.list(&[c.get(this,S("device"))?]));}
store(&v_authorized_227,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){'v_opt_229: {c.get({let optional=c.get(c.global("navigator"),S("hid"))?;if optional.nil(){break 'v_opt_229 U;}optional},S("getDevices"))?}}else{left}}){c.wait(c.method(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?,S("catch"),&[c.func(v_callback_230,false,Some(this),&[])])?)?}else{c.list(&[])}});
store(&v_siblings_228,c.method(v_authorized_227.get(),S("filter"),&[c.func(v_callback_231,false,Some(this),&[])])?);
return Ok({if c.truth(B(c.cmp(c.get(v_siblings_228.get(),S("length"))?,D(1.0))>0.0)){c.list(&[c.get(this,S("device"))?])}else{c.list(&{let mut v_v_233=Vec::new();v_v_233.push(c.get(this,S("device"))?);v_v_233.extend(c.items(v_siblings_228.get())?);v_v_233})}});
}
Ok(U)
}
// CoolerMasterMm712HidClient_connect @ 443
fn v_CoolerMasterMm712HidClient_connect_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_235=Cell::new(U);
store(&v_generation_235,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"CoolerMasterMm712HidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The MM712 configuration collection is unavailable.")])?);
}}
if c.truth('v_opt_236: {c.get({let optional=c.get(this,S("link"))?;if optional.nil(){break 'v_opt_236 U;}optional},S("opened"))?}){return Ok(U);}
{'v_loop_237: for elem in c.items(c.wait(c.method(this,S("candidates"),&[])?)?)?{c.step()?;let v_candidate_238=Cell::new(U);store(&v_candidate_238,elem);'v_loop_237_next: {{
let v_attached_239=Cell::new(U);
store(&v_attached_239,c.wait(c.method(this,S("attach"),&[v_candidate_238.get(),v_generation_235.get()])?)?);
let _=c.method(this,S("expectGeneration"),&[v_generation_235.get()])?;
if c.truth(v_attached_239.get()){return Ok(U);}
}}}}
return Err(c.new_(c.global("Error"),&[c.add(S("The MM712 did not answer. Move the mouse to wake it and close MasterPlus+, then try again. "),S("If the browser lists the dongle twice, choose the other entry."))])?);
}
Ok(U)
}
// CoolerMasterMm712HidClient_expectGeneration @ 458
fn v_CoolerMasterMm712HidClient_expectGeneration_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_241=Cell::new(U);
store(&v_generation_241,arg(args,0));
{

if c.truth(B(!c.eq(v_generation_241.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("The MM712 was closed.")])?);}
}
Ok(U)
}
// callback @ 477
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CoolerMasterMm712HidClient_attach @ 463
fn v_CoolerMasterMm712HidClient_attach_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_243=Cell::new(U);
let v_generation_244=Cell::new(U);
store(&v_candidate_243,arg(args,0));
store(&v_generation_244,arg(args,1));
{

{let result=match (||->Result<Flow,V>{{

if c.truth(B(!c.truth(c.get(v_candidate_243.get(),S("opened"))?))){let _=c.wait(c.method(v_candidate_243.get(),S("open"),&[])?)?;}
let _=c.method(this,S("expectGeneration"),&[v_generation_244.get()])?;
let _=c.method(v_candidate_243.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("link");c.set(obj,key,v_candidate_243.get())?};
let _=c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712DecodeStatus")?,U,&[c.wait(c.method(this,S("exchange"),&[c.method(this,S("request"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_CMD_STATUS")?,D(0.0)])?])?)?])?;
return Ok(Flow::Return(B(true)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("link");c.set(obj,key,Null)?};
let _=c.method(v_candidate_243.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(v_candidate_243.get(),S("opened"))?){let _=c.wait(c.method(c.method(v_candidate_243.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_245,false,Some(this),&[])])?)?;}
return Ok(Flow::Return(B(false)));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 483
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_247=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_request_247)])?)
}
// CoolerMasterMm712HidClient_read @ 482
fn v_CoolerMasterMm712HidClient_read_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_247=c.slot(U);
c.assign(v_request_247,arg(args,0));
{

return Ok(c.method(c.method(this,S("exchange"),&[c.val(v_request_247)])?,S("catch"),&[c.func(v_callback_248,false,Some(this),&[v_request_247])])?);
}
Ok(U)
}
// callback @ 490
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_250=caps[0];


Ok(c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[c.concat(&[S("The MM712 did not answer command 0x"),c.method(c.get(c.val(v_request_250),D(0.0))?,S("toString"),&[D(16.0)])?,S(".")])])?])?)
}
// callback @ 492
fn v_callback_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_258=Cell::new(U);
store(&v_error_258,arg(args,0));
{

let _=c.method(this,S("failWaiter"),&[{if c.truth(B(c.is_a(v_error_258.get(),c.global("Error")))){v_error_258.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_258.get()])?])?}}])?;
}
Ok(U)
}
// callback @ 489
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_250=caps[0];
let v_link_251=caps[1];
let v_resolve_253=Cell::new(U);
let v_reject_254=Cell::new(U);
store(&v_resolve_253,arg(args,0));
store(&v_reject_254,arg(args,1));
{
let v_timer_255=Cell::new(U);
store(&v_timer_255,c.call(c.global("setTimeout"),U,&[c.func(v_callback_256,false,Some(this),&[v_request_250]),c.load("m_drivers_coolermaster_mm712_hid",super::m_drivers_coolermaster_mm712_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("request"),c.val(v_request_250)),
(S("resolve"),v_resolve_253.get()),
(S("reject"),v_reject_254.get()),
(S("timer"),v_timer_255.get())]))?};
let _=c.method(c.method(c.val(v_link_251),S("sendReport"),&[c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[c.val(v_request_250)])?])?,S("catch"),&[c.func(v_callback_257,false,Some(this),&[])])?;
}
Ok(U)
}
// CoolerMasterMm712HidClient_exchange @ 485
fn v_CoolerMasterMm712HidClient_exchange_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_250=c.slot(U);
c.assign(v_request_250,arg(args,0));
{
let v_link_251=c.slot(U);
c.assign(v_link_251,c.get(this,S("link"))?);
if c.truth(B(!c.truth(c.val(v_link_251)))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[S("The MM712 is not connected.")])?])?);}
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_252,false,Some(this),&[v_request_250,v_link_251])])?);
}
Ok(U)
}
// callback @ 499
fn v_callback_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_261=caps[0];
let v_operation_260=caps[1];


{

let _=c.method(this,S("expectGeneration"),&[c.val(v_generation_261)])?;
let _=c.wait(c.method(this,S("connect"),&[c.val(v_generation_261)])?)?;
return Ok(c.call(c.val(v_operation_260),U,&[])?);
}
Ok(U)
}
// callback @ 504
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CoolerMasterMm712HidClient_serialized @ 497
fn v_CoolerMasterMm712HidClient_serialized_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_260=c.slot(U);
c.assign(v_operation_260,arg(args,0));
{
let v_generation_261=c.slot(U);
let v_run_262=Cell::new(U);
c.assign(v_generation_261,c.get(this,S("generation"))?);
store(&v_run_262,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_263,true,Some(this),&[v_generation_261,v_operation_260])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_262.get(),S("catch"),&[c.func(v_callback_264,false,Some(this),&[])])?)?};
return Ok(v_run_262.get());
}
Ok(U)
}
// CoolerMasterMm712HidClient_failWaiter @ 507
fn v_CoolerMasterMm712HidClient_failWaiter_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_266=Cell::new(U);
store(&v_error_266,arg(args,0));
{
let v_waiter_267=Cell::new(U);
store(&v_waiter_267,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_267.get()))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_267.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_267.get(),S("reject"),&[v_error_266.get()])?;
}
Ok(U)
}
// callback @ 34
fn v_callback_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_270=Cell::new(U);
store(&v_event_270,arg(args,0));
{
let v_buffer_271=Cell::new(U);
let v_byteOffset_272=Cell::new(U);
let v_byteLength_273=Cell::new(U);
let v_reply_274=Cell::new(U);
let v_waiter_275=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_270.get(),S("reportId"))?,c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"MM712_REPORT_ID")?))){return Ok(U);}
let v_v_276=c.get(v_event_270.get(),S("data"))?;store(&v_buffer_271,c.get(v_v_276,S("buffer"))?);store(&v_byteOffset_272,c.get(v_v_276,S("byteOffset"))?);store(&v_byteLength_273,c.get(v_v_276,S("byteLength"))?);
store(&v_reply_274,c.new_(c.global("Uint8Array"),&[c.method(v_buffer_271.get(),S("slice"),&[v_byteOffset_272.get(),c.add(v_byteOffset_272.get(),v_byteLength_273.get())])?])?);
store(&v_waiter_275,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_275.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_coolermaster_mm712",super::m_coolermaster_mm712::init,"mm712IsReply")?,U,&[c.get(v_waiter_275.get(),S("request"))?,v_reply_274.get()])?))}else{left}}){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_275.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_275.get(),S("resolve"),&[v_reply_274.get()])?;
}
Ok(U)
}
// CoolerMasterMm712HidClient_fields @ 0
fn v_CoolerMasterMm712HidClient_fields_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("link");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("unfinished");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_269,false,Some(this),&[]))?};
}
Ok(U)
}
