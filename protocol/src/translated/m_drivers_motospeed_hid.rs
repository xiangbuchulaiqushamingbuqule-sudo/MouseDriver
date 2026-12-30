// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/motospeed/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_motospeed_hid","hasControlCollection",c.func(v_hasControlCollection_1,false,None,&[]));
c.define("m_drivers_motospeed_hid","outputReportLength",c.func(v_outputReportLength_11,false,None,&[]));
c.define("m_drivers_motospeed_hid","LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Spectrum")]));
c.define("m_drivers_motospeed_hid","MotospeedHidClient",{let class=c.class("MotospeedHidClient",U,c.func(v_MotospeedHidClient_fields_174,false,None,&[]),c.func(v_MotospeedHidClient_constructor_23,false,None,&[]),&[(true,false,"isSupported",c.func(v_MotospeedHidClient_isSupported_27,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_MotospeedHidClient_pollIntervalMs_31,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_MotospeedHidClient_getDpiOptions_32,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_MotospeedHidClient_getSupportedPollingRates_36,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_MotospeedHidClient_getSleepOptions_38,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_MotospeedHidClient_getDebounceMaxMs_42,false,None,&[])),
(false,false,"open",c.func(v_MotospeedHidClient_open_43,true,None,&[])),
(false,false,"close",c.func(v_MotospeedHidClient_close_44,true,None,&[])),
(false,false,"startNotifications",c.func(v_MotospeedHidClient_startNotifications_47,true,None,&[])),
(false,false,"readSettings",c.func(v_MotospeedHidClient_readSettings_49,true,None,&[])),
(false,false,"readStatus",c.func(v_MotospeedHidClient_readStatus_51,true,None,&[])),
(false,false,"setDpi",c.func(v_MotospeedHidClient_setDpi_54,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_MotospeedHidClient_setDpiStageValue_59,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_MotospeedHidClient_setActiveDpiStage_65,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_MotospeedHidClient_setDpiStageCount_69,true,None,&[])),
(false,false,"setPollingRate",c.func(v_MotospeedHidClient_setPollingRate_73,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_MotospeedHidClient_setDebounceTime_77,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_MotospeedHidClient_setSleepTimeout_81,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_MotospeedHidClient_setLiftOffDistance_85,true,None,&[])),
(false,false,"setMotionSync",c.func(v_MotospeedHidClient_setMotionSync_87,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_MotospeedHidClient_setAngleSnapping_89,true,None,&[])),
(false,false,"setRippleControl",c.func(v_MotospeedHidClient_setRippleControl_91,true,None,&[])),
(false,false,"setInvertScroll",c.func(v_MotospeedHidClient_setInvertScroll_93,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_MotospeedHidClient_setPerformanceMode_95,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_MotospeedHidClient_setButtonMapping_97,true,None,&[])),
(false,false,"setLighting",c.func(v_MotospeedHidClient_setLighting_102,true,None,&[])),
(false,false,"updateDpi",c.func(v_MotospeedHidClient_updateDpi_116,true,None,&[])),
(false,false,"updateGeneral",c.func(v_MotospeedHidClient_updateGeneral_125,true,None,&[])),
(false,false,"writeVerified",c.func(v_MotospeedHidClient_writeVerified_134,true,None,&[])),
(false,false,"confirm",c.func(v_MotospeedHidClient_confirm_138,true,None,&[])),
(false,false,"send",c.func(v_MotospeedHidClient_send_141,true,None,&[])),
(false,false,"readSettingsDirect",c.func(v_MotospeedHidClient_readSettingsDirect_145,false,None,&[])),
(false,false,"run",c.func(v_MotospeedHidClient_run_167,true,None,&[]))]);class});
Ok(U)
}
// callback @ 377
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_6=Cell::new(U);
store(&v_r_6,arg(args,0));
Ok(B(c.eq(c.get(v_r_6.get(),S("reportId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_INPUT_REPORT_ID")?)))
}
// callback @ 378
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_8=Cell::new(U);
store(&v_r_8,arg(args,0));
Ok(B(c.eq(c.get(v_r_8.get(),S("reportId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_SETTINGS_REPORT_ID")?)))
}
// callback @ 379
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_10=Cell::new(U);
store(&v_r_10,arg(args,0));
Ok(B(c.eq(c.get(v_r_10.get(),S("reportId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?)))
}
// callback @ 376
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_4.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_4.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 375
fn v_hasControlCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 385
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_13=caps[0];
let v_candidate_19=Cell::new(U);
store(&v_candidate_19,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_19.get(),S("reportId"))?,c.val(v_reportId_13))))
}
// callback @ 387
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_21=Cell::new(U);
let v_item_22=Cell::new(U);
store(&v_bits_21,arg(args,0));
store(&v_item_22,arg(args,1));
Ok(c.add(v_bits_21.get(),D(c.num(c.get(v_item_22.get(),S("reportSize"))?)*c.num(c.get(v_item_22.get(),S("reportCount"))?))))
}
// outputReportLength @ 382
fn v_outputReportLength_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_12=Cell::new(U);
let v_reportId_13=c.slot(U);
store(&v_collections_12,arg(args,0));
c.assign(v_reportId_13,arg(args,1));
{

{'v_loop_14: for elem in c.items(v_collections_12.get())?{c.step()?;let v_collection_15=Cell::new(U);store(&v_collection_15,elem);'v_loop_14_next: {{
let v_nested_16=Cell::new(U);
if c.truth(B(c.eq(c.get(v_collection_15.get(),S("usagePage"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_USAGE_PAGE")?))){{
let v_report_17=Cell::new(U);
store(&v_report_17,c.method(c.get(v_collection_15.get(),S("outputReports"))?,S("find"),&[c.func(v_callback_18,false,Some(this),&[v_reportId_13])])?);
if c.truth(v_report_17.get()){return Ok(D(c.num(c.method(c.get(v_report_17.get(),S("items"))?,S("reduce"),&[c.func(v_callback_20,false,Some(this),&[]),D(0.0)])?)/c.num(D(8.0))));}
}}
store(&v_nested_16,c.call(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"outputReportLength")?,U,&[c.get(v_collection_15.get(),S("children"))?,c.val(v_reportId_13)])?);
if c.truth(v_nested_16.get()){return Ok(v_nested_16.get());}
}}}}
return Ok(D(0.0));
}
Ok(U)
}
// MotospeedHidClient_constructor @ 30
fn v_MotospeedHidClient_constructor_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_24=Cell::new(U);
let v_timeoutMs_25=Cell::new(U);
store(&v_device_24,arg(args,0));
let v_v_26=arg(args,1);store(&v_timeoutMs_25,if v_v_26.undef(){D(2000.0)}else{v_v_26});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_24.get())?};
let _={let obj=this;let key=S("timeoutMs");c.set(obj,key,v_timeoutMs_25.get())?};
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_timeoutMs_25.get()])?));if !c.truth(left){B(c.cmp(v_timeoutMs_25.get(),D(0.0))<=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Timeout must be positive.")])?);
}}
}
Ok(U)
}
// callback @ 39
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_device_28=caps[0];
let v_product_30=Cell::new(U);
store(&v_product_30,arg(args,0));
Ok(B(c.eq(c.get(v_product_30.get(),S("productId"))?,c.get(c.val(v_device_28),S("productId"))?)))
}
// MotospeedHidClient_isSupported @ 37
fn v_MotospeedHidClient_isSupported_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_28=c.slot(U);
c.assign(v_device_28,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(c.val(v_device_28),S("vendorId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_PRODUCTS")?,S("some"),&[c.func(v_callback_29,false,Some(this),&[v_device_28])])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"hasControlCollection")?,U,&[c.get(c.val(v_device_28),S("collections"))?])?}else{left}});
}
Ok(U)
}
// MotospeedHidClient_pollIntervalMs @ 42
fn v_MotospeedHidClient_pollIntervalMs_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// callback @ 46
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___34=Cell::new(U);
let v_i_35=Cell::new(U);
store(&v___34,arg(args,0));
store(&v_i_35,arg(args,1));
Ok(D(c.num(c.add(v_i_35.get(),D(1.0)))*c.num(D(100.0))))
}
// MotospeedHidClient_getDpiOptions @ 45
fn v_MotospeedHidClient_getDpiOptions_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(260.0))]),c.func(v_callback_33,false,Some(this),&[])])?);
}
Ok(U)
}
// MotospeedHidClient_getSupportedPollingRates @ 48
fn v_MotospeedHidClient_getSupportedPollingRates_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_POLLING_RATES")?)?);v_v_37}));
}
Ok(U)
}
// callback @ 52
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___40=Cell::new(U);
let v_i_41=Cell::new(U);
store(&v___40,arg(args,0));
store(&v_i_41,arg(args,1));
Ok(D(c.num(c.add(v_i_41.get(),D(1.0)))*c.num(D(60.0))))
}
// MotospeedHidClient_getSleepOptions @ 51
fn v_MotospeedHidClient_getSleepOptions_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(60.0))]),c.func(v_callback_39,false,Some(this),&[])])?);
}
Ok(U)
}
// MotospeedHidClient_getDebounceMaxMs @ 54
fn v_MotospeedHidClient_getDebounceMaxMs_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(20.0));
}
Ok(U)
}
// MotospeedHidClient_open @ 57
fn v_MotospeedHidClient_open_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"MotospeedHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Motospeed X6 control interface.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}}
}
Ok(U)
}
// callback @ 68
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MotospeedHidClient_close @ 65
fn v_MotospeedHidClient_close_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
let _='v_opt_45: {{let recv=this;let meth={let optional=c.get(recv,S("cancelRead"))?;if optional.nil(){break 'v_opt_45 U;}optional};c.call(meth,recv,&[])?}};
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[])])?)?;
}
Ok(U)
}
// MotospeedHidClient_startNotifications @ 73
fn v_MotospeedHidClient_startNotifications_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_48=Cell::new(U);
store(&v__onChange_48,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 77
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.method(this,S("readSettingsDirect"),&[])?);
}
Ok(U)
}
// MotospeedHidClient_readSettings @ 76
fn v_MotospeedHidClient_readSettings_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_50,true,Some(this),&[])])?);
}
Ok(U)
}
// MotospeedHidClient_readStatus @ 82
fn v_MotospeedHidClient_readStatus_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_52=Cell::new(U);
let v_wireless_53=Cell::new(U);
store(&v_settings_52,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_wireless_53,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(65504.0))));
return Ok(c.obj(&[(S("brand"),S("Motospeed")),
(S("name"),S("Motospeed X6")),
(S("batteryPercent"),c.get(v_settings_52.get(),S("batteryPercent"))?),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_settings_52.get(),S("charging"))?,Null))){S("Unknown")}else{{if c.truth(c.get(v_settings_52.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}}),
(S("connectionType"),{if c.truth(v_wireless_53.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_53.get()){S("8K receiver")}else{S("USB")}}),
(S("dpi"),c.get(c.get(v_settings_52.get(),S("dpiStages"))?,c.get(v_settings_52.get(),S("activeDpiStage"))?)?),
(S("dpiStages"),c.method(c.get(v_settings_52.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(v_settings_52.get(),S("dpiStageCount"))?])?),
(S("activeDpiStage"),c.get(v_settings_52.get(),S("activeDpiStage"))?),
(S("pollingRateHz"),c.get(v_settings_52.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("firmware"),c.list(&[])),
(S("liftOffDistance"),c.get(v_settings_52.get(),S("liftOffDistance"))?),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("motionSync"),c.get(v_settings_52.get(),S("motionSync"))?),
(S("angleSnapping"),c.get(v_settings_52.get(),S("angleSnapping"))?),
(S("rippleControl"),c.get(v_settings_52.get(),S("rippleControl"))?),
(S("invertScroll"),c.get(v_settings_52.get(),S("invertScroll"))?),
(S("supportsInvertScroll"),B(true)),
(S("performanceMode"),c.get(v_settings_52.get(),S("esportsMode"))?),
(S("debounceMs"),c.get(v_settings_52.get(),S("debounceMs"))?),
(S("sleepTimeout"),D(c.num(c.get(v_settings_52.get(),S("sleepMinutes"))?)*c.num(D(60.0)))),
(S("lighting"),c.call(c.global("structuredClone"),U,&[c.get(this,S("lighting"))?])?),
(S("ui"),c.literal("{\"family\":\"motospeed\",\"defaultDisplayName\":\"Motospeed X6\",\"hideSignalCard\":true,\"hideUnsupportedPollingRates\":true,\"showAdvancedSection\":true,\"dpiStageEditor\":{\"maxStages\":5,\"countEditable\":true,\"minDpi\":100,\"maxDpi\":26000,\"stepDpi\":100}}")?)]));
}
Ok(U)
}
// callback @ 132
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_55=caps[0];
let v_current_58=Cell::new(U);
store(&v_current_58,arg(args,0));
{

let _={let obj=c.get(v_current_58.get(),S("dpiStages"))?;let key=c.get(v_current_58.get(),S("activeDpiStage"))?;c.set(obj,key,c.val(v_dpi_55))?};
}
Ok(U)
}
// MotospeedHidClient_setDpi @ 131
fn v_MotospeedHidClient_setDpi_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_55=c.slot(U);
c.assign(v_dpi_55,arg(args,0));
{
let v_confirmed_56=Cell::new(U);
store(&v_confirmed_56,c.wait(c.method(this,S("updateDpi"),&[c.func(v_callback_57,false,Some(this),&[v_dpi_55])])?)?);
return Ok(c.get(c.get(v_confirmed_56.get(),S("dpiStages"))?,c.get(v_confirmed_56.get(),S("activeDpiStage"))?)?);
}
Ok(U)
}
// callback @ 140
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_61=caps[0];
let v_stage_60=caps[1];
let v_current_64=Cell::new(U);
store(&v_current_64,arg(args,0));
{

let _={let obj=c.get(v_current_64.get(),S("dpiStages"))?;let key=c.val(v_stage_60);c.set(obj,key,c.val(v_dpi_61))?};
}
Ok(U)
}
// MotospeedHidClient_setDpiStageValue @ 137
fn v_MotospeedHidClient_setDpiStageValue_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_60=c.slot(U);
let v_dpi_61=c.slot(U);
c.assign(v_stage_60,arg(args,0));
c.assign(v_dpi_61,arg(args,1));
{
let v_confirmed_62=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_60)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_60),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_60),D(4.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("DPI stage must be 0 through 4.")])?);}
store(&v_confirmed_62,c.wait(c.method(this,S("updateDpi"),&[c.func(v_callback_63,false,Some(this),&[v_dpi_61,v_stage_60])])?)?);
return Ok(c.get(c.get(v_confirmed_62.get(),S("dpiStages"))?,c.val(v_stage_60))?);
}
Ok(U)
}
// callback @ 146
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_66=caps[0];
let v_current_68=Cell::new(U);
store(&v_current_68,arg(args,0));
{

let _={let obj=v_current_68.get();let key=S("activeDpiStage");c.set(obj,key,c.val(v_slot_66))?};
}
Ok(U)
}
// MotospeedHidClient_setActiveDpiStage @ 145
fn v_MotospeedHidClient_setActiveDpiStage_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_66=c.slot(U);
c.assign(v_slot_66,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("updateDpi"),&[c.func(v_callback_67,false,Some(this),&[v_slot_66])])?)?,S("activeDpiStage"))?);
}
Ok(U)
}
// callback @ 153
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_70=caps[0];
let v_current_72=Cell::new(U);
store(&v_current_72,arg(args,0));
{

let _={let obj=v_current_72.get();let key=S("dpiStageCount");c.set(obj,key,c.val(v_count_70))?};
let _={let obj=v_current_72.get();let key=S("activeDpiStage");c.set(obj,key,c.method(c.global("Math"),S("min"),&[c.get(v_current_72.get(),S("activeDpiStage"))?,D(c.num(c.val(v_count_70))-c.num(D(1.0)))])?)?};
}
Ok(U)
}
// MotospeedHidClient_setDpiStageCount @ 150
fn v_MotospeedHidClient_setDpiStageCount_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_70=c.slot(U);
c.assign(v_count_70,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_70)])?));if !c.truth(left){B(c.cmp(c.val(v_count_70),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_70),D(5.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("DPI stage count must be 1 through 5.")])?);}
return Ok(c.get(c.wait(c.method(this,S("updateDpi"),&[c.func(v_callback_71,false,Some(this),&[v_count_70])])?)?,S("dpiStageCount"))?);
}
Ok(U)
}
// callback @ 159
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_74=caps[0];
let v_s_76=Cell::new(U);
store(&v_s_76,arg(args,0));
Ok(B(c.eq(c.get(v_s_76.get(),S("pollingRateHz"))?,c.val(v_hz_74))))
}
// MotospeedHidClient_setPollingRate @ 158
fn v_MotospeedHidClient_setPollingRate_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_74=c.slot(U);
c.assign(v_hz_74,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("writeVerified"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildPollingCommand")?,U,&[c.val(v_hz_74)])?,c.func(v_callback_75,false,Some(this),&[v_hz_74])])?)?,S("pollingRateHz"))?);
}
Ok(U)
}
// callback @ 162
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_78=caps[0];
let v_s_80=Cell::new(U);
store(&v_s_80,arg(args,0));
Ok(B(c.eq(c.get(v_s_80.get(),S("debounceMs"))?,c.val(v_ms_78))))
}
// MotospeedHidClient_setDebounceTime @ 161
fn v_MotospeedHidClient_setDebounceTime_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_78=c.slot(U);
c.assign(v_ms_78,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("writeVerified"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildDebounceCommand")?,U,&[c.val(v_ms_78)])?,c.func(v_callback_79,false,Some(this),&[v_ms_78])])?)?,S("debounceMs"))?);
}
Ok(U)
}
// callback @ 165
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_82=caps[0];
let v_s_84=Cell::new(U);
store(&v_s_84,arg(args,0));
Ok(B(c.eq(D(c.num(c.get(v_s_84.get(),S("sleepMinutes"))?)*c.num(D(60.0))),c.val(v_seconds_82))))
}
// MotospeedHidClient_setSleepTimeout @ 164
fn v_MotospeedHidClient_setSleepTimeout_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_82=c.slot(U);
c.assign(v_seconds_82,arg(args,0));
{

return Ok(D(c.num(c.get(c.wait(c.method(this,S("writeVerified"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildSleepCommand")?,U,&[D(c.num(c.val(v_seconds_82))/c.num(D(60.0)))])?,c.func(v_callback_83,false,Some(this),&[v_seconds_82])])?)?,S("sleepMinutes"))?)*c.num(D(60.0))));
}
Ok(U)
}
// MotospeedHidClient_setLiftOffDistance @ 167
fn v_MotospeedHidClient_setLiftOffDistance_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_86=Cell::new(U);
store(&v_value_86,arg(args,0));
{

if c.truth({let left=B(!c.eq(v_value_86.get(),S("Low")));if c.truth(left){B(!c.eq(v_value_86.get(),S("High")))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Motospeed lift-off distance must be Low or High.")])?);}
let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("liftOffDistance"),v_value_86.get())])])?)?;
return Ok(v_value_86.get());
}
Ok(U)
}
// MotospeedHidClient_setMotionSync @ 173
fn v_MotospeedHidClient_setMotionSync_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_88=Cell::new(U);
store(&v_value_88,arg(args,0));
{

let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("motionSync"),v_value_88.get())])])?)?;
return Ok(v_value_88.get());
}
Ok(U)
}
// MotospeedHidClient_setAngleSnapping @ 177
fn v_MotospeedHidClient_setAngleSnapping_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_90=Cell::new(U);
store(&v_value_90,arg(args,0));
{

let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("angleSnapping"),v_value_90.get())])])?)?;
return Ok(v_value_90.get());
}
Ok(U)
}
// MotospeedHidClient_setRippleControl @ 181
fn v_MotospeedHidClient_setRippleControl_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_92=Cell::new(U);
store(&v_value_92,arg(args,0));
{

let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("rippleControl"),v_value_92.get())])])?)?;
return Ok(v_value_92.get());
}
Ok(U)
}
// MotospeedHidClient_setInvertScroll @ 185
fn v_MotospeedHidClient_setInvertScroll_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_94=Cell::new(U);
store(&v_value_94,arg(args,0));
{

let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("invertScroll"),v_value_94.get())])])?)?;
return Ok(v_value_94.get());
}
Ok(U)
}
// MotospeedHidClient_setPerformanceMode @ 189
fn v_MotospeedHidClient_setPerformanceMode_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_96=Cell::new(U);
store(&v_value_96,arg(args,0));
{

let _=c.wait(c.method(this,S("updateGeneral"),&[c.obj(&[(S("esportsMode"),v_value_96.get())])])?)?;
return Ok(v_value_96.get());
}
Ok(U)
}
// callback @ 195
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_100=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.val(v_packet_100)])?)?;
}
Ok(U)
}
// MotospeedHidClient_setButtonMapping @ 193
fn v_MotospeedHidClient_setButtonMapping_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_98=Cell::new(U);
let v_mapping_99=Cell::new(U);
store(&v_button_98,arg(args,0));
store(&v_mapping_99,arg(args,1));
{
let v_packet_100=c.slot(U);
c.assign(v_packet_100,c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildButtonCommand")?,U,&[v_button_98.get(),v_mapping_99.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_101,true,Some(this),&[v_packet_100])])?)?;
}
Ok(U)
}
// callback @ 243
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_107=caps[0];
let v_mode_108=caps[1];
let v_color_109=caps[2];
let v_brightness_104=caps[3];
let v_common_105=caps[4];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.val(v_packet_107)])?)?;
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_115=c.obj(&[]);c.copy(v_obj_115,c.get(this,S("lighting"))?)?;
c.set(v_obj_115,S("mode"),c.val(v_mode_108))?;
c.set(v_obj_115,S("color"),c.val(v_color_109))?;
c.set(v_obj_115,S("brightness"),c.val(v_brightness_104))?;
c.set(v_obj_115,S("speed"),c.get(c.val(v_common_105),S("speed"))?)?;v_obj_115})?};
return Ok(c.call(c.global("structuredClone"),U,&[c.get(this,S("lighting"))?])?);
}
Ok(U)
}
// MotospeedHidClient_setLighting @ 205
fn v_MotospeedHidClient_setLighting_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_103=Cell::new(U);
store(&v_lighting_103,arg(args,0));
{
let v_brightness_104=c.slot(U);
let v_common_105=c.slot(U);
let v_effect_106=Cell::new(U);
let v_packet_107=c.slot(U);
let v_mode_108=c.slot(U);
let v_color_109=c.slot(U);
c.assign(v_brightness_104,{let left=c.get(v_lighting_103.get(),S("brightness"))?;if left.nil(){D(100.0)}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.val(v_brightness_104)])?));if !c.truth(left){B(c.cmp(c.val(v_brightness_104),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_brightness_104),D(100.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Brightness must be 0 through 100 percent.")])?);}
c.assign(v_common_105,c.obj(&[(S("brightness"),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.val(v_brightness_104))*c.num(D(255.0))))/c.num(D(100.0)))])?),
(S("speed"),{let left=c.get(v_lighting_103.get(),S("speed"))?;if left.nil(){D(128.0)}else{left}})]));
store(&v_effect_106,U);
'v_switch_110:{let disc=c.get(v_lighting_103.get(),S("mode"))?;let start=if c.eq(disc,S("Off")){0}else if c.eq(disc,S("Spectrum")){1}else if c.eq(disc,S("Static")){2}else if c.eq(disc,S("Breathing single")){3}else {4};if start<=0 {let _={store(&v_effect_106,c.obj(&[(S("mode"),S("off"))]))};
break 'v_switch_110;}
if start<=1 {let _={store(&v_effect_106,{let v_obj_111=c.obj(&[]);c.set(v_obj_111,S("mode"),S("rainbow"))?;
c.copy(v_obj_111,c.val(v_common_105))?;v_obj_111})};
break 'v_switch_110;}
if start<=2 {}
if start<=3 {{
let v_color_112=Cell::new(U);
store(&v_color_112,c.get(v_lighting_103.get(),S("color"))?);
if c.truth({let left=B(!c.truth(v_color_112.get()));if !c.truth(left){B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[v_color_112.get()])?))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Lighting requires a #rrggbb color.")])?);}
let _={store(&v_effect_106,{let v_obj_113=c.obj(&[]);c.set(v_obj_113,S("mode"),{if c.truth(B(c.eq(c.get(v_lighting_103.get(),S("mode"))?,S("Static")))){S("static")}else{S("breathing")}})?;
c.copy(v_obj_113,c.val(v_common_105))?;
c.set(v_obj_113,S("color"),c.list(&[c.call(c.global("parseInt"),U,&[c.method(v_color_112.get(),S("slice"),&[D(1.0),D(3.0)])?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.method(v_color_112.get(),S("slice"),&[D(3.0),D(5.0)])?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.method(v_color_112.get(),S("slice"),&[D(5.0),D(7.0)])?,D(16.0)])?]))?;v_obj_113})};
break 'v_switch_110;
}}
if start<=4 {return Err(c.new_(c.global("RangeError"),&[S("Unsupported Motospeed lighting mode.")])?);}}
c.assign(v_packet_107,c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildLightingCommand")?,U,&[v_effect_106.get()])?);
c.assign(v_mode_108,c.get(v_lighting_103.get(),S("mode"))?);
c.assign(v_color_109,c.get(v_lighting_103.get(),S("color"))?);
return Ok(c.method(this,S("run"),&[c.func(v_callback_114,true,Some(this),&[v_packet_107,v_mode_108,v_color_109,v_brightness_104,v_common_105])])?);
}
Ok(U)
}
// callback @ 264
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_119=caps[0];
let v_dpi_123=Cell::new(U);
let v_i_124=Cell::new(U);
store(&v_dpi_123,arg(args,0));
store(&v_i_124,arg(args,1));
Ok(B(c.eq(v_dpi_123.get(),c.get(c.get(c.val(v_wanted_119),S("dpiStages"))?,v_i_124.get())?)))
}
// callback @ 262
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_119=caps[0];
let v_s_121=Cell::new(U);
store(&v_s_121,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_s_121.get(),S("activeDpiStage"))?,c.get(c.val(v_wanted_119),S("activeDpiStage"))?));if c.truth(left){B(c.eq(c.get(v_s_121.get(),S("dpiStageCount"))?,c.get(c.val(v_wanted_119),S("dpiStageCount"))?))}else{left}};if c.truth(left){c.method(c.get(v_s_121.get(),S("dpiStages"))?,S("every"),&[c.func(v_callback_122,false,Some(this),&[v_wanted_119])])?}else{left}})
}
// callback @ 257
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_117=caps[0];


