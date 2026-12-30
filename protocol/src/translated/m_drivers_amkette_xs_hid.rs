// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/amkette/xs-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_amkette_xs_hid","watchDisconnects",c.func(v_watchDisconnects_1,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","stateFor",c.func(v_stateFor_6,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","resetAmketteXsWriteState",c.func(v_resetAmketteXsWriteState_15,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","hasCollection",c.func(v_hasCollection_17,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","isAmketteDevice",c.func(v_isAmketteDevice_25,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","batteryState",c.func(v_batteryState_27,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","delay",c.func(v_delay_30,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","bytesOf",c.func(v_bytesOf_34,false,None,&[]));
c.define("m_drivers_amkette_xs_hid","COMMAND_ATTEMPTS",D(3.0));
c.define("m_drivers_amkette_xs_hid","ACK_POLL_DELAYS_MS",c.list(&[D(60.0),D(90.0),D(150.0),D(300.0)]));
c.define("m_drivers_amkette_xs_hid","DPI_AXIS_GAP_MS",D(200.0));
c.define("m_drivers_amkette_xs_hid","STATUS_WAIT_MS",D(300.0));
c.define("m_drivers_amkette_xs_hid","CONFIRM_POLLS",D(4.0));
c.define("m_drivers_amkette_xs_hid","CONFIRM_POLL_MS",D(400.0));
c.define("m_drivers_amkette_xs_hid","BRIGHTNESS_PERCENT",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_amkette_xs_hid","BASIC_EFFECT_CODES",c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_LIGHTING_SCHEMES")?,D(1.0))?);
c.define("m_drivers_amkette_xs_hid","LIGHTING_MODE_NAMES",c.obj(&[(S("0"),S("Off")),
(S("2"),S("Breathing single")),
(S("3"),S("Static"))]));
c.define("m_drivers_amkette_xs_hid","LIFT_OFF_LEVEL_MM",c.obj(&[(S("Low"),D(1.0)),
(S("High"),D(2.0))]));
c.define("m_drivers_amkette_xs_hid","VENDOR_DEFAULTS",c.obj(&[(S("liftOffMm"),D(2.0)),
(S("sleepMinutes"),D(1.0)),
(S("angleSnapping"),B(false)),
(S("motionSync"),B(true)),
(S("rippleControl"),B(false))]));
c.define("m_drivers_amkette_xs_hid","claimsByProduct",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_amkette_xs_hid","disconnected",c.new_(c.global("WeakSet"),&[])?);
c.define("m_drivers_amkette_xs_hid","watchedHid",Null);
c.define("m_drivers_amkette_xs_hid","queues",c.new_(c.global("WeakMap"),&[])?);
c.define("m_drivers_amkette_xs_hid","AmketteXsHidClient",{let class=c.class("AmketteXsHidClient",U,c.func(v_AmketteXsHidClient_fields_278,false,None,&[]),c.func(v_AmketteXsHidClient_constructor_36,false,None,&[]),&[(true,false,"isSupported",c.func(v_AmketteXsHidClient_isSupported_38,false,None,&[])),
(false,false,"open",c.func(v_AmketteXsHidClient_open_40,true,None,&[])),
(false,false,"close",c.func(v_AmketteXsHidClient_close_41,false,None,&[])),
(false,false,"startNotifications",c.func(v_AmketteXsHidClient_startNotifications_43,true,None,&[])),
(false,false,"deviceBrand",c.func(v_AmketteXsHidClient_deviceBrand_45,false,None,&[])),
(false,false,"displayName",c.func(v_AmketteXsHidClient_displayName_46,false,None,&[])),
(false,false,"isBluetooth",c.func(v_AmketteXsHidClient_isBluetooth_50,false,None,&[])),
(false,false,"isWireless",c.func(v_AmketteXsHidClient_isWireless_51,false,None,&[])),
(false,false,"connectionDetail",c.func(v_AmketteXsHidClient_connectionDetail_52,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AmketteXsHidClient_getDpiOptions_54,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_AmketteXsHidClient_getSleepOptions_55,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_AmketteXsHidClient_getSupportedPollingRates_59,false,None,&[])),
(false,false,"lightingEffects",c.func(v_AmketteXsHidClient_lightingEffects_61,false,None,&[])),
(false,false,"requestTelemetry",c.func(v_AmketteXsHidClient_requestTelemetry_63,true,None,&[])),
(false,false,"waitForTelemetry",c.func(v_AmketteXsHidClient_waitForTelemetry_64,false,None,&[])),
(false,false,"refreshTelemetry",c.func(v_AmketteXsHidClient_refreshTelemetry_79,true,None,&[])),
(false,false,"confirmByTelemetry",c.func(v_AmketteXsHidClient_confirmByTelemetry_83,true,None,&[])),
(false,false,"enqueue",c.func(v_AmketteXsHidClient_enqueue_91,false,None,&[])),
(false,false,"nextSequence",c.func(v_AmketteXsHidClient_nextSequence_95,false,None,&[])),
(false,false,"sendFrame",c.func(v_AmketteXsHidClient_sendFrame_96,true,None,&[])),
(false,false,"send",c.func(v_AmketteXsHidClient_send_105,false,None,&[])),
(false,false,"transmit",c.func(v_AmketteXsHidClient_transmit_109,true,None,&[])),
(false,false,"requireSensor",c.func(v_AmketteXsHidClient_requireSensor_120,false,None,&[])),
(false,false,"tableFor",c.func(v_AmketteXsHidClient_tableFor_123,false,None,&[])),
(false,false,"awaitSensorReport",c.func(v_AmketteXsHidClient_awaitSensorReport_127,true,None,&[])),
(false,false,"writeDpiTable",c.func(v_AmketteXsHidClient_writeDpiTable_128,true,None,&[])),
(false,false,"activeStage",c.func(v_AmketteXsHidClient_activeStage_138,false,None,&[])),
(false,false,"readStatus",c.func(v_AmketteXsHidClient_readStatus_142,false,None,&[])),
(false,false,"buildStatus",c.func(v_AmketteXsHidClient_buildStatus_144,false,None,&[])),
(false,false,"setPollingRate",c.func(v_AmketteXsHidClient_setPollingRate_176,true,None,&[])),
(false,false,"setDpi",c.func(v_AmketteXsHidClient_setDpi_184,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AmketteXsHidClient_setDpiStageValue_188,false,None,&[])),
(false,false,"writeStageValue",c.func(v_AmketteXsHidClient_writeStageValue_192,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AmketteXsHidClient_setActiveDpiStage_197,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_AmketteXsHidClient_setDpiStageCount_205,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_AmketteXsHidClient_setDpiStageColor_214,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AmketteXsHidClient_setLiftOffDistance_223,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AmketteXsHidClient_setSleepTimeout_228,true,None,&[])),
(false,false,"writeSensorOptions",c.func(v_AmketteXsHidClient_writeSensorOptions_233,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AmketteXsHidClient_setAngleSnapping_240,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AmketteXsHidClient_setMotionSync_242,true,None,&[])),
(false,false,"setRippleControl",c.func(v_AmketteXsHidClient_setRippleControl_244,true,None,&[])),
(false,false,"setLighting",c.func(v_AmketteXsHidClient_setLighting_246,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_AmketteXsHidClient_setButtonMapping_261,true,None,&[]))]);class});
Ok(U)
}
// callback @ 48
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_5=Cell::new(U);
store(&v_event_5,arg(args,0));
Ok(c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"disconnected")?,S("add"),&[c.get(v_event_5.get(),S("device"))?])?)
}
// watchDisconnects @ 43
fn v_watchDisconnects_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_hid_2=Cell::new(U);
store(&v_hid_2,'v_opt_3: {c.get({let optional=c.get(c.global("globalThis"),S("navigator"))?;if optional.nil(){break 'v_opt_3 U;}optional},S("hid"))?});
if c.truth({let left=B(!c.truth(v_hid_2.get()));if !c.truth(left){B(c.eq(v_hid_2.get(),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"watchedHid")?))}else{left}}){return Ok(U);}
let _={c.define("m_drivers_amkette_xs_hid","watchedHid",v_hid_2.get())};
let _=c.method(v_hid_2.get(),S("addEventListener"),&[S("disconnect"),c.func(v_callback_4,false,Some(this),&[])])?;
}
Ok(U)
}
// callback @ 63
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_7=caps[0];
let v_entry_11=Cell::new(U);
store(&v_entry_11,arg(args,0));
Ok(B(c.eq(c.get(v_entry_11.get(),S("device"))?,c.val(v_device_7))))
}
// callback @ 64
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_13=Cell::new(U);
store(&v_entry_13,arg(args,0));
Ok(c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"disconnected")?,S("has"),&[c.get(v_entry_13.get(),S("device"))?])?)
}
// stateFor @ 58
fn v_stateFor_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=c.slot(U);
c.assign(v_device_7,arg(args,0));
{
let v_claims_8=Cell::new(U);
let v_claim_9=Cell::new(U);
let _=c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"watchDisconnects")?,U,&[])?;
store(&v_claims_8,c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"claimsByProduct")?,S("get"),&[c.get(c.val(v_device_7),S("productId"))?])?);
if c.truth(B(!c.truth(v_claims_8.get()))){let _=c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"claimsByProduct")?,S("set"),&[c.get(c.val(v_device_7),S("productId"))?,{store(&v_claims_8,c.list(&[]))}])?;}
store(&v_claim_9,{let left=c.method(v_claims_8.get(),S("find"),&[c.func(v_callback_10,false,Some(this),&[v_device_7])])?;if left.nil(){c.method(v_claims_8.get(),S("find"),&[c.func(v_callback_12,false,Some(this),&[])])?}else{left}});
if c.truth(v_claim_9.get()){{

let _={let obj=v_claim_9.get();let key=S("device");c.set(obj,key,c.val(v_device_7))?};
}}else{{

let _={store(&v_claim_9,c.obj(&[(S("device"),c.val(v_device_7)),
(S("state"),c.obj(&[(S("dpiStages"),Null),
(S("dpiColors"),c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DEFAULT_DPI_COLORS")?)?);v_v_14})),
(S("liftOffMm"),Null),
(S("sleepMinutes"),Null),
(S("angleSnapping"),Null),
(S("motionSync"),Null),
(S("rippleControl"),Null),
(S("buttons"),c.method(c.new_(c.global("Array"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_POSITIONS")?])?,S("fill"),&[Null])?),
(S("brightness"),D(4.0)),
(S("speed"),D(3.0))]))]))};
let _=c.method(v_claims_8.get(),S("push"),&[v_claim_9.get()])?;
}}
return Ok(c.get(v_claim_9.get(),S("state"))?);
}
Ok(U)
}
// resetAmketteXsWriteState @ 95
fn v_resetAmketteXsWriteState_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_16=Cell::new(U);
store(&v_productId_16,arg(args,0));
{

if c.truth(B(c.eq(v_productId_16.get(),U))){let _=c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"claimsByProduct")?,S("clear"),&[])?;}else{let _=c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"claimsByProduct")?,S("delete"),&[v_productId_16.get()])?;}
}
Ok(U)
}
// callback @ 104
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_featureReport_20=caps[0];
let v_report_24=Cell::new(U);
store(&v_report_24,arg(args,0));
Ok(B(c.eq(c.get(v_report_24.get(),S("reportId"))?,c.val(v_featureReport_20))))
}
// callback @ 102
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usage_19=caps[0];
let v_featureReport_20=caps[1];
let v_collection_22=Cell::new(U);
store(&v_collection_22,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_22.get(),S("usagePage"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_22.get(),S("usage"))?,c.val(v_usage_19)))}else{left}};if c.truth(left){{let left=B(c.eq(c.val(v_featureReport_20),U));if !c.truth(left){c.method(c.get(v_collection_22.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_23,false,Some(this),&[v_featureReport_20])])?}else{left}}}else{left}};if !c.truth(left){c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"hasCollection")?,U,&[c.get(v_collection_22.get(),S("children"))?,c.val(v_usage_19),c.val(v_featureReport_20)])?}else{left}})
}
// hasCollection @ 101
fn v_hasCollection_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_18=Cell::new(U);
let v_usage_19=c.slot(U);
let v_featureReport_20=c.slot(U);
store(&v_collections_18,arg(args,0));
c.assign(v_usage_19,arg(args,1));
c.assign(v_featureReport_20,arg(args,2));
{

return Ok(c.method(v_collections_18.get(),S("some"),&[c.func(v_callback_21,false,Some(this),&[v_usage_19,v_featureReport_20])])?);
}
Ok(U)
}
// isAmketteDevice @ 108
fn v_isAmketteDevice_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_26=Cell::new(U);
store(&v_device_26,arg(args,0));
{

return Ok(B(!c.eq(c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteXsModel")?,U,&[c.get(v_device_26.get(),S("productName"))?])?,Null)));
}
Ok(U)
}
// batteryState @ 112
fn v_batteryState_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_telemetry_28=Cell::new(U);
store(&v_telemetry_28,arg(args,0));
{

if c.truth(B(!c.truth(v_telemetry_28.get()))){return Ok(S("Unknown"));}
'v_switch_29:{let disc=c.get(v_telemetry_28.get(),S("batteryStatusCode"))?;let start=if c.eq(disc,D(0.0)){0}else if c.eq(disc,D(1.0)){1}else if c.eq(disc,D(2.0)){2}else {3};if start<=0 {return Ok(S("Discharging"));}
if start<=1 {return Ok(S("Charging"));}
if start<=2 {return Ok({if c.truth(B(c.eq(c.get(v_telemetry_28.get(),S("batteryPercent"))?,D(100.0)))){S("Full")}else{S("Unknown")}});}
if start<=3 {return Ok(S("Unknown"));}}
}
Ok(U)
}
// callback @ 123
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_31=caps[0];
let v_resolve_33=Cell::new(U);
store(&v_resolve_33,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_33.get(),c.val(v_ms_31)])?)
}
// delay @ 122
fn v_delay_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_31=c.slot(U);
c.assign(v_ms_31,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_32,false,Some(this),&[v_ms_31])])?);
}
Ok(U)
}
// bytesOf @ 125
fn v_bytesOf_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_35=Cell::new(U);
store(&v_view_35,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_35.get(),S("buffer"))?,c.get(v_view_35.get(),S("byteOffset"))?,c.get(v_view_35.get(),S("byteLength"))?])?);
}
Ok(U)
}
// AmketteXsHidClient_constructor @ 146
fn v_AmketteXsHidClient_constructor_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_37=Cell::new(U);
store(&v_device_37,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_37.get())?};
}
Ok(U)
}
// AmketteXsHidClient_isSupported @ 149
fn v_AmketteXsHidClient_isSupported_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_39=Cell::new(U);
store(&v_device_39,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_device_39.get(),S("vendorId"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_PRODUCT_IDS")?,S("has"),&[c.get(v_device_39.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"hasCollection")?,U,&[c.get(v_device_39.get(),S("collections"))?,c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_USAGE")?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_CONFIG_REPORT_ID")?])?}else{left}};if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"hasCollection")?,U,&[c.get(v_device_39.get(),S("collections"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_USAGE")?])?))}else{left}});
}
Ok(U)
}
// AmketteXsHidClient_open @ 168
fn v_AmketteXsHidClient_open_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"AmketteXsHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse's configuration collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("openRequestPending");c.set(obj,key,B(true))?};
let _=c.wait(c.method(this,S("requestTelemetry"),&[])?)?;
}}
}
Ok(U)
}
// callback @ 186
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _={let obj=this;let key=S("telemetry");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("openRequestPending");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onChange");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AmketteXsHidClient_close @ 185
fn v_AmketteXsHidClient_close_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_42,true,Some(this),&[])])?);
}
Ok(U)
}
// AmketteXsHidClient_startNotifications @ 204
fn v_AmketteXsHidClient_startNotifications_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_44=Cell::new(U);
store(&v_onChange_44,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _={let obj=this;let key=S("onChange");c.set(obj,key,{let left=v_onChange_44.get();if left.nil(){Null}else{left}})?};
return Ok(B(false));
}
Ok(U)
}
// AmketteXsHidClient_deviceBrand @ 214
fn v_AmketteXsHidClient_deviceBrand_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Amkette"));
}
Ok(U)
}
// AmketteXsHidClient_displayName @ 217
fn v_AmketteXsHidClient_displayName_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_47=Cell::new(U);
let v_name_48=Cell::new(U);
store(&v_model_47,c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteXsModel")?,U,&[c.get(c.get(this,S("device"))?,S("productName"))?])?);
if c.truth(v_model_47.get()){return Ok(c.get(v_model_47.get(),S("name"))?);}
store(&v_name_48,'v_opt_49: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_49 U;}c.method(recv,S("trim"),&[])?}});
return Ok({if c.truth({let left=v_name_48.get();if c.truth(left){B(!c.truth(c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteIsReceiverName")?,U,&[v_name_48.get()])?))}else{left}}){v_name_48.get()}else{c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_FALLBACK_NAME")?}});
}
Ok(U)
}
// AmketteXsHidClient_isBluetooth @ 225
fn v_AmketteXsHidClient_isBluetooth_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_BLUETOOTH_PRODUCT_ID")?)));
}
Ok(U)
}
// AmketteXsHidClient_isWireless @ 228
fn v_AmketteXsHidClient_isWireless_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRELESS_PRODUCT_ID")?));if !c.truth(left){c.method(this,S("isBluetooth"),&[])?}else{left}});
}
Ok(U)
}
// AmketteXsHidClient_connectionDetail @ 232
fn v_AmketteXsHidClient_connectionDetail_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.method(this,S("isBluetooth"),&[])?){{
let v_slot_53=Cell::new(U);
store(&v_slot_53,c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteBluetoothSlot")?,U,&[c.get(c.get(this,S("device"))?,S("productName"))?])?);
return Ok({if c.truth(B(c.eq(v_slot_53.get(),Null))){S("Bluetooth")}else{c.concat(&[S("Bluetooth, slot "),v_slot_53.get(),S("")])}});
}}
return Ok({if c.truth(c.method(this,S("isWireless"),&[])?){S("2.4 GHz receiver")}else{S("USB")}});
}
Ok(U)
}
// AmketteXsHidClient_getDpiOptions @ 239
fn v_AmketteXsHidClient_getDpiOptions_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// AmketteXsHidClient_getSleepOptions @ 243
fn v_AmketteXsHidClient_getSleepOptions_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_56=Cell::new(U);
store(&v_options_56,c.list(&[]));
{let v_minutes_58=Cell::new(U);store(&v_minutes_58,c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MIN_MINUTES")?);'v_loop_57: while c.truth(B(c.cmp(v_minutes_58.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MAX_MINUTES")?)<=0.0)){c.step()?;'v_loop_57_next: {let _=c.method(v_options_56.get(),S("push"),&[D(c.num(v_minutes_58.get())*c.num(D(60.0)))])?;}let _={let old=v_minutes_58.get();let new=c.add(old,D(1.0));store(&v_minutes_58,new);old};}}
return Ok(v_options_56.get());
}
Ok(U)
}
// AmketteXsHidClient_getSupportedPollingRates @ 249
fn v_AmketteXsHidClient_getSupportedPollingRates_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSupportedPollingRates")?,U,&[{let left='v_opt_60: {c.get({let optional=c.get(this,S("telemetry"))?;if optional.nil(){break 'v_opt_60 U;}optional},S("maxPollingCode"))?};if left.nil(){Null}else{left}}])?);
}
Ok(U)
}
// AmketteXsHidClient_lightingEffects @ 253
fn v_AmketteXsHidClient_lightingEffects_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq('v_opt_62: {c.get({let optional=c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteXsModel")?,U,&[c.get(c.get(this,S("device"))?,S("productName"))?])?;if optional.nil(){break 'v_opt_62 U;}optional},S("lightingScheme"))?},D(4.0)))){c.list(&[])}else{c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"BASIC_EFFECT_CODES")?}});
}
Ok(U)
}
// AmketteXsHidClient_requestTelemetry @ 257
fn v_AmketteXsHidClient_requestTelemetry_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_CONFIG_REPORT_ID")?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 272
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_check_71=caps[0];
let v_waiter_76=Cell::new(U);
store(&v_waiter_76,arg(args,0));
Ok(B(!c.eq(v_waiter_76.get(),c.val(v_check_71))))
}
// callback @ 268
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_69=caps[0];
let v_check_71=caps[1];
let v_timer_72=caps[2];
let v_resolve_68=caps[3];
let v_value_74=Cell::new(U);
store(&v_value_74,arg(args,0));
{

if c.truth(c.val(v_settled_69)){return Ok(U);}
let _={c.assign(v_settled_69,B(true))};
let _={let obj=this;let key=S("telemetryWaiters");c.set(obj,key,c.method(c.get(this,S("telemetryWaiters"))?,S("filter"),&[c.func(v_callback_75,false,Some(this),&[v_check_71])])?)?};
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_72)])?;
let _=c.call(c.val(v_resolve_68),U,&[v_value_74.get()])?;
}
Ok(U)
}
// callback @ 276
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_69=caps[0];
let v_accept_65=caps[1];
let v_finish_70=caps[2];
let v_check_71=caps[3];


