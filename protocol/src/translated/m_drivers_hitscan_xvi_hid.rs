// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/hitscan/xvi-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_hitscan_xvi_hid","hitscanXviDecodeFlagPayload",c.func(v_hitscanXviDecodeFlagPayload_1,false,None,&[]));
c.define("m_drivers_hitscan_xvi_hid","hitscanXviDelay",c.func(v_hitscanXviDelay_6,false,None,&[]));
c.define("m_drivers_hitscan_xvi_hid","POLL_INTERVAL_MS",D(20.0));
c.define("m_drivers_hitscan_xvi_hid","POLLS_PER_SEND",D(30.0));
c.define("m_drivers_hitscan_xvi_hid","SENDS",D(5.0));
c.define("m_drivers_hitscan_xvi_hid","CHUNK_BYTES",D(50.0));
c.define("m_drivers_hitscan_xvi_hid","LIFT_OFF_STOPS",c.obj(&[(S("0.7"),S("Low")),
(S("1"),S("Medium")),
(S("2"),S("High"))]));
c.define("m_drivers_hitscan_xvi_hid","SIGNAL_BARS",c.obj(&[(S("1"),D(4.0)),
(S("2"),D(2.0)),
(S("3"),D(1.0))]));
c.define("m_drivers_hitscan_xvi_hid","DEFAULT_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0)]));
c.define("m_drivers_hitscan_xvi_hid","HitscanXviHidClient",{let class=c.class("HitscanXviHidClient",U,c.func(v_HitscanXviHidClient_fields_424,false,None,&[]),c.func(v_HitscanXviHidClient_constructor_10,false,None,&[]),&[(true,false,"isSupported",c.func(v_HitscanXviHidClient_isSupported_14,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_HitscanXviHidClient_pollIntervalMs_26,false,None,&[])),
(false,false,"displayName",c.func(v_HitscanXviHidClient_displayName_27,false,None,&[])),
(false,false,"deviceBrand",c.func(v_HitscanXviHidClient_deviceBrand_31,false,None,&[])),
(false,false,"isWireless",c.func(v_HitscanXviHidClient_isWireless_32,false,None,&[])),
(false,false,"maxDpi",c.func(v_HitscanXviHidClient_maxDpi_34,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_HitscanXviHidClient_getDpiOptions_35,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_HitscanXviHidClient_getSupportedPollingRates_39,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_HitscanXviHidClient_getSleepOptions_41,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_HitscanXviHidClient_getDebounceMaxMs_43,false,None,&[])),
(false,false,"startNotifications",c.func(v_HitscanXviHidClient_startNotifications_44,false,None,&[])),
(false,false,"open",c.func(v_HitscanXviHidClient_open_53,false,None,&[])),
(false,false,"close",c.func(v_HitscanXviHidClient_close_57,true,None,&[])),
(false,false,"run",c.func(v_HitscanXviHidClient_run_60,false,None,&[])),
(false,false,"transact",c.func(v_HitscanXviHidClient_transact_64,true,None,&[])),
(false,false,"patch",c.func(v_HitscanXviHidClient_patch_76,false,None,&[])),
(false,false,"optional",c.func(v_HitscanXviHidClient_optional_79,true,None,&[])),
(false,false,"readStatus",c.func(v_HitscanXviHidClient_readStatus_81,true,None,&[])),
(false,false,"readLiveStatus",c.func(v_HitscanXviHidClient_readLiveStatus_121,true,None,&[])),
(false,false,"liftOffScale",c.func(v_HitscanXviHidClient_liftOffScale_132,false,None,&[])),
(false,false,"readSettings",c.func(v_HitscanXviHidClient_readSettings_135,true,None,&[])),
(false,false,"readButtonSet",c.func(v_HitscanXviHidClient_readButtonSet_162,true,None,&[])),
(false,false,"readButton",c.func(v_HitscanXviHidClient_readButton_172,true,None,&[])),
(false,false,"writeFlag",c.func(v_HitscanXviHidClient_writeFlag_176,true,None,&[])),
(false,false,"writeStages",c.func(v_HitscanXviHidClient_writeStages_184,true,None,&[])),
(false,false,"setDpi",c.func(v_HitscanXviHidClient_setDpi_200,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_HitscanXviHidClient_setDpiStageValue_210,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_HitscanXviHidClient_setDpiStageCount_222,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_HitscanXviHidClient_setActiveDpiStage_231,false,None,&[])),
(false,false,"setDpiStageColor",c.func(v_HitscanXviHidClient_setDpiStageColor_239,false,None,&[])),
(false,false,"setSeparateDpiAxes",c.func(v_HitscanXviHidClient_setSeparateDpiAxes_254,false,None,&[])),
(false,false,"setPollingRate",c.func(v_HitscanXviHidClient_setPollingRate_259,false,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_HitscanXviHidClient_setLiftOffDistance_264,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_HitscanXviHidClient_setSleepTimeout_274,false,None,&[])),
(false,false,"setAngleTuning",c.func(v_HitscanXviHidClient_setAngleTuning_279,false,None,&[])),
(false,false,"setMotionSync",c.func(v_HitscanXviHidClient_setMotionSync_284,false,None,&[])),
(false,false,"setHyperMode",c.func(v_HitscanXviHidClient_setHyperMode_289,false,None,&[])),
(false,false,"setTrackingMode",c.func(v_HitscanXviHidClient_setTrackingMode_294,false,None,&[])),
(false,false,"setScrollHighPerformance",c.func(v_HitscanXviHidClient_setScrollHighPerformance_299,false,None,&[])),
(false,false,"setSpdt",c.func(v_HitscanXviHidClient_setSpdt_306,false,None,&[])),
(false,false,"setClickTimings",c.func(v_HitscanXviHidClient_setClickTimings_312,false,None,&[])),
(false,false,"readButtonBindings",c.func(v_HitscanXviHidClient_readButtonBindings_319,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_HitscanXviHidClient_setButtonMapping_328,false,None,&[])),
(false,false,"setActiveProfile",c.func(v_HitscanXviHidClient_setActiveProfile_346,false,None,&[])),
(false,false,"renameProfile",c.func(v_HitscanXviHidClient_renameProfile_352,false,None,&[])),
(false,false,"resetProfile",c.func(v_HitscanXviHidClient_resetProfile_363,false,None,&[])),
(false,false,"readBattery",c.func(v_HitscanXviHidClient_readBattery_367,true,None,&[])),
(false,false,"readMacros",c.func(v_HitscanXviHidClient_readMacros_369,true,None,&[])),
(false,false,"readMacroNow",c.func(v_HitscanXviHidClient_readMacroNow_376,true,None,&[])),
(false,false,"writeMacro",c.func(v_HitscanXviHidClient_writeMacro_389,false,None,&[])),
(false,false,"deleteMacro",c.func(v_HitscanXviHidClient_deleteMacro_411,false,None,&[])),
(false,false,"currentProfile",c.func(v_HitscanXviHidClient_currentProfile_422,true,None,&[]))]);class});
Ok(U)
}
// hitscanXviDecodeFlagPayload @ 792
fn v_hitscanXviDecodeFlagPayload_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_2=Cell::new(U);
let v_reply_3=Cell::new(U);
store(&v_profileId_2,arg(args,0));
store(&v_reply_3,arg(args,1));
{
let v_payload_4=Cell::new(U);
let v_value_5=Cell::new(U);
store(&v_payload_4,c.method(v_reply_3.get(),S("subarray"),&[D(6.0)])?);
if c.truth(B(!c.eq(c.get(v_payload_4.get(),D(0.0))?,v_profileId_2.get()))){return Ok(Null);}
store(&v_value_5,c.get(v_payload_4.get(),D(1.0))?);
return Ok({if c.truth({let left=B(c.eq(v_value_5.get(),D(0.0)));if !c.truth(left){B(c.eq(v_value_5.get(),D(1.0)))}else{left}}){B(c.eq(v_value_5.get(),D(1.0)))}else{Null}});
}
Ok(U)
}
// callback @ 801
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_7=caps[0];
let v_resolve_9=Cell::new(U);
store(&v_resolve_9,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_9.get(),c.val(v_milliseconds_7)])?)
}
// hitscanXviDelay @ 800
fn v_hitscanXviDelay_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_7=c.slot(U);
c.assign(v_milliseconds_7,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_8,false,Some(this),&[v_milliseconds_7])])?);
}
Ok(U)
}
// HitscanXviHidClient_constructor @ 36
fn v_HitscanXviHidClient_constructor_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
let v_options_12=Cell::new(U);
store(&v_device_11,arg(args,0));
let v_v_13=arg(args,1);store(&v_options_12,if v_v_13.undef(){c.obj(&[])}else{v_v_13});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_11.get())?};
let _={let obj=this;let key=S("notify");c.set(obj,key,c.get(v_options_12.get(),S("onNotification"))?)?};
}
Ok(U)
}
// callback @ 44
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_24=Cell::new(U);
let v_item_25=Cell::new(U);
store(&v_bits_24,arg(args,0));
store(&v_item_25,arg(args,1));
Ok(c.add(v_bits_24.get(),D(c.num(c.get(v_item_25.get(),S("reportSize"))?)*c.num(c.get(v_item_25.get(),S("reportCount"))?))))
}
// callback @ 43
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_22=Cell::new(U);
store(&v_report_22,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_22.get(),S("reportId"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_22.get(),S("items"))?,S("reduce"),&[c.func(v_callback_23,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PACKET_LENGTH")?)*c.num(D(8.0)))))}else{left}})
}
// callback @ 43
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_control_16=caps[0];
let v_collection_20=Cell::new(U);
store(&v_collection_20,arg(args,0));
Ok({let left=c.method(c.get(v_collection_20.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_21,false,Some(this),&[])])?;if !c.truth(left){c.call(c.val(v_control_16),U,&[{let left=c.get(v_collection_20.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 43
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_control_16=caps[0];
let v_collections_18=Cell::new(U);
store(&v_collections_18,arg(args,0));
Ok(c.method(v_collections_18.get(),S("some"),&[c.func(v_callback_19,false,Some(this),&[v_control_16])])?)
}
// HitscanXviHidClient_isSupported @ 40
fn v_HitscanXviHidClient_isSupported_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{
let v_control_16=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(v_device_15.get(),S("vendorId"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PRODUCTS")?,S("has"),&[c.get(v_device_15.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
c.assign(v_control_16,c.func(v_callback_17,false,Some(this),&[v_control_16]));
return Ok(c.call(c.val(v_control_16),U,&[c.get(v_device_15.get(),S("collections"))?])?);
}
Ok(U)
}
// HitscanXviHidClient_pollIntervalMs @ 48
fn v_HitscanXviHidClient_pollIntervalMs_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWireless"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// HitscanXviHidClient_displayName @ 51
fn v_HitscanXviHidClient_displayName_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_28=Cell::new(U);
store(&v_product_28,c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth('v_opt_29: {c.get({let optional=v_product_28.get();if optional.nil(){break 'v_opt_29 U;}optional},S("model"))?}){return Ok(c.concat(&[S("Hitscan "),c.get(v_product_28.get(),S("model"))?,S("")]));}
return Ok({let left='v_opt_30: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_30 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Hitscan mouse")}else{left}});
}
Ok(U)
}
// HitscanXviHidClient_deviceBrand @ 57
fn v_HitscanXviHidClient_deviceBrand_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Hitscan"));
}
Ok(U)
}
// HitscanXviHidClient_isWireless @ 60
fn v_HitscanXviHidClient_isWireless_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_33: {c.get({let optional=c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_33 U;}optional},S("transport"))?},S("receiver"))));
}
Ok(U)
}
// HitscanXviHidClient_maxDpi @ 63
fn v_HitscanXviHidClient_maxDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?);
}
Ok(U)
}
// HitscanXviHidClient_getDpiOptions @ 66
fn v_HitscanXviHidClient_getDpiOptions_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_36=Cell::new(U);
store(&v_values_36,c.list(&[]));
{let v_dpi_38=Cell::new(U);store(&v_dpi_38,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?);'v_loop_37: while c.truth(B(c.cmp(v_dpi_38.get(),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_37_next: {let _=c.method(v_values_36.get(),S("push"),&[v_dpi_38.get()])?;}let _={let old=v_dpi_38.get();let new=c.add(old,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_STEP")?);store(&v_dpi_38,new);new};}}
return Ok(v_values_36.get());
}
Ok(U)
}
// HitscanXviHidClient_getSupportedPollingRates @ 72
fn v_HitscanXviHidClient_getSupportedPollingRates_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_POLLING_RATES")?)?);v_v_40}));
}
Ok(U)
}
// HitscanXviHidClient_getSleepOptions @ 75
fn v_HitscanXviHidClient_getSleepOptions_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_SLEEP_OPTIONS")?)?);v_v_42}));
}
Ok(U)
}
// HitscanXviHidClient_getDebounceMaxMs @ 78
fn v_HitscanXviHidClient_getDebounceMaxMs_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_TIMING_MAX_MS")?);
}
Ok(U)
}
// callback @ 85
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_52=Cell::new(U);
store(&v_report_52,arg(args,0));
Ok(B(c.eq(c.get(v_report_52.get(),S("reportId"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_NOTIFICATION_REPORT_ID")?)))
}
// callback @ 85
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_carries_46=caps[0];
let v_collection_50=Cell::new(U);
store(&v_collection_50,arg(args,0));
Ok({let left=c.method(c.get(v_collection_50.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_51,false,Some(this),&[])])?;if !c.truth(left){c.call(c.val(v_carries_46),U,&[{let left=c.get(v_collection_50.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 85
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_carries_46=caps[0];
let v_collections_48=Cell::new(U);
store(&v_collections_48,arg(args,0));
Ok(c.method(v_collections_48.get(),S("some"),&[c.func(v_callback_49,false,Some(this),&[v_carries_46])])?)
}
// HitscanXviHidClient_startNotifications @ 82
fn v_HitscanXviHidClient_startNotifications_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_45=Cell::new(U);
store(&v_listener_45,arg(args,0));
{
let v_carries_46=c.slot(U);
if c.truth(B(!c.eq(v_listener_45.get(),U))){let _={let obj=this;let key=S("notifications");c.set(obj,key,v_listener_45.get())?};}
c.assign(v_carries_46,c.func(v_callback_47,false,Some(this),&[v_carries_46]));
if c.truth(B(!c.truth(c.call(c.val(v_carries_46),U,&[c.get(c.get(this,S("device"))?,S("collections"))?])?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInput"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
return Ok(B(true));
}
Ok(U)
}
// callback @ 104
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_55=Cell::new(U);
store(&v_error_55,arg(args,0));
{

let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
return Err(v_error_55.get());
}
Ok(U)
}
// callback @ 99
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(c.get(this,S("disposed"))?){return Err(c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?);}
}
Ok(U)
}
// HitscanXviHidClient_open @ 96
fn v_HitscanXviHidClient_open_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("disposed"))?){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?])?);}
let _={let obj=this;let key=S("opening");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.call(c.func(v_callback_56,true,Some(this),&[]),U,&[])?,S("catch"),&[c.func(v_callback_54,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("opening"))?);
}
Ok(U)
}
// callback @ 113
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HitscanXviHidClient_close @ 110
fn v_HitscanXviHidClient_close_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("disposed");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _=c.wait('v_opt_58: {{let recv=c.get(this,S("opening"))?;if recv.nil(){break 'v_opt_58 U;}c.method(recv,S("catch"),&[c.func(v_callback_59,false,Some(this),&[])])?}})?;
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _=c.wait(c.get(this,S("queue"))?)?;
if c.truth(c.get(this,S("listening"))?){let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInput"))?])?;}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 125
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HitscanXviHidClient_run @ 123
fn v_HitscanXviHidClient_run_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_61=Cell::new(U);
store(&v_task_61,arg(args,0));
{
let v_operation_62=Cell::new(U);
store(&v_operation_62,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_61.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_operation_62.get(),S("catch"),&[c.func(v_callback_63,false,Some(this),&[])])?)?};
return Ok(v_operation_62.get());
}
Ok(U)
}
// HitscanXviHidClient_transact @ 128
fn v_HitscanXviHidClient_transact_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_65=Cell::new(U);
store(&v_request_65,arg(args,0));
{
let v_label_66=Cell::new(U);
let v_lastError_67=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_label_66,c.concat(&[S("0x"),c.method({let left=c.get(v_request_65.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("")]));
store(&v_lastError_67,Null);
{let v_send_69=Cell::new(U);store(&v_send_69,D(0.0));'v_loop_68: while c.truth(B(c.cmp(v_send_69.get(),c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"SENDS")?)<0.0)){c.step()?;'v_loop_68_next: {{

if c.truth(c.get(this,S("disposed"))?){return Err(c.new_(c.global("Error"),&[S("The Hitscan client is closed.")])?);}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_REPORT_ID")?,v_request_65.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_70=Cell::new(U);store(&v_error_70,caught);{

return Err({if c.truth(B(c.is_a(v_error_70.get(),c.global("Error")))){v_error_70.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_70.get()])?])?}});
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_68;},Flow::Continue=>{break 'v_loop_68_next;}}}
{let v_poll_72=Cell::new(U);store(&v_poll_72,D(0.0));'v_loop_71: while c.truth(B(c.cmp(v_poll_72.get(),c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"POLLS_PER_SEND")?)<0.0)){c.step()?;'v_loop_71_next: {{
let v_view_73=Cell::new(U);
let v_reply_74=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"hitscanXviDelay")?,U,&[c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"POLL_INTERVAL_MS")?])?)?;
store(&v_view_73,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_view_73,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_REPORT_ID")?])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_75=Cell::new(U);store(&v_error_75,caught);{

let _={store(&v_lastError_67,v_error_75.get())};
if c.truth({let left=c.get(this,S("disposed"))?;if !c.truth(left){B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))}else{left}}){return Err({if c.truth(B(c.is_a(v_error_75.get(),c.global("Error")))){v_error_75.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_75.get()])?])?}});}
return Ok(Flow::Continue);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_71;},Flow::Continue=>{break 'v_loop_71_next;}}}
store(&v_reply_74,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviReply")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_73.get(),S("buffer"))?,c.get(v_view_73.get(),S("byteOffset"))?,c.get(v_view_73.get(),S("byteLength"))?])?,v_request_65.get()])?);
if c.truth(B(!c.truth(v_reply_74.get()))){break 'v_loop_71_next;}
if c.truth(B(c.eq(c.get(v_reply_74.get(),D(0.0))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_STATUS_ASLEEP")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("displayName"),&[])?,S(" is asleep or out of range. Move it, then retry.")])])?);
}}
return Ok(v_reply_74.get());
}}let _={let old=v_poll_72.get();let new=c.add(old,D(1.0));store(&v_poll_72,new);old};}}
}}let _={let old=v_send_69.get();let new=c.add(old,D(1.0));store(&v_send_69,new);old};}}
return Err({if c.truth(B(c.is_a(v_lastError_67.get(),c.global("Error")))){v_lastError_67.get()}else{c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("displayName"),&[])?,S(" did not answer command "),v_label_66.get(),S(".")])])?}});
}
Ok(U)
}
// HitscanXviHidClient_patch @ 167
fn v_HitscanXviHidClient_patch_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_77=Cell::new(U);
store(&v_changes_77,arg(args,0));
{

if c.truth(c.get(this,S("lastStatus"))?){let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_78=c.obj(&[]);c.copy(v_obj_78,c.get(this,S("lastStatus"))?)?;
c.copy(v_obj_78,v_changes_77.get())?;v_obj_78})?};}
}
Ok(U)
}
// HitscanXviHidClient_optional @ 171
fn v_HitscanXviHidClient_optional_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_80=Cell::new(U);
store(&v_read_80,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_80.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 191
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDevicePidRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDevicePid")?])?)
}
// callback @ 201
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_104=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileNameGetRequest")?,U,&[c.val(v_id_104)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileName")?])?)
}
// callback @ 205
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviBatteryRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeBattery")?])?)
}
// callback @ 207
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSignalRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSignal")?])?)
}
// callback @ 223
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_115=Cell::new(U);
store(&v_stage_115,arg(args,0));
Ok(c.get(v_stage_115.get(),S("x"))?)
}
// callback @ 246
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_118=Cell::new(U);
let v_v_119=arg(args,0);store(&v_label_118,c.get(v_v_119,D(0.0))?);
Ok(v_label_118.get())
}
// callback @ 180
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_live_82=caps[0];


