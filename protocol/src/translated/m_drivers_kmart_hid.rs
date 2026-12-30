// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/kmart/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_kmart_hid","hasControlCollection",c.func(v_hasControlCollection_1,false,None,&[]));
c.define("m_drivers_kmart_hid","kmartBattery",c.func(v_kmartBattery_7,false,None,&[]));
c.define("m_drivers_kmart_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PRODUCT_IDS")?])?);
c.define("m_drivers_kmart_hid","READ_PAUSE_MS",D(10.0));
c.define("m_drivers_kmart_hid","WRITE_PAUSE_MS",D(60.0));
c.define("m_drivers_kmart_hid","STATUS_ATTEMPTS",D(3.0));
c.define("m_drivers_kmart_hid","DEFAULT_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0),D(6400.0)]));
c.define("m_drivers_kmart_hid","M802_DEFAULT_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(3200.0),D(6400.0),D(12800.0)]));
c.define("m_drivers_kmart_hid","M802_DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_kmart_hid","M802_DEFAULT_LIFT_OFF",S("High"));
c.define("m_drivers_kmart_hid","M802_DEFAULT_DEBOUNCE_MS",D(12.0));
c.define("m_drivers_kmart_hid","M802_DEFAULT_SLEEP_SECONDS",D(360.0));
c.define("m_drivers_kmart_hid","M802_LIGHTING_COLOR_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_drivers_kmart_hid","IN9_DEFAULT_POLLING_HZ",D(500.0));
c.define("m_drivers_kmart_hid","IN9_LIGHTING_COLOR_MODES",c.list(&[S("Static")]));
c.define("m_drivers_kmart_hid","sleep",c.func(v_callback_10,false,Some(this),&[]));
c.define("m_drivers_kmart_hid","KmartHidClient",{let class=c.class("KmartHidClient",U,c.func(v_KmartHidClient_fields_306,false,None,&[]),c.func(v_KmartHidClient_constructor_14,false,None,&[]),&[(true,false,"isSupported",c.func(v_KmartHidClient_isSupported_16,false,None,&[])),
(false,false,"deviceBrand",c.func(v_KmartHidClient_deviceBrand_18,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_KmartHidClient_pollIntervalMs_19,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_KmartHidClient_getDpiOptions_20,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_KmartHidClient_getSupportedPollingRates_22,false,None,&[])),
(false,false,"open",c.func(v_KmartHidClient_open_24,true,None,&[])),
(false,false,"close",c.func(v_KmartHidClient_close_25,true,None,&[])),
(false,false,"startNotifications",c.func(v_KmartHidClient_startNotifications_27,true,None,&[])),
(false,false,"readStatus",c.func(v_KmartHidClient_readStatus_29,true,None,&[])),
(false,false,"setDpi",c.func(v_KmartHidClient_setDpi_38,true,None,&[])),
(false,false,"setPollingRate",c.func(v_KmartHidClient_setPollingRate_47,true,None,&[])),
(false,false,"buildM802Status",c.func(v_KmartHidClient_buildM802Status_53,false,None,&[])),
(false,false,"buildIn9Status",c.func(v_KmartHidClient_buildIn9Status_70,false,None,&[])),
(false,false,"applyModelIdentity",c.func(v_KmartHidClient_applyModelIdentity_86,false,None,&[])),
(false,false,"attachM802Controls",c.func(v_KmartHidClient_attachM802Controls_91,false,None,&[])),
(false,false,"attachIn9Controls",c.func(v_KmartHidClient_attachIn9Controls_189,false,None,&[])),
(false,false,"buildIn9Lighting",c.func(v_KmartHidClient_buildIn9Lighting_269,false,None,&[])),
(false,false,"buildM802Lighting",c.func(v_KmartHidClient_buildM802Lighting_274,false,None,&[])),
(false,false,"clampedStageCount",c.func(v_KmartHidClient_clampedStageCount_279,false,None,&[])),
(false,false,"writeDpiTable",c.func(v_KmartHidClient_writeDpiTable_281,true,None,&[])),
(false,false,"requireVerifiedPath",c.func(v_KmartHidClient_requireVerifiedPath_287,false,None,&[])),
(false,false,"requireLinked",c.func(v_KmartHidClient_requireLinked_288,true,None,&[])),
(false,false,"queryStatus",c.func(v_KmartHidClient_queryStatus_290,true,None,&[])),
(false,false,"write",c.func(v_KmartHidClient_write_295,true,None,&[])),
(false,false,"nextSequence",c.func(v_KmartHidClient_nextSequence_300,false,None,&[])),
(false,false,"run",c.func(v_KmartHidClient_run_301,true,None,&[]))]);class});
Ok(U)
}
// callback @ 20
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_ID")?)))
}
// callback @ 19
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_4.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 18
fn v_hasControlCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// kmartBattery @ 24
fn v_kmartBattery_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_8=Cell::new(U);
let v_asleep_9=Cell::new(U);
store(&v_status_8,arg(args,0));
store(&v_asleep_9,arg(args,1));
{

if c.truth(v_asleep_9.get()){return Ok(c.obj(&[(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown"))]));}
return Ok(c.obj(&[(S("batteryPercent"),c.get(v_status_8.get(),S("batteryPercent"))?),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_status_8.get(),S("chargeState"))?,D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(c.get(v_status_8.get(),S("chargeState"))?,D(2.0)))){S("Full")}else{S("Discharging")}}}})]));
}
Ok(U)
}
// callback @ 23
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_11=caps[0];
let v_resolve_13=Cell::new(U);
store(&v_resolve_13,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_13.get(),c.val(v_ms_11)])?)
}
// callback @ 23
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_11=c.slot(U);
c.assign(v_ms_11,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_12,false,Some(this),&[v_ms_11])])?)
}
// KmartHidClient_constructor @ 94
fn v_KmartHidClient_constructor_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_15.get())?};
}
Ok(U)
}
// KmartHidClient_isSupported @ 95
fn v_KmartHidClient_isSupported_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_17.get(),S("vendorId"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_17.get(),S("productId"))?])?}else{left}};if c.truth(left){{let left=B(c.eq(c.get(c.get(v_device_17.get(),S("collections"))?,S("length"))?,D(0.0)));if !c.truth(left){c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"hasControlCollection")?,U,&[c.get(v_device_17.get(),S("collections"))?])?}else{left}}}else{left}});
}
Ok(U)
}
// KmartHidClient_deviceBrand @ 101
fn v_KmartHidClient_deviceBrand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("detectedBrand"))?);
}
Ok(U)
}
// KmartHidClient_pollIntervalMs @ 102
fn v_KmartHidClient_pollIntervalMs_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// KmartHidClient_getDpiOptions @ 103
fn v_KmartHidClient_getDpiOptions_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items({let left=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(this,S("sensor"))?])?;if left.nil(){c.load("m_kmart_index",super::m_kmart_index::init,"KMART_PMW3325_DPI_VALUES")?}else{left}})?);v_v_21}));
}
Ok(U)
}
// KmartHidClient_getSupportedPollingRates @ 106
fn v_KmartHidClient_getSupportedPollingRates_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_POLLING_RATES")?)?);v_v_23}));
}
Ok(U)
}
// KmartHidClient_open @ 107
fn v_KmartHidClient_open_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"KmartHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){return Err(c.new_(c.global("Error"),&[S("Kmart configuration collection is unavailable.")])?);}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 114
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// KmartHidClient_close @ 113
fn v_KmartHidClient_close_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_26,true,Some(this),&[])])?)?;
}
Ok(U)
}
// KmartHidClient_startNotifications @ 117
fn v_KmartHidClient_startNotifications_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_28=Cell::new(U);
store(&v__onChange_28,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 119
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_31=Cell::new(U);
let v_receiver_32=Cell::new(U);
let v_asleep_33=Cell::new(U);
let v_stage_34=Cell::new(U);
let v_note_35=Cell::new(U);
store(&v_status_31,c.wait(c.method(this,S("queryStatus"),&[])?)?);
let _=c.method(this,S("applyModelIdentity"),&[v_status_31.get()])?;
store(&v_receiver_32,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_RECEIVER_PRODUCT_ID")?)));
store(&v_asleep_33,{let left=v_receiver_32.get();if c.truth(left){B(!c.truth(c.get(v_status_31.get(),S("linked"))?))}else{left}});
if c.truth(c.get(this,S("isM802"))?){{

return Ok(c.method(this,S("buildM802Status"),&[v_status_31.get(),v_receiver_32.get(),v_asleep_33.get()])?);
}}
if c.truth(c.get(this,S("isIn9"))?){{

return Ok(c.method(this,S("buildIn9Status"),&[v_status_31.get(),v_receiver_32.get(),v_asleep_33.get()])?);
}}
if c.truth(B(c.eq(c.get(v_status_31.get(),S("pollingRateHz"))?,Null))){return Err(c.new_(c.global("Error"),&[S("Kmart reported an unrecognised polling interval.")])?);}
store(&v_stage_34,c.method(c.global("Math"),S("min"),&[c.get(v_status_31.get(),S("activeStage"))?,D(c.num(c.get(c.get(this,S("stages"))?,S("length"))?)-c.num(D(1.0)))])?);
store(&v_note_35,{if c.truth(B(!c.truth(v_receiver_32.get()))){S("Changes over the USB cable are not verified yet; connect through the 2.4 GHz receiver to change settings.")}else{{if c.truth(v_asleep_33.get()){S("The mouse is asleep. Move it to change settings.")}else{{if c.truth(B(!c.eq(c.get(v_status_31.get(),S("sensor"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PMW3325")?))){S("This sensor has no verified DPI table, so only the polling rate can be changed.")}else{{if c.truth(c.get(this,S("stagesWritten"))?){S("The DPI shown is the value OpenMouse last sent; this mouse cannot report it back to confirm.")}else{c.concat(&[S("This mouse cannot report its DPI stages, so no DPI is shown until you set one. The first DPI change writes all six stages: the active one to your choice and the others to "),c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"DEFAULT_STAGES")?,S("join"),&[S(", ")])?,S(" DPI.")])}}}}}}}});
return Ok({let v_obj_36=c.obj(&[]);c.set(v_obj_36,S("brand"),S("Kmart"))?;
c.set(v_obj_36,S("name"),S("Kmart Wireless Gaming Mouse"))?;
c.copy(v_obj_36,c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"kmartBattery")?,U,&[v_status_31.get(),v_asleep_33.get()])?)?;
c.set(v_obj_36,S("dpi"),{if c.truth(c.get(this,S("stagesWritten"))?){c.get(c.get(this,S("stages"))?,v_stage_34.get())?}else{D(0.0)}})?;
c.set(v_obj_36,S("pollingRateHz"),c.get(v_status_31.get(),S("pollingRateHz"))?)?;
c.set(v_obj_36,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_36,S("activeProfile"),Null)?;
c.set(v_obj_36,S("connectionType"),{if c.truth(v_receiver_32.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_36,S("connectionDetail"),{if c.truth(v_receiver_32.get()){{if c.truth(c.get(v_status_31.get(),S("linked"))?){S("2.4 GHz receiver")}else{S("2.4 GHz receiver (mouse asleep)")}}}else{S("USB")}})?;
c.set(v_obj_36,S("liftOffDistance"),Null)?;
c.set(v_obj_36,S("firmware"),c.list(&[c.get(v_status_31.get(),S("firmwareTag"))?]))?;
c.set(v_obj_36,S("ui"),{let v_obj_37=c.obj(&[]);c.set(v_obj_37,S("family"),S("kmart"))?;
c.set(v_obj_37,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_37,S("hideProcessingCard"),B(true))?;
c.set(v_obj_37,S("hideSignalCard"),B(true))?;
c.set(v_obj_37,S("hideSleepCard"),B(true))?;
c.set(v_obj_37,S("defaultDisplayName"),S("Kmart Wireless Gaming Mouse"))?;
c.set(v_obj_37,S("settingsReady"),{let left=v_receiver_32.get();if c.truth(left){B(!c.truth(v_asleep_33.get()))}else{left}})?;
c.copy(v_obj_37,{if c.truth(v_note_35.get()){c.obj(&[(S("statusNote"),v_note_35.get())])}else{c.obj(&[])}})?;v_obj_37})?;v_obj_36});
}
Ok(U)
}
// KmartHidClient_readStatus @ 118
fn v_KmartHidClient_readStatus_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_30,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 170
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_39=caps[0];


{
let v_status_41=Cell::new(U);
let v_dpiValues_42=Cell::new(U);
let v_enabled_43=Cell::new(U);
let v_stage_44=Cell::new(U);
let v_stages_45=Cell::new(U);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_41,c.wait(c.method(this,S("requireLinked"),&[])?)?);
let _=c.method(this,S("applyModelIdentity"),&[v_status_41.get()])?;
store(&v_dpiValues_42,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(v_status_41.get(),S("sensor"))?])?);
if c.truth(B(!c.truth(v_dpiValues_42.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("detectedBrand"))?,S(" sensor 0x"),c.method(c.get(v_status_41.get(),S("sensor"))?,S("toString"),&[D(16.0)])?,S(" has no verified DPI table.")])])?);
}}
if c.truth(B(!c.truth(c.method(v_dpiValues_42.get(),S("includes"),&[c.val(v_dpi_39)])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),c.val(v_dpi_39),S(" is not supported by this mouse.")])])?);}
store(&v_enabled_43,c.method(this,S("clampedStageCount"),&[v_status_41.get()])?);
store(&v_stage_44,c.method(c.global("Math"),S("min"),&[c.get(v_status_41.get(),S("activeStage"))?,D(c.num(v_enabled_43.get())-c.num(D(1.0)))])?);
store(&v_stages_45,c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.get(this,S("stages"))?)?);v_v_46}));
let _={let obj=v_stages_45.get();let key=v_stage_44.get();c.set(obj,key,c.val(v_dpi_39))?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_45.get(),v_stage_44.get(),v_enabled_43.get(),c.get(v_status_41.get(),S("sensor"))?])?)?;
return Ok(c.val(v_dpi_39));
}
Ok(U)
}
// KmartHidClient_setDpi @ 169
fn v_KmartHidClient_setDpi_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_39=c.slot(U);
c.assign(v_dpi_39,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_40,true,Some(this),&[v_dpi_39])])?);
}
Ok(U)
}
// callback @ 191
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_interval_49=caps[0];
let v_rate_48=caps[1];