{

if c.truth(c.val(v_settled_69)){return Ok(U);}
if c.truth({let left=c.get(this,S("telemetry"))?;if c.truth(left){c.call(c.val(v_accept_65),U,&[c.get(this,S("telemetry"))?])?}else{left}}){let _=c.call(c.val(v_finish_70),U,&[c.get(this,S("telemetry"))?])?;}else{let _=c.method(c.get(this,S("telemetryWaiters"))?,S("push"),&[c.val(v_check_71)])?;}
}
Ok(U)
}
// callback @ 284
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_70=caps[0];


Ok(c.call(c.val(v_finish_70),U,&[Null])?)
}
// callback @ 266
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_accept_65=caps[0];
let v_timeoutMs_66=caps[1];
let v_resolve_68=c.slot(U);
c.assign(v_resolve_68,arg(args,0));
{
let v_settled_69=c.slot(U);
let v_finish_70=c.slot(U);
let v_check_71=c.slot(U);
let v_timer_72=c.slot(U);
c.assign(v_settled_69,B(false));
c.assign(v_finish_70,c.func(v_callback_73,false,Some(this),&[v_settled_69,v_check_71,v_timer_72,v_resolve_68]));
c.assign(v_check_71,c.func(v_callback_77,false,Some(this),&[v_settled_69,v_accept_65,v_finish_70,v_check_71]));
c.assign(v_timer_72,c.call(c.global("setTimeout"),U,&[c.func(v_callback_78,false,Some(this),&[v_finish_70]),c.val(v_timeoutMs_66)])?);
let _=c.call(c.val(v_check_71),U,&[])?;
}
Ok(U)
}
// AmketteXsHidClient_waitForTelemetry @ 265
fn v_AmketteXsHidClient_waitForTelemetry_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_accept_65=c.slot(U);
let v_timeoutMs_66=c.slot(U);
c.assign(v_accept_65,arg(args,0));
c.assign(v_timeoutMs_66,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_67,false,Some(this),&[v_accept_65,v_timeoutMs_66])])?);
}
Ok(U)
}
// callback @ 296
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(c.cmp(c.get(this,S("telemetryCount"))?,D(0.0))>0.0))
}
// callback @ 301
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_80=caps[0];


