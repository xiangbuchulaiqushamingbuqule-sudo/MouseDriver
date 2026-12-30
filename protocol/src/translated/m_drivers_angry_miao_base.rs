// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/angry-miao/base.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_angry_miao_base","AngryMiaoHidClient",{let class=c.class("AngryMiaoHidClient",U,c.func(v_AngryMiaoHidClient_fields_112,false,None,&[]),c.func(v_AngryMiaoHidClient_constructor_1,false,None,&[]),&[(false,true,"supportedPollingRates",c.func(v_AngryMiaoHidClient_supportedPollingRates_3,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AngryMiaoHidClient_getDpiOptions_6,false,None,&[])),
(false,false,"open",c.func(v_AngryMiaoHidClient_open_14,true,None,&[])),
(false,false,"close",c.func(v_AngryMiaoHidClient_close_15,true,None,&[])),
(false,false,"enqueue",c.func(v_AngryMiaoHidClient_enqueue_16,false,None,&[])),
(false,false,"exclusive",c.func(v_AngryMiaoHidClient_exclusive_20,false,None,&[])),
(false,false,"setReportRate",c.func(v_AngryMiaoHidClient_setReportRate_24,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AngryMiaoHidClient_setPollingRate_27,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AngryMiaoHidClient_setLiftOffDistance_29,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AngryMiaoHidClient_setAngleSnapping_32,true,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_AngryMiaoHidClient_getDebounceMaxMs_35,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_AngryMiaoHidClient_getDebounceOptions_37,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_AngryMiaoHidClient_setDebounceTime_42,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_AngryMiaoHidClient_getSleepOptions_50,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AngryMiaoHidClient_setSleepTimeout_52,true,None,&[])),
(false,false,"setRippleControl",c.func(v_AngryMiaoHidClient_setRippleControl_56,true,None,&[])),
(false,false,"setMotionSync",c.func(v_AngryMiaoHidClient_setMotionSync_59,true,None,&[])),
(false,false,"setTurboMode",c.func(v_AngryMiaoHidClient_setTurboMode_62,false,None,&[])),
(false,false,"setDpiForStage",c.func(v_AngryMiaoHidClient_setDpiForStage_65,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AngryMiaoHidClient_setDpiStageValue_70,false,None,&[])),
(false,false,"setDpi",c.func(v_AngryMiaoHidClient_setDpi_74,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AngryMiaoHidClient_setActiveDpiStage_79,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_AngryMiaoHidClient_setDpiStageCount_82,false,None,&[])),
(false,false,"writeStageDpi",c.func(v_AngryMiaoHidClient_writeStageDpi_89,true,None,&[])),
(false,false,"getButtonOptions",c.func(v_AngryMiaoHidClient_getButtonOptions_99,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_AngryMiaoHidClient_setButtonMapping_101,false,None,&[])),
(false,false,"resetButtonMappings",c.func(v_AngryMiaoHidClient_resetButtonMappings_105,false,None,&[]))]);class});
Ok(U)
}
// AngryMiaoHidClient_constructor @ 13
fn v_AngryMiaoHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 17
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_5=Cell::new(U);
store(&v_hz_5,arg(args,0));
Ok(B(c.cmp(v_hz_5.get(),c.get(c.get(this,S("model"))?,S("maxPollingHz"))?)<=0.0))
}
// AngryMiaoHidClient_supportedPollingRates @ 16
fn v_AngryMiaoHidClient_supportedPollingRates_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_RATES")?,S("filter"),&[c.func(v_callback_4,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 22
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_7=caps[0];
let v_dpiStep_9=caps[1];
let v___12=Cell::new(U);
let v_i_13=Cell::new(U);
store(&v___12,arg(args,0));
store(&v_i_13,arg(args,1));
Ok(c.add(c.val(v_minDpi_7),D(c.num(v_i_13.get())*c.num(c.val(v_dpiStep_9)))))
}
// AngryMiaoHidClient_getDpiOptions @ 20
fn v_AngryMiaoHidClient_getDpiOptions_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_minDpi_7=c.slot(U);
let v_maxDpi_8=Cell::new(U);
let v_dpiStep_9=c.slot(U);
let v_v_10=c.get(this,S("model"))?;c.assign(v_minDpi_7,c.get(v_v_10,S("minDpi"))?);store(&v_maxDpi_8,c.get(v_v_10,S("maxDpi"))?);c.assign(v_dpiStep_9,c.get(v_v_10,S("dpiStep"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_maxDpi_8.get())-c.num(c.val(v_minDpi_7))))/c.num(c.val(v_dpiStep_9)))])?,D(1.0)))]),c.func(v_callback_11,false,Some(this),&[v_minDpi_7,v_dpiStep_9])])?);
}
Ok(U)
}
// AngryMiaoHidClient_open @ 24
fn v_AngryMiaoHidClient_open_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// AngryMiaoHidClient_close @ 28
fn v_AngryMiaoHidClient_close_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 34
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AngryMiaoHidClient_enqueue @ 32
fn v_AngryMiaoHidClient_enqueue_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_17=Cell::new(U);
store(&v_task_17,arg(args,0));
{
let v_run_18=Cell::new(U);
store(&v_run_18,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_17.get(),v_task_17.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_18.get(),S("catch"),&[c.func(v_callback_19,false,Some(this),&[])])?)?};
return Ok(v_run_18.get());
}
Ok(U)
}
// callback @ 44
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AngryMiaoHidClient_exclusive @ 42
fn v_AngryMiaoHidClient_exclusive_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_21=Cell::new(U);
store(&v_operation_21,arg(args,0));
{
let v_run_22=Cell::new(U);
store(&v_run_22,c.method(c.get(this,S("settingsQueue"))?,S("then"),&[v_operation_21.get(),v_operation_21.get()])?);
let _={let obj=this;let key=S("settingsQueue");c.set(obj,key,c.method(v_run_22.get(),S("catch"),&[c.func(v_callback_23,false,Some(this),&[])])?)?};
return Ok(v_run_22.get());
}
Ok(U)
}
// callback @ 52
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_25=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("reportRateHz"),c.val(v_hz_25))])])?)
}
// AngryMiaoHidClient_setReportRate @ 48
fn v_AngryMiaoHidClient_setReportRate_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_25=c.slot(U);
c.assign(v_hz_25,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[c.val(v_hz_25)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported rate "),c.val(v_hz_25),S(" Hz. Supported: "),c.method(c.get(this,S("supportedPollingRates"))?,S("join"),&[S(", ")])?,S("")])])?);
}}
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_26,false,Some(this),&[v_hz_25])])?)?;
return Ok(c.val(v_hz_25));
}
Ok(U)
}
// AngryMiaoHidClient_setPollingRate @ 55
fn v_AngryMiaoHidClient_setPollingRate_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_28=Cell::new(U);
store(&v_rate_28,arg(args,0));
{

return Ok(c.method(this,S("setReportRate"),&[v_rate_28.get()])?);
}
Ok(U)
}
// callback @ 61
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_level_30=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("liftOff"),c.val(v_level_30))])])?)
}
// AngryMiaoHidClient_setLiftOffDistance @ 58
fn v_AngryMiaoHidClient_setLiftOffDistance_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_30=c.slot(U);
c.assign(v_level_30,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_LIFT_OFF_LEVELS")?,S("includes"),&[c.val(v_level_30)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off level \""),c.val(v_level_30),S("\" is not available on this model.")])])?);}
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_31,false,Some(this),&[v_level_30])])?)?;
return Ok(c.val(v_level_30));
}
Ok(U)
}
// callback @ 65
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_33=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("angleSnapping"),c.val(v_enabled_33))])])?)
}
// AngryMiaoHidClient_setAngleSnapping @ 64
fn v_AngryMiaoHidClient_setAngleSnapping_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_33=c.slot(U);
c.assign(v_enabled_33,arg(args,0));
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_34,false,Some(this),&[v_enabled_33])])?)?;
return Ok(c.val(v_enabled_33));
}
Ok(U)
}
// AngryMiaoHidClient_getDebounceMaxMs @ 68
fn v_AngryMiaoHidClient_getDebounceMaxMs_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Math"),S("max"),&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?)?);v_v_36})?);
}
Ok(U)
}
// callback @ 72
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_39=Cell::new(U);
let v_b_40=Cell::new(U);
store(&v_a_39,arg(args,0));
store(&v_b_40,arg(args,1));
Ok(D(c.num(v_a_39.get())-c.num(v_b_40.get())))
}
// AngryMiaoHidClient_getDebounceOptions @ 71
fn v_AngryMiaoHidClient_getDebounceOptions_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_41=Vec::new();v_v_41.extend(c.items(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?)?);v_v_41}),S("sort"),&[c.func(v_callback_38,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 76
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_43=caps[0];
let v_label_47=Cell::new(U);
store(&v_label_47,arg(args,0));
Ok(c.method(c.global("Math"),S("abs"),&[D(c.num(v_label_47.get())-c.num(c.val(v_ms_43)))])?)
}
// callback @ 78
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_gear_45=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("debounceGear"),c.val(v_gear_45))])])?)
}
// AngryMiaoHidClient_setDebounceTime @ 75
fn v_AngryMiaoHidClient_setDebounceTime_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_43=c.slot(U);
c.assign(v_ms_43,arg(args,0));
{
let v_distance_44=Cell::new(U);
let v_gear_45=c.slot(U);
store(&v_distance_44,c.method(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?,S("map"),&[c.func(v_callback_46,false,Some(this),&[v_ms_43])])?);
c.assign(v_gear_45,c.method(v_distance_44.get(),S("indexOf"),&[c.method(c.global("Math"),S("min"),&{let mut v_v_48=Vec::new();v_v_48.extend(c.items(v_distance_44.get())?);v_v_48})?])?);
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_49,false,Some(this),&[v_gear_45])])?)?;
return Ok(c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?,c.val(v_gear_45))?);
}
Ok(U)
}
// AngryMiaoHidClient_getSleepOptions @ 81
fn v_AngryMiaoHidClient_getSleepOptions_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_SLEEP_OPTIONS")?)?);v_v_51}));
}
Ok(U)
}
// callback @ 86
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_s_54=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("sleepSeconds"),c.val(v_s_54))])])?)
}
// AngryMiaoHidClient_setSleepTimeout @ 84
fn v_AngryMiaoHidClient_setSleepTimeout_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_53=Cell::new(U);
store(&v_seconds_53,arg(args,0));
{
let v_s_54=c.slot(U);
c.assign(v_s_54,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(65535.0),c.method(c.global("Math"),S("round"),&[v_seconds_53.get()])?])?])?);
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_55,false,Some(this),&[v_s_54])])?)?;
return Ok(c.val(v_s_54));
}
Ok(U)
}
// callback @ 90
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_57=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("rippleControl"),c.val(v_enabled_57))])])?)
}
// AngryMiaoHidClient_setRippleControl @ 89
fn v_AngryMiaoHidClient_setRippleControl_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_57=c.slot(U);
c.assign(v_enabled_57,arg(args,0));
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_58,false,Some(this),&[v_enabled_57])])?)?;
return Ok(c.val(v_enabled_57));
}
Ok(U)
}
// callback @ 94
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_60=caps[0];