{
let v_before_51=Cell::new(U);
let v_confirmed_52=Cell::new(U);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_before_51,c.wait(c.method(this,S("requireLinked"),&[])?)?);
let _=c.method(this,S("applyModelIdentity"),&[v_before_51.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("pollingInterval"))?,c.list(&[c.val(v_interval_49)])])?)?;
store(&v_confirmed_52,c.wait(c.method(this,S("queryStatus"),&[])?)?);
if c.truth({let left=c.get(this,S("isM802"))?;if !c.truth(left){c.get(this,S("isIn9"))?}else{left}}){{

if c.truth(B(!c.truth(c.get(v_confirmed_52.get(),S("linked"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),{if c.truth(c.get(this,S("isIn9"))?){S("INPHIC IN9")}else{S("Delux M800 Pro")}},S(" disconnected while setting polling rate.")])])?);
}}
let _={let obj=this;let key=S("lastPollingRateHz");c.set(obj,key,c.val(v_rate_48))?};
return Ok(c.val(v_rate_48));
}}
if c.truth(B(!c.eq(c.get(v_confirmed_52.get(),S("pollingRateHz"))?,c.val(v_rate_48)))){return Err(c.new_(c.global("Error"),&[S("Kmart polling-rate write did not persist.")])?);}
return Ok(c.val(v_rate_48));
}
Ok(U)
}
// KmartHidClient_setPollingRate @ 189
fn v_KmartHidClient_setPollingRate_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_48=c.slot(U);
c.assign(v_rate_48,arg(args,0));
{
let v_interval_49=c.slot(U);
c.assign(v_interval_49,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartPollingInterval")?,U,&[c.val(v_rate_48)])?);
return Ok(c.method(this,S("run"),&[c.func(v_callback_50,true,Some(this),&[v_interval_49,v_rate_48])])?);
}
Ok(U)
}
// callback @ 243
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_66=Cell::new(U);
store(&v_entry_66,arg(args,0));
Ok(c.get(v_entry_66.get(),S("label"))?)
}
// KmartHidClient_buildM802Status @ 209
fn v_KmartHidClient_buildM802Status_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_54=Cell::new(U);
let v_receiver_55=Cell::new(U);
let v_asleep_56=Cell::new(U);
store(&v_status_54,arg(args,0));
store(&v_receiver_55,arg(args,1));
store(&v_asleep_56,arg(args,2));
{
let v_enabled_57=Cell::new(U);
let v_stage_58=Cell::new(U);
let v_dpiValues_59=Cell::new(U);
let v_defaultStages_60=Cell::new(U);
let v_note_61=Cell::new(U);
store(&v_enabled_57,c.method(this,S("clampedStageCount"),&[v_status_54.get()])?);
store(&v_stage_58,c.method(c.global("Math"),S("min"),&[c.get(v_status_54.get(),S("activeStage"))?,D(c.num(v_enabled_57.get())-c.num(D(1.0)))])?);
store(&v_dpiValues_59,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(v_status_54.get(),S("sensor"))?])?);
store(&v_defaultStages_60,c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_STAGES")?,S("slice"),&[D(0.0),v_enabled_57.get()])?);
store(&v_note_61,{if c.truth(B(!c.truth(v_receiver_55.get()))){S("Changes over the USB cable are not verified yet; connect through the 2.4 GHz receiver to change settings.")}else{{if c.truth(v_asleep_56.get()){S("The mouse is asleep. Move it to change settings.")}else{{if c.truth(B(!c.truth(v_dpiValues_59.get()))){S("This sensor has no verified DPI table, so only polling rate, LOD, debounce, and sleep can be changed.")}else{{if c.truth(c.get(this,S("stagesUncertain"))?){S("A previous DPI-stage write could not be confirmed, so the current DPI stages are unknown until you set them again.")}else{{if c.truth(c.get(this,S("stagesWritten"))?){S("The M800 Pro cannot report its stored DPI, polling rate, LOD, debounce, or sleep back; values shown follow what OpenMouse last wrote.")}else{c.concat(&[S("The M800 Pro cannot report its stored settings back. The first DPI edit writes "),v_enabled_57.get(),S(" stages seeded from "),c.method(v_defaultStages_60.get(),S("join"),&[S(", ")])?,S(" DPI.")])}}}}}}}}}});
return Ok({let v_obj_62=c.obj(&[]);c.set(v_obj_62,S("brand"),S("Delux"))?;
c.set(v_obj_62,S("name"),S("Delux M800 Pro"))?;
c.copy(v_obj_62,c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"kmartBattery")?,U,&[v_status_54.get(),v_asleep_56.get()])?)?;
c.set(v_obj_62,S("dpi"),{if c.truth(c.get(this,S("stagesUncertain"))?){D(0.0)}else{c.get(c.get(this,S("stages"))?,v_stage_58.get())?}})?;
c.copy(v_obj_62,{if c.truth(c.get(this,S("stagesUncertain"))?){c.obj(&[])}else{c.obj(&[(S("dpiStages"),c.method(c.get(this,S("stages"))?,S("slice"),&[D(0.0),v_enabled_57.get()])?)])}})?;
c.set(v_obj_62,S("activeDpiStage"),v_stage_58.get())?;
c.set(v_obj_62,S("dpiStageColors"),c.method(c.get(this,S("dpiColors"))?,S("slice"),&[D(0.0),v_enabled_57.get()])?)?;
c.set(v_obj_62,S("pollingRateHz"),{let left={let left=c.get(v_status_54.get(),S("pollingRateHz"))?;if left.nil(){c.get(this,S("lastPollingRateHz"))?}else{left}};if left.nil(){c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_POLLING_HZ")?}else{left}})?;
c.set(v_obj_62,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_62,S("activeProfile"),Null)?;
c.set(v_obj_62,S("connectionType"),{if c.truth(v_receiver_55.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_62,S("connectionDetail"),{if c.truth(v_receiver_55.get()){{if c.truth(c.get(v_status_54.get(),S("linked"))?){S("2.4 GHz receiver")}else{S("2.4 GHz receiver (mouse asleep)")}}}else{S("USB")}})?;
c.set(v_obj_62,S("liftOffDistance"),{let left=c.get(this,S("lastLiftOffDistance"))?;if left.nil(){c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_LIFT_OFF")?}else{left}})?;
c.set(v_obj_62,S("supportedLiftOffDistances"),c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIFT_OFF_LEVELS")?)?);v_v_63}))?;
c.set(v_obj_62,S("debounceMs"),{let left=c.get(this,S("lastDebounceMs"))?;if left.nil(){c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_DEBOUNCE_MS")?}else{left}})?;
c.set(v_obj_62,S("sleepTimeout"),{let left=c.get(this,S("lastSleepTimeout"))?;if left.nil(){c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_SLEEP_SECONDS")?}else{left}})?;
c.set(v_obj_62,S("buttonMappings"),{let v_obj_64=c.obj(&[]);c.copy(v_obj_64,c.get(this,S("buttonMappings"))?)?;v_obj_64})?;
c.set(v_obj_62,S("buttonOptions"),c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_65,false,Some(this),&[])])?)?;
c.set(v_obj_62,S("defaultButtonMappings"),{let v_obj_67=c.obj(&[]);c.copy(v_obj_67,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?)?;v_obj_67})?;
c.set(v_obj_62,S("lighting"),c.method(this,S("buildM802Lighting"),&[])?)?;
c.set(v_obj_62,S("firmware"),c.list(&[c.get(v_status_54.get(),S("firmwareTag"))?]))?;
c.set(v_obj_62,S("ui"),{let v_obj_68=c.obj(&[]);c.set(v_obj_68,S("family"),S("delux-m800-pro"))?;
c.set(v_obj_68,S("valuesVerified"),B(false))?;
c.set(v_obj_68,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_68,S("hideProcessingCard"),B(true))?;
c.set(v_obj_68,S("hideSignalCard"),B(true))?;
c.set(v_obj_68,S("hideAdvancedLighting"),B(true))?;
c.set(v_obj_68,S("showAdvancedSection"),B(true))?;
c.set(v_obj_68,S("defaultDisplayName"),S("Delux M800 Pro"))?;
c.set(v_obj_68,S("settingsReady"),{let left=v_receiver_55.get();if c.truth(left){B(!c.truth(v_asleep_56.get()))}else{left}})?;
c.set(v_obj_68,S("pollingNote"),S("The M800 Pro cannot report its current polling rate; the value shown is the last one written by OpenMouse."))?;
c.copy(v_obj_68,{if c.truth(v_dpiValues_59.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(v_dpiValues_59.get(),D(0.0))?),
(S("maxDpi"),c.get(v_dpiValues_59.get(),D(c.num(c.get(v_dpiValues_59.get(),S("length"))?)-c.num(D(1.0))))?),
(S("stepDpi"),D(50.0)),
(S("dpiValues"),c.list(&{let mut v_v_69=Vec::new();v_v_69.extend(c.items(v_dpiValues_59.get())?);v_v_69}))]))])}else{c.obj(&[])}})?;
c.copy(v_obj_68,{if c.truth(v_note_61.get()){c.obj(&[(S("statusNote"),v_note_61.get())])}else{c.obj(&[])}})?;v_obj_68})?;v_obj_62});
}
Ok(U)
}
// callback @ 303
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_82=Cell::new(U);
store(&v_entry_82,arg(args,0));
Ok(c.get(v_entry_82.get(),S("label"))?)
}
// KmartHidClient_buildIn9Status @ 272
fn v_KmartHidClient_buildIn9Status_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_71=Cell::new(U);
let v_receiver_72=Cell::new(U);
let v_asleep_73=Cell::new(U);
store(&v_status_71,arg(args,0));
store(&v_receiver_72,arg(args,1));
store(&v_asleep_73,arg(args,2));
{
let v_enabled_74=Cell::new(U);
let v_stage_75=Cell::new(U);
let v_dpiValues_76=Cell::new(U);
let v_defaultStages_77=Cell::new(U);
let v_note_78=Cell::new(U);
store(&v_enabled_74,c.method(this,S("clampedStageCount"),&[v_status_71.get()])?);
store(&v_stage_75,c.method(c.global("Math"),S("min"),&[c.get(v_status_71.get(),S("activeStage"))?,D(c.num(v_enabled_74.get())-c.num(D(1.0)))])?);
store(&v_dpiValues_76,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(v_status_71.get(),S("sensor"))?])?);
store(&v_defaultStages_77,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_DEFAULT_STAGES")?,S("slice"),&[D(0.0),v_enabled_74.get()])?);
store(&v_note_78,{if c.truth(B(!c.truth(v_receiver_72.get()))){S("Changes over the USB cable are not verified yet; connect through the 2.4 GHz receiver to change settings.")}else{{if c.truth(v_asleep_73.get()){S("The mouse is asleep. Move it to change settings.")}else{{if c.truth(B(!c.truth(v_dpiValues_76.get()))){S("This sensor has no verified DPI table, so only polling rate, lighting, and buttons can be changed.")}else{{if c.truth(c.get(this,S("stagesUncertain"))?){S("A previous DPI-stage write could not be confirmed, so the current DPI stages are unknown until you set them again.")}else{{if c.truth(c.get(this,S("stagesWritten"))?){S("The INPHIC IN9 cannot report its stored DPI, polling rate, lighting, or button map back; values shown follow what OpenMouse last wrote.")}else{c.concat(&[S("The INPHIC IN9 cannot report its stored settings back. The first DPI edit writes "),v_enabled_74.get(),S(" stages seeded from "),c.method(v_defaultStages_77.get(),S("join"),&[S(", ")])?,S(" DPI.")])}}}}}}}}}});
return Ok({let v_obj_79=c.obj(&[]);c.set(v_obj_79,S("brand"),S("INPHIC"))?;
c.set(v_obj_79,S("name"),S("INPHIC IN9"))?;
c.copy(v_obj_79,c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"kmartBattery")?,U,&[v_status_71.get(),v_asleep_73.get()])?)?;
c.set(v_obj_79,S("dpi"),{if c.truth(c.get(this,S("stagesUncertain"))?){D(0.0)}else{c.get(c.get(this,S("stages"))?,v_stage_75.get())?}})?;
c.copy(v_obj_79,{if c.truth(c.get(this,S("stagesUncertain"))?){c.obj(&[])}else{c.obj(&[(S("dpiStages"),c.method(c.get(this,S("stages"))?,S("slice"),&[D(0.0),v_enabled_74.get()])?)])}})?;
c.set(v_obj_79,S("activeDpiStage"),v_stage_75.get())?;
c.set(v_obj_79,S("dpiStageColors"),c.method(c.get(this,S("dpiColors"))?,S("slice"),&[D(0.0),v_enabled_74.get()])?)?;
c.set(v_obj_79,S("pollingRateHz"),{let left={let left=c.get(v_status_71.get(),S("pollingRateHz"))?;if left.nil(){c.get(this,S("lastPollingRateHz"))?}else{left}};if left.nil(){c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"IN9_DEFAULT_POLLING_HZ")?}else{left}})?;
c.set(v_obj_79,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_79,S("activeProfile"),Null)?;
c.set(v_obj_79,S("connectionType"),{if c.truth(v_receiver_72.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_79,S("connectionDetail"),{if c.truth(v_receiver_72.get()){{if c.truth(c.get(v_status_71.get(),S("linked"))?){S("2.4 GHz receiver")}else{S("2.4 GHz receiver (mouse asleep)")}}}else{S("USB")}})?;
c.set(v_obj_79,S("liftOffDistance"),Null)?;
c.set(v_obj_79,S("buttonMappings"),{let v_obj_80=c.obj(&[]);c.copy(v_obj_80,c.get(this,S("buttonMappings"))?)?;v_obj_80})?;
c.set(v_obj_79,S("buttonOptions"),c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_81,false,Some(this),&[])])?)?;
c.set(v_obj_79,S("defaultButtonMappings"),{let v_obj_83=c.obj(&[]);c.copy(v_obj_83,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?)?;v_obj_83})?;
c.set(v_obj_79,S("lighting"),c.method(this,S("buildIn9Lighting"),&[])?)?;
c.set(v_obj_79,S("firmware"),c.list(&[c.get(v_status_71.get(),S("firmwareTag"))?]))?;
c.set(v_obj_79,S("ui"),{let v_obj_84=c.obj(&[]);c.set(v_obj_84,S("family"),S("inphic-in9"))?;
c.set(v_obj_84,S("valuesVerified"),B(false))?;
c.set(v_obj_84,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_84,S("hideProcessingCard"),B(true))?;
c.set(v_obj_84,S("hideSignalCard"),B(true))?;
c.set(v_obj_84,S("hideSleepCard"),B(true))?;
c.set(v_obj_84,S("hideAdvancedLighting"),B(true))?;
c.set(v_obj_84,S("defaultDisplayName"),S("INPHIC IN9"))?;
c.set(v_obj_84,S("settingsReady"),{let left=v_receiver_72.get();if c.truth(left){B(!c.truth(v_asleep_73.get()))}else{left}})?;
c.set(v_obj_84,S("pollingNote"),S("The INPHIC IN9 cannot report its current polling rate; the value shown is the last one written by OpenMouse."))?;
c.copy(v_obj_84,{if c.truth(v_dpiValues_76.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(v_dpiValues_76.get(),D(0.0))?),
(S("maxDpi"),c.get(v_dpiValues_76.get(),D(c.num(c.get(v_dpiValues_76.get(),S("length"))?)-c.num(D(1.0))))?),
(S("stepDpi"),D(100.0)),
(S("dpiValues"),c.list(&{let mut v_v_85=Vec::new();v_v_85.extend(c.items(v_dpiValues_76.get())?);v_v_85}))]))])}else{c.obj(&[])}})?;
c.copy(v_obj_84,{if c.truth(v_note_78.get()){c.obj(&[(S("statusNote"),v_note_78.get())])}else{c.obj(&[])}})?;v_obj_84})?;v_obj_79});
}
Ok(U)
}
// KmartHidClient_applyModelIdentity @ 332
fn v_KmartHidClient_applyModelIdentity_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_87=Cell::new(U);
store(&v_status_87,arg(args,0));
{

let _={let obj=this;let key=S("sensor");c.set(obj,key,c.get(v_status_87.get(),S("sensor"))?)?};
if c.truth({let left=B(c.eq(c.get(v_status_87.get(),S("modelTag"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_MODEL_DELUX_M800_PRO")?));if c.truth(left){B(!c.truth(c.get(this,S("isM802"))?))}else{left}}){{

let _={let obj=this;let key=S("isM802");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("detectedBrand");c.set(obj,key,S("Delux"))?};
if c.truth(B(!c.truth(c.get(this,S("stagesWritten"))?))){{

let _={let obj=this;let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_88=Vec::new();v_v_88.extend(c.items(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_DEFAULT_STAGES")?)?);v_v_88}))?};
}}
let _=c.method(this,S("attachM802Controls"),&[])?;
}}else{if c.truth({let left=B(c.eq(c.get(v_status_87.get(),S("firmwareTag"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_MODEL_INPHIC_IN9")?));if c.truth(left){B(!c.truth(c.get(this,S("isIn9"))?))}else{left}}){{

let _={let obj=this;let key=S("isIn9");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("detectedBrand");c.set(obj,key,S("INPHIC"))?};
if c.truth(B(!c.truth(c.get(this,S("stagesWritten"))?))){{

let _={let obj=this;let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_89=Vec::new();v_v_89.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_DEFAULT_STAGES")?)?);v_v_89}))?};
}}
let _={let obj=this;let key=S("dpiColors");c.set(obj,key,c.list(&{let mut v_v_90=Vec::new();v_v_90.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_DEFAULT_DPI_COLORS")?)?);v_v_90}))?};
let _=c.method(this,S("attachIn9Controls"),&[])?;
}}}
}
Ok(U)
}
// callback @ 353
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEBOUNCE_OPTIONS")?)
}
// callback @ 354
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&{let mut v_v_94=Vec::new();v_v_94.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_SLEEP_OPTIONS")?)?);v_v_94}))
}
// callback @ 355
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_97=Cell::new(U);
store(&v_entry_97,arg(args,0));
Ok(c.get(v_entry_97.get(),S("label"))?)
}
// callback @ 355
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_96,false,Some(this),&[])])?)
}
// callback @ 356
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok({let v_obj_99=c.obj(&[]);c.copy(v_obj_99,c.get(this,S("buttonMappings"))?)?;v_obj_99})
}
// callback @ 357
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok({let v_obj_101=c.obj(&[]);c.copy(v_obj_101,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?)?;v_obj_101})
}
// callback @ 358
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_103=caps[0];
let v_dpi_104=caps[1];


{
let v_status_106=Cell::new(U);
let v_dpiValues_107=Cell::new(U);
let v_enabled_108=Cell::new(U);
let v_active_109=Cell::new(U);
let v_stages_110=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_103)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_103),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_103),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_103),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_106,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_dpiValues_107,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(v_status_106.get(),S("sensor"))?])?);
if c.truth(B(!c.truth(v_dpiValues_107.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Delux sensor 0x"),c.method(c.get(v_status_106.get(),S("sensor"))?,S("toString"),&[D(16.0)])?,S(" has no verified DPI table.")])])?);}
if c.truth(B(!c.truth(c.method(v_dpiValues_107.get(),S("includes"),&[c.val(v_dpi_104)])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),c.val(v_dpi_104),S(" is not supported by this mouse.")])])?);}
store(&v_enabled_108,c.method(c.global("Math"),S("max"),&[c.method(this,S("clampedStageCount"),&[v_status_106.get()])?,c.add(c.val(v_stage_103),D(1.0))])?);
store(&v_active_109,c.method(c.global("Math"),S("min"),&[c.get(v_status_106.get(),S("activeStage"))?,D(c.num(v_enabled_108.get())-c.num(D(1.0)))])?);
store(&v_stages_110,c.list(&{let mut v_v_111=Vec::new();v_v_111.extend(c.items(c.get(this,S("stages"))?)?);v_v_111}));
let _={let obj=v_stages_110.get();let key=c.val(v_stage_103);c.set(obj,key,c.val(v_dpi_104))?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_110.get(),v_active_109.get(),v_enabled_108.get(),c.get(v_status_106.get(),S("sensor"))?])?)?;
return Ok(c.val(v_dpi_104));
}
Ok(U)
}
// callback @ 358
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_103=c.slot(U);
let v_dpi_104=c.slot(U);
c.assign(v_stage_103,arg(args,0));
c.assign(v_dpi_104,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_105,true,Some(this),&[v_stage_103,v_dpi_104])])?)
}
// callback @ 376
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_113=caps[0];