Ok(B(c.cmp(c.get(this,S("telemetryCount"))?,c.val(v_before_80))>0.0))
}
// AmketteXsHidClient_refreshTelemetry @ 293
fn v_AmketteXsHidClient_refreshTelemetry_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_before_80=c.slot(U);
if c.truth(c.get(this,S("openRequestPending"))?){{

let _={let obj=this;let key=S("openRequestPending");c.set(obj,key,B(false))?};
let _=c.wait(c.method(this,S("waitForTelemetry"),&[c.func(v_callback_81,false,Some(this),&[]),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"STATUS_WAIT_MS")?])?)?;
return Ok(U);
}}
c.assign(v_before_80,c.get(this,S("telemetryCount"))?);
let _=c.wait(c.method(this,S("requestTelemetry"),&[])?)?;
let _=c.wait(c.method(this,S("waitForTelemetry"),&[c.func(v_callback_82,false,Some(this),&[v_before_80]),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"STATUS_WAIT_MS")?])?)?;
}
Ok(U)
}
// callback @ 312
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_before_87=caps[0];
let v_accept_84=caps[1];
let v_telemetry_90=Cell::new(U);
store(&v_telemetry_90,arg(args,0));
Ok({let left=B(c.cmp(c.get(this,S("telemetryCount"))?,c.val(v_before_87))>0.0);if c.truth(left){c.call(c.val(v_accept_84),U,&[v_telemetry_90.get()])?}else{left}})
}
// AmketteXsHidClient_confirmByTelemetry @ 308
fn v_AmketteXsHidClient_confirmByTelemetry_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_accept_84=c.slot(U);
c.assign(v_accept_84,arg(args,0));
{

{let v_poll_86=Cell::new(U);store(&v_poll_86,D(0.0));'v_loop_85: while c.truth(B(c.cmp(v_poll_86.get(),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"CONFIRM_POLLS")?)<0.0)){c.step()?;'v_loop_85_next: {{
let v_before_87=c.slot(U);
let v_match_88=Cell::new(U);
c.assign(v_before_87,c.get(this,S("telemetryCount"))?);
let _=c.wait(c.method(this,S("requestTelemetry"),&[])?)?;
store(&v_match_88,c.wait(c.method(this,S("waitForTelemetry"),&[c.func(v_callback_89,false,Some(this),&[v_before_87,v_accept_84]),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"CONFIRM_POLL_MS")?])?)?);
if c.truth(v_match_88.get()){return Ok(v_match_88.get());}
}}let _={let old=v_poll_86.get();let new=c.add(old,D(1.0));store(&v_poll_86,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 320
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AmketteXsHidClient_enqueue @ 318
fn v_AmketteXsHidClient_enqueue_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_92=Cell::new(U);
store(&v_action_92,arg(args,0));
{
let v_run_93=Cell::new(U);
store(&v_run_93,c.method({let left=c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"queues")?,S("get"),&[c.get(this,S("device"))?])?;if left.nil(){c.method(c.global("Promise"),S("resolve"),&[])?}else{left}},S("then"),&[v_action_92.get()])?);
let _=c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"queues")?,S("set"),&[c.get(this,S("device"))?,c.method(v_run_93.get(),S("catch"),&[c.func(v_callback_94,false,Some(this),&[])])?])?;
return Ok(v_run_93.get());
}
Ok(U)
}
// AmketteXsHidClient_nextSequence @ 323
fn v_AmketteXsHidClient_nextSequence_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("sequence");c.set(obj,key,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixNextSequence")?,U,&[c.get(this,S("sequence"))?])?)?};
return Ok(c.get(this,S("sequence"))?);
}
Ok(U)
}
// AmketteXsHidClient_sendFrame @ 328
fn v_AmketteXsHidClient_sendFrame_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_97=Cell::new(U);
store(&v_frame_97,arg(args,0));
{
let v_lastError_98=Cell::new(U);
store(&v_lastError_98,Null);
{let v_attempt_100=Cell::new(U);store(&v_attempt_100,D(0.0));'v_loop_99: while c.truth(B(c.cmp(v_attempt_100.get(),c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"COMMAND_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_99_next: {{

let _=c.wait(c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"delay")?,U,&[c.add(D(100.0),D(c.num(v_attempt_100.get())*c.num(D(50.0))))])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[v_frame_97.get()])?])?)?;
{'v_loop_101: for elem in c.items(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"ACK_POLL_DELAYS_MS")?)?{c.step()?;let v_wait_102=Cell::new(U);store(&v_wait_102,elem);'v_loop_101_next: {{
let v_ack_103=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"delay")?,U,&[v_wait_102.get()])?)?;
store(&v_ack_103,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_COMMAND_REPORT_ID")?])?)?);
if c.truth(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixAckOk")?,U,&[c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"bytesOf")?,U,&[v_ack_103.get()])?])?){return Ok(Flow::Return(U));}
}}}}
let _={store(&v_lastError_98,c.new_(c.global("Error"),&[S("The mouse did not acknowledge the command.")])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_104=Cell::new(U);store(&v_error_104,caught);{

let _={store(&v_lastError_98,v_error_104.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_99;},Flow::Continue=>{break 'v_loop_99_next;}}}
}}let _={let old=v_attempt_100.get();let new=c.add(old,D(1.0));store(&v_attempt_100,new);old};}}
return Err({if c.truth(B(c.is_a(v_lastError_98.get(),c.global("Error")))){v_lastError_98.get()}else{c.new_(c.global("Error"),&[S("The mouse did not acknowledge the command.")])?}});
}
Ok(U)
}
// callback @ 356
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_build_106=caps[0];
let v_confirm_107=caps[1];