{
let v_firmware_85=Cell::new(U);
let v_wireless_86=Cell::new(U);
let v_receiverFirmware_87=Cell::new(U);
let v_pairedPid_88=Cell::new(U);
let v_model_89=Cell::new(U);
let v_name_90=Cell::new(U);
let v_profileCount_91=Cell::new(U);
let v_profileId_92=Cell::new(U);
let v_names_93=Cell::new(U);
let v_settings_94=Cell::new(U);
let v_battery_95=Cell::new(U);
let v_signal_96=Cell::new(U);
let v_stages_97=Cell::new(U);
let v_active_98=Cell::new(U);
let v_dpi_99=Cell::new(U);
let v_firmwareList_100=Cell::new(U);
if c.truth({let left=c.val(v_live_82);if c.truth(left){c.get(this,S("lastStatus"))?}else{left}}){return Ok(c.wait(c.method(this,S("readLiveStatus"),&[c.get(this,S("lastStatus"))?])?)?);}
store(&v_firmware_85,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeFirmware")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFirmwareRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.truth(v_firmware_85.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not report valid firmware.")])?);}
store(&v_wireless_86,c.method(this,S("isWireless"),&[])?);
store(&v_receiverFirmware_87,{if c.truth(v_wireless_86.get()){c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeFirmware")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFirmwareRequest")?,U,&[D(0.0)])?])?)?])?}else{Null}});
store(&v_pairedPid_88,{if c.truth(v_wireless_86.get()){c.wait(c.method(this,S("optional"),&[c.func(v_callback_101,false,Some(this),&[])])?)?}else{c.get(c.get(this,S("device"))?,S("productId"))?}});
store(&v_model_89,'v_opt_102: {c.get({let optional=c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_PRODUCTS")?,S("get"),&[{let left=v_pairedPid_88.get();if left.nil(){D(-c.num(D(1.0)))}else{left}}])?;if optional.nil(){break 'v_opt_102 U;}optional},S("model"))?});
store(&v_name_90,{if c.truth(v_model_89.get()){c.concat(&[S("Hitscan "),v_model_89.get(),S("")])}else{c.method(this,S("displayName"),&[])?}});
store(&v_profileCount_91,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileCount")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileListRequest")?,U,&[])?])?)?])?);
store(&v_profileId_92,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileId")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileGetRequest")?,U,&[])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_profileCount_91.get()));if !c.truth(left){B(!c.truth(v_profileId_92.get()))}else{left}};if !c.truth(left){B(c.cmp(v_profileId_92.get(),v_profileCount_91.get())>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Hitscan profile table is invalid.")])?);}
store(&v_names_93,c.list(&[]));
{let v_id_104=c.slot(U);c.assign(v_id_104,D(1.0));'v_loop_103: while c.truth(B(c.cmp(c.val(v_id_104),v_profileCount_91.get())<=0.0)){c.step()?;'v_loop_103_next: {{
let v_decoded_105=Cell::new(U);
store(&v_decoded_105,c.wait(c.method(this,S("optional"),&[c.func(v_callback_106,false,Some(this),&[v_id_104])])?)?);
let _=c.method(v_names_93.get(),S("push"),&[{let left='v_opt_107: {c.get({let optional=v_decoded_105.get();if optional.nil(){break 'v_opt_107 U;}optional},S("name"))?};if !c.truth(left){c.concat(&[S("Profile "),c.val(v_id_104),S("")])}else{left}}])?;
}}let _={let old=c.val(v_id_104);let new=c.add(old,D(1.0));c.assign(v_id_104,new);old};}}
store(&v_settings_94,c.wait(c.method(this,S("readSettings"),&[v_profileId_92.get()])?)?);
store(&v_battery_95,c.wait(c.method(this,S("optional"),&[c.func(v_callback_108,false,Some(this),&[])])?)?);
store(&v_signal_96,{if c.truth(v_wireless_86.get()){c.wait(c.method(this,S("optional"),&[c.func(v_callback_109,false,Some(this),&[])])?)?}else{Null}});
store(&v_stages_97,c.get(v_settings_94.get(),S("stages"))?);
store(&v_active_98,c.get(v_settings_94.get(),S("activeStage"))?);
store(&v_dpi_99,{let left='v_opt_110: {c.get({let optional=c.get(v_stages_97.get(),v_active_98.get())?;if optional.nil(){break 'v_opt_110 U;}optional},S("x"))?};if left.nil(){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?}else{left}});
store(&v_firmwareList_100,c.list(&[c.concat(&[S("Mouse "),v_firmware_85.get(),S("")])]));
if c.truth(v_receiverFirmware_87.get()){let _=c.method(v_firmwareList_100.get(),S("push"),&[c.concat(&[S("Dongle "),v_receiverFirmware_87.get(),S("")])])?;}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_111=c.obj(&[]);c.set(v_obj_111,S("brand"),S("Hitscan"))?;
c.set(v_obj_111,S("name"),v_name_90.get())?;
c.set(v_obj_111,S("batteryPercent"),{let left='v_opt_112: {c.get({let optional=v_battery_95.get();if optional.nil(){break 'v_opt_112 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_111,S("batteryState"),{if c.truth(v_battery_95.get()){{if c.truth(c.get(v_battery_95.get(),S("charging"))?){{if c.truth(B(c.cmp(c.get(v_battery_95.get(),S("percent"))?,D(100.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_111,S("dpi"),v_dpi_99.get())?;
c.copy(v_obj_111,{if c.truth(c.get(v_settings_94.get(),S("splitDpi"))?){c.obj(&[(S("dpiY"),{let left='v_opt_113: {c.get({let optional=c.get(v_stages_97.get(),v_active_98.get())?;if optional.nil(){break 'v_opt_113 U;}optional},S("y"))?};if left.nil(){v_dpi_99.get()}else{left}})])}else{c.obj(&[])}})?;
c.set(v_obj_111,S("supportsSeparateDpiAxes"),c.get(v_settings_94.get(),S("splitDpi"))?)?;
c.set(v_obj_111,S("dpiStages"),c.method(c.method(v_stages_97.get(),S("slice"),&[D(0.0),c.get(v_settings_94.get(),S("stageCount"))?])?,S("map"),&[c.func(v_callback_114,false,Some(this),&[])])?)?;
c.set(v_obj_111,S("dpiStageColors"),c.get(v_settings_94.get(),S("colors"))?)?;
c.set(v_obj_111,S("activeDpiStage"),v_active_98.get())?;
c.set(v_obj_111,S("pollingRateHz"),c.get(v_settings_94.get(),S("pollingRateHz"))?)?;
c.set(v_obj_111,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_111,S("activeProfile"),v_profileId_92.get())?;
c.set(v_obj_111,S("profileCount"),v_profileCount_91.get())?;
c.set(v_obj_111,S("profileNames"),v_names_93.get())?;
c.set(v_obj_111,S("connectionType"),{if c.truth(v_wireless_86.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_111,S("connectionDetail"),{if c.truth(v_wireless_86.get()){S("2.4 GHz receiver · Hitscan web protocol")}else{S("USB · Hitscan web protocol")}})?;
c.set(v_obj_111,S("motionSync"),c.get(v_settings_94.get(),S("motionSync"))?)?;
c.set(v_obj_111,S("hyperMode"),c.get(v_settings_94.get(),S("hyperMode"))?)?;
c.set(v_obj_111,S("hitscanCompetitiveMode"),c.get(v_settings_94.get(),S("competitiveMode"))?)?;
c.set(v_obj_111,S("angleTuning"),c.get(v_settings_94.get(),S("angle"))?)?;
c.set(v_obj_111,S("sleepTimeout"),c.get(v_settings_94.get(),S("sleep"))?)?;
c.set(v_obj_111,S("liftOffDistance"),{let left=c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"LIFT_OFF_STOPS")?,c.get(v_settings_94.get(),S("liftOff"))?)?;if left.nil(){Null}else{left}})?;
c.set(v_obj_111,S("liftOffScale"),c.method(this,S("liftOffScale"),&[c.get(v_settings_94.get(),S("liftOff"))?])?)?;
c.set(v_obj_111,S("debounceMs"),{let left='v_opt_116: {c.get({let optional=c.get(v_settings_94.get(),S("timings"))?;if optional.nil(){break 'v_opt_116 U;}optional},S("beforePress"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_111,S("hitscanClickTimings"),c.get(v_settings_94.get(),S("timings"))?)?;
c.set(v_obj_111,S("hitscanSpdt"),c.get(v_settings_94.get(),S("spdt"))?)?;
c.set(v_obj_111,S("hitscanTournamentScroll"),c.get(v_settings_94.get(),S("scrollHighPerformance"))?)?;
c.set(v_obj_111,S("signalStrength"),{if c.truth(v_signal_96.get()){{let left=c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"SIGNAL_BARS")?,c.get(v_signal_96.get(),S("level"))?)?;if left.nil(){Null}else{left}}}else{Null}})?;
c.set(v_obj_111,S("buttonMappings"),c.get(v_settings_94.get(),S("buttonMappings"))?)?;
c.set(v_obj_111,S("buttonOptions"),c.method(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_BUTTON_LABELS")?,S("map"),&[c.func(v_callback_117,false,Some(this),&[])])?)?;
c.set(v_obj_111,S("fixedButtons"),c.get(v_settings_94.get(),S("fixedButtons"))?)?;
c.set(v_obj_111,S("firmware"),v_firmwareList_100.get())?;
c.set(v_obj_111,S("ui"),{let v_obj_120=c.obj(&[]);c.set(v_obj_120,S("family"),S("hitscan-xvi"))?;
c.set(v_obj_120,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_120,S("hideRippleControl"),B(true))?;
c.set(v_obj_120,S("hideAngleSnapping"),B(true))?;
c.set(v_obj_120,S("showAdvancedSection"),B(true))?;
c.copy(v_obj_120,{if c.truth(v_wireless_86.get()){c.obj(&[(S("forceShowBattery"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_120,S("defaultDisplayName"),v_name_90.get())?;
c.set(v_obj_120,S("statusNote"),S("Hitscan's control.hitscan.com protocol; not tested on hardware yet."))?;
c.set(v_obj_120,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?),
(S("maxDpi"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MAX")?),
(S("stepDpi"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_STEP")?)]))?;v_obj_120})?;v_obj_111})?};
return Ok(c.get(this,S("lastStatus"))?);
}
Ok(U)
}
// HitscanXviHidClient_readStatus @ 179
fn v_HitscanXviHidClient_readStatus_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_live_82=c.slot(U);
let v_v_83=arg(args,0);c.assign(v_live_82,if v_v_83.undef(){B(false)}else{v_v_83});
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[v_live_82])])?);
}
Ok(U)
}
// callback @ 271
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviBatteryRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeBattery")?])?)
}
// callback @ 274
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSignalRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSignal")?])?)
}
// HitscanXviHidClient_readLiveStatus @ 270
fn v_HitscanXviHidClient_readLiveStatus_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_previous_122=Cell::new(U);
store(&v_previous_122,arg(args,0));
{
let v_battery_123=Cell::new(U);
let v_profileId_124=Cell::new(U);
let v_signal_125=Cell::new(U);
let v_next_126=Cell::new(U);
store(&v_battery_123,c.wait(c.method(this,S("optional"),&[c.func(v_callback_127,false,Some(this),&[])])?)?);
store(&v_profileId_124,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileId")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileGetRequest")?,U,&[])?])?)?])?);
store(&v_signal_125,{if c.truth(c.method(this,S("isWireless"),&[])?){c.wait(c.method(this,S("optional"),&[c.func(v_callback_128,false,Some(this),&[])])?)?}else{Null}});
store(&v_next_126,{let v_obj_129=c.obj(&[]);c.copy(v_obj_129,v_previous_122.get())?;
c.set(v_obj_129,S("batteryPercent"),{let left='v_opt_130: {c.get({let optional=v_battery_123.get();if optional.nil(){break 'v_opt_130 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_129,S("batteryState"),{if c.truth(v_battery_123.get()){{if c.truth(c.get(v_battery_123.get(),S("charging"))?){{if c.truth(B(c.cmp(c.get(v_battery_123.get(),S("percent"))?,D(100.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_129,S("signalStrength"),{if c.truth(v_signal_125.get()){{let left=c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"SIGNAL_BARS")?,c.get(v_signal_125.get(),S("level"))?)?;if left.nil(){Null}else{left}}}else{c.get(v_previous_122.get(),S("signalStrength"))?}})?;v_obj_129});
if c.truth({let left=v_profileId_124.get();if c.truth(left){B(!c.eq(v_profileId_124.get(),c.get(v_previous_122.get(),S("activeProfile"))?))}else{left}}){{

let _={store(&v_next_126,{let v_obj_131=c.obj(&[]);c.copy(v_obj_131,v_next_126.get())?;
c.set(v_obj_131,S("activeProfile"),v_profileId_124.get())?;v_obj_131})};
}}
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_next_126.get())?};
return Ok(v_next_126.get());
}
Ok(U)
}
// HitscanXviHidClient_liftOffScale @ 288
fn v_HitscanXviHidClient_liftOffScale_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_133=Cell::new(U);
store(&v_millimetres_133,arg(args,0));
{

return Ok(c.obj(&[(S("value"),v_millimetres_133.get()),
(S("min"),{let left=c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,D(0.0))?;if left.nil(){D(0.7)}else{left}}),
(S("max"),{let left=c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,D(c.num(c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,S("length"))?)-c.num(D(1.0))))?;if left.nil(){D(2.0)}else{left}}),
(S("millimetres"),v_millimetres_133.get()),
(S("minMillimetres"),{let left=c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,D(0.0))?;if left.nil(){D(0.7)}else{left}}),
(S("maxMillimetres"),{let left=c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,D(c.num(c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?,S("length"))?)-c.num(D(1.0))))?;if left.nil(){D(2.0)}else{left}}),
(S("millimetresByCode"),c.list(&{let mut v_v_134=Vec::new();v_v_134.extend(c.items(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_LIFT_OFF_MILLIMETRES")?)?);v_v_134}))]));
}
Ok(U)
}
// callback @ 313
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiColorsGetRequest")?,U,&[c.val(v_profileId_136)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDpiColors")?])?)
}
// callback @ 315
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSleepGetRequest")?,U,&[c.val(v_profileId_136)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSleep")?])?)
}
// callback @ 319
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


