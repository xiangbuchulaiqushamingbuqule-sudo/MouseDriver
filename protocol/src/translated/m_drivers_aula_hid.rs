// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/aula/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_aula_hid","hasSettingsReport",c.func(v_hasSettingsReport_1,false,None,&[]));
c.define("m_drivers_aula_hid","NAME",S("AULA SC380 Pro"));
c.define("m_drivers_aula_hid","MODEL_SIGNATURE",c.list(&[D(4.0),D(0.0),D(0.0),D(0.0),D(0.0),D(46.0)]));
c.define("m_drivers_aula_hid","WRITE_SETTINGS",D(4.0));
c.define("m_drivers_aula_hid","READ_IDENTITY",D(5.0));
c.define("m_drivers_aula_hid","READ_LINK",D(7.0));
c.define("m_drivers_aula_hid","READ_BATTERY",D(9.0));
c.define("m_drivers_aula_hid","delay",c.func(v_callback_5,false,Some(this),&[]));
c.define("m_drivers_aula_hid","AulaSc380ProHidClient",{let class=c.class("AulaSc380ProHidClient",U,c.func(v_AulaSc380ProHidClient_fields_91,false,None,&[]),c.func(v_AulaSc380ProHidClient_constructor_9,false,None,&[]),&[(true,false,"isSupported",c.func(v_AulaSc380ProHidClient_isSupported_11,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_AulaSc380ProHidClient_supportedPollingRates_13,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AulaSc380ProHidClient_getDpiOptions_15,false,None,&[])),
(false,false,"open",c.func(v_AulaSc380ProHidClient_open_19,true,None,&[])),
(false,false,"close",c.func(v_AulaSc380ProHidClient_close_20,true,None,&[])),
(false,false,"readStatus",c.func(v_AulaSc380ProHidClient_readStatus_22,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AulaSc380ProHidClient_setPollingRate_36,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AulaSc380ProHidClient_setActiveDpiStage_43,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AulaSc380ProHidClient_setDpiStageValue_50,false,None,&[])),
(false,false,"setDpiStageAxes",c.func(v_AulaSc380ProHidClient_setDpiStageAxes_53,false,None,&[])),
(false,false,"setDpi",c.func(v_AulaSc380ProHidClient_setDpi_61,false,None,&[])),
(false,false,"identify",c.func(v_AulaSc380ProHidClient_identify_69,true,None,&[])),
(false,false,"isLinked",c.func(v_AulaSc380ProHidClient_isLinked_74,true,None,&[])),
(false,false,"readSettings",c.func(v_AulaSc380ProHidClient_readSettings_75,false,None,&[])),
(false,false,"read",c.func(v_AulaSc380ProHidClient_read_76,true,None,&[])),
(false,false,"update",c.func(v_AulaSc380ProHidClient_update_81,false,None,&[])),
(false,false,"run",c.func(v_AulaSc380ProHidClient_run_86,false,None,&[]))]);class});
Ok(U)
}
// callback @ 11
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_4=Cell::new(U);
store(&v_report_4,arg(args,0));
Ok(B(c.eq(c.get(v_report_4.get(),S("reportId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?)))
}
// hasSettingsReport @ 9
fn v_hasSettingsReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_2=Cell::new(U);
store(&v_collection_2,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_collection_2.get(),S("usagePage"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_2.get(),S("usage"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_2.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.get(v_collection_2.get(),S("children"))?,S("some"),&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"hasSettingsReport")?])?}else{left}});
}
Ok(U)
}
// callback @ 8
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_6=caps[0];
let v_resolve_8=Cell::new(U);
store(&v_resolve_8,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_8.get(),c.val(v_ms_6)])?)
}
// callback @ 8
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_6=c.slot(U);
c.assign(v_ms_6,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_7,false,Some(this),&[v_ms_6])])?)
}
// AulaSc380ProHidClient_constructor @ 18
fn v_AulaSc380ProHidClient_constructor_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_10.get())?};
}
Ok(U)
}
// AulaSc380ProHidClient_isSupported @ 21
fn v_AulaSc380ProHidClient_isSupported_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_12.get(),S("vendorId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_12.get(),S("productId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_RECEIVER_ID")?))}else{left}};if c.truth(left){c.method(c.get(v_device_12.get(),S("collections"))?,S("some"),&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"hasSettingsReport")?])?}else{left}});
}
Ok(U)
}
// AulaSc380ProHidClient_supportedPollingRates @ 25
fn v_AulaSc380ProHidClient_supportedPollingRates_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_POLLING_RATES")?)?);v_v_14}));
}
Ok(U)
}
// callback @ 29
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___17=Cell::new(U);
let v_index_18=Cell::new(U);
store(&v___17,arg(args,0));
store(&v_index_18,arg(args,1));
Ok(D(c.num(c.add(v_index_18.get(),D(1.0)))*c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))
}
// AulaSc380ProHidClient_getDpiOptions @ 28
fn v_AulaSc380ProHidClient_getDpiOptions_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_MAX_DPI")?)/c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))]),c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// AulaSc380ProHidClient_open @ 31
fn v_AulaSc380ProHidClient_open_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 36
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AulaSc380ProHidClient_close @ 35
fn v_AulaSc380ProHidClient_close_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_21,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 47
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 42
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_linked_24=Cell::new(U);
let v_settings_25=Cell::new(U);
let v_battery_26=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("identify"),&[])?)?;
store(&v_linked_24,c.wait(c.method(this,S("isLinked"),&[])?)?);
store(&v_settings_25,{if c.truth(v_linked_24.get()){c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[c.wait(c.method(this,S("readSettings"),&[])?)?])?}else{Null}});
store(&v_battery_26,{if c.truth(v_linked_24.get()){'v_opt_27: {c.get({let optional=c.wait(c.method(c.method(this,S("read"),&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"READ_BATTERY")?,D(1.0),D(1.0)])?,S("catch"),&[c.func(v_callback_28,false,Some(this),&[])])?)?;if optional.nil(){break 'v_opt_27 U;}optional},D(0.0))?}}else{U}});
return Ok(c.obj(&[(S("brand"),S("AULA")),
(S("name"),c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"NAME")?),
(S("ui"),{let v_obj_29=c.obj(&[]);c.set(v_obj_29,S("family"),S("aula-sc380-pro"))?;
c.set(v_obj_29,S("defaultDisplayName"),c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"NAME")?)?;
c.set(v_obj_29,S("settingsReady"),B(!c.eq(v_settings_25.get(),Null)))?;
c.set(v_obj_29,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_29,S("hideProcessingCard"),B(true))?;
c.set(v_obj_29,S("hideSleepCard"),B(true))?;
c.set(v_obj_29,S("hideSignalCard"),B(true))?;
c.copy(v_obj_29,{if c.truth(v_settings_25.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(v_settings_25.get(),S("x"))?,S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?),
(S("maxDpi"),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_MAX_DPI")?),
(S("stepDpi"),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)]))])}else{c.obj(&[(S("statusNote"),S("Wake the mouse to read its settings."))])}})?;v_obj_29}),
(S("dpi"),{let left='v_opt_30: {c.get(c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_30 U;}optional},S("x"))?,c.get(v_settings_25.get(),S("active"))?)?};if left.nil(){D(0.0)}else{left}}),
(S("dpiY"),'v_opt_31: {c.get(c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_31 U;}optional},S("y"))?,c.get(v_settings_25.get(),S("active"))?)?}),
(S("dpiStages"),'v_opt_32: {c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_32 U;}optional},S("x"))?}),
(S("dpiStagesY"),'v_opt_33: {c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_33 U;}optional},S("y"))?}),
(S("activeDpiStage"),'v_opt_34: {c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_34 U;}optional},S("active"))?}),
(S("supportsSeparateDpiAxes"),B(!c.eq(v_settings_25.get(),Null))),
(S("pollingRateHz"),{let left='v_opt_35: {c.get({let optional=v_settings_25.get();if optional.nil(){break 'v_opt_35 U;}optional},S("polling"))?};if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("batteryPercent"),{if c.truth({let left=B(!c.eq(v_battery_26.get(),U));if c.truth(left){B(c.cmp(v_battery_26.get(),D(100.0))<=0.0)}else{left}}){v_battery_26.get()}else{Null}}),
(S("batteryState"),S("Unknown")),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// AulaSc380ProHidClient_readStatus @ 41
fn v_AulaSc380ProHidClient_readStatus_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_23,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 91
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_38=caps[0];
let v_block_40=Cell::new(U);
store(&v_block_40,arg(args,0));
{

let _={let obj=v_block_40.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_block_40.get(),D(2.0))?)&c.int(D(240.0)))as f64))|c.int(c.val(v_code_38)))as f64))?};
}
Ok(U)
}
// callback @ 91
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_37=caps[0];
let v_actual_42=Cell::new(U);
store(&v_actual_42,arg(args,0));
Ok(B(c.eq(c.get(v_actual_42.get(),S("polling"))?,c.val(v_hz_37))))
}
// AulaSc380ProHidClient_setPollingRate @ 87
fn v_AulaSc380ProHidClient_setPollingRate_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_37=c.slot(U);
c.assign(v_hz_37,arg(args,0));
{
let v_code_38=c.slot(U);
c.assign(v_code_38,c.add(c.method(c.get(this,S("supportedPollingRates"))?,S("indexOf"),&[c.val(v_hz_37)])?,D(1.0)));
if c.truth(B(c.eq(c.val(v_code_38),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("Unsupported AULA SC380 Pro polling rate.")])?);}
return Ok(c.method(this,S("update"),&[c.func(v_callback_39,false,Some(this),&[v_code_38]),c.func(v_callback_41,false,Some(this),&[v_hz_37])])?);
}
Ok(U)
}
// callback @ 94
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_44=caps[0];
let v_block_46=Cell::new(U);
let v_current_47=Cell::new(U);
store(&v_block_46,arg(args,0));
store(&v_current_47,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_44)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_44),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_44),c.get(c.get(v_current_47.get(),S("x"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC380 Pro DPI stage.")])?);
}}
let _={let obj=v_block_46.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.add(c.val(v_stage_44),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_block_46.get(),D(3.0))?)&c.int(D(15.0)))as f64)))as f64))?};
}
Ok(U)
}
// callback @ 99
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_44=caps[0];
let v_actual_49=Cell::new(U);
store(&v_actual_49,arg(args,0));
Ok(B(c.eq(c.get(v_actual_49.get(),S("active"))?,c.val(v_stage_44))))
}
// AulaSc380ProHidClient_setActiveDpiStage @ 93
fn v_AulaSc380ProHidClient_setActiveDpiStage_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_44=c.slot(U);
c.assign(v_stage_44,arg(args,0));
{

return Ok(c.method(this,S("update"),&[c.func(v_callback_45,false,Some(this),&[v_stage_44]),c.func(v_callback_48,false,Some(this),&[v_stage_44])])?);
}
Ok(U)
}
// AulaSc380ProHidClient_setDpiStageValue @ 101
fn v_AulaSc380ProHidClient_setDpiStageValue_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_51=Cell::new(U);
let v_dpi_52=Cell::new(U);
store(&v_stage_51,arg(args,0));
store(&v_dpi_52,arg(args,1));
{

return Ok(c.method(this,S("setDpiStageAxes"),&[v_stage_51.get(),v_dpi_52.get(),v_dpi_52.get()])?);
}
Ok(U)
}
// callback @ 105
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_54=caps[0];
let v_x_55=caps[1];
let v_y_56=caps[2];
let v_block_58=Cell::new(U);
store(&v_block_58,arg(args,0));
Ok(c.call(c.load("m_aula_index",super::m_aula_index::init,"setSc380ProStageDpi")?,U,&[v_block_58.get(),c.val(v_stage_54),c.val(v_x_55),c.val(v_y_56)])?)
}
// callback @ 105
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_54=caps[0];
let v_x_55=caps[1];
let v_y_56=caps[2];
let v_actual_60=Cell::new(U);
store(&v_actual_60,arg(args,0));
Ok({let left=B(c.eq(c.get(c.get(v_actual_60.get(),S("x"))?,c.val(v_stage_54))?,c.val(v_x_55)));if c.truth(left){B(c.eq(c.get(c.get(v_actual_60.get(),S("y"))?,c.val(v_stage_54))?,c.val(v_y_56)))}else{left}})
}
// AulaSc380ProHidClient_setDpiStageAxes @ 104
fn v_AulaSc380ProHidClient_setDpiStageAxes_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_54=c.slot(U);
let v_x_55=c.slot(U);
let v_y_56=c.slot(U);
c.assign(v_stage_54,arg(args,0));
c.assign(v_x_55,arg(args,1));
c.assign(v_y_56,arg(args,2));
{

return Ok(c.method(this,S("update"),&[c.func(v_callback_57,false,Some(this),&[v_stage_54,v_x_55,v_y_56]),c.func(v_callback_59,false,Some(this),&[v_stage_54,v_x_55,v_y_56])])?);
}
Ok(U)
}
// callback @ 109
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_63=caps[0];
let v_dpi_62=caps[1];
let v_block_65=Cell::new(U);
let v_current_66=Cell::new(U);
store(&v_block_65,arg(args,0));
store(&v_current_66,arg(args,1));
{

let _={c.assign(v_stage_63,c.get(v_current_66.get(),S("active"))?)};
let _=c.call(c.load("m_aula_index",super::m_aula_index::init,"setSc380ProStageDpi")?,U,&[v_block_65.get(),c.val(v_stage_63),c.val(v_dpi_62),c.val(v_dpi_62)])?;
}
Ok(U)
}
// callback @ 112
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_63=caps[0];
let v_dpi_62=caps[1];
let v_actual_68=Cell::new(U);
store(&v_actual_68,arg(args,0));
Ok({let left=B(c.eq(c.get(c.get(v_actual_68.get(),S("x"))?,c.val(v_stage_63))?,c.val(v_dpi_62)));if c.truth(left){B(c.eq(c.get(c.get(v_actual_68.get(),S("y"))?,c.val(v_stage_63))?,c.val(v_dpi_62)))}else{left}})
}
// AulaSc380ProHidClient_setDpi @ 107
fn v_AulaSc380ProHidClient_setDpi_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_62=c.slot(U);
c.assign(v_dpi_62,arg(args,0));
{
let v_stage_63=c.slot(U);
c.assign(v_stage_63,D(0.0));
return Ok(c.method(this,S("update"),&[c.func(v_callback_64,false,Some(this),&[v_stage_63,v_dpi_62]),c.func(v_callback_67,false,Some(this),&[v_stage_63,v_dpi_62])])?);
}
Ok(U)
}
// callback @ 116
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_signature_70=caps[0];
let v_byte_72=Cell::new(U);
let v_index_73=Cell::new(U);
store(&v_byte_72,arg(args,0));
store(&v_index_73,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_signature_70),v_index_73.get())?,v_byte_72.get())))
}
// AulaSc380ProHidClient_identify @ 114
fn v_AulaSc380ProHidClient_identify_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_signature_70=c.slot(U);
c.assign(v_signature_70,c.wait(c.method(this,S("read"),&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"READ_IDENTITY")?,D(1.0),c.get(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"MODEL_SIGNATURE")?,S("length"))?])?)?);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"MODEL_SIGNATURE")?,S("every"),&[c.func(v_callback_71,false,Some(this),&[v_signature_70])])?))){{

return Err(c.new_(c.global("Error"),&[S("This receiver did not identify as an AULA SC380 Pro.")])?);
}}
}
Ok(U)
}
// AulaSc380ProHidClient_isLinked @ 120
fn v_AulaSc380ProHidClient_isLinked_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.wait(c.method(this,S("read"),&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"READ_LINK")?,D(0.0),D(1.0)])?)?,D(0.0))?,D(1.0))));
}
Ok(U)
}
// AulaSc380ProHidClient_readSettings @ 123
fn v_AulaSc380ProHidClient_readSettings_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("read"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_READ_SETTINGS")?,D(0.0),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_SETTINGS_LENGTH")?])?);
}
Ok(U)
}
// AulaSc380ProHidClient_read @ 126
fn v_AulaSc380ProHidClient_read_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_77=Cell::new(U);
let v_argument_78=Cell::new(U);
let v_length_79=Cell::new(U);
store(&v_command_77,arg(args,0));
store(&v_argument_78,arg(args,1));
store(&v_length_79,arg(args,2));
{
let v_view_80=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[v_command_77.get(),v_argument_78.get(),v_length_79.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"delay")?,U,&[D(30.0)])?)?;
store(&v_view_80,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?])?)?);
return Ok(c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProReply")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_80.get(),S("buffer"))?,c.get(v_view_80.get(),S("byteOffset"))?,c.get(v_view_80.get(),S("byteLength"))?])?,v_command_77.get(),v_argument_78.get(),v_length_79.get()])?);
}
Ok(U)
}
// callback @ 133
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_82=caps[0];
let v_verify_83=caps[1];