Ok(c.method(this,S("transmit"),&[c.val(v_build_106),c.val(v_confirm_107)])?)
}
// AmketteXsHidClient_send @ 355
fn v_AmketteXsHidClient_send_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_build_106=c.slot(U);
let v_confirm_107=c.slot(U);
c.assign(v_build_106,arg(args,0));
c.assign(v_confirm_107,arg(args,1));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_108,false,Some(this),&[v_build_106,v_confirm_107])])?);
}
Ok(U)
}
// callback @ 365
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("nextSequence"),&[])?)
}
// AmketteXsHidClient_transmit @ 363
fn v_AmketteXsHidClient_transmit_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_build_110=Cell::new(U);
let v_confirm_111=Cell::new(U);
store(&v_build_110,arg(args,0));
store(&v_confirm_111,arg(args,1));
{
let v_frames_112=Cell::new(U);
let v_before_113=Cell::new(U);
let v_confirmed_114=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_frames_112,c.call(v_build_110.get(),U,&[c.func(v_callback_115,false,Some(this),&[])])?);
{'v_loop_116: for elem in c.items(c.method({if c.truth(c.method(c.global("Array"),S("isArray"),&[v_frames_112.get()])?){v_frames_112.get()}else{c.list(&[v_frames_112.get()])}},S("entries"),&[])?)?{c.step()?;let v_index_117=Cell::new(U);
let v_frame_118=Cell::new(U);let v_v_119=elem;store(&v_index_117,c.get(v_v_119,D(0.0))?);store(&v_frame_118,c.get(v_v_119,D(1.0))?);'v_loop_116_next: {{

if c.truth(B(c.cmp(v_index_117.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"delay")?,U,&[c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"DPI_AXIS_GAP_MS")?])?)?;}
let _=c.wait(c.method(this,S("sendFrame"),&[v_frame_118.get()])?)?;
}}}}
if c.truth(B(!c.truth(v_confirm_111.get()))){return Ok(U);}
store(&v_before_113,c.get(this,S("telemetryCount"))?);
store(&v_confirmed_114,c.wait(c.method(this,S("confirmByTelemetry"),&[c.get(v_confirm_111.get(),S("accept"))?])?)?);
if c.truth({let left={let left={let left=B(!c.truth(v_confirmed_114.get()));if c.truth(left){B(c.cmp(c.get(this,S("telemetryCount"))?,v_before_113.get())>0.0)}else{left}};if c.truth(left){c.get(this,S("telemetry"))?}else{left}};if c.truth(left){B(!c.truth(c.method(v_confirm_111.get(),S("accept"),&[c.get(this,S("telemetry"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.method(v_confirm_111.get(),S("mismatch"),&[c.get(this,S("telemetry"))?])?])?);
}}
}
Ok(U)
}
// AmketteXsHidClient_requireSensor @ 383
fn v_AmketteXsHidClient_requireSensor_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensorType_121=Cell::new(U);
store(&v_sensorType_121,{let left='v_opt_122: {c.get({let optional=c.get(this,S("telemetry"))?;if optional.nil(){break 'v_opt_122 U;}optional},S("sensorType"))?};if left.nil(){Null}else{left}});
if c.truth(B(c.eq(v_sensorType_121.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("The mouse has not reported its sensor yet, so DPI cannot be written safely.")])?);
}}
return Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSensor")?,U,&[v_sensorType_121.get()])?);
}
Ok(U)
}
// AmketteXsHidClient_tableFor @ 391
fn v_AmketteXsHidClient_tableFor_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_124=Cell::new(U);
store(&v_state_124,arg(args,0));
{

return Ok({if c.truth(c.get(v_state_124.get(),S("dpiStages"))?){c.list(&{let mut v_v_125=Vec::new();v_v_125.extend(c.items(c.get(v_state_124.get(),S("dpiStages"))?)?);v_v_125})}else{c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixDefaultDpiStages")?,U,&[c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSensor")?,U,&[{let left='v_opt_126: {c.get({let optional=c.get(this,S("telemetry"))?;if optional.nil(){break 'v_opt_126 U;}optional},S("sensorType"))?};if left.nil(){Null}else{left}}])?])?}});
}
Ok(U)
}
// AmketteXsHidClient_awaitSensorReport @ 398
fn v_AmketteXsHidClient_awaitSensorReport_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.truth(c.get(this,S("telemetry"))?))){let _=c.wait(c.method(this,S("refreshTelemetry"),&[])?)?;}
}
Ok(U)
}
// callback @ 408
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_134=caps[0];
let v_sensor_132=caps[1];
let v_state_133=caps[2];
let v_sequence_136=Cell::new(U);
store(&v_sequence_136,arg(args,0));
Ok(c.list(&[c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetDpiFrame")?,U,&[c.call(v_sequence_136.get(),U,&[])?,c.val(v_table_134),c.val(v_sensor_132),S("x")])?,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetDpiFrame")?,U,&[c.call(v_sequence_136.get(),U,&[])?,c.val(v_table_134),c.val(v_sensor_132),S("y")])?,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetDpiColorsFrame")?,U,&[c.call(v_sequence_136.get(),U,&[])?,c.get(c.val(v_state_133),S("dpiColors"))?])?]))
}
// AmketteXsHidClient_writeDpiTable @ 404
fn v_AmketteXsHidClient_writeDpiTable_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_129=Cell::new(U);
let v_activeStage_130=Cell::new(U);
let v_confirm_131=Cell::new(U);
store(&v_stages_129,arg(args,0));
store(&v_activeStage_130,arg(args,1));
store(&v_confirm_131,arg(args,2));
{
let v_sensor_132=c.slot(U);
let v_state_133=c.slot(U);
let v_table_134=c.slot(U);
c.assign(v_sensor_132,c.method(this,S("requireSensor"),&[])?);
c.assign(v_state_133,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
c.assign(v_table_134,c.obj(&[(S("stages"),v_stages_129.get()),
(S("activeStage"),v_activeStage_130.get())]));
let _=c.wait(c.method(this,S("transmit"),&[c.func(v_callback_135,false,Some(this),&[v_table_134,v_sensor_132,v_state_133]),v_confirm_131.get()])?)?;
let _={let obj=c.val(v_state_133);let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_137=Vec::new();v_v_137.extend(c.items(v_stages_129.get())?);v_v_137}))?};
}
Ok(U)
}
// AmketteXsHidClient_activeStage @ 415
fn v_AmketteXsHidClient_activeStage_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_139=Cell::new(U);
store(&v_count_139,arg(args,0));
{
let v_reported_140=Cell::new(U);
store(&v_reported_140,{let left='v_opt_141: {c.get({let optional=c.get(this,S("telemetry"))?;if optional.nil(){break 'v_opt_141 U;}optional},S("dpiStage"))?};if left.nil(){D(0.0)}else{left}});
return Ok({if c.truth(B(c.cmp(v_reported_140.get(),v_count_139.get())<0.0)){v_reported_140.get()}else{D(0.0)}});
}
Ok(U)
}
// callback @ 420
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("refreshTelemetry"),&[])?)?;
return Ok(c.method(this,S("buildStatus"),&[])?);
}
Ok(U)
}
// AmketteXsHidClient_readStatus @ 419
fn v_AmketteXsHidClient_readStatus_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_143,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 439
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_159=Cell::new(U);
store(&v_code_159,arg(args,0));
Ok(c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"LIGHTING_MODE_NAMES")?,v_code_159.get())?)
}
// callback @ 458
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liftOffMm_155=caps[0];
let v_mm_169=Cell::new(U);
let v_v_170=arg(args,0);store(&v_mm_169,c.get(v_v_170,D(1.0))?);
Ok(B(c.eq(v_mm_169.get(),c.val(v_liftOffMm_155))))
}
// AmketteXsHidClient_buildStatus @ 426
fn v_AmketteXsHidClient_buildStatus_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_telemetry_145=Cell::new(U);
let v_state_146=Cell::new(U);
let v_sensor_147=Cell::new(U);
let v_wireless_148=Cell::new(U);
let v_stages_149=Cell::new(U);
let v_activeStage_150=Cell::new(U);
let v_effects_151=Cell::new(U);
let v_mode_152=Cell::new(U);
let v_lighting_153=Cell::new(U);
let v_buttonMappings_154=Cell::new(U);
let v_liftOffMm_155=c.slot(U);
let v_liftOff_156=Cell::new(U);
store(&v_telemetry_145,c.get(this,S("telemetry"))?);
store(&v_state_146,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
store(&v_sensor_147,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSensor")?,U,&[{let left='v_opt_157: {c.get({let optional=v_telemetry_145.get();if optional.nil(){break 'v_opt_157 U;}optional},S("sensorType"))?};if left.nil(){Null}else{left}}])?);
store(&v_wireless_148,c.method(this,S("isWireless"),&[])?);
store(&v_stages_149,c.method(this,S("tableFor"),&[v_state_146.get()])?);
store(&v_activeStage_150,c.method(this,S("activeStage"),&[c.get(v_stages_149.get(),S("length"))?])?);
store(&v_effects_151,c.method(this,S("lightingEffects"),&[])?);
store(&v_mode_152,{if c.truth(v_telemetry_145.get()){{let left=c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"LIGHTING_MODE_NAMES")?,c.get(v_telemetry_145.get(),S("ledModeCode"))?)?;if left.nil(){Null}else{left}}}else{Null}});
store(&v_lighting_153,{if c.truth({let left=v_telemetry_145.get();if c.truth(left){B(c.cmp(c.get(v_effects_151.get(),S("length"))?,D(0.0))>0.0)}else{left}}){c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(v_effects_151.get(),S("map"),&[c.func(v_callback_158,false,Some(this),&[])])?),
(S("mode"),v_mode_152.get()),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single")])),
(S("speeds"),c.list(&{let mut v_v_160=Vec::new();v_v_160.extend(c.items(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SPEED_LEVELS")?)?);v_v_160})),
(S("speed"),c.get(v_state_146.get(),S("speed"))?),
(S("brightness"),{let left=c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"BRIGHTNESS_PERCENT")?,D(c.num(c.get(v_state_146.get(),S("brightness"))?)-c.num(D(1.0))))?;if left.nil(){D(100.0)}else{left}}),
(S("brightnessLevels"),c.list(&{let mut v_v_161=Vec::new();v_v_161.extend(c.items(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"BRIGHTNESS_PERCENT")?)?);v_v_161}))])}else{U}});
store(&v_buttonMappings_154,c.obj(&[]));
{'v_loop_162: for elem in c.items(c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_SLOTS")?,S("entries"),&[])?)?{c.step()?;let v_index_163=Cell::new(U);
let v_slot_164=Cell::new(U);let v_v_165=elem;store(&v_index_163,c.get(v_v_165,D(0.0))?);store(&v_slot_164,c.get(v_v_165,D(1.0))?);'v_loop_162_next: {{
let v_code_166=Cell::new(U);
store(&v_code_166,c.get(c.get(v_state_146.get(),S("buttons"))?,v_index_163.get())?);
let _={let obj=v_buttonMappings_154.get();let key=c.get(v_slot_164.get(),S("name"))?;c.set(obj,key,{let left={if c.truth(v_code_166.get()){c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixButtonActionName")?,U,&[v_code_166.get()])?}else{Null}};if left.nil(){c.get(v_slot_164.get(),S("factory"))?}else{left}})?};
}}}}
c.assign(v_liftOffMm_155,{let left=c.get(v_state_146.get(),S("liftOffMm"))?;if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("liftOffMm"))?}else{left}});
store(&v_liftOff_156,{let left='v_opt_167: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"LIFT_OFF_LEVEL_MM")?])?,S("find"),&[c.func(v_callback_168,false,Some(this),&[v_liftOffMm_155])])?;if optional.nil(){break 'v_opt_167 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
return Ok({let v_obj_171=c.obj(&[]);c.set(v_obj_171,S("brand"),c.method(this,S("deviceBrand"),&[])?)?;
c.set(v_obj_171,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_171,S("ui"),c.obj(&[(S("family"),S("amkette-xs")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSignalCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("defaultDisplayName"),c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_FALLBACK_NAME")?),
(S("statusNote"),S("This mouse reports battery, active DPI stage, polling rate and lighting mode. DPI values, lift-off, sleep, processing options and buttons cannot be read back: they show what OpenMouse last wrote, and the vendor app's defaults until then. Choosing a stage or changing a DPI value writes the whole stage table as shown here, replacing stages stored on the mouse by another tool.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MIN")?),
(S("maxDpi"),c.get(v_sensor_147.get(),S("maxDpi"))?),
(S("stepDpi"),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_STEP")?)]))]))?;
c.set(v_obj_171,S("batteryPercent"),{let left='v_opt_172: {c.get({let optional=v_telemetry_145.get();if optional.nil(){break 'v_opt_172 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_171,S("batteryState"),c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"batteryState")?,U,&[v_telemetry_145.get()])?)?;
c.set(v_obj_171,S("dpi"),{let left=c.get(v_stages_149.get(),v_activeStage_150.get())?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_171,S("dpiStages"),c.list(&{let mut v_v_173=Vec::new();v_v_173.extend(c.items(v_stages_149.get())?);v_v_173}))?;
c.set(v_obj_171,S("activeDpiStage"),v_activeStage_150.get())?;
c.set(v_obj_171,S("dpiStageColors"),c.method(c.get(v_state_146.get(),S("dpiColors"))?,S("slice"),&[D(0.0),c.get(v_stages_149.get(),S("length"))?])?)?;
c.set(v_obj_171,S("pollingRateHz"),{let left='v_opt_174: {c.get({let optional=v_telemetry_145.get();if optional.nil(){break 'v_opt_174 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_171,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_171,S("activeProfile"),Null)?;
c.set(v_obj_171,S("connectionType"),{if c.truth(v_wireless_148.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_171,S("connectionDetail"),c.method(this,S("connectionDetail"),&[])?)?;
c.set(v_obj_171,S("liftOffDistance"),v_liftOff_156.get())?;
c.set(v_obj_171,S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")]))?;
c.set(v_obj_171,S("sleepTimeout"),D(c.num({let left=c.get(v_state_146.get(),S("sleepMinutes"))?;if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("sleepMinutes"))?}else{left}})*c.num(D(60.0))))?;
c.set(v_obj_171,S("angleSnapping"),{let left=c.get(v_state_146.get(),S("angleSnapping"))?;if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("angleSnapping"))?}else{left}})?;
c.set(v_obj_171,S("motionSync"),{let left=c.get(v_state_146.get(),S("motionSync"))?;if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("motionSync"))?}else{left}})?;
c.set(v_obj_171,S("rippleControl"),{let left=c.get(v_state_146.get(),S("rippleControl"))?;if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("rippleControl"))?}else{left}})?;
c.set(v_obj_171,S("buttonMappings"),v_buttonMappings_154.get())?;
c.set(v_obj_171,S("buttonOptions"),c.list(&{let mut v_v_175=Vec::new();v_v_175.extend(c.items(c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_ACTIONS")?,S("keys"),&[])?)?);v_v_175}))?;
c.copy(v_obj_171,{if c.truth(v_lighting_153.get()){c.obj(&[(S("lighting"),v_lighting_153.get())])}else{c.obj(&[])}})?;
c.set(v_obj_171,S("firmware"),c.list(&[]))?;v_obj_171});
}
Ok(U)
}
// callback @ 508
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_177=caps[0];
let v_sequence_179=Cell::new(U);
store(&v_sequence_179,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetPollingRateFrame")?,U,&[c.call(v_sequence_179.get(),U,&[])?,c.val(v_pollingRateHz_177)])?)
}
// callback @ 509
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_177=caps[0];
let v_value_181=Cell::new(U);
store(&v_value_181,arg(args,0));
Ok(B(c.eq(c.get(v_value_181.get(),S("pollingRateHz"))?,c.val(v_pollingRateHz_177))))
}
// callback @ 510
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_183=Cell::new(U);
store(&v_value_183,arg(args,0));
Ok(c.concat(&[S("The mouse still reports "),c.get(v_value_183.get(),S("pollingRateHz"))?,S(" Hz after the change.")]))
}
// AmketteXsHidClient_setPollingRate @ 504
fn v_AmketteXsHidClient_setPollingRate_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_177=c.slot(U);
c.assign(v_pollingRateHz_177,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_pollingRateHz_177)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not offer "),c.val(v_pollingRateHz_177),S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.func(v_callback_178,false,Some(this),&[v_pollingRateHz_177]),c.obj(&[(S("accept"),c.func(v_callback_180,false,Some(this),&[v_pollingRateHz_177])),
(S("mismatch"),c.func(v_callback_182,false,Some(this),&[]))])])?)?;
return Ok(c.val(v_pollingRateHz_177));
}
Ok(U)
}
// callback @ 515
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_185=caps[0];