Ok(c.method(this,S("applySettings"),&[c.obj(&[(S("motionSync"),c.val(v_enabled_60))])])?)
}
// AngryMiaoHidClient_setMotionSync @ 93
fn v_AngryMiaoHidClient_setMotionSync_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_60=c.slot(U);
c.assign(v_enabled_60,arg(args,0));
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_61,false,Some(this),&[v_enabled_60])])?)?;
return Ok(c.val(v_enabled_60));
}
Ok(U)
}
// callback @ 99
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_63=caps[0];


Ok(c.method(this,S("writeBlastMode"),&[c.val(v_enabled_63)])?)
}
// AngryMiaoHidClient_setTurboMode @ 98
fn v_AngryMiaoHidClient_setTurboMode_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_63=c.slot(U);
c.assign(v_enabled_63,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_64,false,Some(this),&[v_enabled_63])])?);
}
Ok(U)
}
// callback @ 103
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x_66=caps[0];
let v_y_67=caps[1];
let v_index_68=caps[2];


Ok(c.method(this,S("writeStageDpi"),&[c.val(v_x_66),c.val(v_y_67),c.val(v_index_68)])?)
}
// AngryMiaoHidClient_setDpiForStage @ 102
fn v_AngryMiaoHidClient_setDpiForStage_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_66=c.slot(U);
let v_y_67=c.slot(U);
let v_index_68=c.slot(U);
c.assign(v_x_66,arg(args,0));
c.assign(v_y_67,arg(args,1));
c.assign(v_index_68,arg(args,2));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_69,false,Some(this),&[v_x_66,v_y_67,v_index_68])])?);
}
Ok(U)
}
// callback @ 107
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_72=caps[0];
let v_stage_71=caps[1];


