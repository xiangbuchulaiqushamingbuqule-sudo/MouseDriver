// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/mouse-1k-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_mouse_1k_hid","delay",c.func(v_delay_1,false,None,&[]));
c.define("m_drivers_keychron_mouse_1k_hid","REPORT_LENGTH",D(20.0));
c.define("m_drivers_keychron_mouse_1k_hid","BUTTON_REPORT_LENGTH",D(64.0));
c.define("m_drivers_keychron_mouse_1k_hid","RECEIVER_ANSWER_DELAY_MS",D(200.0));
c.define("m_drivers_keychron_mouse_1k_hid","ANSWER_ATTEMPTS",D(5.0));
c.define("m_drivers_keychron_mouse_1k_hid","ANSWER_RETRY_MS",D(50.0));
c.define("m_drivers_keychron_mouse_1k_hid","POLLING_TABLE",c.list(&[D(0.0),D(1.0),D(2.0)]));
c.define("m_drivers_keychron_mouse_1k_hid","CMD",c.obj(&[(S("receiverState"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("receiverState"))?),
(S("firmware"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("firmware"))?),
(S("identity"),D(6.0)),
(S("status"),D(7.0)),
(S("readLightMode"),D(18.0)),
(S("readLight"),D(24.0)),
(S("writeLightMode"),D(34.0)),
(S("writeLightBrightness"),D(35.0)),
(S("writeLightSpeed"),D(39.0)),
(S("writeLightColor"),D(40.0)),
(S("polling"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("polling"))?),
(S("readButton"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("readButton"))?),
(S("writeButton"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("writeButton"))?)]));
c.define("m_drivers_keychron_mouse_1k_hid","Keychron1kHidClient",{let class=c.class("Keychron1kHidClient",U,c.func(v_Keychron1kHidClient_fields_213,false,None,&[]),c.func(v_Keychron1kHidClient_constructor_5,false,None,&[]),&[(true,false,"isSupported",c.func(v_Keychron1kHidClient_isSupported_7,false,None,&[])),
(false,false,"open",c.func(v_Keychron1kHidClient_open_15,true,None,&[])),
(false,false,"close",c.func(v_Keychron1kHidClient_close_16,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_Keychron1kHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_Keychron1kHidClient_getDebounceOptions_25,false,None,&[])),
(false,false,"readStatus",c.func(v_Keychron1kHidClient_readStatus_29,true,None,&[])),
(false,false,"setDpi",c.func(v_Keychron1kHidClient_setDpi_58,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_Keychron1kHidClient_setDpiStageValue_61,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_Keychron1kHidClient_setActiveDpiStage_71,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_Keychron1kHidClient_setDpiStageCount_75,true,None,&[])),
(false,false,"setPollingRate",c.func(v_Keychron1kHidClient_setPollingRate_80,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_Keychron1kHidClient_setLiftOffDistance_87,true,None,&[])),
(false,false,"setMotionSync",c.func(v_Keychron1kHidClient_setMotionSync_96,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_Keychron1kHidClient_setAngleSnapping_98,true,None,&[])),
(false,false,"setRippleControl",c.func(v_Keychron1kHidClient_setRippleControl_100,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_Keychron1kHidClient_setDebounceTime_102,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_Keychron1kHidClient_setButtonMapping_105,true,None,&[])),
(false,false,"setLighting",c.func(v_Keychron1kHidClient_setLighting_118,true,None,&[])),
(false,true,"label",c.func(v_Keychron1kHidClient_label_125,false,None,&[])),
(false,true,"receiver",c.func(v_Keychron1kHidClient_receiver_127,false,None,&[])),
(false,false,"pollingRate",c.func(v_Keychron1kHidClient_pollingRate_128,false,None,&[])),
(false,false,"lodChoices",c.func(v_Keychron1kHidClient_lodChoices_131,false,None,&[])),
(false,false,"writeSensorFlag",c.func(v_Keychron1kHidClient_writeSensorFlag_132,true,None,&[])),
(false,false,"writeSensor",c.func(v_Keychron1kHidClient_writeSensor_137,true,None,&[])),
(false,false,"unreachableStatus",c.func(v_Keychron1kHidClient_unreachableStatus_139,false,None,&[])),
(false,false,"requireDpi",c.func(v_Keychron1kHidClient_requireDpi_142,false,None,&[])),
(false,false,"requireStage",c.func(v_Keychron1kHidClient_requireStage_148,false,None,&[])),
(false,false,"readSettings",c.func(v_Keychron1kHidClient_readSettings_151,true,None,&[])),
(false,false,"readIdentity",c.func(v_Keychron1kHidClient_readIdentity_155,true,None,&[])),
(false,false,"readPower",c.func(v_Keychron1kHidClient_readPower_166,true,None,&[])),
(false,false,"readModel",c.func(v_Keychron1kHidClient_readModel_170,true,None,&[])),
(false,false,"readButtons",c.func(v_Keychron1kHidClient_readButtons_177,true,None,&[])),
(false,false,"readButton",c.func(v_Keychron1kHidClient_readButton_182,true,None,&[])),
(false,false,"readLight",c.func(v_Keychron1kHidClient_readLight_187,true,None,&[])),
(false,false,"write",c.func(v_Keychron1kHidClient_write_194,true,None,&[])),
(false,false,"request",c.func(v_Keychron1kHidClient_request_199,true,None,&[]))]);class});
Ok(U)
}
// callback @ 401
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// delay @ 400
fn v_delay_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// Keychron1kHidClient_constructor @ 47
fn v_Keychron1kHidClient_constructor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_6=Cell::new(U);
store(&v_device_6,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_6.get())?};
}
Ok(U)
}
// callback @ 55
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_12=Cell::new(U);
store(&v_report_12,arg(args,0));
Ok(B(c.eq(c.get(v_report_12.get(),S("reportId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?)))
}
// callback @ 53
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_10=Cell::new(U);
store(&v_collection_10,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_10.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_10.get(),S("usage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_USAGE")?))}else{left}};if c.truth(left){c.method({let left=c.get(v_collection_10.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?}else{left}})
}
// callback @ 56
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_14=Cell::new(U);
store(&v_collection_14,arg(args,0));
Ok(B(c.eq(c.get(v_collection_14.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_USAGE_PAGE")?)))
}
// Keychron1kHidClient_isSupported @ 51
fn v_Keychron1kHidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_8.get(),S("vendorId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){c.method(c.get(v_device_8.get(),S("collections"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}};if c.truth(left){B(!c.truth(c.method(c.get(v_device_8.get(),S("collections"))?,S("some"),&[c.func(v_callback_13,false,Some(this),&[])])?))}else{left}});
}
Ok(U)
}
// Keychron1kHidClient_open @ 58
fn v_Keychron1kHidClient_open_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// Keychron1kHidClient_close @ 62
fn v_Keychron1kHidClient_close_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 68
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_min_18=caps[0];
let v___23=Cell::new(U);
let v_index_24=Cell::new(U);
store(&v___23,arg(args,0));
store(&v_index_24,arg(args,1));
Ok(c.add(c.val(v_min_18),D(c.num(v_index_24.get())*c.num(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?))))
}
// Keychron1kHidClient_getDpiOptions @ 66
fn v_Keychron1kHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_min_18=c.slot(U);
let v_max_19=Cell::new(U);
let v_v_21={let left='v_opt_20: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_20 U;}optional},S("dpi"))?};if left.nil(){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEFAULT_DPI")?}else{left}};c.assign(v_min_18,c.get(v_v_21,D(0.0))?);store(&v_max_19,c.get(v_v_21,D(1.0))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_max_19.get())-c.num(c.val(v_min_18))))/c.num(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?))])?,D(1.0)))]),c.func(v_callback_22,false,Some(this),&[v_min_18])])?);
}
Ok(U)
}
// callback @ 71
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___27=Cell::new(U);
let v_ms_28=Cell::new(U);
store(&v___27,arg(args,0));
store(&v_ms_28,arg(args,1));
Ok(v_ms_28.get())
}
// Keychron1kHidClient_getDebounceOptions @ 70
fn v_Keychron1kHidClient_getDebounceOptions_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_26,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 84
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_identity_30=caps[0];