{
let v_stages_187=Cell::new(U);
let _=c.wait(c.method(this,S("awaitSensorReport"),&[])?)?;
store(&v_stages_187,c.method(this,S("tableFor"),&[c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?])?);
return Ok(c.method(this,S("writeStageValue"),&[v_stages_187.get(),c.method(this,S("activeStage"),&[c.get(v_stages_187.get(),S("length"))?])?,c.val(v_dpi_185)])?);
}
Ok(U)
}
// AmketteXsHidClient_setDpi @ 514
fn v_AmketteXsHidClient_setDpi_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_185=c.slot(U);
c.assign(v_dpi_185,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_186,true,Some(this),&[v_dpi_185])])?);
}
Ok(U)
}
// callback @ 522
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_189=caps[0];
let v_dpi_190=caps[1];


{

let _=c.wait(c.method(this,S("awaitSensorReport"),&[])?)?;
return Ok(c.method(this,S("writeStageValue"),&[c.method(this,S("tableFor"),&[c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?])?,c.val(v_stage_189),c.val(v_dpi_190)])?);
}
Ok(U)
}
// AmketteXsHidClient_setDpiStageValue @ 521
fn v_AmketteXsHidClient_setDpiStageValue_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_189=c.slot(U);
let v_dpi_190=c.slot(U);
c.assign(v_stage_189,arg(args,0));
c.assign(v_dpi_190,arg(args,1));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_191,true,Some(this),&[v_stage_189,v_dpi_190])])?);
}
Ok(U)
}
// AmketteXsHidClient_writeStageValue @ 528
fn v_AmketteXsHidClient_writeStageValue_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_193=Cell::new(U);
let v_stage_194=Cell::new(U);
let v_dpi_195=Cell::new(U);
store(&v_stages_193,arg(args,0));
store(&v_stage_194,arg(args,1));
store(&v_dpi_195,arg(args,2));
{
let v_value_196=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_194.get()])?));if !c.truth(left){B(c.cmp(v_stage_194.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_194.get(),c.get(v_stages_193.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(v_stage_194.get(),D(1.0)),S(".")])])?);
}}
store(&v_value_196,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixClampDpi")?,U,&[v_dpi_195.get(),c.method(this,S("requireSensor"),&[])?])?);
let _={let obj=v_stages_193.get();let key=v_stage_194.get();c.set(obj,key,v_value_196.get())?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_193.get(),c.method(this,S("activeStage"),&[c.get(v_stages_193.get(),S("length"))?])?])?)?;
return Ok(v_value_196.get());
}
Ok(U)
}
// callback @ 552
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_198=caps[0];
let v_value_202=Cell::new(U);
store(&v_value_202,arg(args,0));
Ok(B(c.eq(c.get(v_value_202.get(),S("dpiStage"))?,c.val(v_stage_198))))
}
// callback @ 553
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_204=Cell::new(U);
store(&v_value_204,arg(args,0));
Ok(c.concat(&[S("The mouse still reports DPI stage "),c.add(c.get(v_value_204.get(),S("dpiStage"))?,D(1.0)),S(" after the change.")]))
}
// callback @ 545
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_198=caps[0];