{
let v_reply_155=Cell::new(U);
store(&v_reply_155,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFlagGetRequest")?,U,&[c.val(v_profileId_136),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("trackingModeGet"))?])?])?)?);
return Ok(c.call(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"hitscanXviDecodeFlagPayload")?,U,&[c.val(v_profileId_136),v_reply_155.get()])?);
}
Ok(U)
}
// callback @ 323
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSpdtGetRequest")?,U,&[c.val(v_profileId_136)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSpdt")?])?)
}
// callback @ 324
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviScrollHighPerformanceGetRequest")?,U,&[c.val(v_profileId_136)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeScrollHighPerformance")?])?)
}
// callback @ 325
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviTimingsGetRequest")?,U,&[c.val(v_profileId_136)])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeTimings")?])?)
}
// callback @ 326
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_136=caps[0];


Ok(c.method(this,S("readButtonSet"),&[c.val(v_profileId_136)])?)
}
// HitscanXviHidClient_readSettings @ 299
fn v_HitscanXviHidClient_readSettings_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_136=c.slot(U);
c.assign(v_profileId_136,arg(args,0));
{
let v_stages_137=Cell::new(U);
let v_active_138=Cell::new(U);
let v_pollingRateHz_139=Cell::new(U);
let v_liftOff_140=Cell::new(U);
let v_colors_141=Cell::new(U);
let v_splitDpi_142=Cell::new(U);
let v_sleep_143=Cell::new(U);
let v_angle_144=Cell::new(U);
let v_motionSync_145=Cell::new(U);
let v_hyperMode_146=Cell::new(U);
let v_competitiveMode_147=Cell::new(U);
let v_spdt_148=Cell::new(U);
let v_scrollHighPerformance_149=Cell::new(U);
let v_timings_150=Cell::new(U);
let v_buttons_151=Cell::new(U);
store(&v_stages_137,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDpiStages")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiStagesGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
if c.truth({let left=B(!c.truth(v_stages_137.get()));if !c.truth(left){B(c.cmp(c.get(c.get(v_stages_137.get(),S("stages"))?,S("length"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned an unsupported DPI stage table.")])?);
}}
store(&v_active_138,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeActiveStage")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviActiveStageGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
if c.truth({let left=B(!c.truth(v_active_138.get()));if !c.truth(left){B(c.cmp(v_active_138.get(),c.get(c.get(v_stages_137.get(),S("stages"))?,S("length"))?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned an invalid active DPI stage.")])?);}
store(&v_pollingRateHz_139,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodePollingRate")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviPollingRateGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
store(&v_liftOff_140,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeLiftOff")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviLiftOffGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
if c.truth({let left=B(c.eq(v_pollingRateHz_139.get(),Null));if !c.truth(left){B(c.eq(v_liftOff_140.get(),Null))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned invalid core settings.")])?);}
store(&v_colors_141,c.wait(c.method(this,S("optional"),&[c.func(v_callback_152,false,Some(this),&[v_profileId_136])])?)?);
store(&v_splitDpi_142,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSplitDpi")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSplitDpiGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
store(&v_sleep_143,c.wait(c.method(this,S("optional"),&[c.func(v_callback_153,false,Some(this),&[v_profileId_136])])?)?);
store(&v_angle_144,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeAngle")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviAngleGetRequest")?,U,&[c.val(v_profileId_136)])?])?)?])?);
store(&v_motionSync_145,c.call(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"hitscanXviDecodeFlagPayload")?,U,&[c.val(v_profileId_136),c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFlagGetRequest")?,U,&[c.val(v_profileId_136),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("motionSyncGet"))?])?])?)?])?);
store(&v_hyperMode_146,c.call(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"hitscanXviDecodeFlagPayload")?,U,&[c.val(v_profileId_136),c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFlagGetRequest")?,U,&[c.val(v_profileId_136),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("hyperModeGet"))?])?])?)?])?);
store(&v_competitiveMode_147,c.wait(c.method(this,S("optional"),&[c.func(v_callback_154,true,Some(this),&[v_profileId_136])])?)?);
store(&v_spdt_148,c.wait(c.method(this,S("optional"),&[c.func(v_callback_156,false,Some(this),&[v_profileId_136])])?)?);
store(&v_scrollHighPerformance_149,c.wait(c.method(this,S("optional"),&[c.func(v_callback_157,false,Some(this),&[v_profileId_136])])?)?);
store(&v_timings_150,c.wait(c.method(this,S("optional"),&[c.func(v_callback_158,false,Some(this),&[v_profileId_136])])?)?);
store(&v_buttons_151,c.wait(c.method(this,S("optional"),&[c.func(v_callback_159,false,Some(this),&[v_profileId_136])])?)?);
if c.truth({let left={let left={let left=B(c.eq(v_splitDpi_142.get(),Null));if !c.truth(left){B(c.eq(v_angle_144.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_motionSync_145.get(),Null))}else{left}};if !c.truth(left){B(c.eq(v_hyperMode_146.get(),Null))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned invalid sensor settings.")])?);
}}
return Ok(c.obj(&[(S("stageCount"),c.get(c.get(v_stages_137.get(),S("stages"))?,S("length"))?),
(S("activeStage"),D(c.num(v_active_138.get())-c.num(D(1.0)))),
(S("stages"),c.get(v_stages_137.get(),S("stages"))?),
(S("splitDpi"),v_splitDpi_142.get()),
(S("colors"),{let left=v_colors_141.get();if left.nil(){c.list(&[])}else{left}}),
(S("pollingRateHz"),v_pollingRateHz_139.get()),
(S("liftOff"),v_liftOff_140.get()),
(S("sleep"),v_sleep_143.get()),
(S("angle"),v_angle_144.get()),
(S("motionSync"),v_motionSync_145.get()),
(S("hyperMode"),v_hyperMode_146.get()),
(S("competitiveMode"),v_competitiveMode_147.get()),
(S("spdt"),v_spdt_148.get()),
(S("scrollHighPerformance"),v_scrollHighPerformance_149.get()),
(S("timings"),v_timings_150.get()),
(S("buttonMappings"),{let left='v_opt_160: {c.get({let optional=v_buttons_151.get();if optional.nil(){break 'v_opt_160 U;}optional},S("buttonMappings"))?};if left.nil(){c.obj(&[])}else{left}}),
(S("fixedButtons"),{let left='v_opt_161: {c.get({let optional=v_buttons_151.get();if optional.nil(){break 'v_opt_161 U;}optional},S("fixedButtons"))?};if left.nil(){c.list(&[])}else{left}})]));
}
Ok(U)
}
// HitscanXviHidClient_readButtonSet @ 350
fn v_HitscanXviHidClient_readButtonSet_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_163=Cell::new(U);
store(&v_profileId_163,arg(args,0));
{
let v_mappings_164=Cell::new(U);
let v_fixed_165=Cell::new(U);
store(&v_mappings_164,c.obj(&[]));
store(&v_fixed_165,c.list(&[]));
{'v_loop_166: for elem in c.items(c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_NAMES")?,S("entries"),&[])?)?{c.step()?;let v_index_167=Cell::new(U);
let v_name_168=Cell::new(U);let v_v_169=elem;store(&v_index_167,c.get(v_v_169,D(0.0))?);store(&v_name_168,c.get(v_v_169,D(1.0))?);'v_loop_166_next: {{
let v_binding_170=Cell::new(U);
let v_action_171=Cell::new(U);
store(&v_binding_170,c.wait(c.method(this,S("readButton"),&[v_profileId_163.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_IDS")?,v_index_167.get())?])?)?);
store(&v_action_171,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeButtonAction")?,U,&[c.obj(&[(S("functionId"),c.get(v_binding_170.get(),S("functionId"))?),
(S("data"),c.get(v_binding_170.get(),S("data"))?)])])?);
let _={let obj=v_mappings_164.get();let key=v_name_168.get();c.set(obj,key,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviButtonLabel")?,U,&[v_action_171.get()])?)?};
if c.truth({let left=B(!c.eq(v_name_168.get(),S("Left")));if c.truth(left){B(c.eq(c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviButtonActionForLabel")?,U,&[c.get(v_mappings_164.get(),v_name_168.get())?])?,Null))}else{left}}){let _=c.method(v_fixed_165.get(),S("push"),&[v_name_168.get()])?;}
}}}}
return Ok(c.obj(&[(S("buttonMappings"),v_mappings_164.get()),
(S("fixedButtons"),v_fixed_165.get())]));
}
Ok(U)
}
// HitscanXviHidClient_readButton @ 362
fn v_HitscanXviHidClient_readButton_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_173=Cell::new(U);
let v_buttonId_174=Cell::new(U);
store(&v_profileId_173,arg(args,0));
store(&v_buttonId_174,arg(args,1));
{
let v_decoded_175=Cell::new(U);
store(&v_decoded_175,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeButton")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviButtonGetRequest")?,U,&[v_profileId_173.get(),v_buttonId_174.get(),D(10.0)])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_decoded_175.get()));if !c.truth(left){B(!c.eq(c.get(v_decoded_175.get(),S("profileId"))?,v_profileId_173.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_decoded_175.get(),S("buttonId"))?,v_buttonId_174.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned an invalid button reply.")])?);
}}
if c.truth(B(c.cmp(c.get(c.get(v_decoded_175.get(),S("data"))?,S("length"))?,D(10.0))>0.0)){{

let _={store(&v_decoded_175,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeButton")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviButtonGetRequest")?,U,&[v_profileId_173.get(),v_buttonId_174.get(),c.get(c.get(v_decoded_175.get(),S("data"))?,S("length"))?])?])?)?])?)};
if c.truth({let left={let left=B(!c.truth(v_decoded_175.get()));if !c.truth(left){B(!c.eq(c.get(v_decoded_175.get(),S("profileId"))?,v_profileId_173.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_decoded_175.get(),S("buttonId"))?,v_buttonId_174.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned an invalid button reply.")])?);
}}
}}
return Ok(c.obj(&[(S("functionId"),c.get(v_decoded_175.get(),S("functionId"))?),
(S("data"),c.get(v_decoded_175.get(),S("data"))?)]));
}
Ok(U)
}
// HitscanXviHidClient_writeFlag @ 375
fn v_HitscanXviHidClient_writeFlag_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_177=Cell::new(U);
let v_command_178=Cell::new(U);
let v_enabled_179=Cell::new(U);
let v_label_180=Cell::new(U);
store(&v_profileId_177,arg(args,0));
store(&v_command_178,arg(args,1));
store(&v_enabled_179,arg(args,2));
store(&v_label_180,arg(args,3));
{
let v_getCommand_181=Cell::new(U);
let v_reply_182=Cell::new(U);
let v_confirmed_183=Cell::new(U);
store(&v_getCommand_181,D((c.int(v_command_178.get())|c.int(D(128.0)))as f64));
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFlagSetRequest")?,U,&[v_profileId_177.get(),v_command_178.get(),v_enabled_179.get()])?])?)?;
store(&v_reply_182,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviFlagGetRequest")?,U,&[v_profileId_177.get(),v_getCommand_181.get()])?])?)?);
store(&v_confirmed_183,c.call(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"hitscanXviDecodeFlagPayload")?,U,&[v_profileId_177.get(),v_reply_182.get()])?);
if c.truth(B(!c.eq(v_confirmed_183.get(),v_enabled_179.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept "),v_label_180.get(),S(" "),{if c.truth(v_confirmed_183.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_183.get());
}
Ok(U)
}
// callback @ 392
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_187=caps[0];
let v_stage_191=Cell::new(U);
let v_index_192=Cell::new(U);
store(&v_stage_191,arg(args,0));
store(&v_index_192,arg(args,1));
Ok({let left=B(c.eq(c.get(v_stage_191.get(),S("x"))?,'v_opt_193: {c.get({let optional=c.get(c.get(c.val(v_confirmed_187),S("stages"))?,v_index_192.get())?;if optional.nil(){break 'v_opt_193 U;}optional},S("x"))?}));if c.truth(left){B(c.eq(c.get(v_stage_191.get(),S("y"))?,'v_opt_194: {c.get({let optional=c.get(c.get(c.val(v_confirmed_187),S("stages"))?,v_index_192.get())?;if optional.nil(){break 'v_opt_194 U;}optional},S("y"))?}))}else{left}})
}
// callback @ 396
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_197=Cell::new(U);
store(&v_stage_197,arg(args,0));
Ok(c.get(v_stage_197.get(),S("x"))?)
}
// HitscanXviHidClient_writeStages @ 384
fn v_HitscanXviHidClient_writeStages_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_185=Cell::new(U);
let v_stages_186=Cell::new(U);
store(&v_profileId_185,arg(args,0));
store(&v_stages_186,arg(args,1));
{
let v_confirmed_187=c.slot(U);
let v_expected_188=Cell::new(U);
let v_equal_189=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiStagesSetRequest")?,U,&[v_profileId_185.get(),v_stages_186.get()])?])?)?;
c.assign(v_confirmed_187,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDpiStages")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiStagesGetRequest")?,U,&[v_profileId_185.get()])?])?)?])?);
if c.truth(B(!c.truth(c.val(v_confirmed_187)))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not return its DPI table.")])?);}
if c.truth(B(!c.eq(c.get(c.get(c.val(v_confirmed_187),S("stages"))?,S("length"))?,c.get(v_stages_186.get(),S("length"))?))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different DPI stage count.")])?);}
store(&v_expected_188,c.method(v_stages_186.get(),S("slice"),&[D(0.0),c.get(c.get(c.val(v_confirmed_187),S("stages"))?,S("length"))?])?);
store(&v_equal_189,c.method(v_expected_188.get(),S("every"),&[c.func(v_callback_190,false,Some(this),&[v_confirmed_187])])?);
if c.truth(B(!c.truth(v_equal_189.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not retain the requested DPI stages.")])?);}
let _=c.method(this,S("patch"),&[{let v_obj_195=c.obj(&[]);c.set(v_obj_195,S("dpiStages"),c.method(c.get(c.val(v_confirmed_187),S("stages"))?,S("map"),&[c.func(v_callback_196,false,Some(this),&[])])?)?;
c.copy(v_obj_195,{if c.truth(B(c.eq('v_opt_198: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_198 U;}optional},S("activeDpiStage"))?},U))){c.obj(&[])}else{c.obj(&[(S("dpi"),{let left='v_opt_199: {c.get({let optional=c.get(c.get(c.val(v_confirmed_187),S("stages"))?,c.get(c.get(this,S("lastStatus"))?,S("activeDpiStage"))?)?;if optional.nil(){break 'v_opt_199 U;}optional},S("x"))?};if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("dpi"))?}else{left}})])}})?;v_obj_195}])?;
return Ok(c.get(c.val(v_confirmed_187),S("stages"))?);
}
Ok(U)
}
// callback @ 409
fn v_callback_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_204=caps[0];
let v_dpi_201=caps[1];
let v_entry_207=Cell::new(U);
let v_index_208=Cell::new(U);
store(&v_entry_207,arg(args,0));
store(&v_index_208,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_208.get(),c.get(c.val(v_settings_204),S("activeStage"))?))){c.obj(&[(S("x"),c.val(v_dpi_201)),
(S("y"),{if c.truth(c.get(c.val(v_settings_204),S("splitDpi"))?){c.get(v_entry_207.get(),S("y"))?}else{c.val(v_dpi_201)}})])}else{v_entry_207.get()}})
}
// callback @ 404
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_201=caps[0];


{
let v_profileId_203=Cell::new(U);
let v_settings_204=c.slot(U);
let v_stages_205=Cell::new(U);
store(&v_profileId_203,c.wait(c.method(this,S("currentProfile"),&[])?)?);
c.assign(v_settings_204,c.wait(c.method(this,S("readSettings"),&[v_profileId_203.get()])?)?);
if c.truth(B(!c.truth(c.get(c.get(c.val(v_settings_204),S("stages"))?,c.get(c.val(v_settings_204),S("activeStage"))?)?))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse reported no active DPI stage.")])?);}
store(&v_stages_205,c.method(c.get(c.val(v_settings_204),S("stages"))?,S("map"),&[c.func(v_callback_206,false,Some(this),&[v_settings_204,v_dpi_201])])?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profileId_203.get(),v_stages_205.get()])?)?;
let _=c.method(this,S("patch"),&[{let v_obj_209=c.obj(&[]);c.set(v_obj_209,S("dpi"),c.val(v_dpi_201))?;
c.copy(v_obj_209,{if c.truth(c.get(c.val(v_settings_204),S("splitDpi"))?){c.obj(&[(S("dpiY"),c.val(v_dpi_201))])}else{c.obj(&[])}})?;v_obj_209}])?;
return Ok(c.val(v_dpi_201));
}
Ok(U)
}
// HitscanXviHidClient_setDpi @ 403
fn v_HitscanXviHidClient_setDpi_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_201=c.slot(U);
c.assign(v_dpi_201,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_202,true,Some(this),&[v_dpi_201])])?);
}
Ok(U)
}
// callback @ 426
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_211=caps[0];
let v_updated_217=caps[1];
let v_value_220=Cell::new(U);
let v_index_221=Cell::new(U);
store(&v_value_220,arg(args,0));
store(&v_index_221,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_221.get(),c.val(v_stage_211)))){c.val(v_updated_217)}else{v_value_220.get()}})
}
// callback @ 418
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_211=caps[0];
let v_dpi_212=caps[1];