Ok(c.method(this,S("writeStageDpi"),&[c.val(v_dpi_72),c.val(v_dpi_72),c.val(v_stage_71)])?)
}
// AngryMiaoHidClient_setDpiStageValue @ 106
fn v_AngryMiaoHidClient_setDpiStageValue_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_71=c.slot(U);
let v_dpi_72=c.slot(U);
c.assign(v_stage_71,arg(args,0));
c.assign(v_dpi_72,arg(args,1));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_73,false,Some(this),&[v_dpi_72,v_stage_71])])?);
}
Ok(U)
}
// callback @ 110
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_75=caps[0];
let v_dpiY_76=caps[1];


Ok(c.method(this,S("writeStageDpi"),&[c.val(v_dpi_75),c.val(v_dpiY_76),D(-c.num(D(1.0)))])?)
}
// AngryMiaoHidClient_setDpi @ 109
fn v_AngryMiaoHidClient_setDpi_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_75=c.slot(U);
let v_dpiY_76=c.slot(U);
c.assign(v_dpi_75,arg(args,0));
let v_v_77=arg(args,1);c.assign(v_dpiY_76,if v_v_77.undef(){c.val(v_dpi_75)}else{v_v_77});
{

let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_78,false,Some(this),&[v_dpi_75,v_dpiY_76])])?)?;
return Ok(c.val(v_dpi_75));
}
Ok(U)
}
// callback @ 114
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_80=caps[0];