{
let v_status_115=Cell::new(U);
let v_enabled_116=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_113)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_113),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_113),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_113),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_115,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_enabled_116,c.method(this,S("clampedStageCount"),&[v_status_115.get()])?);
if c.truth(B(c.cmp(c.val(v_stage_113),v_enabled_116.get())>=0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),c.add(c.val(v_stage_113),D(1.0)),S(" is not enabled.")])])?);}
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.list(&{let mut v_v_117=Vec::new();v_v_117.extend(c.items(c.get(this,S("stages"))?)?);v_v_117}),c.val(v_stage_113),v_enabled_116.get(),c.get(v_status_115.get(),S("sensor"))?])?)?;
return Ok(c.val(v_stage_113));
}
Ok(U)
}
// callback @ 376
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_113=c.slot(U);
c.assign(v_stage_113,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_114,true,Some(this),&[v_stage_113])])?)
}
// callback @ 388
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_119=caps[0];


{
let v_status_121=Cell::new(U);
let v_active_122=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_119)])?));if !c.truth(left){B(c.cmp(c.val(v_count_119),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_119),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Delux M800 Pro supports 1–"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_121,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_active_122,c.method(c.global("Math"),S("min"),&[c.get(v_status_121.get(),S("activeStage"))?,D(c.num(c.val(v_count_119))-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.list(&{let mut v_v_123=Vec::new();v_v_123.extend(c.items(c.get(this,S("stages"))?)?);v_v_123}),v_active_122.get(),c.val(v_count_119),c.get(v_status_121.get(),S("sensor"))?])?)?;
return Ok(c.val(v_count_119));
}
Ok(U)
}
// callback @ 388
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_119=c.slot(U);
c.assign(v_count_119,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_120,true,Some(this),&[v_count_119])])?)
}
// callback @ 398
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_level_125=caps[0];