{
let v_profileId_214=Cell::new(U);
let v_settings_215=Cell::new(U);
let v_entry_216=Cell::new(U);
let v_updated_217=c.slot(U);
let v_stages_218=Cell::new(U);
store(&v_profileId_214,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_settings_215,c.wait(c.method(this,S("readSettings"),&[v_profileId_214.get()])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_211)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_211),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_211),c.get(c.get(v_settings_215.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_211),D(1.0)),S(".")])])?);
}}
store(&v_entry_216,c.get(c.get(v_settings_215.get(),S("stages"))?,c.val(v_stage_211))?);
c.assign(v_updated_217,c.obj(&[(S("x"),c.val(v_dpi_212)),
(S("y"),{if c.truth(c.get(v_settings_215.get(),S("splitDpi"))?){c.get(v_entry_216.get(),S("y"))?}else{c.val(v_dpi_212)}})]));
store(&v_stages_218,c.method(c.get(v_settings_215.get(),S("stages"))?,S("map"),&[c.func(v_callback_219,false,Some(this),&[v_stage_211,v_updated_217])])?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profileId_214.get(),v_stages_218.get()])?)?;
return Ok(c.val(v_dpi_212));
}
Ok(U)
}
// HitscanXviHidClient_setDpiStageValue @ 417
fn v_HitscanXviHidClient_setDpiStageValue_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_211=c.slot(U);
let v_dpi_212=c.slot(U);
c.assign(v_stage_211,arg(args,0));
c.assign(v_dpi_212,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_213,true,Some(this),&[v_stage_211,v_dpi_212])])?);
}
Ok(U)
}
// callback @ 441
fn v_callback_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_226=caps[0];
let v___229=Cell::new(U);
let v_index_230=Cell::new(U);
store(&v___229,arg(args,0));
store(&v_index_230,arg(args,1));
Ok({let left=c.get(c.get(c.val(v_settings_226),S("stages"))?,v_index_230.get())?;if left.nil(){c.obj(&[(S("x"),{let left=c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,v_index_230.get())?;if left.nil(){c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,D(c.num(c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,S("length"))?)-c.num(D(1.0))))?}else{left}}),
(S("y"),{let left=c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,v_index_230.get())?;if left.nil(){c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,D(c.num(c.get(c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"DEFAULT_STAGES")?,S("length"))?)-c.num(D(1.0))))?}else{left}})])}else{left}})
}
// callback @ 432
fn v_callback_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_223=caps[0];