{
let v_stages_200=Cell::new(U);
let _=c.wait(c.method(this,S("awaitSensorReport"),&[])?)?;
store(&v_stages_200,c.method(this,S("tableFor"),&[c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_198)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_198),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_198),c.get(v_stages_200.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_198),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_200.get(),c.val(v_stage_198),c.obj(&[(S("accept"),c.func(v_callback_201,false,Some(this),&[v_stage_198])),
(S("mismatch"),c.func(v_callback_203,false,Some(this),&[]))])])?)?;
return Ok(c.val(v_stage_198));
}
Ok(U)
}
// AmketteXsHidClient_setActiveDpiStage @ 544
fn v_AmketteXsHidClient_setActiveDpiStage_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_198=c.slot(U);
c.assign(v_stage_198,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_199,true,Some(this),&[v_stage_198])])?);
}
Ok(U)
}
// callback @ 567
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_209=caps[0];
let v_fallback_212=Cell::new(U);
let v_index_213=Cell::new(U);
store(&v_fallback_212,arg(args,0));
store(&v_index_213,arg(args,1));
Ok({let left=c.get(c.val(v_current_209),v_index_213.get())?;if left.nil(){v_fallback_212.get()}else{left}})
}
// callback @ 562
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_206=caps[0];


{
let v_sensor_208=Cell::new(U);
let v_current_209=c.slot(U);
let v_stages_210=Cell::new(U);
let _=c.wait(c.method(this,S("awaitSensorReport"),&[])?)?;
store(&v_sensor_208,c.method(this,S("requireSensor"),&[])?);
c.assign(v_current_209,c.method(this,S("tableFor"),&[c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?])?);
store(&v_stages_210,c.method(c.method(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixDefaultDpiStages")?,U,&[v_sensor_208.get(),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?])?,S("map"),&[c.func(v_callback_211,false,Some(this),&[v_current_209])])?,S("slice"),&[D(0.0),c.val(v_count_206)])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_210.get(),c.method(this,S("activeStage"),&[c.get(v_stages_210.get(),S("length"))?])?])?)?;
return Ok(c.val(v_count_206));
}
Ok(U)
}
// AmketteXsHidClient_setDpiStageCount @ 558
fn v_AmketteXsHidClient_setDpiStageCount_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_206=c.slot(U);
c.assign(v_count_206,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_206)])?));if !c.truth(left){B(c.cmp(c.val(v_count_206),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_206),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A DPI table needs 1 to "),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?,S(" stages.")])])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_207,true,Some(this),&[v_count_206])])?);
}
Ok(U)
}
// callback @ 582
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_colors_219=caps[0];
let v_sequence_222=Cell::new(U);
store(&v_sequence_222,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetDpiColorsFrame")?,U,&[c.call(v_sequence_222.get(),U,&[])?,c.val(v_colors_219)])?)
}
// callback @ 578
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_216=caps[0];
let v_index_215=caps[1];