{
let v_data_127=Cell::new(U);
store(&v_data_127,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartLiftOffData")?,U,&[c.val(v_level_125)])?);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("liftOff"))?,v_data_127.get()])?)?;
let _={let obj=this;let key=S("lastLiftOffDistance");c.set(obj,key,c.val(v_level_125))?};
return Ok(c.val(v_level_125));
}
Ok(U)
}
// callback @ 398
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_125=c.slot(U);
c.assign(v_level_125,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_126,true,Some(this),&[v_level_125])])?)
}
// callback @ 406
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_129=caps[0];


{
let v_data_131=Cell::new(U);
store(&v_data_131,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDebounceData")?,U,&[c.val(v_ms_129)])?);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("debounce"))?,v_data_131.get()])?)?;
let _={let obj=this;let key=S("lastDebounceMs");c.set(obj,key,c.val(v_ms_129))?};
return Ok(c.val(v_ms_129));
}
Ok(U)
}
// callback @ 406
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_129=c.slot(U);
c.assign(v_ms_129,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_130,true,Some(this),&[v_ms_129])])?)
}
// callback @ 414
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_133=caps[0];


{
let v_data_135=Cell::new(U);
store(&v_data_135,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartSleepData")?,U,&[c.val(v_seconds_133)])?);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("power"))?,v_data_135.get()])?)?;
let _={let obj=this;let key=S("lastSleepTimeout");c.set(obj,key,c.val(v_seconds_133))?};
return Ok(c.val(v_seconds_133));
}
Ok(U)
}
// callback @ 414
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_133=c.slot(U);
c.assign(v_seconds_133,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_134,true,Some(this),&[v_seconds_133])])?)
}
// callback @ 422
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_137=caps[0];
let v_color_138=caps[1];


{
let v_normalized_140=Cell::new(U);
let v_next_141=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_137)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_137),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_137),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_137),D(1.0)),S(".")])])?);
}}
let _=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[c.val(v_color_138)])?;
store(&v_normalized_140,{if c.truth(c.method(c.method(c.val(v_color_138),S("trim"),&[])?,S("startsWith"),&[S("#")])?){c.method(c.method(c.val(v_color_138),S("trim"),&[])?,S("toLowerCase"),&[])?}else{c.concat(&[S("#"),c.method(c.method(c.val(v_color_138),S("trim"),&[])?,S("toLowerCase"),&[])?,S("")])}});
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
store(&v_next_141,c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.get(this,S("dpiColors"))?)?);v_v_142}));
let _={let obj=v_next_141.get();let key=c.val(v_stage_137);c.set(obj,key,v_normalized_140.get())?};
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("dpiColors"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiColorsData")?,U,&[v_next_141.get()])?])?)?;
let _={let obj=this;let key=S("dpiColors");c.set(obj,key,v_next_141.get())?};
return Ok(v_normalized_140.get());
}
Ok(U)
}
// callback @ 422
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_137=c.slot(U);
let v_color_138=c.slot(U);
c.assign(v_stage_137,arg(args,0));
c.assign(v_color_138,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_139,true,Some(this),&[v_stage_137,v_color_138])])?)
}
// callback @ 436
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_144=caps[0];