{
let v_profileId_225=Cell::new(U);
let v_settings_226=c.slot(U);
let v_stages_227=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_223)])?));if !c.truth(left){B(c.cmp(c.val(v_count_223),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_223),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse supports between 1 and "),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);
}}
store(&v_profileId_225,c.wait(c.method(this,S("currentProfile"),&[])?)?);
c.assign(v_settings_226,c.wait(c.method(this,S("readSettings"),&[v_profileId_225.get()])?)?);
if c.truth(B(c.cmp(c.get(c.val(v_settings_226),S("activeStage"))?,c.val(v_count_223))>=0.0)){{

let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviActiveStageSetRequest")?,U,&[v_profileId_225.get(),c.val(v_count_223)])?])?)?;
}}
store(&v_stages_227,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_count_223))]),c.func(v_callback_228,false,Some(this),&[v_settings_226])])?);
let _=c.wait(c.method(this,S("writeStages"),&[v_profileId_225.get(),v_stages_227.get()])?)?;
return Ok(c.val(v_count_223));
}
Ok(U)
}
// HitscanXviHidClient_setDpiStageCount @ 431
fn v_HitscanXviHidClient_setDpiStageCount_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_223=c.slot(U);
c.assign(v_count_223,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_224,true,Some(this),&[v_count_223])])?);
}
Ok(U)
}
// callback @ 447
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_232=caps[0];


{
let v_profileId_234=Cell::new(U);
let v_settings_235=Cell::new(U);
let v_confirmed_236=Cell::new(U);
store(&v_profileId_234,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_settings_235,c.wait(c.method(this,S("readSettings"),&[v_profileId_234.get()])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_232)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_232),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_232),c.get(c.get(v_settings_235.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_232),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviActiveStageSetRequest")?,U,&[v_profileId_234.get(),c.add(c.val(v_stage_232),D(1.0))])?])?)?;
store(&v_confirmed_236,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeActiveStage")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviActiveStageGetRequest")?,U,&[v_profileId_234.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_236.get(),c.add(c.val(v_stage_232),D(1.0))))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different DPI stage.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeDpiStage"),c.val(v_stage_232)),
(S("dpi"),{let left={let left='v_opt_237: {c.get({let optional=c.get(c.get(v_settings_235.get(),S("stages"))?,c.val(v_stage_232))?;if optional.nil(){break 'v_opt_237 U;}optional},S("x"))?};if left.nil(){'v_opt_238: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_238 U;}optional},S("dpi"))?}}else{left}};if left.nil(){c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_DPI_MIN")?}else{left}})])])?;
return Ok(c.val(v_stage_232));
}
Ok(U)
}
// HitscanXviHidClient_setActiveDpiStage @ 446
fn v_HitscanXviHidClient_setActiveDpiStage_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_232=c.slot(U);
c.assign(v_stage_232,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_233,true,Some(this),&[v_stage_232])])?);
}
Ok(U)
}
// callback @ 475
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_250=caps[0];
let v_at_252=Cell::new(U);
store(&v_at_252,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_value_250),S("slice"),&[v_at_252.get(),c.add(v_at_252.get(),D(2.0))])?,D(16.0)])?)
}
// callback @ 475
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_250=c.slot(U);
c.assign(v_value_250,arg(args,0));
Ok(c.method(c.list(&[D(1.0),D(3.0),D(5.0)]),S("map"),&[c.func(v_callback_251,false,Some(this),&[v_value_250])])?)
}
// callback @ 462
fn v_callback_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_241=caps[0];
let v_stage_240=caps[1];


{
let v_match_243=Cell::new(U);
let v_profileId_244=Cell::new(U);
let v_current_245=Cell::new(U);
let v_hex_246=Cell::new(U);
let v_rgb_247=Cell::new(U);
let v_confirmed_248=Cell::new(U);
store(&v_match_243,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(c.val(v_color_241),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_243.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_color_241),S(" is not a #rrggbb colour.")])])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_240)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_240),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_240),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_240),D(1.0)),S(".")])])?);
}}
store(&v_profileId_244,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_current_245,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDpiColors")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiColorsGetRequest")?,U,&[v_profileId_244.get()])?])?)?])?);
if c.truth(B(!c.truth(v_current_245.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not return its stage colours.")])?);}
store(&v_hex_246,c.method(c.get(v_match_243.get(),D(1.0))?,S("toLowerCase"),&[])?);
let _={let obj=v_current_245.get();let key=c.val(v_stage_240);c.set(obj,key,c.concat(&[S("#"),v_hex_246.get(),S("")]))?};
store(&v_rgb_247,c.method(v_current_245.get(),S("flatMap"),&[c.func(v_callback_249,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiColorsSetRequest")?,U,&[v_profileId_244.get(),v_rgb_247.get()])?])?)?;
store(&v_confirmed_248,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeDpiColors")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDpiColorsGetRequest")?,U,&[v_profileId_244.get()])?])?)?])?);
if c.truth(B(!c.eq('v_opt_253: {c.get({let optional=v_confirmed_248.get();if optional.nil(){break 'v_opt_253 U;}optional},c.val(v_stage_240))?},c.concat(&[S("#"),v_hex_246.get(),S("")])))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not retain the stage colour.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("dpiStageColors"),v_confirmed_248.get())])])?;
return Ok(c.concat(&[S("#"),v_hex_246.get(),S("")]));
}
Ok(U)
}
// HitscanXviHidClient_setDpiStageColor @ 461
fn v_HitscanXviHidClient_setDpiStageColor_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_240=c.slot(U);
let v_color_241=c.slot(U);
c.assign(v_stage_240,arg(args,0));
c.assign(v_color_241,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_242,true,Some(this),&[v_color_241,v_stage_240])])?);
}
Ok(U)
}
// callback @ 485
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_255=caps[0];


