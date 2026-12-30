// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/wlmouse/beast-x-4k-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_wlmouse_beast_x_4k_hid","QUERY_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","DPI_MIN",D(50.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","DPI_MAX",D(26000.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","DPI_STEP",D(50.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","SLEEP_SECONDS",c.list(&[D(30.0),D(60.0),D(300.0)]));
c.define("m_drivers_wlmouse_beast_x_4k_hid","DEBOUNCE_MAX_MS",D(12.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","HIGH_MODE_MAX_HZ",D(1000.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","PROFILE_MAX",D(7.0));
c.define("m_drivers_wlmouse_beast_x_4k_hid","LIFT_OFF_BY_MM",c.obj(&[(S("1"),S("Medium")),
(S("2"),S("High"))]));
c.define("m_drivers_wlmouse_beast_x_4k_hid","WLMouseBeastX4kHidClient",{let class=c.class("WLMouseBeastX4kHidClient",U,c.func(v_WLMouseBeastX4kHidClient_fields_128,false,None,&[]),c.func(v_WLMouseBeastX4kHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_WLMouseBeastX4kHidClient_isSupported_3,false,None,&[])),
(false,false,"open",c.func(v_WLMouseBeastX4kHidClient_open_11,true,None,&[])),
(false,false,"close",c.func(v_WLMouseBeastX4kHidClient_close_12,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_WLMouseBeastX4kHidClient_getDpiOptions_13,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_WLMouseBeastX4kHidClient_getSleepOptions_17,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_WLMouseBeastX4kHidClient_getDebounceOptions_19,false,None,&[])),
(false,false,"readStatus",c.func(v_WLMouseBeastX4kHidClient_readStatus_23,true,None,&[])),
(false,false,"setDpi",c.func(v_WLMouseBeastX4kHidClient_setDpi_27,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_WLMouseBeastX4kHidClient_setDpiStageValue_31,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_WLMouseBeastX4kHidClient_setActiveDpiStage_38,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_WLMouseBeastX4kHidClient_setDpiStageCount_42,true,None,&[])),
(false,false,"setPollingRate",c.func(v_WLMouseBeastX4kHidClient_setPollingRate_46,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_WLMouseBeastX4kHidClient_setLiftOffDistance_51,true,None,&[])),
(false,false,"setMotionSync",c.func(v_WLMouseBeastX4kHidClient_setMotionSync_56,true,None,&[])),
(false,false,"setHyperMode",c.func(v_WLMouseBeastX4kHidClient_setHyperMode_60,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_WLMouseBeastX4kHidClient_setDebounceTime_66,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_WLMouseBeastX4kHidClient_setSleepTimeout_70,true,None,&[])),
(false,false,"requireSlot",c.func(v_WLMouseBeastX4kHidClient_requireSlot_74,false,None,&[])),
(false,false,"set",c.func(v_WLMouseBeastX4kHidClient_set_76,true,None,&[])),
(false,false,"update",c.func(v_WLMouseBeastX4kHidClient_update_82,true,None,&[])),
(false,false,"readBlock",c.func(v_WLMouseBeastX4kHidClient_readBlock_95,true,None,&[])),
(false,false,"request",c.func(v_WLMouseBeastX4kHidClient_request_103,false,None,&[])),
(false,false,"exchange",c.func(v_WLMouseBeastX4kHidClient_exchange_114,true,None,&[]))]);class});
Ok(U)
}
// WLMouseBeastX4kHidClient_constructor @ 34
fn v_WLMouseBeastX4kHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 40
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_8=Cell::new(U);
store(&v_report_8,arg(args,0));
Ok(B(c.eq(c.get(v_report_8.get(),S("reportId"))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_REPORT_ID")?)))
}
// callback @ 41
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_REPORT_ID")?)))
}
// callback @ 40
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left=c.method(c.get(v_collection_6.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?;if c.truth(left){c.method(c.get(v_collection_6.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}})
}
// WLMouseBeastX4kHidClient_isSupported @ 37
fn v_WLMouseBeastX4kHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_wlmouse_index",super::m_wlmouse_index::init,"WLMOUSE_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_PRODUCT_ID")?))}else{left}};if c.truth(left){c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// WLMouseBeastX4kHidClient_open @ 43
fn v_WLMouseBeastX4kHidClient_open_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// WLMouseBeastX4kHidClient_close @ 51
fn v_WLMouseBeastX4kHidClient_close_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 60
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___15=Cell::new(U);
let v_index_16=Cell::new(U);
store(&v___15,arg(args,0));
store(&v_index_16,arg(args,1));
Ok(c.add(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MIN")?,D(c.num(v_index_16.get())*c.num(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_STEP")?))))
}
// WLMouseBeastX4kHidClient_getDpiOptions @ 59
fn v_WLMouseBeastX4kHidClient_getDpiOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MAX")?)-c.num(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MIN")?)))/c.num(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_STEP")?)),D(1.0)))]),c.func(v_callback_14,false,Some(this),&[])])?);
}
Ok(U)
}
// WLMouseBeastX4kHidClient_getSleepOptions @ 62
fn v_WLMouseBeastX4kHidClient_getSleepOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"SLEEP_SECONDS")?)?);v_v_18}));
}
Ok(U)
}
// callback @ 66
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___21=Cell::new(U);
let v_ms_22=Cell::new(U);
store(&v___21,arg(args,0));
store(&v_ms_22,arg(args,1));
Ok(v_ms_22.get())
}
// WLMouseBeastX4kHidClient_getDebounceOptions @ 65
fn v_WLMouseBeastX4kHidClient_getDebounceOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_20,false,Some(this),&[])])?);
}
Ok(U)
}
// WLMouseBeastX4kHidClient_readStatus @ 68
fn v_WLMouseBeastX4kHidClient_readStatus_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_24=Cell::new(U);
let v_dpiStages_25=Cell::new(U);
store(&v_settings_24,c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kDecodeSettings")?,U,&[c.get(c.wait(c.method(this,S("readBlock"),&[])?)?,S("block"))?])?);
store(&v_dpiStages_25,c.method(c.get(v_settings_24.get(),S("stageDpis"))?,S("slice"),&[D(0.0),c.get(v_settings_24.get(),S("stageCount"))?])?);
return Ok(c.obj(&[(S("brand"),S("WLMouse")),
(S("name"),S("WLmouse Beast X 4K")),
(S("ui"),c.obj(&[(S("family"),S("wlmouse-4k")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideAngleSnapping"),B(true)),
(S("hideRippleControl"),B(true)),
(S("statusNote"),S("Lift-off: Medium is 1 mm, High is 2 mm.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MIN")?),
(S("maxDpi"),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MAX")?),
(S("stepDpi"),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_STEP")?)]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(v_dpiStages_25.get(),c.get(v_settings_24.get(),S("activeStage"))?)?;if left.nil(){c.get(v_dpiStages_25.get(),D(0.0))?}else{left}}),
(S("dpiStages"),v_dpiStages_25.get()),
(S("activeDpiStage"),c.get(v_settings_24.get(),S("activeStage"))?),
(S("pollingRateHz"),{let left=c.get(v_settings_24.get(),S("pollingRateHz"))?;if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_POLLING_RATES")?)?);v_v_26})),
(S("activeProfile"),Null),
(S("liftOffDistance"),{let left=c.get(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"LIFT_OFF_BY_MM")?,c.get(v_settings_24.get(),S("liftOffMm"))?)?;if left.nil(){Null}else{left}}),
(S("supportedLiftOffDistances"),c.list(&[S("Medium"),S("High")])),
(S("motionSync"),c.get(v_settings_24.get(),S("motionSync"))?),
(S("hyperMode"),c.get(v_settings_24.get(),S("highMode"))?),
(S("debounceMs"),c.get(v_settings_24.get(),S("debounceMs"))?),
(S("sleepTimeout"),{let left=c.get(v_settings_24.get(),S("sleepSeconds"))?;if !c.truth(left){Null}else{left}}),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setDpi @ 105
fn v_WLMouseBeastX4kHidClient_setDpi_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_28=Cell::new(U);
store(&v_dpi_28,arg(args,0));
{
let v_activeStage_29=Cell::new(U);
let v_v_30=c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kDecodeSettings")?,U,&[c.get(c.wait(c.method(this,S("readBlock"),&[])?)?,S("block"))?])?;store(&v_activeStage_29,c.get(v_v_30,S("activeStage"))?);
return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[v_activeStage_29.get(),v_dpi_28.get()])?)?);
}
Ok(U)
}
// callback @ 116
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_33=caps[0];
let v_x_34=caps[1];
let v_block_37=Cell::new(U);
store(&v_block_37,arg(args,0));
{

let _={let obj=v_block_37.get();let key=c.val(v_x_34);c.set(obj,key,D((c.int(c.val(v_dpi_33))&c.int(D(255.0)))as f64))?};
let _={let obj=v_block_37.get();let key=c.add(c.val(v_x_34),D(1.0));c.set(obj,key,D((c.int(c.val(v_dpi_33))>>(c.int(D(8.0))&31))as f64))?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setDpiStageValue @ 109
fn v_WLMouseBeastX4kHidClient_setDpiStageValue_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_32=Cell::new(U);
let v_dpi_33=c.slot(U);
store(&v_stage_32,arg(args,0));
c.assign(v_dpi_33,arg(args,1));
{
let v_x_34=c.slot(U);
let v_confirmed_35=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_dpi_33)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_33),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_33),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_dpi_33))%c.num(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Beast X 4K DPI must be a multiple of "),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_STEP")?,S(" between "),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MIN")?,S(" and "),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DPI_MAX")?,S(".")])])?);
}}
let _=c.method(this,S("requireSlot"),&[v_stage_32.get()])?;
c.assign(v_x_34,c.add(c.add(c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("stages"))?,D(c.num(v_stage_32.get())*c.num(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_LENGTH")?))),D(2.0)));
store(&v_confirmed_35,c.get(c.get(c.wait(c.method(this,S("update"),&[c.func(v_callback_36,false,Some(this),&[v_dpi_33,v_x_34])])?)?,S("stageDpis"))?,v_stage_32.get())?);
if c.truth(B(!c.eq(v_confirmed_35.get(),c.val(v_dpi_33)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K kept "),v_confirmed_35.get(),S(" DPI on stage "),c.add(v_stage_32.get(),D(1.0)),S(" instead of "),c.val(v_dpi_33),S(".")])])?);}
return Ok(c.val(v_dpi_33));
}
Ok(U)
}
// callback @ 126
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_39=caps[0];
let v_block_41=Cell::new(U);
store(&v_block_41,arg(args,0));
{

if c.truth(B(c.cmp(c.val(v_stage_39),c.get(v_block_41.get(),c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("stageCount"))?)?)>=0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K only cycles "),c.get(v_block_41.get(),c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("stageCount"))?)?,S(" DPI stages.")])])?);}
let _={let obj=v_block_41.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("activeStage"))?;c.set(obj,key,c.val(v_stage_39))?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setActiveDpiStage @ 124
fn v_WLMouseBeastX4kHidClient_setActiveDpiStage_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_39=c.slot(U);
c.assign(v_stage_39,arg(args,0));
{

let _=c.method(this,S("requireSlot"),&[c.val(v_stage_39)])?;
return Ok(c.wait(c.method(this,S("set"),&[S("activeStage"),c.val(v_stage_39),S("its active DPI stage"),c.func(v_callback_40,false,Some(this),&[v_stage_39])])?)?);
}
Ok(U)
}
// callback @ 136
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_43=caps[0];
let v_block_45=Cell::new(U);
store(&v_block_45,arg(args,0));
{

let _={let obj=v_block_45.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("stageCount"))?;c.set(obj,key,c.val(v_count_43))?};
if c.truth(B(c.cmp(c.get(v_block_45.get(),c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("activeStage"))?)?,c.val(v_count_43))>=0.0)){let _={let obj=v_block_45.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("activeStage"))?;c.set(obj,key,D(c.num(c.val(v_count_43))-c.num(D(1.0))))?};}
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setDpiStageCount @ 132
fn v_WLMouseBeastX4kHidClient_setDpiStageCount_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_43=c.slot(U);
c.assign(v_count_43,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_43)])?));if !c.truth(left){B(c.cmp(c.val(v_count_43),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_43),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K holds between 1 and "),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?,S(" DPI stages.")])])?);
}}
return Ok(c.wait(c.method(this,S("set"),&[S("stageCount"),c.val(v_count_43),S("its DPI stage count"),c.func(v_callback_44,false,Some(this),&[v_count_43])])?)?);
}
Ok(U)
}
// callback @ 146
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_48=caps[0];
let v_rateHz_47=caps[1];
let v_block_50=Cell::new(U);
store(&v_block_50,arg(args,0));
{

let _={let obj=v_block_50.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("pollingIndex"))?;c.set(obj,key,c.val(v_index_48))?};
if c.truth(B(c.cmp(c.val(v_rateHz_47),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"HIGH_MODE_MAX_HZ")?)>0.0)){let _={let obj=v_block_50.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("highMode"))?;c.set(obj,key,D(0.0))?};}
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setPollingRate @ 142
fn v_WLMouseBeastX4kHidClient_setPollingRate_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_47=c.slot(U);
c.assign(v_rateHz_47,arg(args,0));
{
let v_index_48=c.slot(U);
c.assign(v_index_48,c.method(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_POLLING_RATES")?,S("indexOf"),&[c.val(v_rateHz_47)])?);
if c.truth(B(c.cmp(c.val(v_index_48),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K does not support "),c.val(v_rateHz_47),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("set"),&[S("pollingRateHz"),c.val(v_rateHz_47),S("its polling rate"),c.func(v_callback_49,false,Some(this),&[v_index_48,v_rateHz_47])])?)?;
return Ok(c.val(v_rateHz_47));
}
Ok(U)
}
// callback @ 157
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mm_53=caps[0];
let v_block_55=Cell::new(U);
store(&v_block_55,arg(args,0));
{

let _={let obj=v_block_55.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("liftOff"))?;c.set(obj,key,D(c.num(c.val(v_mm_53))-c.num(D(1.0))))?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setLiftOffDistance @ 153
fn v_WLMouseBeastX4kHidClient_setLiftOffDistance_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_52=Cell::new(U);
store(&v_lod_52,arg(args,0));
{
let v_mm_53=c.slot(U);
c.assign(v_mm_53,{if c.truth(B(c.eq(v_lod_52.get(),S("Medium")))){D(1.0)}else{{if c.truth(B(c.eq(v_lod_52.get(),S("High")))){D(2.0)}else{Null}}}});
if c.truth(B(c.eq(c.val(v_mm_53),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K has no "),c.method(v_lod_52.get(),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
let _=c.wait(c.method(this,S("set"),&[S("liftOffMm"),c.val(v_mm_53),S("its lift-off distance"),c.func(v_callback_54,false,Some(this),&[v_mm_53])])?)?;
return Ok(v_lod_52.get());
}
Ok(U)
}
// callback @ 161
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_57=caps[0];
let v_block_59=Cell::new(U);
store(&v_block_59,arg(args,0));
{

let _={let obj=v_block_59.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("motionSync"))?;c.set(obj,key,{if c.truth(c.val(v_enabled_57)){D(1.0)}else{D(0.0)}})?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setMotionSync @ 160
fn v_WLMouseBeastX4kHidClient_setMotionSync_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_57=c.slot(U);
c.assign(v_enabled_57,arg(args,0));
{

return Ok(c.wait(c.method(this,S("set"),&[S("motionSync"),c.val(v_enabled_57),S("Motion Sync"),c.func(v_callback_58,false,Some(this),&[v_enabled_57])])?)?);
}
Ok(U)
}
// callback @ 171
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_61=caps[0];
let v_block_65=Cell::new(U);
store(&v_block_65,arg(args,0));
{

let _={let obj=v_block_65.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("highMode"))?;c.set(obj,key,{if c.truth(c.val(v_enabled_61)){D(1.0)}else{D(0.0)}})?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setHyperMode @ 164
fn v_WLMouseBeastX4kHidClient_setHyperMode_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_61=c.slot(U);
c.assign(v_enabled_61,arg(args,0));
{

if c.truth(c.val(v_enabled_61)){{
let v_pollingRateHz_62=Cell::new(U);
let v_v_63=c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kDecodeSettings")?,U,&[c.get(c.wait(c.method(this,S("readBlock"),&[])?)?,S("block"))?])?;store(&v_pollingRateHz_62,c.get(v_v_63,S("pollingRateHz"))?);
if c.truth(B(c.cmp({let left=v_pollingRateHz_62.get();if left.nil(){D(0.0)}else{left}},c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"HIGH_MODE_MAX_HZ")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[S("High-speed mode cannot run at 2000 Hz or 4000 Hz. Lower the polling rate first.")])?);
}}
}}
return Ok(c.wait(c.method(this,S("set"),&[S("highMode"),c.val(v_enabled_61),S("high-speed mode"),c.func(v_callback_64,false,Some(this),&[v_enabled_61])])?)?);
}
Ok(U)
}
// callback @ 177
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_debounceMs_67=caps[0];
let v_block_69=Cell::new(U);
store(&v_block_69,arg(args,0));
{

let _={let obj=v_block_69.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("debounceMs"))?;c.set(obj,key,c.val(v_debounceMs_67))?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setDebounceTime @ 173
fn v_WLMouseBeastX4kHidClient_setDebounceTime_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_67=c.slot(U);
c.assign(v_debounceMs_67,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_debounceMs_67)])?));if !c.truth(left){B(c.cmp(c.val(v_debounceMs_67),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_debounceMs_67),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Beast X 4K debounce must be between 0 and "),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
return Ok(c.wait(c.method(this,S("set"),&[S("debounceMs"),c.val(v_debounceMs_67),S("its debounce"),c.func(v_callback_68,false,Some(this),&[v_debounceMs_67])])?)?);
}
Ok(U)
}
// callback @ 183
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_71=caps[0];
let v_block_73=Cell::new(U);
store(&v_block_73,arg(args,0));
{

let _={let obj=v_block_73.get();let key=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("sleepSeconds"))?;c.set(obj,key,D((c.int(c.val(v_seconds_71))&c.int(D(255.0)))as f64))?};
let _={let obj=v_block_73.get();let key=c.add(c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?,S("sleepSeconds"))?,D(1.0));c.set(obj,key,D((c.int(c.val(v_seconds_71))>>(c.int(D(8.0))&31))as f64))?};
}
Ok(U)
}
// WLMouseBeastX4kHidClient_setSleepTimeout @ 179
fn v_WLMouseBeastX4kHidClient_setSleepTimeout_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_71=c.slot(U);
c.assign(v_seconds_71,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"SLEEP_SECONDS")?,S("includes"),&[c.val(v_seconds_71)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Beast X 4K sleep must be one of "),c.method(c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"SLEEP_SECONDS")?,S("join"),&[S(", ")])?,S(" seconds.")])])?);
}}
return Ok(c.wait(c.method(this,S("set"),&[S("sleepSeconds"),c.val(v_seconds_71),S("its sleep timeout"),c.func(v_callback_72,false,Some(this),&[v_seconds_71])])?)?);
}
Ok(U)
}
// WLMouseBeastX4kHidClient_requireSlot @ 188
fn v_WLMouseBeastX4kHidClient_requireSlot_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_75=Cell::new(U);
store(&v_stage_75,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_75.get()])?));if !c.truth(left){B(c.cmp(v_stage_75.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_75.get(),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?,S(".")])])?);
}}
}
Ok(U)
}
// WLMouseBeastX4kHidClient_set @ 193
fn v_WLMouseBeastX4kHidClient_set_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_77=Cell::new(U);
let v_value_78=Cell::new(U);
let v_label_79=Cell::new(U);
let v_edit_80=Cell::new(U);
store(&v_field_77,arg(args,0));
store(&v_value_78,arg(args,1));
store(&v_label_79,arg(args,2));
store(&v_edit_80,arg(args,3));
{
let v_confirmed_81=Cell::new(U);
store(&v_confirmed_81,c.get(c.wait(c.method(this,S("update"),&[v_edit_80.get()])?)?,v_field_77.get())?);
if c.truth(B(!c.eq(v_confirmed_81.get(),v_value_78.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K kept "),v_label_79.get(),S(" at "),v_confirmed_81.get(),S(" instead of "),v_value_78.get(),S(".")])])?);}
return Ok(v_confirmed_81.get());
}
Ok(U)
}
// callback @ 207
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_85=caps[0];
let v_offset_89=caps[1];
let v_byte_92=Cell::new(U);
let v_index_93=Cell::new(U);
store(&v_byte_92,arg(args,0));
store(&v_index_93,arg(args,1));
Ok(B(c.eq(v_byte_92.get(),c.get(c.val(v_block_85),c.add(c.val(v_offset_89),v_index_93.get()))?)))
}
// callback @ 214
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WLMouseBeastX4kHidClient_update @ 199
fn v_WLMouseBeastX4kHidClient_update_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_83=Cell::new(U);
store(&v_edit_83,arg(args,0));
{
let v_base_84=Cell::new(U);
let v_block_85=c.slot(U);
let v_next_86=Cell::new(U);
let v_v_87=c.wait(c.method(this,S("readBlock"),&[])?)?;store(&v_base_84,c.get(v_v_87,S("base"))?);c.assign(v_block_85,c.get(v_v_87,S("block"))?);
store(&v_next_86,c.method(c.val(v_block_85),S("slice"),&[])?);
let _=c.call(v_edit_83.get(),U,&[v_next_86.get()])?;
let _=c.wait(c.method(this,S("request"),&[c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_COMMAND")?,S("openSession"))?])?)?;
{let result=(||->Result<Flow,V>{{

{let v_offset_89=c.slot(U);c.assign(v_offset_89,D(0.0));'v_loop_88: while c.truth(B(c.cmp(c.val(v_offset_89),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS_LENGTH")?)<0.0)){c.step()?;'v_loop_88_next: {{
let v_chunk_90=Cell::new(U);
store(&v_chunk_90,c.method(v_next_86.get(),S("subarray"),&[c.val(v_offset_89),c.add(c.val(v_offset_89),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?)])?);
if c.truth(c.method(v_chunk_90.get(),S("every"),&[c.func(v_callback_91,false,Some(this),&[v_block_85,v_offset_89])])?){break 'v_loop_88_next;}
let _=c.wait(c.method(this,S("request"),&[c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_COMMAND")?,S("writeSettings"))?,c.add(v_base_84.get(),c.val(v_offset_89)),v_chunk_90.get()])?)?;
}}let _={let old=c.val(v_offset_89);let new=c.add(old,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?);c.assign(v_offset_89,new);new};}}
}Ok(Flow::Next)})();{

let _=c.wait(c.method(c.method(this,S("request"),&[c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_COMMAND")?,S("closeSession"))?])?,S("catch"),&[c.func(v_callback_94,false,Some(this),&[])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kDecodeSettings")?,U,&[c.get(c.wait(c.method(this,S("readBlock"),&[])?)?,S("block"))?])?);
}
Ok(U)
}
// WLMouseBeastX4kHidClient_readBlock @ 219
fn v_WLMouseBeastX4kHidClient_readBlock_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_96=Cell::new(U);
let v_base_97=Cell::new(U);
let v_block_98=Cell::new(U);
store(&v_profile_96,{let left=c.get(c.get(c.wait(c.method(this,S("request"),&[c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_COMMAND")?,S("readSettings"))?,D(0.0),c.list(&[]),D(1.0)])?)?,S("data"))?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(v_profile_96.get(),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"PROFILE_MAX")?)>0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K reported an unknown profile "),v_profile_96.get(),S(".")])])?);}
store(&v_base_97,D((c.int(v_profile_96.get())<<(c.int(D(7.0))&31))as f64));
store(&v_block_98,c.new_(c.global("Uint8Array"),&[c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS_LENGTH")?])?);
{let v_offset_100=Cell::new(U);store(&v_offset_100,D(0.0));'v_loop_99: while c.truth(B(c.cmp(v_offset_100.get(),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS_LENGTH")?)<0.0)){c.step()?;'v_loop_99_next: {{
let v_length_101=Cell::new(U);
let v_reply_102=Cell::new(U);
store(&v_length_101,c.method(c.global("Math"),S("min"),&[c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?,D(c.num(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS_LENGTH")?)-c.num(v_offset_100.get()))])?);
store(&v_reply_102,c.wait(c.method(this,S("request"),&[c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_COMMAND")?,S("readSettings"))?,c.add(v_base_97.get(),v_offset_100.get()),c.list(&[]),v_length_101.get()])?)?);
if c.truth(B(c.cmp(c.get(c.get(v_reply_102.get(),S("data"))?,S("length"))?,v_length_101.get())<0.0)){return Err(c.new_(c.global("Error"),&[S("The Beast X 4K returned a short settings read.")])?);}
let _=c.method(v_block_98.get(),S("set"),&[c.get(v_reply_102.get(),S("data"))?,v_offset_100.get()])?;
}}let _={let old=v_offset_100.get();let new=c.add(old,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?);store(&v_offset_100,new);new};}}
return Ok(c.obj(&[(S("base"),v_base_97.get()),
(S("block"),v_block_98.get())]));
}
Ok(U)
}
// callback @ 235
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_104=caps[0];
let v_address_105=caps[1];
let v_data_106=caps[2];
let v_length_107=caps[3];


Ok(c.method(this,S("exchange"),&[c.val(v_command_104),c.val(v_address_105),c.val(v_data_106),c.val(v_length_107)])?)
}
// callback @ 236
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WLMouseBeastX4kHidClient_request @ 234
fn v_WLMouseBeastX4kHidClient_request_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_104=c.slot(U);
let v_address_105=c.slot(U);
let v_data_106=c.slot(U);
let v_length_107=c.slot(U);
c.assign(v_command_104,arg(args,0));
let v_v_108=arg(args,1);c.assign(v_address_105,if v_v_108.undef(){D(0.0)}else{v_v_108});
let v_v_109=arg(args,2);c.assign(v_data_106,if v_v_109.undef(){c.list(&[])}else{v_v_109});
let v_v_110=arg(args,3);c.assign(v_length_107,if v_v_110.undef(){c.get(c.val(v_data_106),S("length"))?}else{v_v_110});
{
let v_run_111=Cell::new(U);
store(&v_run_111,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_112,false,Some(this),&[v_command_104,v_address_105,v_data_106,v_length_107])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_111.get(),S("catch"),&[c.func(v_callback_113,false,Some(this),&[])])?)?};
return Ok(v_run_111.get());
}
Ok(U)
}
// callback @ 244
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hex_119=caps[0];
let v_reject_124=caps[1];


Ok(c.call(c.val(v_reject_124),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K did not answer command "),c.val(v_hex_119),S(".")])])?])?)
}
// callback @ 243
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hex_119=caps[0];
let v_timer_120=caps[1];
let v_command_115=caps[2];
let v_address_116=caps[3];
let v_resolve_123=Cell::new(U);
let v_reject_124=c.slot(U);
store(&v_resolve_123,arg(args,0));
c.assign(v_reject_124,arg(args,1));
{

let _={c.assign(v_timer_120,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_125,false,Some(this),&[v_hex_119,v_reject_124]),c.load("m_drivers_wlmouse_beast_x_4k_hid",super::m_drivers_wlmouse_beast_x_4k_hid::init,"QUERY_TIMEOUT_MS")?])?)};
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_115)),
(S("address"),c.val(v_address_116)),
(S("resolve"),v_resolve_123.get())]))?};
}
Ok(U)
}
// callback @ 247
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WLMouseBeastX4kHidClient_exchange @ 239
fn v_WLMouseBeastX4kHidClient_exchange_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_115=c.slot(U);
let v_address_116=c.slot(U);
let v_data_117=Cell::new(U);
let v_length_118=Cell::new(U);
c.assign(v_command_115,arg(args,0));
c.assign(v_address_116,arg(args,1));
store(&v_data_117,arg(args,2));
store(&v_length_118,arg(args,3));
{
let v_hex_119=c.slot(U);
let v_timer_120=c.slot(U);
let v_reply_121=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_hex_119,c.concat(&[S("0x"),c.method(c.method(c.val(v_command_115),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
c.assign(v_timer_120,D(0.0));
store(&v_reply_121,c.new_(c.global("Promise"),&[c.func(v_callback_122,false,Some(this),&[v_hex_119,v_timer_120,v_command_115,v_address_116])])?);
let _={let _=c.method(v_reply_121.get(),S("catch"),&[c.func(v_callback_126,false,Some(this),&[])])?;U};
{let result=(||->Result<Flow,V>{{
let v_answer_127=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_REPORT_ID")?,c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kEncodeRequest")?,U,&[c.val(v_command_115),c.val(v_address_116),v_data_117.get(),v_length_118.get()])?])?)?;
store(&v_answer_127,c.wait(v_reply_121.get())?);
if c.truth(c.method(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STATUS_ERRORS")?,S("has"),&[c.get(v_answer_127.get(),S("status"))?])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Beast X 4K rejected command "),c.val(v_hex_119),S(" (status 0x"),c.method(c.get(v_answer_127.get(),S("status"))?,S("toString"),&[D(16.0)])?,S(").")])])?);
}}
return Ok(Flow::Return(v_answer_127.get()));
}Ok(Flow::Next)})();{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timer_120)])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 26
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_130=Cell::new(U);
store(&v_event_130,arg(args,0));
{
let v_reply_131=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_130.get(),S("reportId"))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_REPORT_ID")?));if !c.truth(left){B(!c.truth(c.get(this,S("waiter"))?))}else{left}}){return Ok(U);}
store(&v_reply_131,c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kDecodeReply")?,U,&[c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_130.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_130.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_130.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_130.get(),S("data"))?,S("byteLength"))?)])?])?])?);
if c.truth({let left={let left=B(!c.truth(v_reply_131.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_131.get(),S("command"))?,c.get(c.get(this,S("waiter"))?,S("command"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_131.get(),S("address"))?,c.get(c.get(this,S("waiter"))?,S("address"))?))}else{left}}){return Ok(U);}
let _=c.method(c.get(this,S("waiter"))?,S("resolve"),&[v_reply_131.get()])?;
}
Ok(U)
}
// WLMouseBeastX4kHidClient_fields @ 0
fn v_WLMouseBeastX4kHidClient_fields_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_129,false,Some(this),&[]))?};
}
Ok(U)
}