{
let v_mode_146=Cell::new(U);
let v_selectedColor_147=Cell::new(U);
let v_color_148=Cell::new(U);
let v_brightness_149=Cell::new(U);
let v_speed_150=Cell::new(U);
let v_data_151=Cell::new(U);
let v_trimmedColor_152=Cell::new(U);
let v_normalizedColor_153=Cell::new(U);
if c.truth({let left=c.get(c.val(v_lighting_144),S("zone"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_144),S("zone"))?,S("Mouse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Delux M800 Pro lighting zone \""),c.get(c.val(v_lighting_144),S("zone"))?,S("\".")])])?);
}}
if c.truth({let left=B(!c.truth(c.get(c.val(v_lighting_144),S("mode"))?));if !c.truth(left){B(!c.truth(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_MODES")?,S("includes"),&[c.get(c.val(v_lighting_144),S("mode"))?])?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Delux M800 Pro lighting mode \""),c.call(c.global("String"),U,&[c.get(c.val(v_lighting_144),S("mode"))?])?,S("\".")])])?);
}}
store(&v_mode_146,c.get(c.val(v_lighting_144),S("mode"))?);
store(&v_selectedColor_147,{if c.truth(c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_LIGHTING_COLOR_MODES")?,S("includes"),&[v_mode_146.get()])?){c.get(c.val(v_lighting_144),S("color"))?}else{Null}});
store(&v_color_148,{let left=v_selectedColor_147.get();if left.nil(){c.get(c.get(this,S("lightingState"))?,S("color"))?}else{left}});
store(&v_brightness_149,{let left=c.get(c.val(v_lighting_144),S("brightness"))?;if left.nil(){c.get(c.get(this,S("lightingState"))?,S("brightness"))?}else{left}});
store(&v_speed_150,{let left=c.get(c.val(v_lighting_144),S("speed"))?;if left.nil(){c.get(c.get(this,S("lightingState"))?,S("speed"))?}else{left}});
store(&v_data_151,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartLightingData")?,U,&[c.obj(&[(S("mode"),v_mode_146.get()),
(S("color"),v_color_148.get()),
(S("brightness"),v_brightness_149.get()),
(S("speed"),v_speed_150.get())])])?);
store(&v_trimmedColor_152,c.method(c.method(v_color_148.get(),S("trim"),&[])?,S("toLowerCase"),&[])?);
store(&v_normalizedColor_153,{if c.truth(c.method(v_trimmedColor_152.get(),S("startsWith"),&[S("#")])?){v_trimmedColor_152.get()}else{c.concat(&[S("#"),v_trimmedColor_152.get(),S("")])}});
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("lighting"))?,v_data_151.get()])?)?;
let _={let obj=this;let key=S("lightingState");c.set(obj,key,c.obj(&[(S("mode"),v_mode_146.get()),
(S("color"),v_normalizedColor_153.get()),
(S("brightness"),v_brightness_149.get()),
(S("speed"),v_speed_150.get())]))?};
return Ok(c.method(this,S("buildM802Lighting"),&[])?);
}
Ok(U)
}
// callback @ 436
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_144=c.slot(U);
c.assign(v_lighting_144,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_145,true,Some(this),&[v_lighting_144])])?)
}
// callback @ 474
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_targetButton_159=caps[0];
let v_name_165=Cell::new(U);
store(&v_name_165,arg(args,0));
Ok(B(!c.eq(v_name_165.get(),c.val(v_targetButton_159))))
}
// callback @ 476
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_targetButton_159=caps[0];
let v_next_161=caps[1];
let v_name_171=Cell::new(U);
store(&v_name_171,arg(args,0));
Ok({let left=B(!c.eq(v_name_171.get(),c.val(v_targetButton_159)));if c.truth(left){B(c.eq(c.get(c.val(v_next_161),v_name_171.get())?,S("Left click")))}else{left}})
}
// callback @ 457
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_155=caps[0];
let v_action_156=caps[1];


{
let v_buttonIndex_158=Cell::new(U);
let v_targetButton_159=c.slot(U);
let v_code_160=Cell::new(U);
let v_next_161=c.slot(U);
let v_hasOtherVerifiedLeftClick_162=Cell::new(U);
store(&v_buttonIndex_158,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_155)])?);
if c.truth(B(c.cmp(v_buttonIndex_158.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Delux M800 Pro button \""),c.val(v_button_155),S("\".")])])?);}
c.assign(v_targetButton_159,c.val(v_button_155));
store(&v_code_160,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartM802ButtonActionCode")?,U,&[c.val(v_action_156)])?);
if c.truth(B(!c.truth(v_code_160.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Delux M800 Pro button action \""),c.val(v_action_156),S("\".")])])?);}
c.assign(v_next_161,{let v_obj_163=c.obj(&[]);c.copy(v_obj_163,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_163,c.val(v_targetButton_159),c.val(v_action_156))?;v_obj_163});
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.val(v_next_161)])?,S("includes"),&[S("Left click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
store(&v_hasOtherVerifiedLeftClick_162,c.method(c.list(&{let mut v_v_166=Vec::new();v_v_166.extend(c.items(c.get(this,S("verifiedLeftClickButtons"))?)?);v_v_166}),S("some"),&[c.func(v_callback_164,false,Some(this),&[v_targetButton_159])])?);
if c.truth({let left=B(!c.eq(c.val(v_action_156),S("Left click")));if c.truth(left){B(!c.truth(v_hasOtherVerifiedLeftClick_162.get()))}else{left}}){{
let v_anchor_167=Cell::new(U);
let v_anchorIndex_168=Cell::new(U);
let v_leftClickCode_169=Cell::new(U);
store(&v_anchor_167,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("find"),&[c.func(v_callback_170,false,Some(this),&[v_targetButton_159,v_next_161])])?);
store(&v_anchorIndex_168,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("indexOf"),&[v_anchor_167.get()])?);
store(&v_leftClickCode_169,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartM802ButtonActionCode")?,U,&[S("Left click")])?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_anchorIndex_168.get(),v_leftClickCode_169.get()])?])?)?;
let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_anchor_167.get();c.set(obj,key,S("Left click"))?};
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[v_anchor_167.get()])?;
}}
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("delete"),&[c.val(v_targetButton_159)])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_buttonIndex_158.get(),v_code_160.get()])?])?)?;
if c.truth(B(c.eq(c.val(v_action_156),S("Left click")))){let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[c.val(v_targetButton_159)])?;}
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,c.val(v_next_161))?};
return Ok(c.val(v_action_156));
}
Ok(U)
}
// callback @ 457
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_155=c.slot(U);
let v_action_156=c.slot(U);
c.assign(v_button_155,arg(args,0));
c.assign(v_action_156,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_157,true,Some(this),&[v_button_155,v_action_156])])?)
}
// callback @ 492
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
{let v_index_175=Cell::new(U);store(&v_index_175,D(0.0));'v_loop_174: while c.truth(B(c.cmp(v_index_175.get(),c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("length"))?)<0.0)){c.step()?;'v_loop_174_next: {{
let v_name_176=Cell::new(U);
let v_label_177=Cell::new(U);
let v_code_178=Cell::new(U);
store(&v_name_176,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,v_index_175.get())?);
store(&v_label_177,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?,v_name_176.get())?);
store(&v_code_178,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartM802ButtonActionCode")?,U,&[v_label_177.get()])?);
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("delete"),&[v_name_176.get()])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_index_175.get(),v_code_178.get()])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_179=Cell::new(U);store(&v_error_179,caught);{

if c.truth({let left=B(c.eq(c.get(c.get(this,S("buttonMappings"))?,v_name_176.get())?,S("Left click")));if c.truth(left){B(!c.eq(v_label_177.get(),S("Left click")))}else{left}}){{

let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_name_176.get();c.set(obj,key,v_label_177.get())?};
}}
return Err(v_error_179.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_174;},Flow::Continue=>{break 'v_loop_174_next;}}}
let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_name_176.get();c.set(obj,key,v_label_177.get())?};
if c.truth(B(c.eq(v_label_177.get(),S("Left click")))){let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[v_name_176.get()])?;}
}}let _={let old=v_index_175.get();let new=c.add(old,D(1.0));store(&v_index_175,new);new};}}
}
Ok(U)
}
// callback @ 492
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("run"),&[c.func(v_callback_173,true,Some(this),&[])])?)
}
// callback @ 516
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_181=caps[0];
let v_events_182=caps[1];