{
let v_profileId_257=Cell::new(U);
let v_confirmed_258=Cell::new(U);
store(&v_profileId_257,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSplitDpiSetRequest")?,U,&[v_profileId_257.get(),c.val(v_enabled_255)])?])?)?;
store(&v_confirmed_258,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSplitDpi")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSplitDpiGetRequest")?,U,&[v_profileId_257.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_258.get(),c.val(v_enabled_255)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept separate X/Y "),{if c.truth(v_confirmed_258.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("supportsSeparateDpiAxes"),v_confirmed_258.get())])])?;
return Ok(v_confirmed_258.get());
}
Ok(U)
}
// HitscanXviHidClient_setSeparateDpiAxes @ 484
fn v_HitscanXviHidClient_setSeparateDpiAxes_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_255=c.slot(U);
c.assign(v_enabled_255,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_256,true,Some(this),&[v_enabled_255])])?);
}
Ok(U)
}
// callback @ 496
fn v_callback_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_260=caps[0];


{
let v_profileId_262=Cell::new(U);
let v_confirmed_263=Cell::new(U);
store(&v_profileId_262,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviPollingRateSetRequest")?,U,&[v_profileId_262.get(),c.val(v_hz_260)])?])?)?;
store(&v_confirmed_263,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodePollingRate")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviPollingRateGetRequest")?,U,&[v_profileId_262.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_263.get(),c.val(v_hz_260)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept "),{let left=v_confirmed_263.get();if left.nil(){S("an unknown")}else{left}},S(" Hz instead of "),c.val(v_hz_260),S(" Hz.")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("pollingRateHz"),v_confirmed_263.get())])])?;
return Ok(v_confirmed_263.get());
}
Ok(U)
}
// HitscanXviHidClient_setPollingRate @ 495
fn v_HitscanXviHidClient_setPollingRate_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_260=c.slot(U);
c.assign(v_hz_260,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_261,true,Some(this),&[v_hz_260])])?);
}
Ok(U)
}
// callback @ 507
fn v_callback_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_265=caps[0];
let v_stop_269=Cell::new(U);
let v_v_270=arg(args,0);store(&v_stop_269,c.get(v_v_270,D(1.0))?);
Ok(B(c.eq(v_stop_269.get(),c.val(v_value_265))))
}
// callback @ 510
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_millimetres_266=caps[0];
let v_value_265=caps[1];


{
let v_profileId_272=Cell::new(U);
let v_confirmed_273=Cell::new(U);
store(&v_profileId_272,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviLiftOffSetRequest")?,U,&[v_profileId_272.get(),c.call(c.global("Number"),U,&[c.val(v_millimetres_266)])?])?])?)?;
store(&v_confirmed_273,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeLiftOff")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviLiftOffGetRequest")?,U,&[v_profileId_272.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_273.get(),c.call(c.global("Number"),U,&[c.val(v_millimetres_266)])?))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different lift-off distance.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("liftOffDistance"),c.val(v_value_265)),
(S("liftOffScale"),c.method(this,S("liftOffScale"),&[v_confirmed_273.get()])?)])])?;
return Ok(c.val(v_value_265));
}
Ok(U)
}
// HitscanXviHidClient_setLiftOffDistance @ 506
fn v_HitscanXviHidClient_setLiftOffDistance_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_265=c.slot(U);
c.assign(v_value_265,arg(args,0));
{
let v_millimetres_266=c.slot(U);
c.assign(v_millimetres_266,'v_opt_267: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"LIFT_OFF_STOPS")?])?,S("find"),&[c.func(v_callback_268,false,Some(this),&[v_value_265])])?;if optional.nil(){break 'v_opt_267 U;}optional},D(0.0))?});
if c.truth(B(c.eq(c.val(v_millimetres_266),U))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_265),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?])?);}
return Ok(c.method(this,S("run"),&[c.func(v_callback_271,true,Some(this),&[v_millimetres_266,v_value_265])])?);
}
Ok(U)
}
// callback @ 524
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_275=caps[0];


{
let v_profileId_277=Cell::new(U);
let v_confirmed_278=Cell::new(U);
store(&v_profileId_277,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSleepSetRequest")?,U,&[v_profileId_277.get(),c.val(v_seconds_275)])?])?)?;
store(&v_confirmed_278,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSleep")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSleepGetRequest")?,U,&[v_profileId_277.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_278.get(),c.val(v_seconds_275)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept "),{let left=v_confirmed_278.get();if left.nil(){S("no")}else{left}},S(" auto-sleep instead of "),{let left=c.val(v_seconds_275);if left.nil(){S("no")}else{left}},S(" s.")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("sleepTimeout"),v_confirmed_278.get())])])?;
return Ok(v_confirmed_278.get());
}
Ok(U)
}
// HitscanXviHidClient_setSleepTimeout @ 520
fn v_HitscanXviHidClient_setSleepTimeout_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_275=c.slot(U);
c.assign(v_seconds_275,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.val(v_seconds_275),Null));if c.truth(left){B(!c.truth(c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_SLEEP_OPTIONS")?,S("includes"),&[c.val(v_seconds_275)])?))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Hitscan auto-sleep offers "),c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_SLEEP_OPTIONS")?,S("join"),&[S(", ")])?,S(" seconds.")])])?])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_276,true,Some(this),&[v_seconds_275])])?);
}
Ok(U)
}
// callback @ 535
fn v_callback_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_280=caps[0];


{
let v_profileId_282=Cell::new(U);
let v_confirmed_283=Cell::new(U);
store(&v_profileId_282,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviAngleSetRequest")?,U,&[v_profileId_282.get(),c.val(v_degrees_280)])?])?)?;
store(&v_confirmed_283,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeAngle")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviAngleGetRequest")?,U,&[v_profileId_282.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_283.get(),c.val(v_degrees_280)))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different sensor angle.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("angleTuning"),v_confirmed_283.get())])])?;
return Ok(v_confirmed_283.get());
}
Ok(U)
}
// HitscanXviHidClient_setAngleTuning @ 534
fn v_HitscanXviHidClient_setAngleTuning_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_280=c.slot(U);
c.assign(v_degrees_280,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_281,true,Some(this),&[v_degrees_280])])?);
}
Ok(U)
}
// callback @ 546
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_285=caps[0];


{
let v_profileId_287=Cell::new(U);
let v_confirmed_288=Cell::new(U);
store(&v_profileId_287,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_confirmed_288,c.wait(c.method(this,S("writeFlag"),&[v_profileId_287.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("motionSyncSet"))?,c.val(v_enabled_285),S("Motion Sync")])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("motionSync"),v_confirmed_288.get())])])?;
return Ok(v_confirmed_288.get());
}
Ok(U)
}
// HitscanXviHidClient_setMotionSync @ 545
fn v_HitscanXviHidClient_setMotionSync_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_285=c.slot(U);
c.assign(v_enabled_285,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_286,true,Some(this),&[v_enabled_285])])?);
}
Ok(U)
}
// callback @ 554
fn v_callback_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_290=caps[0];


{
let v_profileId_292=Cell::new(U);
let v_confirmed_293=Cell::new(U);
store(&v_profileId_292,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_confirmed_293,c.wait(c.method(this,S("writeFlag"),&[v_profileId_292.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("hyperModeSet"))?,c.val(v_enabled_290),S("Performance mode")])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("hyperMode"),v_confirmed_293.get())])])?;
return Ok(v_confirmed_293.get());
}
Ok(U)
}
// HitscanXviHidClient_setHyperMode @ 553
fn v_HitscanXviHidClient_setHyperMode_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_290=c.slot(U);
c.assign(v_enabled_290,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_291,true,Some(this),&[v_enabled_290])])?);
}
Ok(U)
}
// callback @ 562
fn v_callback_296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_295=caps[0];


{
let v_profileId_297=Cell::new(U);
let v_confirmed_298=Cell::new(U);
store(&v_profileId_297,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_confirmed_298,c.wait(c.method(this,S("writeFlag"),&[v_profileId_297.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_COMMAND")?,S("trackingModeSet"))?,c.val(v_enabled_295),S("Competitive mode")])?)?);
let _=c.method(this,S("patch"),&[c.obj(&[(S("hitscanCompetitiveMode"),v_confirmed_298.get())])])?;
return Ok(v_confirmed_298.get());
}
Ok(U)
}
// HitscanXviHidClient_setTrackingMode @ 561
fn v_HitscanXviHidClient_setTrackingMode_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_295=c.slot(U);
c.assign(v_enabled_295,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_296,true,Some(this),&[v_enabled_295])])?);
}
Ok(U)
}
// callback @ 570
fn v_callback_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_300=caps[0];
let v_timeoutMs_301=caps[1];


{
let v_profileId_304=Cell::new(U);
let v_confirmed_305=Cell::new(U);
store(&v_profileId_304,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviScrollHighPerformanceSetRequest")?,U,&[v_profileId_304.get(),c.val(v_enabled_300),c.val(v_timeoutMs_301)])?])?)?;
store(&v_confirmed_305,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeScrollHighPerformance")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviScrollHighPerformanceGetRequest")?,U,&[v_profileId_304.get()])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_305.get(),c.val(v_enabled_300)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept tournament scroll "),{if c.truth(v_confirmed_305.get()){S("on")}else{S("off")}},S(".")])])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("hitscanTournamentScroll"),v_confirmed_305.get())])])?;
return Ok(v_confirmed_305.get());
}
Ok(U)
}
// HitscanXviHidClient_setScrollHighPerformance @ 569
fn v_HitscanXviHidClient_setScrollHighPerformance_299(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_300=c.slot(U);
let v_timeoutMs_301=c.slot(U);
c.assign(v_enabled_300,arg(args,0));
let v_v_302=arg(args,1);c.assign(v_timeoutMs_301,if v_v_302.undef(){D(300.0)}else{v_v_302});
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_303,true,Some(this),&[v_enabled_300,v_timeoutMs_301])])?);
}
Ok(U)
}
// callback @ 581
fn v_callback_309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_left_307=caps[0];
let v_right_308=caps[1];


{
let v_profileId_310=Cell::new(U);
let v_confirmed_311=Cell::new(U);
store(&v_profileId_310,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSpdtSetRequest")?,U,&[v_profileId_310.get(),c.val(v_left_307),c.val(v_right_308)])?])?)?;
store(&v_confirmed_311,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeSpdt")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviSpdtGetRequest")?,U,&[v_profileId_310.get()])?])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_311.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_311.get(),S("left"))?,c.val(v_left_307)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_311.get(),S("right"))?,c.val(v_right_308)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept different SPDT flags.")])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("hitscanSpdt"),v_confirmed_311.get())])])?;
return Ok(v_confirmed_311.get());
}
Ok(U)
}
// HitscanXviHidClient_setSpdt @ 580
fn v_HitscanXviHidClient_setSpdt_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_307=c.slot(U);
let v_right_308=c.slot(U);
c.assign(v_left_307,arg(args,0));
c.assign(v_right_308,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_309,true,Some(this),&[v_left_307,v_right_308])])?);
}
Ok(U)
}
// callback @ 597
fn v_callback_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timings_313=caps[0];
let v_confirmed_316=caps[1];
let v_key_318=Cell::new(U);
store(&v_key_318,arg(args,0));
Ok(B(!c.eq(c.get(c.val(v_timings_313),v_key_318.get())?,c.get(c.val(v_confirmed_316),v_key_318.get())?)))
}
// callback @ 593
fn v_callback_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timings_313=caps[0];