{
let v_wanted_119=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_wanted_119,c.wait(c.method(this,S("readSettingsDirect"),&[])?)?);
let _=c.call(c.val(v_change_117),U,&[c.val(v_wanted_119)])?;
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildDpiCommand")?,U,&[c.val(v_wanted_119)])?])?)?;
return Ok(c.method(this,S("confirm"),&[c.func(v_callback_120,false,Some(this),&[v_wanted_119])])?);
}
Ok(U)
}
// MotospeedHidClient_updateDpi @ 256
fn v_MotospeedHidClient_updateDpi_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_117=c.slot(U);
c.assign(v_change_117,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_118,true,Some(this),&[v_change_117])])?);
}
Ok(U)
}
// callback @ 281
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wanted_130=caps[0];
let v_s_133=Cell::new(U);
store(&v_s_133,arg(args,0));
Ok({let left={let left={let left={let left={let left=B(c.eq(c.get(v_s_133.get(),S("liftOffDistance"))?,c.get(c.val(v_wanted_130),S("liftOffDistance"))?));if c.truth(left){B(c.eq(c.get(v_s_133.get(),S("motionSync"))?,c.get(c.val(v_wanted_130),S("motionSync"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_s_133.get(),S("angleSnapping"))?,c.get(c.val(v_wanted_130),S("angleSnapping"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_s_133.get(),S("rippleControl"))?,c.get(c.val(v_wanted_130),S("rippleControl"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_s_133.get(),S("invertScroll"))?,c.get(c.val(v_wanted_130),S("invertScroll"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_s_133.get(),S("esportsMode"))?,c.get(c.val(v_wanted_130),S("esportsMode"))?))}else{left}})
}
// callback @ 268
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_126=caps[0];


{
let v_current_128=Cell::new(U);
let v_liftOffDistance_129=Cell::new(U);
let v_wanted_130=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_128,c.wait(c.method(this,S("readSettingsDirect"),&[])?)?);
store(&v_liftOffDistance_129,{let left=c.get(c.val(v_change_126),S("liftOffDistance"))?;if left.nil(){c.get(v_current_128.get(),S("liftOffDistance"))?}else{left}});
if c.truth(B(c.eq(v_liftOffDistance_129.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("Unknown Motospeed LOD value; refusing to overwrite it.")])?);
}}
if c.truth(D((c.int(c.get(v_current_128.get(),S("settingsByte"))?)&c.int(D(32.0)))as f64)){{

return Err(c.new_(c.global("Error"),&[S("Unknown Motospeed general setting bit is enabled.")])?);
}}
c.assign(v_wanted_130,{let v_obj_131=c.obj(&[]);c.copy(v_obj_131,v_current_128.get())?;
c.copy(v_obj_131,c.val(v_change_126))?;
c.set(v_obj_131,S("liftOffDistance"),v_liftOffDistance_129.get())?;v_obj_131});
let _=c.wait(c.method(this,S("send"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildGeneralCommand")?,U,&[c.val(v_wanted_130)])?])?)?;
let _=c.wait(c.method(this,S("confirm"),&[c.func(v_callback_132,false,Some(this),&[v_wanted_130])])?)?;
}
Ok(U)
}
// MotospeedHidClient_updateGeneral @ 267
fn v_MotospeedHidClient_updateGeneral_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_126=c.slot(U);
c.assign(v_change_126,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_127,true,Some(this),&[v_change_126])])?)?;
}
Ok(U)
}
// callback @ 290
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_135=caps[0];
let v_matches_136=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("send"),&[c.val(v_packet_135)])?)?;
return Ok(c.method(this,S("confirm"),&[c.val(v_matches_136)])?);
}
Ok(U)
}
// MotospeedHidClient_writeVerified @ 289
fn v_MotospeedHidClient_writeVerified_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_135=c.slot(U);
let v_matches_136=c.slot(U);
c.assign(v_packet_135,arg(args,0));
c.assign(v_matches_136,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_137,true,Some(this),&[v_packet_135,v_matches_136])])?);
}
Ok(U)
}
// MotospeedHidClient_confirm @ 296
fn v_MotospeedHidClient_confirm_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_matches_139=Cell::new(U);
store(&v_matches_139,arg(args,0));
{
let v_settings_140=Cell::new(U);
store(&v_settings_140,c.wait(c.method(this,S("readSettingsDirect"),&[])?)?);
if c.truth(B(!c.truth(c.call(v_matches_139.get(),U,&[v_settings_140.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("Motospeed X6 did not retain the requested setting.")])?);
}}
return Ok(v_settings_140.get());
}
Ok(U)
}
// MotospeedHidClient_send @ 303
fn v_MotospeedHidClient_send_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_142=Cell::new(U);
store(&v_packet_142,arg(args,0));
{
let v_data_143=Cell::new(U);
store(&v_data_143,c.get(v_packet_142.get(),S("data"))?);
if c.truth(B(c.eq(c.get(v_packet_142.get(),S("reportId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_SETTINGS_REPORT_ID")?))){{
let v_length_144=Cell::new(U);
store(&v_length_144,c.call(c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"outputReportLength")?,U,&[c.get(c.get(this,S("device"))?,S("collections"))?,c.get(v_packet_142.get(),S("reportId"))?])?);
if c.truth(B(c.eq(v_length_144.get(),D(60.0)))){{

let _={store(&v_data_143,c.method(v_data_143.get(),S("slice"),&[D(0.0),D(60.0)])?)};
}}else{if c.truth({let left=B(!c.eq(v_length_144.get(),D(0.0)));if c.truth(left){B(!c.eq(v_length_144.get(),D(63.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Motospeed settings report payload length "),v_length_144.get(),S(".")])])?);
}}}
}}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(v_packet_142.get(),S("reportId"))?,c.get(c.new_(c.global("Uint8Array"),&[v_data_143.get()])?,S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 321
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_156=caps[0];
let v_listener_155=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_156)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_155)])?;
let _={let obj=this;let key=S("cancelRead");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 326
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_149=caps[0];
let v_cleanup_152=caps[1];
let v_reject_148=caps[2];
let v_error_159=Cell::new(U);
store(&v_error_159,arg(args,0));
{

if c.truth(c.val(v_settled_149)){return Ok(U);}
let _={c.assign(v_settled_149,B(true))};
let _=c.call(c.val(v_cleanup_152),U,&[])?;
let _=c.call(c.val(v_reject_148),U,&[v_error_159.get()])?;
}
Ok(U)
}
// callback @ 333
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settled_149=caps[0];
let v_sent_150=caps[1];
let v_settings_151=caps[2];
let v_cleanup_152=caps[3];
let v_resolve_147=caps[4];


{

if c.truth({let left={let left=c.val(v_settled_149);if !c.truth(left){B(!c.truth(c.val(v_sent_150)))}else{left}};if !c.truth(left){B(c.eq(c.val(v_settings_151),U))}else{left}}){return Ok(U);}
let _={c.assign(v_settled_149,B(true))};
let _=c.call(c.val(v_cleanup_152),U,&[])?;
let _=c.call(c.val(v_resolve_147),U,&[c.val(v_settings_151)])?;
}
Ok(U)
}
// callback @ 340
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_151=caps[0];
let v_finish_154=caps[1];
let v_fail_153=caps[2];
let v_event_162=Cell::new(U);
store(&v_event_162,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.eq(c.get(v_event_162.get(),S("device"))?,c.get(this,S("device"))?));if !c.truth(left){B(!c.eq(c.get(v_event_162.get(),S("reportId"))?,c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_INPUT_REPORT_ID")?))}else{left}};if !c.truth(left){B(c.eq(c.get(c.get(v_event_162.get(),S("data"))?,S("byteLength"))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.method(c.get(v_event_162.get(),S("data"))?,S("getUint8"),&[D(0.0)])?,D(6.0)))}else{left}}){{

return Ok(U);
}}
{let result=match (||->Result<Flow,V>{{

let _={c.assign(v_settings_151,c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedDecodeSettings")?,U,&[c.get(v_event_162.get(),S("data"))?,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,D(65504.0)))])?)};
let _=c.call(c.val(v_finish_154),U,&[])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_163=Cell::new(U);store(&v_error_163,caught);{

let _=c.call(c.val(v_fail_153),U,&[v_error_163.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 355
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fail_153=caps[0];


Ok(c.call(c.val(v_fail_153),U,&[c.new_(c.global("Error"),&[S("Timed out waiting for Motospeed X6 settings.")])?])?)
}
// callback @ 356
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_fail_153=caps[0];


Ok(c.call(c.val(v_fail_153),U,&[c.new_(c.global("Error"),&[S("Motospeed X6 connection closed.")])?])?)
}
// callback @ 358
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sent_150=caps[0];
let v_finish_154=caps[1];


{

let _={c.assign(v_sent_150,B(true))};
let _=c.call(c.val(v_finish_154),U,&[])?;
}
Ok(U)
}
// callback @ 317
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_147=c.slot(U);
let v_reject_148=c.slot(U);
c.assign(v_resolve_147,arg(args,0));
c.assign(v_reject_148,arg(args,1));
{
let v_settled_149=c.slot(U);
let v_sent_150=c.slot(U);
let v_settings_151=c.slot(U);
let v_cleanup_152=c.slot(U);
let v_fail_153=c.slot(U);
let v_finish_154=c.slot(U);
let v_listener_155=c.slot(U);
let v_timer_156=c.slot(U);
c.assign(v_settled_149,B(false));
c.assign(v_sent_150,B(false));
c.assign(v_settings_151,U);
c.assign(v_cleanup_152,c.func(v_callback_157,false,Some(this),&[v_timer_156,v_listener_155]));
c.assign(v_fail_153,c.func(v_callback_158,false,Some(this),&[v_settled_149,v_cleanup_152,v_reject_148]));
c.assign(v_finish_154,c.func(v_callback_160,false,Some(this),&[v_settled_149,v_sent_150,v_settings_151,v_cleanup_152,v_resolve_147]));
c.assign(v_listener_155,c.func(v_callback_161,false,Some(this),&[v_settings_151,v_finish_154,v_fail_153]));
c.assign(v_timer_156,c.call(c.global("setTimeout"),U,&[c.func(v_callback_164,false,Some(this),&[v_fail_153]),c.get(this,S("timeoutMs"))?])?);
let _={let obj=this;let key=S("cancelRead");c.set(obj,key,c.func(v_callback_165,false,Some(this),&[v_fail_153]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_155)])?;
let _={let _=c.method(c.method(this,S("send"),&[c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"motospeedBuildSettingsRequest")?,U,&[])?])?,S("then"),&[c.func(v_callback_166,false,Some(this),&[v_sent_150,v_finish_154]),c.val(v_fail_153)])?;U};
}
Ok(U)
}
// MotospeedHidClient_readSettingsDirect @ 316
fn v_MotospeedHidClient_readSettingsDirect_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_146,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 366
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_169=caps[0];
let v_operation_168=caps[1];


{

if c.truth(B(!c.eq(c.val(v_generation_169),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("Motospeed X6 connection closed.")])?);}
return Ok(c.call(c.val(v_operation_168),U,&[])?);
}
Ok(U)
}
// callback @ 371
fn v_callback_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 371
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MotospeedHidClient_run @ 364
fn v_MotospeedHidClient_run_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_168=c.slot(U);
c.assign(v_operation_168,arg(args,0));
{
let v_generation_169=c.slot(U);
let v_result_170=Cell::new(U);
c.assign(v_generation_169,c.get(this,S("generation"))?);
store(&v_result_170,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_171,false,Some(this),&[v_generation_169,v_operation_168])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_170.get(),S("then"),&[c.func(v_callback_172,false,Some(this),&[]),c.func(v_callback_173,false,Some(this),&[])])?)?};
return Ok(v_result_170.get());
}
Ok(U)
}
// callback @ 24
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___176=Cell::new(U);
let v_i_177=Cell::new(U);
store(&v___176,arg(args,0));
store(&v_i_177,arg(args,1));
Ok(c.add(v_i_177.get(),D(1.0)))
}
// callback @ 27
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___179=Cell::new(U);
let v_i_180=Cell::new(U);
store(&v___179,arg(args,0));
store(&v_i_180,arg(args,1));
Ok(v_i_180.get())
}
// MotospeedHidClient_fields @ 0
fn v_MotospeedHidClient_fields_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("timeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("cancelRead");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("lighting");c.set(obj,key,c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_drivers_motospeed_hid",super::m_drivers_motospeed_hid::init,"LIGHTING_MODES")?),
(S("mode"),Null),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static"),S("Breathing single")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Breathing single"),S("Spectrum")])),
(S("speeds"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(255.0))]),c.func(v_callback_175,false,Some(this),&[])])?),
(S("speed"),Null),
(S("brightness"),Null),
(S("brightnessLevels"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(101.0))]),c.func(v_callback_178,false,Some(this),&[])])?),
(S("writeOnly"),B(true))]))?};
}
Ok(U)
}