Ok(c.val(v_identity_30))
}
// callback @ 85
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 86
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 117
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_gear_52=Cell::new(U);
store(&v_gear_52,arg(args,0));
Ok(c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,v_gear_52.get())?)
}
// callback @ 132
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_54=Cell::new(U);
let v_action_55=Cell::new(U);
let v_v_56=arg(args,0);store(&v_button_54,c.get(v_v_56,S("button"))?);store(&v_action_55,c.get(v_v_56,S("action"))?);
Ok(c.list(&[c.get(v_button_54.get(),S("name"))?,v_action_55.get()]))
}
// Keychron1kHidClient_readStatus @ 74
fn v_Keychron1kHidClient_readStatus_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_30=c.slot(U);
let v_model_31=Cell::new(U);
let v_settings_32=Cell::new(U);
let v_power_33=Cell::new(U);
let v_buttons_34=Cell::new(U);
let v_light_35=Cell::new(U);
let v_lod_36=Cell::new(U);
let v_activeStage_37=Cell::new(U);
let v_min_38=Cell::new(U);
let v_max_39=Cell::new(U);
let v_sensorOptions_40=Cell::new(U);
let v_name_41=Cell::new(U);
c.assign(v_identity_30,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_model_31,c.wait(c.method(this,S("readModel"),&[c.val(v_identity_30)])?)?);
store(&v_settings_32,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_settings_32,c.wait(c.method(this,S("readSettings"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("unreachableStatus"),&[c.val(v_identity_30)])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_power_33,c.wait(c.method(c.method(this,S("readPower"),&[])?,S("catch"),&[c.func(v_callback_42,false,Some(this),&[v_identity_30])])?)?);
store(&v_buttons_34,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?)?);
store(&v_light_35,{if c.truth('v_opt_44: {c.get({let optional=v_model_31.get();if optional.nil(){break 'v_opt_44 U;}optional},S("light"))?}){c.wait(c.method(c.method(this,S("readLight"),&[])?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?}else{Null}});
store(&v_lod_36,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLiftOff")?,U,&[c.method(this,S("lodChoices"),&[])?,c.get(v_settings_32.get(),S("lod"))?])?);
store(&v_activeStage_37,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[v_settings_32.get(),c.get(c.val(v_identity_30),S("workMode"))?])?);
let v_v_47={let left='v_opt_46: {c.get({let optional=v_model_31.get();if optional.nil(){break 'v_opt_46 U;}optional},S("dpi"))?};if left.nil(){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEFAULT_DPI")?}else{left}};store(&v_min_38,c.get(v_v_47,D(0.0))?);store(&v_max_39,c.get(v_v_47,D(1.0))?);
store(&v_sensorOptions_40,B(!c.truth('v_opt_48: {c.get({let optional=v_model_31.get();if optional.nil(){break 'v_opt_48 U;}optional},S("noSensorOptions"))?})));
store(&v_name_41,c.get(this,S("label"))?);
return Ok({let v_obj_49=c.obj(&[]);c.set(v_obj_49,S("brand"),S("Keychron"))?;
c.set(v_obj_49,S("name"),v_name_41.get())?;
c.set(v_obj_49,S("ui"),{let v_obj_50=c.obj(&[]);c.set(v_obj_50,S("family"),S("keychron-1k"))?;
c.set(v_obj_50,S("defaultDisplayName"),v_name_41.get())?;
c.set(v_obj_50,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_50,S("hideSleepCard"),B(true))?;
c.set(v_obj_50,S("forceShowBattery"),B(true))?;
c.copy(v_obj_50,{if c.truth(c.get(v_lod_36.get(),S("note"))?){c.obj(&[(S("statusNote"),c.get(v_lod_36.get(),S("note"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_50,{if c.truth(v_sensorOptions_40.get()){c.obj(&[])}else{c.obj(&[(S("hideProcessingCard"),B(true))])}})?;
c.set(v_obj_50,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),v_min_38.get()),
(S("maxDpi"),v_max_39.get()),
(S("stepDpi"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?)]))?;v_obj_50})?;
c.set(v_obj_49,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_power_33.get(),S("batteryPercent"))?,D(100.0))<=0.0)){c.get(v_power_33.get(),S("batteryPercent"))?}else{Null}})?;
c.set(v_obj_49,S("batteryState"),{if c.truth(B(c.eq(c.get(v_power_33.get(),S("powerState"))?,D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(c.get(v_power_33.get(),S("powerState"))?,D(2.0)))){S("Full")}else{S("Discharging")}}}})?;
c.set(v_obj_49,S("dpi"),{let left={let left=c.get(c.get(v_settings_32.get(),S("dpiStages"))?,v_activeStage_37.get())?;if left.nil(){c.get(c.get(v_settings_32.get(),S("dpiStages"))?,D(0.0))?}else{left}};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_49,S("dpiStages"),c.method(c.get(v_settings_32.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(v_settings_32.get(),S("stageCount"))?])?)?;
c.set(v_obj_49,S("activeDpiStage"),v_activeStage_37.get())?;
c.set(v_obj_49,S("pollingRateHz"),c.method(this,S("pollingRate"),&[v_settings_32.get(),c.val(v_identity_30)])?)?;
c.set(v_obj_49,S("supportedPollingRates"),c.method(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"POLLING_TABLE")?,S("map"),&[c.func(v_callback_51,false,Some(this),&[])])?)?;
c.set(v_obj_49,S("activeProfile"),Null)?;
c.set(v_obj_49,S("connectionType"),{if c.truth(B(c.eq(c.get(c.val(v_identity_30),S("workMode"))?,D(0.0)))){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_49,S("connectionDetail"),{if c.truth(B(c.eq(c.get(c.val(v_identity_30),S("workMode"))?,D(0.0)))){S("Wired USB")}else{c.concat(&[S("2.4 GHz ("),{let left=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RECEIVERS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){S("Keychron receiver")}else{left}},S(")")])}})?;
c.set(v_obj_49,S("liftOffDistance"),c.get(v_lod_36.get(),S("liftOffDistance"))?)?;
c.copy(v_obj_49,{if c.truth(c.get(v_lod_36.get(),S("supportedLiftOffDistances"))?){c.obj(&[(S("supportedLiftOffDistances"),c.get(v_lod_36.get(),S("supportedLiftOffDistances"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_49,{if c.truth(v_sensorOptions_40.get()){c.obj(&[(S("motionSync"),c.get(v_settings_32.get(),S("motionSync"))?),
(S("angleSnapping"),c.get(v_settings_32.get(),S("angleSnapping"))?),
(S("rippleControl"),c.get(v_settings_32.get(),S("rippleControl"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_49,S("debounceMs"),c.get(v_settings_32.get(),S("debounceMs"))?)?;
c.copy(v_obj_49,{if c.truth(v_buttons_34.get()){c.obj(&[(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(v_buttons_34.get(),S("map"),&[c.func(v_callback_53,false,Some(this),&[])])?])?),
(S("buttonOptions"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtonOptions")?,U,&[S("1k")])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_49,{if c.truth({let left=v_light_35.get();if c.truth(left){'v_opt_57: {c.get({let optional=v_model_31.get();if optional.nil(){break 'v_opt_57 U;}optional},S("light"))?}}else{left}}){c.obj(&[(S("lighting"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[v_light_35.get(),c.get(v_model_31.get(),S("light"))?])?)])}else{c.obj(&[])}})?;
c.set(v_obj_49,S("firmware"),c.list(&[{let left=c.get(c.val(v_identity_30),S("firmware"))?;if left.nil(){S("Firmware unavailable")}else{left}}]))?;v_obj_49});
}
Ok(U)
}
// Keychron1kHidClient_setDpi @ 139
fn v_Keychron1kHidClient_setDpi_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_59=Cell::new(U);
store(&v_dpi_59,arg(args,0));
{
let v_settings_60=Cell::new(U);
store(&v_settings_60,c.wait(c.method(this,S("readSettings"),&[])?)?);
return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[v_settings_60.get(),c.get(c.wait(c.method(this,S("readIdentity"),&[])?)?,S("workMode"))?])?,v_dpi_59.get()])?)?);
}
Ok(U)
}
// callback @ 148
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_62=caps[0];
let v_dpi_63=caps[1];
let v_value_69=Cell::new(U);
let v_index_70=Cell::new(U);
store(&v_value_69,arg(args,0));
store(&v_index_70,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_70.get(),c.val(v_stage_62)))){c.val(v_dpi_63)}else{v_value_69.get()}})
}
// Keychron1kHidClient_setDpiStageValue @ 143
fn v_Keychron1kHidClient_setDpiStageValue_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_62=c.slot(U);
let v_dpi_63=c.slot(U);
c.assign(v_stage_62,arg(args,0));
c.assign(v_dpi_63,arg(args,1));
{
let v_settings_64=Cell::new(U);
let v_identity_65=Cell::new(U);
let v_stages_66=Cell::new(U);
let v_confirmed_67=Cell::new(U);
let _=c.method(this,S("requireDpi"),&[c.val(v_dpi_63)])?;
store(&v_settings_64,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_62),c.get(v_settings_64.get(),S("stageCount"))?])?;
store(&v_identity_65,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_stages_66,c.method(c.get(v_settings_64.get(),S("dpiStages"))?,S("map"),&[c.func(v_callback_68,false,Some(this),&[v_stage_62,v_dpi_63])])?);
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDpi")?,U,&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[v_settings_64.get(),c.get(v_identity_65.get(),S("workMode"))?])?,v_stages_66.get(),c.get(v_settings_64.get(),S("stageCount"))?])?])?)?;
store(&v_confirmed_67,c.get(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("dpiStages"))?,c.val(v_stage_62))?);
if c.truth(B(!c.eq(v_confirmed_67.get(),c.val(v_dpi_63)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_67.get(),S(" DPI on stage "),c.add(c.val(v_stage_62),D(1.0)),S(" instead of "),c.val(v_dpi_63),S(" DPI.")])])?);}
return Ok(v_confirmed_67.get());
}
Ok(U)
}
// Keychron1kHidClient_setActiveDpiStage @ 155
fn v_Keychron1kHidClient_setActiveDpiStage_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_72=Cell::new(U);
store(&v_stage_72,arg(args,0));
{
let v_settings_73=Cell::new(U);
let v_confirmed_74=Cell::new(U);
store(&v_settings_73,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_72.get(),c.get(v_settings_73.get(),S("stageCount"))?])?;
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDpi")?,U,&[v_stage_72.get(),c.get(v_settings_73.get(),S("dpiStages"))?,c.get(v_settings_73.get(),S("stageCount"))?])?])?)?;
store(&v_confirmed_74,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[c.wait(c.method(this,S("readSettings"),&[])?)?,c.get(c.wait(c.method(this,S("readIdentity"),&[])?)?,S("workMode"))?])?);
if c.truth(B(!c.eq(v_confirmed_74.get(),v_stage_72.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept DPI stage "),c.add(v_confirmed_74.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_74.get());
}
Ok(U)
}
// Keychron1kHidClient_setDpiStageCount @ 164
fn v_Keychron1kHidClient_setDpiStageCount_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_76=Cell::new(U);
store(&v_count_76,arg(args,0));
{
let v_settings_77=Cell::new(U);
let v_activeStage_78=Cell::new(U);
let v_confirmed_79=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_76.get()])?));if !c.truth(left){B(c.cmp(v_count_76.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_76.get(),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" holds between 1 and "),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
store(&v_settings_77,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_activeStage_78,c.method(c.global("Math"),S("min"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[v_settings_77.get(),c.get(c.wait(c.method(this,S("readIdentity"),&[])?)?,S("workMode"))?])?,D(c.num(v_count_76.get())-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDpi")?,U,&[v_activeStage_78.get(),c.get(v_settings_77.get(),S("dpiStages"))?,v_count_76.get()])?])?)?;
store(&v_confirmed_79,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("stageCount"))?);
if c.truth(B(!c.eq(v_confirmed_79.get(),v_count_76.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_79.get(),S(" DPI stages instead of "),v_count_76.get(),S(".")])])?);}
return Ok(v_confirmed_79.get());
}
Ok(U)
}
// callback @ 178
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rateHz_81=caps[0];
let v_value_85=Cell::new(U);
store(&v_value_85,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,v_value_85.get())?,c.val(v_rateHz_81))))
}
// Keychron1kHidClient_setPollingRate @ 177
fn v_Keychron1kHidClient_setPollingRate_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_81=c.slot(U);
c.assign(v_rateHz_81,arg(args,0));
{
let v_gear_82=Cell::new(U);
let v_actual_83=Cell::new(U);
store(&v_gear_82,c.method(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"POLLING_TABLE")?,S("findIndex"),&[c.func(v_callback_84,false,Some(this),&[v_rateHz_81])])?);
if c.truth(B(c.cmp(v_gear_82.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" does not support "),c.val(v_rateHz_81),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&{let mut v_v_86=Vec::new();v_v_86.push(c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("polling"))?);v_v_86.push(v_gear_82.get());v_v_86.push(v_gear_82.get());v_v_86.extend(c.items(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"POLLING_TABLE")?)?);v_v_86})])?)?;
store(&v_actual_83,c.method(this,S("pollingRate"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,c.wait(c.method(this,S("readIdentity"),&[])?)?])?);
if c.truth(B(!c.eq(v_actual_83.get(),c.val(v_rateHz_81)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_actual_83.get(),S(" Hz instead of "),c.val(v_rateHz_81),S(" Hz.")])])?);}
return Ok(v_actual_83.get());
}
Ok(U)
}
// callback @ 188
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_88=caps[0];
let v_name_93=Cell::new(U);
let v_v_94=arg(args,0);store(&v_name_93,c.get(v_v_94,D(0.0))?);
Ok(B(c.eq(v_name_93.get(),c.val(v_lod_88))))
}
// Keychron1kHidClient_setLiftOffDistance @ 187
fn v_Keychron1kHidClient_setLiftOffDistance_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_88=c.slot(U);
c.assign(v_lod_88,arg(args,0));
{
let v_code_89=Cell::new(U);
let v_confirmed_90=Cell::new(U);
store(&v_code_89,'v_opt_91: {c.get({let optional=c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLiftOffStops")?,U,&[c.method(this,S("lodChoices"),&[])?])?,S("find"),&[c.func(v_callback_92,false,Some(this),&[v_lod_88])])?;if optional.nil(){break 'v_opt_91 U;}optional},D(1.0))?});
if c.truth(B(c.eq(v_code_89.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no "),c.val(v_lod_88),S(" lift-off distance.")])])?);}
store(&v_confirmed_90,c.wait(c.method(this,S("writeSensor"),&[{let v_obj_95=c.obj(&[]);c.copy(v_obj_95,c.wait(c.method(this,S("readSettings"),&[])?)?)?;
c.set(v_obj_95,S("lod"),v_code_89.get())?;v_obj_95}])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_90.get(),S("lod"))?,v_code_89.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept lift-off code "),c.get(v_confirmed_90.get(),S("lod"))?,S(".")])])?);}
return Ok(c.val(v_lod_88));
}
Ok(U)
}
// Keychron1kHidClient_setMotionSync @ 196
fn v_Keychron1kHidClient_setMotionSync_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_97=Cell::new(U);
store(&v_enabled_97,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("motionSync"),v_enabled_97.get()])?);
}
Ok(U)
}
// Keychron1kHidClient_setAngleSnapping @ 199
fn v_Keychron1kHidClient_setAngleSnapping_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_99=Cell::new(U);
store(&v_enabled_99,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("angleSnapping"),v_enabled_99.get()])?);
}
Ok(U)
}
// Keychron1kHidClient_setRippleControl @ 202
fn v_Keychron1kHidClient_setRippleControl_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_101=Cell::new(U);
store(&v_enabled_101,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("rippleControl"),v_enabled_101.get()])?);
}
Ok(U)
}
// Keychron1kHidClient_setDebounceTime @ 205
fn v_Keychron1kHidClient_setDebounceTime_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_103=Cell::new(U);
store(&v_debounceMs_103,arg(args,0));
{
let v_confirmed_104=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_103.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_103.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_103.get(),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" debounce must be between 0 and "),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDebounce")?,U,&[v_debounceMs_103.get()])?])?)?;
store(&v_confirmed_104,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_104.get(),v_debounceMs_103.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_104.get(),S(" ms debounce instead of "),v_debounceMs_103.get(),S(" ms.")])])?);}
return Ok(v_confirmed_104.get());
}
Ok(U)
}
// callback @ 218
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_106=caps[0];
let v_entry_114=Cell::new(U);
store(&v_entry_114,arg(args,0));
Ok(B(c.eq(c.get(v_entry_114.get(),S("name"))?,c.val(v_button_106))))
}
// callback @ 225
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_108=caps[0];
let v_expected_110=caps[1];
let v_entry_116=Cell::new(U);
store(&v_entry_116,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(c.get(v_entry_116.get(),S("button"))?,S("index"))?,c.get(c.val(v_slot_108),S("index"))?))){c.val(v_expected_110)}else{c.get(v_entry_116.get(),S("action"))?}})
}
// Keychron1kHidClient_setButtonMapping @ 216
fn v_Keychron1kHidClient_setButtonMapping_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_106=c.slot(U);
let v_action_107=Cell::new(U);
c.assign(v_button_106,arg(args,0));
store(&v_action_107,arg(args,1));
{
let v_slot_108=c.slot(U);
let v_code_109=Cell::new(U);
let v_expected_110=c.slot(U);
let v_after_111=Cell::new(U);
let v_confirmed_112=Cell::new(U);
let _=c.wait(c.method(this,S("readModel"),&[c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?;
c.assign(v_slot_108,c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtons")?,U,&[{let left=c.get(this,S("model"))?;if left.nil(){U}else{left}}])?,S("find"),&[c.func(v_callback_113,false,Some(this),&[v_button_106])])?);
if c.truth(B(!c.truth(c.val(v_slot_108)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no \""),c.val(v_button_106),S("\" button.")])])?);}
store(&v_code_109,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeButton")?,U,&[v_action_107.get(),S("1k")])?);
if c.truth(B(!c.truth(v_code_109.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_107.get(),S("\".")])])?);}
c.assign(v_expected_110,{if c.truth(B(c.eq(v_action_107.get(),S("Default")))){c.get(c.val(v_slot_108),S("defaultAction"))?}else{v_action_107.get()}});
store(&v_after_111,c.method(c.wait(c.method(this,S("readButtons"),&[])?)?,S("map"),&[c.func(v_callback_115,false,Some(this),&[v_slot_108,v_expected_110])])?);
if c.truth(B(!c.truth(c.method(v_after_111.get(),S("includes"),&[S("Left Click")])?))){return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_BUTTON_REPORT_ID")?,c.list(&{let mut v_v_117=Vec::new();v_v_117.push(c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("writeButton"))?);v_v_117.push(c.get(c.val(v_slot_108),S("index"))?);v_v_117.push(D(0.0));v_v_117.extend(c.items(v_code_109.get())?);v_v_117})])?)?;
store(&v_confirmed_112,c.wait(c.method(this,S("readButton"),&[c.val(v_slot_108)])?)?);
if c.truth(B(!c.eq(v_confirmed_112.get(),c.val(v_expected_110)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_112.get(),S(" on "),c.val(v_button_106),S(" instead of "),v_action_107.get(),S(".")])])?);}
}
Ok(U)
}
// Keychron1kHidClient_setLighting @ 234
fn v_Keychron1kHidClient_setLighting_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_119=Cell::new(U);
store(&v_lighting_119,arg(args,0));
{
let v_offered_120=Cell::new(U);
let v_light_121=Cell::new(U);
let v_confirmed_122=Cell::new(U);
let _=c.wait(c.method(this,S("readModel"),&[c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?;
store(&v_offered_120,'v_opt_123: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_123 U;}optional},S("light"))?});
if c.truth(B(!c.truth(v_offered_120.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no lighting.")])])?);}
store(&v_light_121,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeLighting")?,U,&[v_lighting_119.get(),v_offered_120.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("writeLightMode"))?,D(1.0),c.get(v_light_121.get(),S("mode"))?])])?)?;
if c.truth(B(!c.eq(c.get(v_light_121.get(),S("mode"))?,D(0.0)))){{

let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("writeLightBrightness"))?,D(1.0),c.get(v_light_121.get(),S("mode"))?,c.get(v_light_121.get(),S("brightness"))?])])?)?;
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("writeLightSpeed"))?,D(1.0),c.get(v_light_121.get(),S("mode"))?,c.get(v_light_121.get(),S("speed"))?])])?)?;
let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&{let mut v_v_124=Vec::new();v_v_124.push(c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("writeLightColor"))?);v_v_124.push(D(1.0));v_v_124.push(c.get(v_light_121.get(),S("mode"))?);v_v_124.extend(c.items(c.get(v_light_121.get(),S("rgb"))?)?);v_v_124})])?)?;
}}
store(&v_confirmed_122,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[c.wait(c.method(this,S("readLight"),&[])?)?,v_offered_120.get()])?);
if c.truth(B(!c.eq(c.get(v_confirmed_122.get(),S("mode"))?,c.get(v_lighting_119.get(),S("mode"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept its "),{let left=c.get(v_confirmed_122.get(),S("mode"))?;if left.nil(){S("previous")}else{left}},S(" lighting.")])])?);}
return Ok(v_confirmed_122.get());
}
Ok(U)
}
// Keychron1kHidClient_label @ 251
fn v_Keychron1kHidClient_label_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_126: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_126 U;}optional},S("name"))?};if left.nil(){S("Keychron mouse")}else{left}});
}
Ok(U)
}
// Keychron1kHidClient_receiver @ 254
fn v_Keychron1kHidClient_receiver_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("identity"))?){B(c.eq(c.get(c.get(this,S("identity"))?,S("workMode"))?,D(1.0)))}else{c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}});
}
Ok(U)
}
// Keychron1kHidClient_pollingRate @ 257
fn v_Keychron1kHidClient_pollingRate_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_129=Cell::new(U);
let v_identity_130=Cell::new(U);
store(&v_settings_129,arg(args,0));
store(&v_identity_130,arg(args,1));
{

return Ok({let left=c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,{let left=c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"POLLING_TABLE")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveGear")?,U,&[v_settings_129.get(),c.get(v_identity_130.get(),S("workMode"))?])?)?;if left.nil(){D(2.0)}else{left}})?;if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// Keychron1kHidClient_lodChoices @ 260
fn v_Keychron1kHidClient_lodChoices_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("model"))?){{let left=c.get(c.get(this,S("model"))?,S("lod"))?;if left.nil(){c.list(&[])}else{left}}}else{c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_STANDARD_LOD")?}});
}
Ok(U)
}
// Keychron1kHidClient_writeSensorFlag @ 263
fn v_Keychron1kHidClient_writeSensorFlag_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_133=Cell::new(U);
let v_enabled_134=Cell::new(U);
store(&v_flag_133,arg(args,0));
store(&v_enabled_134,arg(args,1));
{
let v_confirmed_135=Cell::new(U);
store(&v_confirmed_135,c.wait(c.method(this,S("writeSensor"),&[{let v_obj_136=c.obj(&[]);c.copy(v_obj_136,c.wait(c.method(this,S("readSettings"),&[])?)?)?;
c.set(v_obj_136,v_flag_133.get(),v_enabled_134.get())?;v_obj_136}])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_135.get(),v_flag_133.get())?,v_enabled_134.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_flag_133.get(),S(" "),{if c.truth(c.get(v_confirmed_135.get(),v_flag_133.get())?){S("on")}else{S("off")}},S(".")])])?);}
return Ok(c.get(v_confirmed_135.get(),v_flag_133.get())?);
}
Ok(U)
}
// Keychron1kHidClient_writeSensor @ 270
fn v_Keychron1kHidClient_writeSensor_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_138=Cell::new(U);
store(&v_next_138,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeSensor")?,U,&[v_next_138.get()])?])?)?;
return Ok(c.wait(c.method(this,S("readSettings"),&[])?)?);
}
Ok(U)
}
// Keychron1kHidClient_unreachableStatus @ 274
fn v_Keychron1kHidClient_unreachableStatus_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_140=Cell::new(U);
store(&v_identity_140,arg(args,0));
{
let v_name_141=Cell::new(U);
store(&v_name_141,c.get(this,S("label"))?);
return Ok(c.obj(&[(S("brand"),S("Keychron")),
(S("name"),v_name_141.get()),
(S("ui"),c.obj(&[(S("family"),S("keychron-1k")),
(S("defaultDisplayName"),v_name_141.get()),
(S("settingsReady"),B(false)),
(S("statusNote"),{if c.truth(B(c.eq(c.get(v_identity_140.get(),S("workMode"))?,D(1.0)))){S("The mouse did not answer through the receiver. Wake it and reconnect.")}else{S("The mouse did not answer its settings reads. Reconnect it and try again.")}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(B(c.eq(c.get(v_identity_140.get(),S("workMode"))?,D(0.0)))){S("Wired")}else{S("Wireless")}}),
(S("liftOffDistance"),Null),
(S("firmware"),{if c.truth(c.get(v_identity_140.get(),S("firmware"))?){c.list(&[c.get(v_identity_140.get(),S("firmware"))?])}else{c.list(&[])}})]));
}
Ok(U)
}
// Keychron1kHidClient_requireDpi @ 297
fn v_Keychron1kHidClient_requireDpi_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_143=Cell::new(U);
store(&v_dpi_143,arg(args,0));
{
let v_min_144=Cell::new(U);
let v_max_145=Cell::new(U);
let v_v_147={let left='v_opt_146: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_146 U;}optional},S("dpi"))?};if left.nil(){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEFAULT_DPI")?}else{left}};store(&v_min_144,c.get(v_v_147,D(0.0))?);store(&v_max_145,c.get(v_v_147,D(1.0))?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_143.get()])?));if !c.truth(left){B(c.cmp(v_dpi_143.get(),v_min_144.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_143.get(),v_max_145.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_143.get())%c.num(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" DPI must be a multiple of "),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?,S(" between "),v_min_144.get(),S(" and "),v_max_145.get(),S(".")])])?);
}}
}
Ok(U)
}
// Keychron1kHidClient_requireStage @ 303
fn v_Keychron1kHidClient_requireStage_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_149=Cell::new(U);
let v_stageCount_150=Cell::new(U);
store(&v_stage_149,arg(args,0));
store(&v_stageCount_150,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_149.get()])?));if !c.truth(left){B(c.cmp(v_stage_149.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_149.get(),v_stageCount_150.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_stageCount_150.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 310
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_154=Cell::new(U);
store(&v_answer_154,arg(args,0));
Ok(B(c.eq(c.get(v_answer_154.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("status"))?)))
}
// Keychron1kHidClient_readSettings @ 308
fn v_Keychron1kHidClient_readSettings_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_152=Cell::new(U);
let _=c.wait(c.method(this,S("readModel"),&[c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?;
store(&v_bytes_152,c.wait(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("status"))?]),c.func(v_callback_153,false,Some(this),&[])])?)?);
return Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeSettings")?,U,&[v_bytes_152.get()])?);
}
Ok(U)
}
// callback @ 317
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 317
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_160=Cell::new(U);
store(&v_answer_160,arg(args,0));
Ok(B(c.eq(c.get(v_answer_160.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("identity"))?)))
}
// callback @ 320
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 318
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_163=Cell::new(U);
store(&v_answer_163,arg(args,0));
Ok(B(c.eq(c.get(v_answer_163.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("firmware"))?)))
}
// Keychron1kHidClient_readIdentity @ 314
fn v_Keychron1kHidClient_readIdentity_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_156=Cell::new(U);
let v_firmware_157=Cell::new(U);
if c.truth(c.get(this,S("identity"))?){return Ok(c.get(this,S("identity"))?);}
store(&v_bytes_156,c.wait(c.method(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("identity"))?]),c.func(v_callback_159,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_158,false,Some(this),&[])])?)?);
store(&v_firmware_157,c.wait(c.method(c.method(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("firmware"))?]),c.func(v_callback_162,false,Some(this),&[])])?,S("then"),&[c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherFirmware")?])?,S("catch"),&[c.func(v_callback_161,false,Some(this),&[])])?)?);
let _={let obj=this;let key=S("identity");c.set(obj,key,c.obj(&[(S("firmware"),{let left=v_firmware_157.get();if left.nil(){{if c.truth(v_bytes_156.get()){c.concat(&[S("v"),c.get(v_bytes_156.get(),D(8.0))?,S("."),D((c.int({let left=c.get(v_bytes_156.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64),S("."),D((c.int({let left=c.get(v_bytes_156.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64),S("")])}else{Null}}}else{left}}),
(S("workMode"),{if c.truth(v_bytes_156.get()){D((c.int({let left=c.get(v_bytes_156.get(),D(9.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(7.0)))as f64)}else{c.call(c.global("Number"),U,&[c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?])?}}),
(S("productId"),{if c.truth(v_bytes_156.get()){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_bytes_156.get(),D(5.0)])?}else{Null}}),
(S("batteryPercent"),{let left='v_opt_164: {c.get({let optional=v_bytes_156.get();if optional.nil(){break 'v_opt_164 U;}optional},D(10.0))?};if left.nil(){D(255.0)}else{left}}),
(S("powerState"),D((c.int({let left='v_opt_165: {c.get({let optional=v_bytes_156.get();if optional.nil(){break 'v_opt_165 U;}optional},D(11.0))?};if left.nil(){D(0.0)}else{left}})&c.int(D(3.0)))as f64))]))?};
return Ok(c.get(this,S("identity"))?);
}
Ok(U)
}
// callback @ 332
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_169=Cell::new(U);
store(&v_answer_169,arg(args,0));
Ok(B(c.eq(c.get(v_answer_169.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("identity"))?)))
}
// Keychron1kHidClient_readPower @ 331
fn v_Keychron1kHidClient_readPower_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_167=Cell::new(U);
store(&v_bytes_167,c.wait(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("identity"))?]),c.func(v_callback_168,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("batteryPercent"),{let left=c.get(v_bytes_167.get(),D(10.0))?;if left.nil(){D(255.0)}else{left}}),
(S("powerState"),D((c.int({let left=c.get(v_bytes_167.get(),D(11.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(3.0)))as f64))]));
}
Ok(U)
}
// callback @ 341
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 341
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_176=Cell::new(U);
store(&v_answer_176,arg(args,0));
Ok(B(c.eq(c.get(v_answer_176.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("receiverState"))?)))
}
// Keychron1kHidClient_readModel @ 336
fn v_Keychron1kHidClient_readModel_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_171=Cell::new(U);
store(&v_identity_171,arg(args,0));
{
let v_model_172=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("model"))?,U))){return Ok(c.get(this,S("model"))?);}
store(&v_model_172,{let left=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[c.get(v_identity_171.get(),S("productId"))?])?}else{left}});
if c.truth({let left=B(!c.truth(v_model_172.get()));if c.truth(left){B(c.eq(c.get(v_identity_171.get(),S("workMode"))?,D(1.0)))}else{left}}){{
let v_list_173=Cell::new(U);
store(&v_list_173,c.wait(c.method(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("receiverState"))?]),c.func(v_callback_175,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_174,false,Some(this),&[])])?)?);
let _={store(&v_model_172,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[{if c.truth(v_list_173.get()){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeConnectedMouse")?,U,&[v_list_173.get()])?}else{Null}}])?)};
}}
let _={let obj=this;let key=S("model");c.set(obj,key,{let left=v_model_172.get();if left.nil(){Null}else{left}})?};
return Ok(c.get(this,S("model"))?);
}
Ok(U)
}
// Keychron1kHidClient_readButtons @ 347
fn v_Keychron1kHidClient_readButtons_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buttons_178=Cell::new(U);
let v_result_179=Cell::new(U);
store(&v_buttons_178,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtons")?,U,&[{let left=c.get(this,S("model"))?;if left.nil(){U}else{left}}])?);
if c.truth(B(!c.truth(c.get(v_buttons_178.get(),S("length"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("OpenMouse does not know the "),c.get(this,S("label"))?,S(" buttons.")])])?);}
store(&v_result_179,c.list(&[]));
{'v_loop_180: for elem in c.items(v_buttons_178.get())?{c.step()?;let v_button_181=Cell::new(U);store(&v_button_181,elem);'v_loop_180_next: {let _=c.method(v_result_179.get(),S("push"),&[c.obj(&[(S("button"),v_button_181.get()),
(S("action"),c.wait(c.method(this,S("readButton"),&[v_button_181.get()])?)?)])])?;}}}
return Ok(v_result_179.get());
}
Ok(U)
}
// callback @ 357
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_183=caps[0];
let v_answer_186=Cell::new(U);
store(&v_answer_186,arg(args,0));
Ok({let left=B(c.eq(c.get(v_answer_186.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readButton"))?));if c.truth(left){B(c.eq(c.get(v_answer_186.get(),D(1.0))?,c.get(c.val(v_button_183),S("index"))?))}else{left}})
}
// Keychron1kHidClient_readButton @ 356
fn v_Keychron1kHidClient_readButton_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_183=c.slot(U);
c.assign(v_button_183,arg(args,0));
{
let v_bytes_184=Cell::new(U);
store(&v_bytes_184,c.wait(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_BUTTON_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readButton"))?,c.get(c.val(v_button_183),S("index"))?]),c.func(v_callback_185,false,Some(this),&[v_button_183])])?)?);
return Ok({let left=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeButton")?,U,&[v_bytes_184.get(),S("1k")])?;if left.nil(){c.get(c.val(v_button_183),S("defaultAction"))?}else{left}});
}
Ok(U)
}
// callback @ 362
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_191=Cell::new(U);
store(&v_answer_191,arg(args,0));
Ok(B(c.eq(c.get(v_answer_191.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readLightMode"))?)))
}
// callback @ 363
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_193=Cell::new(U);
store(&v_answer_193,arg(args,0));
Ok(B(c.eq(c.get(v_answer_193.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readLight"))?)))
}
// Keychron1kHidClient_readLight @ 361
fn v_Keychron1kHidClient_readLight_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mode_188=Cell::new(U);
let v_bytes_189=Cell::new(U);
store(&v_mode_188,{let left=c.get(c.wait(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readLightMode"))?]),c.func(v_callback_190,false,Some(this),&[])])?)?,D(3.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_bytes_189,c.wait(c.method(this,S("request"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_REPORT_ID")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"CMD")?,S("readLight"))?,v_mode_188.get()]),c.func(v_callback_192,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("mode"),v_mode_188.get()),
(S("brightness"),{let left=c.get(v_bytes_189.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}}),
(S("speed"),{let left=c.get(v_bytes_189.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}),
(S("rgb"),c.list(&[{let left=c.get(v_bytes_189.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_189.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_189.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}}]))]));
}
Ok(U)
}
// callback @ 368
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 368
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// Keychron1kHidClient_write @ 367
fn v_Keychron1kHidClient_write_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_195=Cell::new(U);
let v_payload_196=Cell::new(U);
store(&v_reportId_195,arg(args,0));
store(&v_payload_196,arg(args,1));
{

let _=c.wait(c.method(c.method(this,S("request"),&[v_reportId_195.get(),c.method(c.global("Array"),S("from"),&[v_payload_196.get()])?,c.func(v_callback_198,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_197,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 376
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_200=caps[0];
let v_payload_201=caps[1];
let v_match_202=caps[2];


{
let v_packet_205=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_packet_205,c.new_(c.global("Uint8Array"),&[{if c.truth(B(c.eq(c.val(v_reportId_200),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_1K_BUTTON_REPORT_ID")?))){c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"BUTTON_REPORT_LENGTH")?}else{c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"REPORT_LENGTH")?}}])?);
let _=c.method(v_packet_205.get(),S("set"),&[c.method(c.val(v_payload_201),S("slice"),&[D(0.0),c.get(v_packet_205.get(),S("length"))?])?])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.val(v_reportId_200),v_packet_205.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_206=Cell::new(U);store(&v_error_206,caught);{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the "),c.get(this,S("label"))?,S(" HID report. "),{if c.truth(B(c.is_a(v_error_206.get(),c.global("Error")))){c.get(v_error_206.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_206.get()])?}},S("")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let v_attempt_208=Cell::new(U);store(&v_attempt_208,D(0.0));'v_loop_207: while c.truth(B(c.cmp(v_attempt_208.get(),c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"ANSWER_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_207_next: {{
let v_view_209=Cell::new(U);
let v_answer_210=Cell::new(U);
if c.truth({let left=B(c.cmp(v_attempt_208.get(),D(0.0))>0.0);if !c.truth(left){c.get(this,S("receiver"))?}else{left}}){let _=c.wait(c.call(c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"delay")?,U,&[{if c.truth(B(c.cmp(v_attempt_208.get(),D(0.0))>0.0)){c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"ANSWER_RETRY_MS")?}else{c.load("m_drivers_keychron_mouse_1k_hid",super::m_drivers_keychron_mouse_1k_hid::init,"RECEIVER_ANSWER_DELAY_MS")?}}])?)?;}
store(&v_view_209,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.val(v_reportId_200)])?)?);
store(&v_answer_210,c.method(c.new_(c.global("Uint8Array"),&[c.get(v_view_209.get(),S("buffer"))?,c.get(v_view_209.get(),S("byteOffset"))?,c.get(v_view_209.get(),S("byteLength"))?])?,S("slice"),&[D(1.0)])?);
if c.truth(c.call(c.val(v_match_202),U,&[v_answer_210.get()])?){return Ok(v_answer_210.get());}
}}let _={let old=v_attempt_208.get();let new=c.add(old,D(1.0));store(&v_attempt_208,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer command 0x"),'v_opt_211: {{let recv=c.get(c.val(v_payload_201),D(0.0))?;if recv.nil(){break 'v_opt_211 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])])?);
}
Ok(U)
}
// callback @ 396
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// Keychron1kHidClient_request @ 375
fn v_Keychron1kHidClient_request_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_200=c.slot(U);
let v_payload_201=c.slot(U);
let v_match_202=c.slot(U);
c.assign(v_reportId_200,arg(args,0));
c.assign(v_payload_201,arg(args,1));
c.assign(v_match_202,arg(args,2));
{
let v_run_203=Cell::new(U);
store(&v_run_203,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_204,true,Some(this),&[v_reportId_200,v_payload_201,v_match_202])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_203.get(),S("catch"),&[c.func(v_callback_212,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_203.get())?);
}
Ok(U)
}
// Keychron1kHidClient_fields @ 0
fn v_Keychron1kHidClient_fields_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("model");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