{
let v_profileId_315=Cell::new(U);
let v_confirmed_316=c.slot(U);
store(&v_profileId_315,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviTimingsSetRequest")?,U,&[v_profileId_315.get(),c.val(v_timings_313)])?])?)?;
c.assign(v_confirmed_316,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeTimings")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviTimingsGetRequest")?,U,&[v_profileId_315.get()])?])?)?])?);
if c.truth({let left=B(!c.truth(c.val(v_confirmed_316)));if !c.truth(left){c.method(c.method(c.global("Object"),S("keys"),&[c.val(v_timings_313)])?,S("some"),&[c.func(v_callback_317,false,Some(this),&[v_timings_313,v_confirmed_316])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept different click timings.")])?);
}}
let _=c.method(this,S("patch"),&[c.obj(&[(S("debounceMs"),c.get(c.val(v_confirmed_316),S("beforePress"))?),
(S("hitscanClickTimings"),c.val(v_confirmed_316))])])?;
return Ok(c.val(v_confirmed_316));
}
Ok(U)
}
// HitscanXviHidClient_setClickTimings @ 592
fn v_HitscanXviHidClient_setClickTimings_312(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timings_313=c.slot(U);
c.assign(v_timings_313,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_314,true,Some(this),&[v_timings_313])])?);
}
Ok(U)
}
// callback @ 608
fn v_callback_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_326=Cell::new(U);
let v_v_327=arg(args,0);store(&v_label_326,c.get(v_v_327,D(0.0))?);
Ok(v_label_326.get())
}
// callback @ 605
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profileId_321=Cell::new(U);
let v_buttonMappings_322=Cell::new(U);
let v_fixedButtons_323=Cell::new(U);
store(&v_profileId_321,c.wait(c.method(this,S("currentProfile"),&[])?)?);
let v_v_324=c.wait(c.method(this,S("readButtonSet"),&[v_profileId_321.get()])?)?;store(&v_buttonMappings_322,c.get(v_v_324,S("buttonMappings"))?);store(&v_fixedButtons_323,c.get(v_v_324,S("fixedButtons"))?);
return Ok(c.obj(&[(S("mappings"),v_buttonMappings_322.get()),
(S("options"),c.method(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"HITSCAN_XVI_BUTTON_LABELS")?,S("map"),&[c.func(v_callback_325,false,Some(this),&[])])?),
(S("fixed"),v_fixedButtons_323.get())]));
}
Ok(U)
}
// HitscanXviHidClient_readButtonBindings @ 604
fn v_HitscanXviHidClient_readButtonBindings_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_320,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 633
fn v_callback_341(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_339=caps[0];
let v_byte_342=Cell::new(U);
let v_at_343=Cell::new(U);
store(&v_byte_342,arg(args,0));
store(&v_at_343,arg(args,1));
Ok(B(!c.eq(v_byte_342.get(),c.get(c.get(c.val(v_encoded_339),S("data"))?,v_at_343.get())?)))
}
// callback @ 612
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_329=caps[0];
let v_label_330=caps[1];


{
let v_index_332=Cell::new(U);
let v_action_333=Cell::new(U);
let v_profileId_334=Cell::new(U);
let v_current_335=Cell::new(U);
let v_currentAction_336=Cell::new(U);
let v_binding_337=Cell::new(U);
let v_confirmed_338=Cell::new(U);
let v_encoded_339=c.slot(U);
let v_mappings_340=Cell::new(U);
store(&v_index_332,c.method(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_329)])?);
if c.truth(B(c.cmp(v_index_332.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no "),c.val(v_button_329),S(" button.")])])?);}
if c.truth(B(c.eq(v_index_332.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The left button cannot be remapped.")])?);}
store(&v_action_333,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviButtonActionForLabel")?,U,&[c.val(v_label_330)])?);
if c.truth(B(!c.truth(v_action_333.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_label_330),S(" is not an action this mouse accepts.")])])?);}
store(&v_profileId_334,c.wait(c.method(this,S("currentProfile"),&[])?)?);
store(&v_current_335,c.wait(c.method(this,S("readButton"),&[v_profileId_334.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_IDS")?,v_index_332.get())?])?)?);
store(&v_currentAction_336,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeButtonAction")?,U,&[v_current_335.get()])?);
if c.truth(c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviIsLeftClick")?,U,&[v_currentAction_336.get()])?){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
store(&v_binding_337,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeButtonAction")?,U,&[v_action_333.get()])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviButtonSetRequest")?,U,&[v_profileId_334.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_IDS")?,v_index_332.get())?,c.get(v_binding_337.get(),S("functionId"))?,c.get(v_binding_337.get(),S("data"))?])?])?)?;
store(&v_confirmed_338,c.wait(c.method(this,S("readButton"),&[v_profileId_334.get(),c.get(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_BUTTON_IDS")?,v_index_332.get())?])?)?);
c.assign(v_encoded_339,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeButtonAction")?,U,&[v_action_333.get()])?);
if c.truth({let left={let left=B(!c.eq(c.get(v_confirmed_338.get(),S("functionId"))?,c.get(c.val(v_encoded_339),S("functionId"))?));if !c.truth(left){B(!c.eq(c.get(c.get(v_confirmed_338.get(),S("data"))?,S("length"))?,c.get(c.get(c.val(v_encoded_339),S("data"))?,S("length"))?))}else{left}};if !c.truth(left){c.method(c.get(v_confirmed_338.get(),S("data"))?,S("some"),&[c.func(v_callback_341,false,Some(this),&[v_encoded_339])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Hitscan mouse kept a different "),c.val(v_button_329),S(" action.")])])?);
}}
store(&v_mappings_340,'v_opt_344: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_344 U;}optional},S("buttonMappings"))?});
if c.truth(v_mappings_340.get()){let _=c.method(this,S("patch"),&[c.obj(&[(S("buttonMappings"),{let v_obj_345=c.obj(&[]);c.copy(v_obj_345,v_mappings_340.get())?;
c.set(v_obj_345,c.val(v_button_329),c.val(v_label_330))?;v_obj_345})])])?;}
}
Ok(U)
}
// HitscanXviHidClient_setButtonMapping @ 611
fn v_HitscanXviHidClient_setButtonMapping_328(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_329=c.slot(U);
let v_label_330=c.slot(U);
c.assign(v_button_329,arg(args,0));
c.assign(v_label_330,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_331,true,Some(this),&[v_button_329,v_label_330])])?);
}
Ok(U)
}
// callback @ 642
fn v_callback_348(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_347=caps[0];


{
let v_count_349=Cell::new(U);
let v_confirmed_350=Cell::new(U);
store(&v_count_349,{let left='v_opt_351: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_351 U;}optional},S("profileCount"))?};if left.nil(){c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileCount")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileListRequest")?,U,&[])?])?)?])?}else{left}});
if c.truth({let left={let left={let left=B(!c.truth(v_count_349.get()));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profileId_347)])?))}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profileId_347),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profileId_347),v_count_349.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no profile "),c.val(v_profileId_347),S(".")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileSetRequest")?,U,&[c.val(v_profileId_347)])?])?)?;
store(&v_confirmed_350,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileId")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileGetRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_350.get(),c.val(v_profileId_347)))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different profile selected.")])?);}
let _=c.method(this,S("patch"),&[c.obj(&[(S("activeProfile"),c.val(v_profileId_347))])])?;
return Ok(v_confirmed_350.get());
}
Ok(U)
}
// HitscanXviHidClient_setActiveProfile @ 641
fn v_HitscanXviHidClient_setActiveProfile_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_347=c.slot(U);
c.assign(v_profileId_347,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_348,true,Some(this),&[v_profileId_347])])?);
}
Ok(U)
}
// callback @ 656
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_354=caps[0];
let v_profileId_353=caps[1];


{
let v_bytes_356=Cell::new(U);
let v_decoded_357=Cell::new(U);
let v_names_358=Cell::new(U);
store(&v_bytes_356,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeGbkName")?,U,&[c.val(v_name_354)])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileNameSetRequest")?,U,&[c.val(v_profileId_353),v_bytes_356.get()])?])?)?;
store(&v_decoded_357,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileName")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileNameGetRequest")?,U,&[c.val(v_profileId_353)])?])?)?])?);
if c.truth(B(!c.eq('v_opt_359: {c.get({let optional=v_decoded_357.get();if optional.nil(){break 'v_opt_359 U;}optional},S("name"))?},c.val(v_name_354)))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse kept a different profile name.")])?);}
store(&v_names_358,'v_opt_360: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_360 U;}optional},S("profileNames"))?});
if c.truth({let left=v_names_358.get();if c.truth(left){B(c.cmp(c.val(v_profileId_353),c.get(v_names_358.get(),S("length"))?)<=0.0)}else{left}}){{
let v_updated_361=Cell::new(U);
store(&v_updated_361,c.list(&{let mut v_v_362=Vec::new();v_v_362.extend(c.items(v_names_358.get())?);v_v_362}));
let _={let obj=v_updated_361.get();let key=D(c.num(c.val(v_profileId_353))-c.num(D(1.0)));c.set(obj,key,c.val(v_name_354))?};
let _=c.method(this,S("patch"),&[c.obj(&[(S("profileNames"),v_updated_361.get())])])?;
}}
return Ok(c.get(v_decoded_357.get(),S("name"))?);
}
Ok(U)
}
// HitscanXviHidClient_renameProfile @ 655
fn v_HitscanXviHidClient_renameProfile_352(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_353=c.slot(U);
let v_name_354=c.slot(U);
c.assign(v_profileId_353,arg(args,0));
c.assign(v_name_354,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_355,true,Some(this),&[v_name_354,v_profileId_353])])?);
}
Ok(U)
}
// callback @ 673
fn v_callback_365(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profileId_364=caps[0];


{
let v_id_366=Cell::new(U);
store(&v_id_366,{let left=c.val(v_profileId_364);if left.nil(){c.wait(c.method(this,S("currentProfile"),&[])?)?}else{left}});
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviResetProfileRequest")?,U,&[v_id_366.get()])?])?)?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
}
Ok(U)
}
// HitscanXviHidClient_resetProfile @ 672
fn v_HitscanXviHidClient_resetProfile_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profileId_364=c.slot(U);
c.assign(v_profileId_364,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_365,true,Some(this),&[v_profileId_364])])?);
}
Ok(U)
}
// callback @ 680
fn v_callback_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviBatteryRequest")?,U,&[])?])?,S("then"),&[c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeBattery")?])?)
}
// HitscanXviHidClient_readBattery @ 679
fn v_HitscanXviHidClient_readBattery_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("optional"),&[c.func(v_callback_368,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 684
fn v_callback_370(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_ids_371=Cell::new(U);
let v_macros_372=Cell::new(U);
store(&v_ids_371,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroIds")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroListRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.truth(v_ids_371.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned a malformed macro list.")])?);}
store(&v_macros_372,c.list(&[]));
{'v_loop_373: for elem in c.items(v_ids_371.get())?{c.step()?;let v_id_374=Cell::new(U);store(&v_id_374,elem);'v_loop_373_next: {{
let v_macro_375=Cell::new(U);
store(&v_macro_375,c.wait(c.method(this,S("readMacroNow"),&[v_id_374.get()])?)?);
if c.truth(B(!c.truth(v_macro_375.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Hitscan macro "),v_id_374.get(),S(" is listed but unreadable.")])])?);}
let _=c.method(v_macros_372.get(),S("push"),&[v_macro_375.get()])?;
}}}}
return Ok(v_macros_372.get());
}
Ok(U)
}
// HitscanXviHidClient_readMacros @ 683
fn v_HitscanXviHidClient_readMacros_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_370,true,Some(this),&[])])?);
}
Ok(U)
}
// HitscanXviHidClient_readMacroNow @ 698
fn v_HitscanXviHidClient_readMacroNow_376(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_377=Cell::new(U);
store(&v_id_377,arg(args,0));
{
let v_size_378=Cell::new(U);
let v_nameReply_379=Cell::new(U);
let v_bytes_380=Cell::new(U);
let v_readOnlyLimit_381=Cell::new(U);
let v_stored_382=Cell::new(U);
let v_events_383=Cell::new(U);
store(&v_size_378,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroSize")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroSizeRequest")?,U,&[v_id_377.get()])?])?)?])?);
if c.truth(B(c.eq(v_size_378.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Hitscan macro size for macro "),v_id_377.get(),S(".")])])?);}
if c.truth(B(c.eq(v_size_378.get(),D(0.0)))){return Ok(Null);}
store(&v_nameReply_379,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroName")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroNameRequest")?,U,&[v_id_377.get()])?])?)?])?);
if c.truth({let left=B(!c.truth(v_nameReply_379.get()));if !c.truth(left){B(!c.eq(c.get(v_nameReply_379.get(),S("id"))?,v_id_377.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Hitscan macro name for macro "),v_id_377.get(),S(".")])])?);}
store(&v_bytes_380,c.list(&[]));
store(&v_readOnlyLimit_381,D(4096.0));
{let v_offset_385=Cell::new(U);store(&v_offset_385,D(0.0));'v_loop_384: while c.truth({let left=B(c.cmp(v_offset_385.get(),v_size_378.get())<0.0);if c.truth(left){B(c.cmp(v_offset_385.get(),v_readOnlyLimit_381.get())<0.0)}else{left}}){c.step()?;'v_loop_384_next: {{
let v_length_386=Cell::new(U);
let v_chunk_387=Cell::new(U);
store(&v_length_386,c.method(c.global("Math"),S("min"),&[c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"CHUNK_BYTES")?,D(c.num(v_size_378.get())-c.num(v_offset_385.get()))])?);
store(&v_chunk_387,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroData")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroDataRequest")?,U,&[v_id_377.get(),v_offset_385.get(),v_length_386.get()])?])?)?,v_id_377.get(),v_offset_385.get(),v_length_386.get()])?);
if c.truth(B(!c.truth(v_chunk_387.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Hitscan macro data for macro "),v_id_377.get(),S(" at "),v_offset_385.get(),S(".")])])?);}
let _=c.method(v_bytes_380.get(),S("push"),&{let mut v_v_388=Vec::new();v_v_388.extend(c.items(v_chunk_387.get())?);v_v_388})?;
}}let _={let old=v_offset_385.get();let new=c.add(old,c.load("m_drivers_hitscan_xvi_hid",super::m_drivers_hitscan_xvi_hid::init,"CHUNK_BYTES")?);store(&v_offset_385,new);new};}}
store(&v_stored_382,c.method(c.global("Uint8Array"),S("from"),&[v_bytes_380.get()])?);
store(&v_events_383,{if c.truth(B(c.cmp(v_size_378.get(),v_readOnlyLimit_381.get())>0.0)){Null}else{c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeMacroEvents")?,U,&[v_stored_382.get()])?}});
return Ok(c.obj(&[(S("id"),v_id_377.get()),
(S("name"),c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeGbkName")?,U,&[c.get(v_nameReply_379.get(),S("bytes"))?])?),
(S("events"),v_events_383.get()),
(S("bytes"),v_stored_382.get()),
(S("readOnly"),{let left=B(c.cmp(v_size_378.get(),v_readOnlyLimit_381.get())>0.0);if !c.truth(left){B(c.eq(v_events_383.get(),Null))}else{left}})]));
}
Ok(U)
}
// callback @ 742
fn v_callback_400(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ids_394=caps[0];
let v_slot_401=Cell::new(U);
store(&v_slot_401,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_ids_394),S("includes"),&[v_slot_401.get()])?)))
}
// callback @ 741
fn v_callback_402(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___403=Cell::new(U);
let v_index_404=Cell::new(U);
store(&v___403,arg(args,0));
store(&v_index_404,arg(args,1));
Ok(c.add(v_index_404.get(),D(1.0)))
}
// callback @ 757
fn v_callback_408(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_392=caps[0];
let v_byte_409=Cell::new(U);
let v_at_410=Cell::new(U);
store(&v_byte_409,arg(args,0));
store(&v_at_410,arg(args,1));
Ok(B(!c.eq(v_byte_409.get(),c.get(c.val(v_bytes_392),v_at_410.get())?)))
}
// callback @ 728
fn v_callback_391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_input_390=caps[0];