{
let v_chunks_184=Cell::new(U);
store(&v_chunks_184,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartMacroChunks")?,U,&[c.val(v_slot_181),c.val(v_events_182)])?);
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
{'v_loop_185: for elem in c.items(v_chunks_184.get())?{c.step()?;let v_chunk_186=Cell::new(U);
let v_data_187=Cell::new(U);let v_v_188=elem;store(&v_chunk_186,c.get(v_v_188,S("chunk"))?);store(&v_data_187,c.get(v_v_188,S("data"))?);'v_loop_185_next: {{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("macro"))?,v_data_187.get(),v_chunk_186.get()])?)?;
}}}}
}
Ok(U)
}
// callback @ 516
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_181=c.slot(U);
let v_events_182=c.slot(U);
c.assign(v_slot_181,arg(args,0));
c.assign(v_events_182,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_183,true,Some(this),&[v_slot_181,v_events_182])])?)
}
// KmartHidClient_attachM802Controls @ 352
fn v_KmartHidClient_attachM802Controls_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("getDebounceOptions");c.set(obj,key,c.func(v_callback_92,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getSleepOptions");c.set(obj,key,c.func(v_callback_93,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getButtonOptions");c.set(obj,key,c.func(v_callback_95,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getButtonMappings");c.set(obj,key,c.func(v_callback_98,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getDefaultButtonMappings");c.set(obj,key,c.func(v_callback_100,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageValue");c.set(obj,key,c.func(v_callback_102,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setActiveDpiStage");c.set(obj,key,c.func(v_callback_112,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageCount");c.set(obj,key,c.func(v_callback_118,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setLiftOffDistance");c.set(obj,key,c.func(v_callback_124,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDebounceTime");c.set(obj,key,c.func(v_callback_128,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setSleepTimeout");c.set(obj,key,c.func(v_callback_132,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageColor");c.set(obj,key,c.func(v_callback_136,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setLighting");c.set(obj,key,c.func(v_callback_143,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setButtonMapping");c.set(obj,key,c.func(v_callback_154,false,Some(this),&[]))?};
let _={let obj=this;let key=S("resetButtonMappings");c.set(obj,key,c.func(v_callback_172,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setM802Macro");c.set(obj,key,c.func(v_callback_180,false,Some(this),&[]))?};
}
Ok(U)
}
// callback @ 526
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_192=Cell::new(U);
store(&v_entry_192,arg(args,0));
Ok(c.get(v_entry_192.get(),S("label"))?)
}
// callback @ 526
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_191,false,Some(this),&[])])?)
}
// callback @ 527
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok({let v_obj_194=c.obj(&[]);c.copy(v_obj_194,c.get(this,S("buttonMappings"))?)?;v_obj_194})
}
// callback @ 528
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok({let v_obj_196=c.obj(&[]);c.copy(v_obj_196,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?)?;v_obj_196})
}
// callback @ 529
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_198=caps[0];
let v_dpi_199=caps[1];


{
let v_status_201=Cell::new(U);
let v_dpiValues_202=Cell::new(U);
let v_enabled_203=Cell::new(U);
let v_active_204=Cell::new(U);
let v_stages_205=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_198)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_198),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_198),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_198),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_201,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_dpiValues_202,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[c.get(v_status_201.get(),S("sensor"))?])?);
if c.truth(B(!c.truth(v_dpiValues_202.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("INPHIC sensor 0x"),c.method(c.get(v_status_201.get(),S("sensor"))?,S("toString"),&[D(16.0)])?,S(" has no verified DPI table.")])])?);}
if c.truth(B(!c.truth(c.method(v_dpiValues_202.get(),S("includes"),&[c.val(v_dpi_199)])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI "),c.val(v_dpi_199),S(" is not supported by this mouse.")])])?);}
store(&v_enabled_203,c.method(c.global("Math"),S("max"),&[c.method(this,S("clampedStageCount"),&[v_status_201.get()])?,c.add(c.val(v_stage_198),D(1.0))])?);
store(&v_active_204,c.method(c.global("Math"),S("min"),&[c.get(v_status_201.get(),S("activeStage"))?,D(c.num(v_enabled_203.get())-c.num(D(1.0)))])?);
store(&v_stages_205,c.list(&{let mut v_v_206=Vec::new();v_v_206.extend(c.items(c.get(this,S("stages"))?)?);v_v_206}));
let _={let obj=v_stages_205.get();let key=c.val(v_stage_198);c.set(obj,key,c.val(v_dpi_199))?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_205.get(),v_active_204.get(),v_enabled_203.get(),c.get(v_status_201.get(),S("sensor"))?])?)?;
return Ok(c.val(v_dpi_199));
}
Ok(U)
}
// callback @ 529
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_198=c.slot(U);
let v_dpi_199=c.slot(U);
c.assign(v_stage_198,arg(args,0));
c.assign(v_dpi_199,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_200,true,Some(this),&[v_stage_198,v_dpi_199])])?)
}
// callback @ 547
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_208=caps[0];


{
let v_status_210=Cell::new(U);
let v_enabled_211=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_208)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_208),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_208),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_208),D(1.0)),S(".")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_210,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_enabled_211,c.method(this,S("clampedStageCount"),&[v_status_210.get()])?);
if c.truth(B(c.cmp(c.val(v_stage_208),v_enabled_211.get())>=0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),c.add(c.val(v_stage_208),D(1.0)),S(" is not enabled.")])])?);}
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.list(&{let mut v_v_212=Vec::new();v_v_212.extend(c.items(c.get(this,S("stages"))?)?);v_v_212}),c.val(v_stage_208),v_enabled_211.get(),c.get(v_status_210.get(),S("sensor"))?])?)?;
return Ok(c.val(v_stage_208));
}
Ok(U)
}
// callback @ 547
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_208=c.slot(U);
c.assign(v_stage_208,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_209,true,Some(this),&[v_stage_208])])?)
}
// callback @ 559
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_214=caps[0];


{
let v_status_216=Cell::new(U);
let v_active_217=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_214)])?));if !c.truth(left){B(c.cmp(c.val(v_count_214),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_214),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("INPHIC IN9 supports 1–"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
store(&v_status_216,c.wait(c.method(this,S("requireLinked"),&[])?)?);
store(&v_active_217,c.method(c.global("Math"),S("min"),&[c.get(v_status_216.get(),S("activeStage"))?,D(c.num(c.val(v_count_214))-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[c.list(&{let mut v_v_218=Vec::new();v_v_218.extend(c.items(c.get(this,S("stages"))?)?);v_v_218}),v_active_217.get(),c.val(v_count_214),c.get(v_status_216.get(),S("sensor"))?])?)?;
return Ok(c.val(v_count_214));
}
Ok(U)
}
// callback @ 559
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_214=c.slot(U);
c.assign(v_count_214,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_215,true,Some(this),&[v_count_214])])?)
}
// callback @ 569
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_220=caps[0];
let v_color_221=caps[1];


{
let v_normalized_223=Cell::new(U);
let v_next_224=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_220)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_220),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_220),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_220),D(1.0)),S(".")])])?);
}}
let _=c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartParseHexColor")?,U,&[c.val(v_color_221)])?;
store(&v_normalized_223,{if c.truth(c.method(c.method(c.val(v_color_221),S("trim"),&[])?,S("startsWith"),&[S("#")])?){c.method(c.method(c.val(v_color_221),S("trim"),&[])?,S("toLowerCase"),&[])?}else{c.concat(&[S("#"),c.method(c.method(c.val(v_color_221),S("trim"),&[])?,S("toLowerCase"),&[])?,S("")])}});
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
store(&v_next_224,c.list(&{let mut v_v_225=Vec::new();v_v_225.extend(c.items(c.get(this,S("dpiColors"))?)?);v_v_225}));
let _={let obj=v_next_224.get();let key=c.val(v_stage_220);c.set(obj,key,v_normalized_223.get())?};
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("dpiColors"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiColorsData")?,U,&[v_next_224.get()])?])?)?;
let _={let obj=this;let key=S("dpiColors");c.set(obj,key,v_next_224.get())?};
return Ok(v_normalized_223.get());
}
Ok(U)
}
// callback @ 569
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_220=c.slot(U);
let v_color_221=c.slot(U);
c.assign(v_stage_220,arg(args,0));
c.assign(v_color_221,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_222,true,Some(this),&[v_stage_220,v_color_221])])?)
}
// callback @ 583
fn v_callback_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_227=caps[0];


{
let v_mode_229=Cell::new(U);
let v_selectedColor_230=Cell::new(U);
let v_color_231=Cell::new(U);
let v_brightness_232=Cell::new(U);
let v_speed_233=Cell::new(U);
let v_data_234=Cell::new(U);
let v_trimmedColor_235=Cell::new(U);
let v_normalizedColor_236=Cell::new(U);
if c.truth({let left=c.get(c.val(v_lighting_227),S("zone"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_227),S("zone"))?,S("Mouse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown INPHIC IN9 lighting zone \""),c.get(c.val(v_lighting_227),S("zone"))?,S("\".")])])?);
}}
if c.truth({let left=B(!c.truth(c.get(c.val(v_lighting_227),S("mode"))?));if !c.truth(left){B(!c.truth(c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_LIGHTING_MODES")?,S("includes"),&[c.get(c.val(v_lighting_227),S("mode"))?])?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported INPHIC IN9 lighting mode \""),c.call(c.global("String"),U,&[c.get(c.val(v_lighting_227),S("mode"))?])?,S("\".")])])?);
}}
store(&v_mode_229,c.get(c.val(v_lighting_227),S("mode"))?);
store(&v_selectedColor_230,{if c.truth(c.method(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"IN9_LIGHTING_COLOR_MODES")?,S("includes"),&[v_mode_229.get()])?){c.get(c.val(v_lighting_227),S("color"))?}else{Null}});
store(&v_color_231,{let left=v_selectedColor_230.get();if left.nil(){c.get(c.get(this,S("in9LightingState"))?,S("color"))?}else{left}});
store(&v_brightness_232,{let left=c.get(c.val(v_lighting_227),S("brightness"))?;if left.nil(){{if c.truth(B(c.eq(v_mode_229.get(),S("Static")))){D(100.0)}else{c.get(c.get(this,S("in9LightingState"))?,S("brightness"))?}}}else{left}});
store(&v_speed_233,{let left=c.get(c.val(v_lighting_227),S("speed"))?;if left.nil(){c.get(c.get(this,S("in9LightingState"))?,S("speed"))?}else{left}});
store(&v_data_234,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartIn9LightingData")?,U,&[c.obj(&[(S("mode"),v_mode_229.get()),
(S("color"),v_color_231.get()),
(S("brightness"),v_brightness_232.get()),
(S("speed"),v_speed_233.get())])])?);
store(&v_trimmedColor_235,c.method(c.method(v_color_231.get(),S("trim"),&[])?,S("toLowerCase"),&[])?);
store(&v_normalizedColor_236,{if c.truth(c.method(v_trimmedColor_235.get(),S("startsWith"),&[S("#")])?){v_trimmedColor_235.get()}else{c.concat(&[S("#"),v_trimmedColor_235.get(),S("")])}});
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("lighting"))?,v_data_234.get()])?)?;
let _={let obj=this;let key=S("in9LightingState");c.set(obj,key,c.obj(&[(S("mode"),v_mode_229.get()),
(S("color"),v_normalizedColor_236.get()),
(S("brightness"),v_brightness_232.get()),
(S("speed"),v_speed_233.get())]))?};
return Ok(c.method(this,S("buildIn9Lighting"),&[])?);
}
Ok(U)
}
// callback @ 583
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_227=c.slot(U);
c.assign(v_lighting_227,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_228,true,Some(this),&[v_lighting_227])])?)
}
// callback @ 618
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_targetButton_242=caps[0];
let v_name_248=Cell::new(U);
store(&v_name_248,arg(args,0));
Ok(B(!c.eq(v_name_248.get(),c.val(v_targetButton_242))))
}
// callback @ 620
fn v_callback_253(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_targetButton_242=caps[0];
let v_next_244=caps[1];
let v_name_254=Cell::new(U);
store(&v_name_254,arg(args,0));
Ok({let left=B(!c.eq(v_name_254.get(),c.val(v_targetButton_242)));if c.truth(left){B(c.eq(c.get(c.val(v_next_244),v_name_254.get())?,S("Left click")))}else{left}})
}
// callback @ 604
fn v_callback_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_238=caps[0];
let v_action_239=caps[1];