{
let v_state_218=Cell::new(U);
let v_colors_219=c.slot(U);
store(&v_state_218,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
c.assign(v_colors_219,c.list(&{let mut v_v_220=Vec::new();v_v_220.extend(c.items(c.get(v_state_218.get(),S("dpiColors"))?)?);v_v_220}));
let _={let obj=c.val(v_colors_219);let key=c.val(v_index_215);c.set(obj,key,c.method(c.val(v_color_216),S("toLowerCase"),&[])?)?};
let _=c.wait(c.method(this,S("transmit"),&[c.func(v_callback_221,false,Some(this),&[v_colors_219])])?)?;
let _={let obj=v_state_218.get();let key=S("dpiColors");c.set(obj,key,c.val(v_colors_219))?};
return Ok(c.get(c.val(v_colors_219),c.val(v_index_215))?);
}
Ok(U)
}
// AmketteXsHidClient_setDpiStageColor @ 573
fn v_AmketteXsHidClient_setDpiStageColor_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_215=c.slot(U);
let v_color_216=c.slot(U);
c.assign(v_index_215,arg(args,0));
c.assign(v_color_216,arg(args,1));
{

let _=c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixParseColor")?,U,&[c.val(v_color_216)])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_index_215)])?));if !c.truth(left){B(c.cmp(c.val(v_index_215),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_index_215),c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_DPI_MAX_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_index_215),D(1.0)),S(".")])])?);
}}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_217,true,Some(this),&[v_color_216,v_index_215])])?);
}
Ok(U)
}
// callback @ 592
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_millimetres_225=caps[0];
let v_sequence_227=Cell::new(U);
store(&v_sequence_227,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetLiftOffFrame")?,U,&[c.call(v_sequence_227.get(),U,&[])?,c.val(v_millimetres_225)])?)
}
// AmketteXsHidClient_setLiftOffDistance @ 587
fn v_AmketteXsHidClient_setLiftOffDistance_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_224=Cell::new(U);
store(&v_level_224,arg(args,0));
{
let v_millimetres_225=c.slot(U);
c.assign(v_millimetres_225,c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"LIFT_OFF_LEVEL_MM")?,v_level_224.get())?);
if c.truth({let left=B(c.eq(c.val(v_millimetres_225),U));if !c.truth(left){B(!c.truth(c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_LIFT_OFF_MM")?,S("includes"),&[c.val(v_millimetres_225)])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse offers Low and High lift-off, not "),v_level_224.get(),S(".")])])?);
}}
let _=c.wait(c.method(this,S("send"),&[c.func(v_callback_226,false,Some(this),&[v_millimetres_225])])?)?;
let _={let obj=c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?;let key=S("liftOffMm");c.set(obj,key,c.val(v_millimetres_225))?};
return Ok(v_level_224.get());
}
Ok(U)
}
// callback @ 600
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_230=caps[0];
let v_sequence_232=Cell::new(U);
store(&v_sequence_232,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetPowerFrame")?,U,&[c.call(v_sequence_232.get(),U,&[])?,c.obj(&[(S("sleepMinutes"),c.val(v_minutes_230)),
(S("wakeOnMove"),B(true)),
(S("lightOnMove"),B(false))])])?)
}
// AmketteXsHidClient_setSleepTimeout @ 597
fn v_AmketteXsHidClient_setSleepTimeout_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_229=Cell::new(U);
store(&v_seconds_229,arg(args,0));
{
let v_minutes_230=c.slot(U);
c.assign(v_minutes_230,c.method(c.global("Math"),S("min"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MAX_MINUTES")?,c.method(c.global("Math"),S("max"),&[c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SLEEP_MIN_MINUTES")?,c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_229.get())/c.num(D(60.0)))])?])?])?);
let _=c.wait(c.method(this,S("send"),&[c.func(v_callback_231,false,Some(this),&[v_minutes_230])])?)?;
let _={let obj=c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?;let key=S("sleepMinutes");c.set(obj,key,c.val(v_minutes_230))?};
return Ok(D(c.num(c.val(v_minutes_230))*c.num(D(60.0))));
}
Ok(U)
}
// callback @ 617
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_237=caps[0];
let v_sequence_239=Cell::new(U);
store(&v_sequence_239,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetSensorOptionsFrame")?,U,&[c.call(v_sequence_239.get(),U,&[])?,c.val(v_next_237)])?)
}
// callback @ 609
fn v_callback_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_234=caps[0];


{
let v_state_236=Cell::new(U);
let v_next_237=c.slot(U);
store(&v_state_236,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
c.assign(v_next_237,c.obj(&[(S("angleSnapping"),{let left={let left=c.get(c.val(v_patch_234),S("angleSnapping"))?;if left.nil(){c.get(v_state_236.get(),S("angleSnapping"))?}else{left}};if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("angleSnapping"))?}else{left}}),
(S("motionSync"),{let left={let left=c.get(c.val(v_patch_234),S("motionSync"))?;if left.nil(){c.get(v_state_236.get(),S("motionSync"))?}else{left}};if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("motionSync"))?}else{left}}),
(S("rippleControl"),{let left={let left=c.get(c.val(v_patch_234),S("rippleControl"))?;if left.nil(){c.get(v_state_236.get(),S("rippleControl"))?}else{left}};if left.nil(){c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"VENDOR_DEFAULTS")?,S("rippleControl"))?}else{left}})]));
let _=c.wait(c.method(this,S("transmit"),&[c.func(v_callback_238,false,Some(this),&[v_next_237])])?)?;
let _=c.method(c.global("Object"),S("assign"),&[v_state_236.get(),c.val(v_next_237)])?;
}
Ok(U)
}
// AmketteXsHidClient_writeSensorOptions @ 608
fn v_AmketteXsHidClient_writeSensorOptions_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_patch_234=c.slot(U);
c.assign(v_patch_234,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_235,true,Some(this),&[v_patch_234])])?);
}
Ok(U)
}
// AmketteXsHidClient_setAngleSnapping @ 621
fn v_AmketteXsHidClient_setAngleSnapping_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_241=Cell::new(U);
store(&v_enabled_241,arg(args,0));
{

let _=c.wait(c.method(this,S("writeSensorOptions"),&[c.obj(&[(S("angleSnapping"),v_enabled_241.get())])])?)?;
return Ok(v_enabled_241.get());
}
Ok(U)
}
// AmketteXsHidClient_setMotionSync @ 625
fn v_AmketteXsHidClient_setMotionSync_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_243=Cell::new(U);
store(&v_enabled_243,arg(args,0));
{

let _=c.wait(c.method(this,S("writeSensorOptions"),&[c.obj(&[(S("motionSync"),v_enabled_243.get())])])?)?;
return Ok(v_enabled_243.get());
}
Ok(U)
}
// AmketteXsHidClient_setRippleControl @ 629
fn v_AmketteXsHidClient_setRippleControl_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_245=Cell::new(U);
store(&v_enabled_245,arg(args,0));
{

let _=c.wait(c.method(this,S("writeSensorOptions"),&[c.obj(&[(S("rippleControl"),v_enabled_245.get())])])?)?;
return Ok(v_enabled_245.get());
}
Ok(U)
}
// callback @ 634
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_247=caps[0];
let v_code_251=Cell::new(U);
store(&v_code_251,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"LIGHTING_MODE_NAMES")?,v_code_251.get())?,c.get(c.val(v_lighting_247),S("mode"))?)))
}
// callback @ 650
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_248=caps[0];
let v_level_254=caps[1];
let v_speed_255=caps[2];
let v_sequence_257=Cell::new(U);
store(&v_sequence_257,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetLightingFrame")?,U,&[c.call(v_sequence_257.get(),U,&[])?,c.obj(&[(S("effect"),c.val(v_effect_248)),
(S("brightness"),c.val(v_level_254)),
(S("speed"),c.val(v_speed_255))])])?)
}
// callback @ 651
fn v_callback_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_248=caps[0];
let v_value_259=Cell::new(U);
store(&v_value_259,arg(args,0));
Ok(B(c.eq(c.get(v_value_259.get(),S("ledModeCode"))?,c.val(v_effect_248))))
}
// callback @ 652
fn v_callback_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(S("The mouse still reports its previous lighting effect after the change."))
}
// callback @ 639
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_247=caps[0];
let v_effect_248=caps[1];
let v_mode_249=caps[2];