{
let v_block_85=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("identify"),&[])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("isLinked"),&[])?)?))){return Err(c.new_(c.global("Error"),&[S("Wake the AULA SC380 Pro before changing settings.")])?);}
store(&v_block_85,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.call(c.val(v_edit_82),U,&[v_block_85.get(),c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[v_block_85.get()])?])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"WRITE_SETTINGS")?,D(0.0),c.get(v_block_85.get(),S("length"))?,v_block_85.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_aula_hid",super::m_drivers_aula_hid::init,"delay")?,U,&[D(250.0)])?)?;
if c.truth(B(!c.truth(c.call(c.val(v_verify_83),U,&[c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[c.wait(c.method(this,S("readSettings"),&[])?)?])?])?))){{

return Err(c.new_(c.global("Error"),&[S("The AULA SC380 Pro did not keep the requested setting.")])?);
}}
}
Ok(U)
}
// AulaSc380ProHidClient_update @ 132
fn v_AulaSc380ProHidClient_update_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_82=c.slot(U);
let v_verify_83=c.slot(U);
c.assign(v_edit_82,arg(args,0));
c.assign(v_verify_83,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[v_edit_82,v_verify_83])])?);
}
Ok(U)
}
// callback @ 149
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 149
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AulaSc380ProHidClient_run @ 147
fn v_AulaSc380ProHidClient_run_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_87=Cell::new(U);
store(&v_operation_87,arg(args,0));
{
let v_result_88=Cell::new(U);
store(&v_result_88,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_87.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_88.get(),S("then"),&[c.func(v_callback_89,false,Some(this),&[]),c.func(v_callback_90,false,Some(this),&[])])?)?};
return Ok(v_result_88.get());
}
Ok(U)
}
// AulaSc380ProHidClient_fields @ 0
fn v_AulaSc380ProHidClient_fields_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