{
let v_buttonIndex_241=Cell::new(U);
let v_targetButton_242=c.slot(U);
let v_code_243=Cell::new(U);
let v_next_244=c.slot(U);
let v_hasOtherVerifiedLeftClick_245=Cell::new(U);
store(&v_buttonIndex_241,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_238)])?);
if c.truth(B(c.cmp(v_buttonIndex_241.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown INPHIC IN9 button \""),c.val(v_button_238),S("\".")])])?);}
c.assign(v_targetButton_242,c.val(v_button_238));
store(&v_code_243,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartIn9ButtonActionCode")?,U,&[c.val(v_action_239)])?);
if c.truth(B(!c.truth(v_code_243.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported INPHIC IN9 button action \""),c.val(v_action_239),S("\".")])])?);}
c.assign(v_next_244,{let v_obj_246=c.obj(&[]);c.copy(v_obj_246,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_246,c.val(v_targetButton_242),c.val(v_action_239))?;v_obj_246});
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.val(v_next_244)])?,S("includes"),&[S("Left click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
store(&v_hasOtherVerifiedLeftClick_245,c.method(c.list(&{let mut v_v_249=Vec::new();v_v_249.extend(c.items(c.get(this,S("verifiedLeftClickButtons"))?)?);v_v_249}),S("some"),&[c.func(v_callback_247,false,Some(this),&[v_targetButton_242])])?);
if c.truth({let left=B(!c.eq(c.val(v_action_239),S("Left click")));if c.truth(left){B(!c.truth(v_hasOtherVerifiedLeftClick_245.get()))}else{left}}){{
let v_anchor_250=Cell::new(U);
let v_anchorIndex_251=Cell::new(U);
let v_leftClickCode_252=Cell::new(U);
store(&v_anchor_250,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("find"),&[c.func(v_callback_253,false,Some(this),&[v_targetButton_242,v_next_244])])?);
store(&v_anchorIndex_251,c.method(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("indexOf"),&[v_anchor_250.get()])?);
store(&v_leftClickCode_252,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartIn9ButtonActionCode")?,U,&[S("Left click")])?);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_anchorIndex_251.get(),v_leftClickCode_252.get()])?])?)?;
let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_anchor_250.get();c.set(obj,key,S("Left click"))?};
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[v_anchor_250.get()])?;
}}
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("delete"),&[c.val(v_targetButton_242)])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_buttonIndex_241.get(),v_code_243.get()])?])?)?;
if c.truth(B(c.eq(c.val(v_action_239),S("Left click")))){let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[c.val(v_targetButton_242)])?;}
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,c.val(v_next_244))?};
return Ok(c.val(v_action_239));
}
Ok(U)
}
// callback @ 604
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_238=c.slot(U);
let v_action_239=c.slot(U);
c.assign(v_button_238,arg(args,0));
c.assign(v_action_239,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_240,true,Some(this),&[v_button_238,v_action_239])])?)
}
// callback @ 634
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
{let v_index_258=Cell::new(U);store(&v_index_258,D(0.0));'v_loop_257: while c.truth(B(c.cmp(v_index_258.get(),c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,S("length"))?)<0.0)){c.step()?;'v_loop_257_next: {{
let v_name_259=Cell::new(U);
let v_label_260=Cell::new(U);
let v_code_261=Cell::new(U);
store(&v_name_259,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_BUTTON_NAMES")?,v_index_258.get())?);
store(&v_label_260,c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?,v_name_259.get())?);
store(&v_code_261,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartIn9ButtonActionCode")?,U,&[v_label_260.get()])?);
let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("delete"),&[v_name_259.get()])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("buttons"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartButtonMappingData")?,U,&[v_index_258.get(),v_code_261.get()])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_262=Cell::new(U);store(&v_error_262,caught);{

if c.truth({let left=B(c.eq(c.get(c.get(this,S("buttonMappings"))?,v_name_259.get())?,S("Left click")));if c.truth(left){B(!c.eq(v_label_260.get(),S("Left click")))}else{left}}){{

let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_name_259.get();c.set(obj,key,v_label_260.get())?};
}}
return Err(v_error_262.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_257;},Flow::Continue=>{break 'v_loop_257_next;}}}
let _={let obj=c.get(this,S("buttonMappings"))?;let key=v_name_259.get();c.set(obj,key,v_label_260.get())?};
if c.truth(B(c.eq(v_label_260.get(),S("Left click")))){let _=c.method(c.get(this,S("verifiedLeftClickButtons"))?,S("add"),&[v_name_259.get()])?;}
}}let _={let old=v_index_258.get();let new=c.add(old,D(1.0));store(&v_index_258,new);new};}}
}
Ok(U)
}
// callback @ 634
fn v_callback_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("run"),&[c.func(v_callback_256,true,Some(this),&[])])?)
}
// callback @ 656
fn v_callback_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_264=caps[0];


{

let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("motionWakeup"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartMotionWakeData")?,U,&[c.val(v_enabled_264)])?])?)?;
return Ok(c.val(v_enabled_264));
}
Ok(U)
}
// callback @ 656
fn v_callback_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_264=c.slot(U);
c.assign(v_enabled_264,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_265,true,Some(this),&[v_enabled_264])])?)
}
// callback @ 662
fn v_callback_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_267=caps[0];