{
let v_bytes_392=c.slot(U);
let v_nameBytes_393=Cell::new(U);
let v_ids_394=c.slot(U);
let v_id_395=Cell::new(U);
let v_size_396=Cell::new(U);
let v_actual_397=Cell::new(U);
let v_expectedName_398=Cell::new(U);
c.assign(v_bytes_392,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeMacroEvents")?,U,&[c.get(c.val(v_input_390),S("events"))?])?);
store(&v_nameBytes_393,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviEncodeGbkName")?,U,&[c.get(c.val(v_input_390),S("name"))?])?);
c.assign(v_ids_394,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroIds")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroListRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.truth(c.val(v_ids_394)))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned a malformed macro list.")])?);}
store(&v_id_395,U);
if c.truth(B(!c.eq(c.get(c.val(v_input_390),S("id"))?,U))){{

if c.truth(B(!c.truth(c.method(c.val(v_ids_394),S("includes"),&[c.get(c.val(v_input_390),S("id"))?])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Hitscan macro "),c.get(c.val(v_input_390),S("id"))?,S(" does not exist.")])])?);}
let _={store(&v_id_395,c.get(c.val(v_input_390),S("id"))?)};
}}else{{
let v_free_399=Cell::new(U);
store(&v_free_399,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_MAX_MACROS")?)]),c.func(v_callback_402,false,Some(this),&[])])?,S("find"),&[c.func(v_callback_400,false,Some(this),&[v_ids_394])])?);
if c.truth(B(c.eq(v_free_399.get(),U))){return Err(c.new_(c.global("Error"),&[S("The Hitscan macro library is full.")])?);}
let _={store(&v_id_395,v_free_399.get())};
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroAllocateRequest")?,U,&[v_id_395.get(),c.get(c.val(v_bytes_392),S("length"))?])?])?)?;
store(&v_size_396,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroSize")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroSizeRequest")?,U,&[v_id_395.get()])?])?)?])?);
if c.truth(B(!c.eq(v_size_396.get(),c.get(c.val(v_bytes_392),S("length"))?))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not allocate the macro size.")])?);}
{let v_offset_406=Cell::new(U);store(&v_offset_406,D(0.0));'v_loop_405: while c.truth(B(c.cmp(v_offset_406.get(),c.get(c.val(v_bytes_392),S("length"))?)<0.0)){c.step()?;'v_loop_405_next: {{
let v_chunk_407=Cell::new(U);
store(&v_chunk_407,c.method(c.val(v_bytes_392),S("subarray"),&[v_offset_406.get(),c.add(v_offset_406.get(),D(51.0))])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroDataSetRequest")?,U,&[v_id_395.get(),v_offset_406.get(),v_chunk_407.get()])?])?)?;
}}let _={let old=v_offset_406.get();let new=c.add(old,D(51.0));store(&v_offset_406,new);new};}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroNameSetRequest")?,U,&[v_id_395.get(),v_nameBytes_393.get()])?])?)?;
store(&v_actual_397,c.wait(c.method(this,S("readMacroNow"),&[v_id_395.get()])?)?);
if c.truth({let left={let left=B(!c.truth(v_actual_397.get()));if !c.truth(left){B(!c.eq(c.get(c.get(v_actual_397.get(),S("bytes"))?,S("length"))?,c.get(c.val(v_bytes_392),S("length"))?))}else{left}};if !c.truth(left){c.method(c.get(v_actual_397.get(),S("bytes"))?,S("some"),&[c.func(v_callback_408,false,Some(this),&[v_bytes_392])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not retain the macro stream.")])?);
}}
store(&v_expectedName_398,c.call(c.load("m_hitscan_xvi_inputs",super::m_hitscan_xvi_inputs::init,"hitscanXviDecodeGbkName")?,U,&[v_nameBytes_393.get()])?);
if c.truth(B(!c.eq(c.get(v_actual_397.get(),S("name"))?,v_expectedName_398.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not retain the macro name.")])?);}
return Ok(v_actual_397.get());
}
Ok(U)
}
// HitscanXviHidClient_writeMacro @ 727
fn v_HitscanXviHidClient_writeMacro_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_input_390=c.slot(U);
c.assign(v_input_390,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_391,true,Some(this),&[v_input_390])])?);
}
Ok(U)
}
// callback @ 773
fn v_callback_420(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_412=caps[0];
let v_label_421=Cell::new(U);
store(&v_label_421,arg(args,0));
Ok(B(c.eq(v_label_421.get(),c.concat(&[S("Macro "),c.val(v_id_412),S("")]))))
}
// callback @ 767
fn v_callback_413(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_412=caps[0];


{
let v_profileCount_414=Cell::new(U);
let v_ids_415=Cell::new(U);
store(&v_profileCount_414,{let left='v_opt_416: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_416 U;}optional},S("profileCount"))?};if left.nil(){c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileCount")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileListRequest")?,U,&[])?])?)?])?}else{left}});
if c.truth(B(!c.truth(v_profileCount_414.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned no profile list.")])?);}
{let v_profileId_418=Cell::new(U);store(&v_profileId_418,D(1.0));'v_loop_417: while c.truth(B(c.cmp(v_profileId_418.get(),v_profileCount_414.get())<=0.0)){c.step()?;'v_loop_417_next: {{
let v_mappings_419=Cell::new(U);
store(&v_mappings_419,c.wait(c.method(this,S("readButtonSet"),&[v_profileId_418.get()])?)?);
if c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.get(v_mappings_419.get(),S("buttonMappings"))?])?,S("some"),&[c.func(v_callback_420,false,Some(this),&[v_id_412])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Hitscan macro "),c.val(v_id_412),S(" is still assigned in profile "),v_profileId_418.get(),S(".")])])?);
}}
}}let _={let old=v_profileId_418.get();let new=c.add(old,D(1.0));store(&v_profileId_418,new);old};}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroDeleteRequest")?,U,&[c.val(v_id_412)])?])?)?;
store(&v_ids_415,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeMacroIds")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviMacroListRequest")?,U,&[])?])?)?])?);
if c.truth({let left=B(!c.truth(v_ids_415.get()));if !c.truth(left){c.method(v_ids_415.get(),S("includes"),&[c.val(v_id_412)])?}else{left}}){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse did not delete the macro.")])?);}
}
Ok(U)
}
// HitscanXviHidClient_deleteMacro @ 766
fn v_HitscanXviHidClient_deleteMacro_411(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_412=c.slot(U);
c.assign(v_id_412,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_413,true,Some(this),&[v_id_412])])?);
}
Ok(U)
}
// HitscanXviHidClient_currentProfile @ 784
fn v_HitscanXviHidClient_currentProfile_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profileId_423=Cell::new(U);
store(&v_profileId_423,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeProfileId")?,U,&[c.wait(c.method(this,S("transact"),&[c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviProfileGetRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.truth(v_profileId_423.get()))){return Err(c.new_(c.global("Error"),&[S("The Hitscan mouse returned an invalid active profile.")])?);}
return Ok(v_profileId_423.get());
}
Ok(U)
}
// callback @ 28
fn v_callback_425(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_426=Cell::new(U);
store(&v_event_426,arg(args,0));
{
let v_bytes_427=Cell::new(U);
let v_notification_428=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_426.get(),S("reportId"))?,c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"HITSCAN_XVI_NOTIFICATION_REPORT_ID")?))){return Ok(U);}
store(&v_bytes_427,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_426.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_426.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_426.get(),S("data"))?,S("byteLength"))?])?);
store(&v_notification_428,c.call(c.load("m_hitscan_xvi",super::m_hitscan_xvi::init,"hitscanXviDecodeNotification")?,U,&[v_bytes_427.get()])?);
if c.truth(v_notification_428.get()){let _='v_opt_429: {c.call({let optional={let left=c.get(this,S("notifications"))?;if left.nil(){c.get(this,S("notify"))?}else{left}};if optional.nil(){break 'v_opt_429 U;}optional},U,&[v_notification_428.get()])?};}
}
Ok(U)
}
// HitscanXviHidClient_fields @ 0
fn v_HitscanXviHidClient_fields_424(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("disposed");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notify");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onInput");c.set(obj,key,c.func(v_callback_425,false,Some(this),&[]))?};
let _={let obj=this;let key=S("notifications");c.set(obj,key,U)?};
}
Ok(U)
}