Ok(c.method(this,S("writeActiveDpiStage"),&[c.val(v_index_80)])?)
}
// AngryMiaoHidClient_setActiveDpiStage @ 113
fn v_AngryMiaoHidClient_setActiveDpiStage_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_80=c.slot(U);
c.assign(v_index_80,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_81,false,Some(this),&[v_index_80])])?);
}
Ok(U)
}
// callback @ 118
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_83=caps[0];


{
let v_brand_85=Cell::new(U);
let v_model_86=Cell::new(U);
let v_maxDpiStages_87=Cell::new(U);
let v_v_88=c.get(this,S("model"))?;store(&v_brand_85,c.get(v_v_88,S("brand"))?);store(&v_model_86,c.get(v_v_88,S("model"))?);store(&v_maxDpiStages_87,c.get(v_v_88,S("maxDpiStages"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_83)])?));if !c.truth(left){B(c.cmp(c.val(v_count_83),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_83),v_maxDpiStages_87.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),v_brand_85.get(),S(" "),v_model_86.get(),S(" holds 1 to "),v_maxDpiStages_87.get(),S(" DPI stages.")])])?);
}}
return Ok(c.method(this,S("writeDpiStageCount"),&[c.val(v_count_83)])?);
}
Ok(U)
}
// AngryMiaoHidClient_setDpiStageCount @ 117
fn v_AngryMiaoHidClient_setDpiStageCount_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_83=c.slot(U);
c.assign(v_count_83,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_84,true,Some(this),&[v_count_83])])?);
}
Ok(U)
}
// callback @ 128
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_93=caps[0];
let v_maxDpi_94=caps[1];
let v_dpiStep_95=caps[2];
let v_v_98=Cell::new(U);
store(&v_v_98,arg(args,0));
Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_v_98.get()])?;if c.truth(left){B(c.cmp(v_v_98.get(),c.val(v_minDpi_93))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_v_98.get(),c.val(v_maxDpi_94))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_v_98.get())-c.num(c.val(v_minDpi_93))))%c.num(c.val(v_dpiStep_95))),D(0.0)))}else{left}})
}
// AngryMiaoHidClient_writeStageDpi @ 126
fn v_AngryMiaoHidClient_writeStageDpi_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_90=Cell::new(U);
let v_y_91=Cell::new(U);
let v_index_92=Cell::new(U);
store(&v_x_90,arg(args,0));
store(&v_y_91,arg(args,1));
store(&v_index_92,arg(args,2));
{
let v_minDpi_93=c.slot(U);
let v_maxDpi_94=c.slot(U);
let v_dpiStep_95=c.slot(U);
let v_v_96=c.get(this,S("model"))?;c.assign(v_minDpi_93,c.get(v_v_96,S("minDpi"))?);c.assign(v_maxDpi_94,c.get(v_v_96,S("maxDpi"))?);c.assign(v_dpiStep_95,c.get(v_v_96,S("dpiStep"))?);
if c.truth(B(!c.truth(c.method(c.list(&[v_x_90.get(),v_y_91.get()]),S("every"),&[c.func(v_callback_97,false,Some(this),&[v_minDpi_93,v_maxDpi_94,v_dpiStep_95])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be "),c.val(v_minDpi_93),S(".."),c.val(v_maxDpi_94),S(" in "),c.val(v_dpiStep_95),S(" DPI steps.")])])?);
}}
let _=c.wait(c.method(this,S("writeDpiStage"),&[v_x_90.get(),v_y_91.get(),v_index_92.get()])?)?;
return Ok(v_x_90.get());
}
Ok(U)
}
// AngryMiaoHidClient_getButtonOptions @ 135
fn v_AngryMiaoHidClient_getButtonOptions_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_100=Vec::new();v_v_100.extend(c.items(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_BUTTON_ACTION_LABELS")?)?);v_v_100}));
}
Ok(U)
}
// callback @ 140
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_102=caps[0];
let v_action_103=caps[1];


Ok(c.method(this,S("writeButtonMapping"),&[c.val(v_button_102),c.val(v_action_103)])?)
}
// AngryMiaoHidClient_setButtonMapping @ 139
fn v_AngryMiaoHidClient_setButtonMapping_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_102=c.slot(U);
let v_action_103=c.slot(U);
c.assign(v_button_102,arg(args,0));
c.assign(v_action_103,arg(args,1));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_104,false,Some(this),&[v_button_102,v_action_103])])?);
}
Ok(U)
}
// callback @ 144
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_current_107=Cell::new(U);
store(&v_current_107,c.wait(c.method(this,S("readButtonMappings"),&[])?)?);
{'v_loop_108: for elem in c.items(c.get(c.get(this,S("model"))?,S("buttons"))?)?{c.step()?;let v_name_109=Cell::new(U);let v_v_110=elem;store(&v_name_109,c.get(v_v_110,S("name"))?);'v_loop_108_next: {{
let v_action_111=Cell::new(U);
store(&v_action_111,c.get(c.get(c.get(this,S("model"))?,S("defaultButtonMappings"))?,v_name_109.get())?);
if c.truth({let left=B(!c.eq(v_action_111.get(),U));if c.truth(left){B(!c.eq(c.get(v_current_107.get(),v_name_109.get())?,v_action_111.get()))}else{left}}){let _=c.wait(c.method(this,S("writeButtonMapping"),&[v_name_109.get(),v_action_111.get()])?)?;}
}}}}
}
Ok(U)
}
// AngryMiaoHidClient_resetButtonMappings @ 143
fn v_AngryMiaoHidClient_resetButtonMappings_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_106,true,Some(this),&[])])?);
}
Ok(U)
}
// AngryMiaoHidClient_fields @ 0
fn v_AngryMiaoHidClient_fields_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("settingsQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