{

let _=c.method(this,S("requireVerifiedPath"),&[])?;
let _=c.wait(c.method(this,S("requireLinked"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("power"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartSleepData")?,U,&[D(c.num(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_DEFAULT_SLEEP_MINUTES")?)*c.num(D(60.0))),c.val(v_enabled_267)])?])?)?;
return Ok(c.val(v_enabled_267));
}
Ok(U)
}
// callback @ 662
fn v_callback_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_267=c.slot(U);
c.assign(v_enabled_267,arg(args,0));
Ok(c.method(this,S("run"),&[c.func(v_callback_268,true,Some(this),&[v_enabled_267])])?)
}
// KmartHidClient_attachIn9Controls @ 525
fn v_KmartHidClient_attachIn9Controls_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("getButtonOptions");c.set(obj,key,c.func(v_callback_190,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getButtonMappings");c.set(obj,key,c.func(v_callback_193,false,Some(this),&[]))?};
let _={let obj=this;let key=S("getDefaultButtonMappings");c.set(obj,key,c.func(v_callback_195,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageValue");c.set(obj,key,c.func(v_callback_197,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setActiveDpiStage");c.set(obj,key,c.func(v_callback_207,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageCount");c.set(obj,key,c.func(v_callback_213,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setDpiStageColor");c.set(obj,key,c.func(v_callback_219,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setLighting");c.set(obj,key,c.func(v_callback_226,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setButtonMapping");c.set(obj,key,c.func(v_callback_237,false,Some(this),&[]))?};
let _={let obj=this;let key=S("resetButtonMappings");c.set(obj,key,c.func(v_callback_255,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setMotionWake");c.set(obj,key,c.func(v_callback_263,false,Some(this),&[]))?};
let _={let obj=this;let key=S("setLightsOffWhileMoving");c.set(obj,key,c.func(v_callback_266,false,Some(this),&[]))?};
}
Ok(U)
}
// KmartHidClient_buildIn9Lighting @ 669
fn v_KmartHidClient_buildIn9Lighting_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&{let mut v_v_270=Vec::new();v_v_270.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_IN9_LIGHTING_MODES")?)?);v_v_270})),
(S("mode"),c.get(c.get(this,S("in9LightingState"))?,S("mode"))?),
(S("color"),c.get(c.get(this,S("in9LightingState"))?,S("color"))?),
(S("color2"),Null),
(S("colorModes"),c.list(&{let mut v_v_271=Vec::new();v_v_271.extend(c.items(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"IN9_LIGHTING_COLOR_MODES")?)?);v_v_271})),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing Loop"),S("Neon")])),
(S("speeds"),c.list(&{let mut v_v_272=Vec::new();v_v_272.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_SPEEDS")?)?);v_v_272})),
(S("speed"),c.get(c.get(this,S("in9LightingState"))?,S("speed"))?),
(S("brightness"),c.get(c.get(this,S("in9LightingState"))?,S("brightness"))?),
(S("brightnessLevels"),c.list(&{let mut v_v_273=Vec::new();v_v_273.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_BRIGHTNESS_LEVELS")?)?);v_v_273})),
(S("writeOnly"),B(true))]));
}
Ok(U)
}
// KmartHidClient_buildM802Lighting @ 686
fn v_KmartHidClient_buildM802Lighting_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&{let mut v_v_275=Vec::new();v_v_275.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_MODES")?)?);v_v_275})),
(S("mode"),c.get(c.get(this,S("lightingState"))?,S("mode"))?),
(S("color"),c.get(c.get(this,S("lightingState"))?,S("color"))?),
(S("color2"),Null),
(S("colorModes"),c.list(&{let mut v_v_276=Vec::new();v_v_276.extend(c.items(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"M802_LIGHTING_COLOR_MODES")?)?);v_v_276})),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single"),S("Cycling"),S("Neon"),S("Wave")])),
(S("speeds"),c.list(&{let mut v_v_277=Vec::new();v_v_277.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_SPEEDS")?)?);v_v_277})),
(S("speed"),c.get(c.get(this,S("lightingState"))?,S("speed"))?),
(S("brightness"),c.get(c.get(this,S("lightingState"))?,S("brightness"))?),
(S("brightnessLevels"),c.list(&{let mut v_v_278=Vec::new();v_v_278.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_LIGHTING_BRIGHTNESS_LEVELS")?)?);v_v_278})),
(S("writeOnly"),B(true))]));
}
Ok(U)
}
// KmartHidClient_clampedStageCount @ 703
fn v_KmartHidClient_clampedStageCount_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_280=Cell::new(U);
store(&v_status_280,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(c.get(v_status_280.get(),S("enabledStageCount"))?,D(1.0))>=0.0);if c.truth(left){B(c.cmp(c.get(v_status_280.get(),S("enabledStageCount"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?)<=0.0)}else{left}}){c.get(v_status_280.get(),S("enabledStageCount"))?}else{{if c.truth(c.get(this,S("isM802"))?){D(5.0)}else{c.load("m_kmart_index",super::m_kmart_index::init,"KMART_DPI_STAGE_COUNT")?}}}});
}
Ok(U)
}
// KmartHidClient_writeDpiTable @ 708
fn v_KmartHidClient_writeDpiTable_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_282=Cell::new(U);
let v_activeStage_283=Cell::new(U);
let v_enabled_284=Cell::new(U);
let v_sensor_285=Cell::new(U);
store(&v_stages_282,arg(args,0));
store(&v_activeStage_283,arg(args,1));
store(&v_enabled_284,arg(args,2));
store(&v_sensor_285,arg(args,3));
{
let v_confirmed_286=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiValuesForSensor")?,U,&[v_sensor_285.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("detectedBrand"))?,S(" sensor 0x"),c.method(v_sensor_285.get(),S("toString"),&[D(16.0)])?,S(" has no verified DPI table.")])])?);
}}
let _={let obj=this;let key=S("stagesWritten");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("stagesUncertain");c.set(obj,key,B(true))?};
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("dpiStages"))?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDpiStagesData")?,U,&[v_stages_282.get(),v_activeStage_283.get(),v_enabled_284.get(),v_sensor_285.get()])?])?)?;
store(&v_confirmed_286,c.wait(c.method(this,S("queryStatus"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_286.get(),S("activeStage"))?,v_activeStage_283.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_286.get(),S("enabledStageCount"))?,v_enabled_284.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("detectedBrand"))?,S(" DPI-stage write did not persist.")])])?);
}}
let _={let obj=this;let key=S("stages");c.set(obj,key,v_stages_282.get())?};
let _={let obj=this;let key=S("stagesWritten");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("stagesUncertain");c.set(obj,key,B(false))?};
}
Ok(U)
}
// KmartHidClient_requireVerifiedPath @ 728
fn v_KmartHidClient_requireVerifiedPath_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_WIRED_PRODUCT_ID")?))){{

return Err(c.new_(c.global("Error"),&[S("Changes over the USB cable are not verified yet; connect through the 2.4 GHz receiver.")])?);
}}
}
Ok(U)
}
// KmartHidClient_requireLinked @ 733
fn v_KmartHidClient_requireLinked_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_289=Cell::new(U);
store(&v_status_289,c.wait(c.method(this,S("queryStatus"),&[])?)?);
if c.truth({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_RECEIVER_PRODUCT_ID")?));if c.truth(left){B(!c.truth(c.get(v_status_289.get(),S("linked"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse is asleep. Move it, then try again.")])?);}
return Ok(v_status_289.get());
}
Ok(U)
}
// KmartHidClient_queryStatus @ 740
fn v_KmartHidClient_queryStatus_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let v_attempt_292=Cell::new(U);store(&v_attempt_292,D(0.0));'v_loop_291: while c.truth(B(c.cmp(v_attempt_292.get(),c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"STATUS_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_291_next: {{
let v_sequence_293=Cell::new(U);
let v_payload_294=Cell::new(U);
store(&v_sequence_293,c.method(this,S("nextSequence"),&[])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_ID")?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartRequest")?,U,&[c.get(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_COMMAND")?,S("status"))?,v_sequence_293.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"sleep")?,U,&[c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"READ_PAUSE_MS")?])?)?;
store(&v_payload_294,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartPayload")?,U,&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_ID")?])?)?])?);
if c.truth({let left=B(c.eq(c.get(v_payload_294.get(),D(3.0))?,v_sequence_293.get()));if c.truth(left){{let left=B(!c.eq(c.get(v_payload_294.get(),D(4.0))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_payload_294.get(),D(5.0))?,D(0.0)))}else{left}}}else{left}}){{

return Ok(c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartDecodeStatus")?,U,&[v_payload_294.get()])?);
}}
}}let _={let old=v_attempt_292.get();let new=c.add(old,D(1.0));store(&v_attempt_292,new);new};}}
return Err(c.new_(c.global("Error"),&[S("Kmart status reply did not match the request.")])?);
}
Ok(U)
}
// KmartHidClient_write @ 758
fn v_KmartHidClient_write_295(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_296=Cell::new(U);
let v_data_297=Cell::new(U);
let v_chunk_298=Cell::new(U);
store(&v_command_296,arg(args,0));
store(&v_data_297,arg(args,1));
let v_v_299=arg(args,2);store(&v_chunk_298,if v_v_299.undef(){D(1.0)}else{v_v_299});
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_kmart_index",super::m_kmart_index::init,"KMART_REPORT_ID")?,c.call(c.load("m_kmart_index",super::m_kmart_index::init,"kmartRequest")?,U,&[v_command_296.get(),c.method(this,S("nextSequence"),&[])?,v_data_297.get(),B(true),v_chunk_298.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"sleep")?,U,&[c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"WRITE_PAUSE_MS")?])?)?;
}
Ok(U)
}
// KmartHidClient_nextSequence @ 763
fn v_KmartHidClient_nextSequence_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("sequence");c.set(obj,key,D((c.int(c.add(c.get(this,S("sequence"))?,D(1.0)))&c.int(D(255.0)))as f64))?};
return Ok(c.get(this,S("sequence"))?);
}
Ok(U)
}
// callback @ 769
fn v_callback_304(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 769
fn v_callback_305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// KmartHidClient_run @ 767
fn v_KmartHidClient_run_301(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_302=Cell::new(U);
store(&v_action_302,arg(args,0));
{
let v_result_303=Cell::new(U);
store(&v_result_303,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_302.get(),v_action_302.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_303.get(),S("then"),&[c.func(v_callback_304,false,Some(this),&[]),c.func(v_callback_305,false,Some(this),&[])])?)?};
return Ok(v_result_303.get());
}
Ok(U)
}
// KmartHidClient_fields @ 0
fn v_KmartHidClient_fields_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("sequence");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_307=Vec::new();v_v_307.extend(c.items(c.load("m_drivers_kmart_hid",super::m_drivers_kmart_hid::init,"DEFAULT_STAGES")?)?);v_v_307}))?};
let _={let obj=this;let key=S("stagesWritten");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("stagesUncertain");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("detectedBrand");c.set(obj,key,S("Kmart"))?};
let _={let obj=this;let key=S("isM802");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("isIn9");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("sensor");c.set(obj,key,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_SENSOR_PMW3325")?)?};
let _={let obj=this;let key=S("lastPollingRateHz");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastLiftOffDistance");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastDebounceMs");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastSleepTimeout");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiColors");c.set(obj,key,c.list(&{let mut v_v_308=Vec::new();v_v_308.extend(c.items(c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_DPI_COLORS")?)?);v_v_308}))?};
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_309=c.obj(&[]);c.copy(v_obj_309,c.load("m_kmart_index",super::m_kmart_index::init,"KMART_M802_DEFAULT_BUTTONS")?)?;v_obj_309})?};
let _={let obj=this;let key=S("verifiedLeftClickButtons");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lightingState");c.set(obj,key,c.obj(&[(S("mode"),S("Static")),
(S("color"),S("#ff0000")),
(S("brightness"),D(100.0)),
(S("speed"),D(2.0))]))?};
let _={let obj=this;let key=S("in9LightingState");c.set(obj,key,c.obj(&[(S("mode"),Null),
(S("color"),S("#ff00ff")),
(S("brightness"),D(50.0)),
(S("speed"),D(2.0))]))?};
let _={let obj=this;let key=S("getDebounceOptions");c.set(obj,key,U)?};
let _={let obj=this;let key=S("getSleepOptions");c.set(obj,key,U)?};
let _={let obj=this;let key=S("getButtonOptions");c.set(obj,key,U)?};
let _={let obj=this;let key=S("getButtonMappings");c.set(obj,key,U)?};
let _={let obj=this;let key=S("getDefaultButtonMappings");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setDpiStageValue");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setActiveDpiStage");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setDpiStageCount");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setDpiStageColor");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setLiftOffDistance");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setDebounceTime");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setSleepTimeout");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setButtonMapping");c.set(obj,key,U)?};
let _={let obj=this;let key=S("resetButtonMappings");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setM802Macro");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setMotionWake");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setLightsOffWhileMoving");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setLighting");c.set(obj,key,U)?};
}
Ok(U)
}