{
let v_state_253=Cell::new(U);
let v_level_254=c.slot(U);
let v_speed_255=c.slot(U);
store(&v_state_253,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
c.assign(v_level_254,{if c.truth(B(c.loose(c.get(c.val(v_lighting_247),S("brightness"))?,Null))){c.get(v_state_253.get(),S("brightness"))?}else{c.get(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BRIGHTNESS_LEVELS")?,c.method(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"BRIGHTNESS_PERCENT")?,S("indexOf"),&[c.get(c.val(v_lighting_247),S("brightness"))?])?)?}});
if c.truth(B(c.eq(c.val(v_level_254),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Brightness "),c.get(c.val(v_lighting_247),S("brightness"))?,S("% is not available.")])])?);}
c.assign(v_speed_255,{let left=c.get(c.val(v_lighting_247),S("speed"))?;if left.nil(){c.get(v_state_253.get(),S("speed"))?}else{left}});
if c.truth(B(!c.truth(c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_SPEED_LEVELS")?,S("includes"),&[c.val(v_speed_255)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lighting speed "),c.val(v_speed_255),S(" is not available.")])])?);
}}
let _=c.wait(c.method(this,S("transmit"),&[c.func(v_callback_256,false,Some(this),&[v_effect_248,v_level_254,v_speed_255]),c.obj(&[(S("accept"),c.func(v_callback_258,false,Some(this),&[v_effect_248])),
(S("mismatch"),c.func(v_callback_260,false,Some(this),&[]))])])?)?;
let _={let obj=v_state_253.get();let key=S("brightness");c.set(obj,key,c.val(v_level_254))?};
let _={let obj=v_state_253.get();let key=S("speed");c.set(obj,key,c.val(v_speed_255))?};
return Ok(c.val(v_mode_249));
}
Ok(U)
}
// AmketteXsHidClient_setLighting @ 633
fn v_AmketteXsHidClient_setLighting_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_247=c.slot(U);
c.assign(v_lighting_247,arg(args,0));
{
let v_effect_248=c.slot(U);
let v_mode_249=c.slot(U);
c.assign(v_effect_248,c.method(c.method(this,S("lightingEffects"),&[])?,S("find"),&[c.func(v_callback_250,false,Some(this),&[v_lighting_247])])?);
if c.truth({let left=B(c.eq(c.val(v_effect_248),U));if !c.truth(left){B(!c.truth(c.get(c.val(v_lighting_247),S("mode"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not offer the "),{let left=c.get(c.val(v_lighting_247),S("mode"))?;if left.nil(){S("selected")}else{left}},S(" lighting effect.")])])?);
}}
c.assign(v_mode_249,c.get(c.val(v_lighting_247),S("mode"))?);
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_252,true,Some(this),&[v_lighting_247,v_effect_248,v_mode_249])])?);
}
Ok(U)
}
// callback @ 666
fn v_callback_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_262=caps[0];
let v_slot_267=Cell::new(U);
store(&v_slot_267,arg(args,0));
Ok(B(c.eq(c.get(v_slot_267.get(),S("name"))?,c.val(v_button_262))))
}
// callback @ 676
fn v_callback_273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changed_270=caps[0];
let v_factory_274=Cell::new(U);
let v_position_275=Cell::new(U);
store(&v_factory_274,arg(args,0));
store(&v_position_275,arg(args,1));
Ok({let left=c.get(c.val(v_changed_270),v_position_275.get())?;if left.nil(){v_factory_274.get()}else{left}})
}
// callback @ 677
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_positions_271=caps[0];
let v_sequence_277=Cell::new(U);
store(&v_sequence_277,arg(args,0));
Ok(c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixSetButtonsFrames")?,U,&[c.list(&[c.call(v_sequence_277.get(),U,&[])?,c.call(v_sequence_277.get(),U,&[])?]),c.val(v_positions_271)])?)
}
// callback @ 672
fn v_callback_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_265=caps[0];
let v_index_264=caps[1];
let v_action_263=caps[2];


{
let v_state_269=Cell::new(U);
let v_changed_270=c.slot(U);
let v_positions_271=c.slot(U);
store(&v_state_269,c.call(c.load("m_drivers_amkette_xs_hid",super::m_drivers_amkette_xs_hid::init,"stateFor")?,U,&[c.get(this,S("device"))?])?);
c.assign(v_changed_270,c.list(&{let mut v_v_272=Vec::new();v_v_272.extend(c.items(c.get(v_state_269.get(),S("buttons"))?)?);v_v_272}));
let _={let obj=c.val(v_changed_270);let key=c.val(v_index_264);c.set(obj,key,c.val(v_code_265))?};
c.assign(v_positions_271,c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_FACTORY_CODES")?,S("map"),&[c.func(v_callback_273,false,Some(this),&[v_changed_270])])?);
let _=c.wait(c.method(this,S("transmit"),&[c.func(v_callback_276,false,Some(this),&[v_positions_271])])?)?;
let _={let obj=v_state_269.get();let key=S("buttons");c.set(obj,key,c.val(v_changed_270))?};
return Ok(c.val(v_action_263));
}
Ok(U)
}
// AmketteXsHidClient_setButtonMapping @ 665
fn v_AmketteXsHidClient_setButtonMapping_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_262=c.slot(U);
let v_action_263=c.slot(U);
c.assign(v_button_262,arg(args,0));
c.assign(v_action_263,arg(args,1));
{
let v_index_264=c.slot(U);
let v_code_265=c.slot(U);
c.assign(v_index_264,c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_SLOTS")?,S("findIndex"),&[c.func(v_callback_266,false,Some(this),&[v_button_262])])?);
if c.truth(B(c.cmp(c.val(v_index_264),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button \""),c.val(v_button_262),S("\".")])])?);}
c.assign(v_code_265,c.method(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"RYUNIX_BUTTON_ACTIONS")?,S("get"),&[c.val(v_action_263)])?);
if c.truth(B(!c.truth(c.val(v_code_265)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),c.val(v_action_263),S("\".")])])?);}
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_268,true,Some(this),&[v_code_265,v_index_264,v_action_263])])?);
}
Ok(U)
}
// callback @ 155
fn v_callback_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_280=Cell::new(U);
store(&v_event_280,arg(args,0));
{
let v_bytes_281=Cell::new(U);
let v_telemetry_282=Cell::new(U);
let v_waiters_283=Cell::new(U);
store(&v_bytes_281,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_280.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_280.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_280.get(),S("data"))?,S("byteLength"))?])?);
store(&v_telemetry_282,c.call(c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"decodeKyuProMx1Telemetry")?,U,&[v_bytes_281.get(),c.get(v_event_280.get(),S("reportId"))?])?);
if c.truth(B(!c.truth(v_telemetry_282.get()))){return Ok(U);}
let _={let obj=this;let key=S("telemetry");c.set(obj,key,v_telemetry_282.get())?};
let _={let obj=this;let key=S("telemetryCount");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
store(&v_waiters_283,c.get(this,S("telemetryWaiters"))?);
let _={let obj=this;let key=S("telemetryWaiters");c.set(obj,key,c.list(&[]))?};
{'v_loop_284: for elem in c.items(v_waiters_283.get())?{c.step()?;let v_wake_285=Cell::new(U);store(&v_wake_285,elem);'v_loop_284_next: {let _=c.call(v_wake_285.get(),U,&[])?;}}}
let _='v_opt_286: {{let recv=this;let meth={let optional=c.get(recv,S("onChange"))?;if optional.nil(){break 'v_opt_286 U;}optional};c.call(meth,recv,&[])?}};
}
Ok(U)
}
// AmketteXsHidClient_fields @ 0
fn v_AmketteXsHidClient_fields_278(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("telemetry");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("telemetryCount");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("openRequestPending");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("sequence");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("telemetryWaiters");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onChange");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_279,false,Some(this),&[]))?};
}
Ok(U)
}
