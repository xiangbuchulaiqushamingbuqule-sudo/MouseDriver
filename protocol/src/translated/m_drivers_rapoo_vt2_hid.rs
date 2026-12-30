// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/rapoo/vt2-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_rapoo_vt2_hid","bytes",c.func(v_bytes_1,false,None,&[]));
c.define("m_drivers_rapoo_vt2_hid","matches",c.func(v_matches_3,false,None,&[]));
c.define("m_drivers_rapoo_vt2_hid","wait",c.func(v_wait_9,false,None,&[]));
c.define("m_drivers_rapoo_vt2_hid","pollingCodes",c.new_(c.global("Map"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_POLLING_RATES")?])?,S("map"),&[c.func(v_callback_13,false,Some(this),&[])])?])?);
c.define("m_drivers_rapoo_vt2_hid","dpiOptions",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("max"))?)/c.num(c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("step"))?)))]),c.func(v_callback_17,false,Some(this),&[])])?);
c.define("m_drivers_rapoo_vt2_hid","debounceOptions",c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(17.0))]),c.func(v_callback_21,false,Some(this),&[])])?)?);v_v_20.push(D(18.0));v_v_20.push(D(20.0));v_v_20.push(D(22.0));v_v_20.push(D(24.0));v_v_20.push(D(26.0));v_v_20.push(D(28.0));v_v_20.push(D(30.0));v_v_20.push(D(32.0));v_v_20}));
c.define("m_drivers_rapoo_vt2_hid","sleepOptions",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(119.0))]),c.func(v_callback_24,false,Some(this),&[])])?);
c.define("m_drivers_rapoo_vt2_hid","REPORT_HEADER_LENGTH",D(7.0));
c.define("m_drivers_rapoo_vt2_hid","RapooVt2HidClient",{let class=c.class("RapooVt2HidClient",U,c.func(v_RapooVt2HidClient_fields_190,false,None,&[]),c.func(v_RapooVt2HidClient_constructor_27,false,None,&[]),&[(true,false,"isSupported",c.func(v_RapooVt2HidClient_isSupported_29,false,None,&[])),
(false,false,"open",c.func(v_RapooVt2HidClient_open_34,true,None,&[])),
(false,false,"close",c.func(v_RapooVt2HidClient_close_35,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_RapooVt2HidClient_getDpiOptions_37,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_RapooVt2HidClient_getPollingRateOptions_39,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_RapooVt2HidClient_getDebounceOptions_44,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_RapooVt2HidClient_getSleepOptions_46,false,None,&[])),
(false,false,"readStatus",c.func(v_RapooVt2HidClient_readStatus_48,false,None,&[])),
(false,false,"setDpi",c.func(v_RapooVt2HidClient_setDpi_54,false,None,&[])),
(false,false,"setDpiStageAxes",c.func(v_RapooVt2HidClient_setDpiStageAxes_61,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RapooVt2HidClient_setActiveDpiStage_67,false,None,&[])),
(false,false,"setDpiStageCount",c.func(v_RapooVt2HidClient_setDpiStageCount_71,false,None,&[])),
(false,false,"setPollingRate",c.func(v_RapooVt2HidClient_setPollingRate_92,false,None,&[])),
(false,false,"setMotionSync",c.func(v_RapooVt2HidClient_setMotionSync_97,false,None,&[])),
(false,false,"setAngleSnapping",c.func(v_RapooVt2HidClient_setAngleSnapping_101,false,None,&[])),
(false,false,"setRippleControl",c.func(v_RapooVt2HidClient_setRippleControl_103,false,None,&[])),
(false,false,"setAngleTuning",c.func(v_RapooVt2HidClient_setAngleTuning_105,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_RapooVt2HidClient_setSleepTimeout_109,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_RapooVt2HidClient_setDebounceTime_113,false,None,&[])),
(false,false,"run",c.func(v_RapooVt2HidClient_run_117,false,None,&[])),
(false,false,"updateProfile",c.func(v_RapooVt2HidClient_updateProfile_121,false,None,&[])),
(false,false,"profileOffset",c.func(v_RapooVt2HidClient_profileOffset_124,true,None,&[])),
(false,false,"readSettings",c.func(v_RapooVt2HidClient_readSettings_127,true,None,&[])),
(false,false,"checkStage",c.func(v_RapooVt2HidClient_checkStage_137,true,None,&[])),
(false,false,"writeStage",c.func(v_RapooVt2HidClient_writeStage_142,true,None,&[])),
(false,false,"writeChanges",c.func(v_RapooVt2HidClient_writeChanges_156,true,None,&[])),
(false,false,"setCorrection",c.func(v_RapooVt2HidClient_setCorrection_167,false,None,&[])),
(false,false,"read",c.func(v_RapooVt2HidClient_read_175,false,None,&[])),
(false,false,"write",c.func(v_RapooVt2HidClient_write_178,true,None,&[])),
(false,false,"exchange",c.func(v_RapooVt2HidClient_exchange_182,true,None,&[]))]);class});
Ok(U)
}
// bytes @ 7
fn v_bytes_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_2=Cell::new(U);
store(&v_view_2,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_2.get(),S("buffer"))?,c.get(v_view_2.get(),S("byteOffset"))?,c.get(v_view_2.get(),S("byteLength"))?])?);
}
Ok(U)
}
// callback @ 11
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_actual_4=caps[0];
let v_value_7=Cell::new(U);
let v_index_8=Cell::new(U);
store(&v_value_7,arg(args,0));
store(&v_index_8,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_actual_4),v_index_8.get())?,v_value_7.get())))
}
// matches @ 10
fn v_matches_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_actual_4=c.slot(U);
let v_expected_5=Cell::new(U);
c.assign(v_actual_4,arg(args,0));
store(&v_expected_5,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(c.val(v_actual_4),S("length"))?,c.get(v_expected_5.get(),S("length"))?));if c.truth(left){c.method(v_expected_5.get(),S("every"),&[c.func(v_callback_6,false,Some(this),&[v_actual_4])])?}else{left}});
}
Ok(U)
}
// callback @ 14
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_10=caps[0];
let v_resolve_12=Cell::new(U);
store(&v_resolve_12,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_12.get(),c.val(v_ms_10)])?)
}
// wait @ 13
fn v_wait_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_10=c.slot(U);
c.assign(v_ms_10,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_11,false,Some(this),&[v_ms_10])])?);
}
Ok(U)
}
// callback @ 2
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_14=Cell::new(U);
let v_hz_15=Cell::new(U);
let v_v_16=arg(args,0);store(&v_code_14,c.get(v_v_16,D(0.0))?);store(&v_hz_15,c.get(v_v_16,D(1.0))?);
Ok(c.list(&[v_hz_15.get(),c.call(c.global("Number"),U,&[v_code_14.get()])?]))
}
// callback @ 3
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___18=Cell::new(U);
let v_index_19=Cell::new(U);
store(&v___18,arg(args,0));
store(&v_index_19,arg(args,1));
Ok(c.add(c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("min"))?,D(c.num(v_index_19.get())*c.num(c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("step"))?))))
}
// callback @ 4
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___22=Cell::new(U);
let v_ms_23=Cell::new(U);
store(&v___22,arg(args,0));
store(&v_ms_23,arg(args,1));
Ok(v_ms_23.get())
}
// callback @ 5
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___25=Cell::new(U);
let v_index_26=Cell::new(U);
store(&v___25,arg(args,0));
store(&v_index_26,arg(args,1));
Ok(D(c.num(c.add(v_index_26.get(),D(2.0)))*c.num(D(60.0))))
}
// RapooVt2HidClient_constructor @ 23
fn v_RapooVt2HidClient_constructor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_28=Cell::new(U);
store(&v_device_28,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_28.get())?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,B(c.eq(c.get(v_device_28.get(),S("productId"))?,c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_RECEIVER_PRODUCT_ID")?)))?};
let _={let obj=this;let key=S("link");c.set(obj,key,{if c.truth(c.get(this,S("wireless"))?){c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_RECEIVER")?}else{c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_WIRED")?}})?};
}
Ok(U)
}
// callback @ 29
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasConfig_31=caps[0];
let v_collection_33=Cell::new(U);
store(&v_collection_33,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_33.get(),S("usagePage"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_33.get(),S("usage"))?,c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_33.get(),S("children"))?,S("some"),&[c.val(v_hasConfig_31)])?}else{left}})
}
// RapooVt2HidClient_isSupported @ 28
fn v_RapooVt2HidClient_isSupported_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_30=Cell::new(U);
store(&v_device_30,arg(args,0));
{
let v_hasConfig_31=c.slot(U);
c.assign(v_hasConfig_31,c.func(v_callback_32,false,Some(this),&[v_hasConfig_31]));
return Ok({let left={let left=B(c.eq(c.get(v_device_30.get(),S("vendorId"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_PRODUCT_IDS")?,S("has"),&[c.get(v_device_30.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_30.get(),S("collections"))?,S("some"),&[c.val(v_hasConfig_31)])?}else{left}});
}
Ok(U)
}
// RapooVt2HidClient_open @ 41
fn v_RapooVt2HidClient_open_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"RapooVt2HidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){return Err(c.new_(c.global("Error"),&[S("The Rapoo VT2 configuration collection is unavailable.")])?);}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// callback @ 52
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("batteryPercent");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RapooVt2HidClient_close @ 51
fn v_RapooVt2HidClient_close_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_36,true,Some(this),&[])])?);
}
Ok(U)
}
// RapooVt2HidClient_getDpiOptions @ 61
fn v_RapooVt2HidClient_getDpiOptions_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"dpiOptions")?)?);v_v_38}));
}
Ok(U)
}
// callback @ 62
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_41=Cell::new(U);
let v_b_42=Cell::new(U);
store(&v_a_41,arg(args,0));
store(&v_b_42,arg(args,1));
Ok(D(c.num(v_a_41.get())-c.num(v_b_42.get())))
}
// RapooVt2HidClient_getPollingRateOptions @ 62
fn v_RapooVt2HidClient_getPollingRateOptions_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"pollingCodes")?,S("keys"),&[])?)?);v_v_43}),S("sort"),&[c.func(v_callback_40,false,Some(this),&[])])?);
}
Ok(U)
}
// RapooVt2HidClient_getDebounceOptions @ 63
fn v_RapooVt2HidClient_getDebounceOptions_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"debounceOptions")?)?);v_v_45}));
}
Ok(U)
}
// RapooVt2HidClient_getSleepOptions @ 64
fn v_RapooVt2HidClient_getSleepOptions_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"sleepOptions")?)?);v_v_47}));
}
Ok(U)
}
// callback @ 68
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 66
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_50=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_settings_50,c.wait(c.method(c.method(this,S("readSettings"),&[])?,S("catch"),&[c.func(v_callback_51,false,Some(this),&[])])?)?);
return Ok({let v_obj_52=c.obj(&[]);c.set(v_obj_52,S("brand"),S("Rapoo"))?;
c.set(v_obj_52,S("name"),c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_NAME")?)?;
c.set(v_obj_52,S("ui"),{let v_obj_53=c.obj(&[]);c.set(v_obj_53,S("family"),S("rapoo-vt2"))?;
c.set(v_obj_53,S("defaultDisplayName"),c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_NAME")?)?;
c.set(v_obj_53,S("settingsReady"),B(!c.eq(v_settings_50.get(),Null)))?;
c.set(v_obj_53,S("valuesVerified"),B(!c.eq(v_settings_50.get(),Null)))?;
c.set(v_obj_53,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_53,S("hideSignalCard"),B(true))?;
c.set(v_obj_53,S("showAdvancedSection"),B(true))?;
c.set(v_obj_53,S("forceShowBattery"),B(true))?;
c.set(v_obj_53,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("stages"))?),
(S("minDpi"),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("min"))?),
(S("maxDpi"),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("max"))?),
(S("stepDpi"),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("step"))?)]))?;
c.copy(v_obj_53,{if c.truth(v_settings_50.get()){c.obj(&[])}else{c.obj(&[(S("statusNote"),S("Wake the Rapoo VT2 to read its settings."))])}})?;v_obj_53})?;
c.set(v_obj_52,S("dpi"),D(0.0))?;
c.set(v_obj_52,S("pollingRateHz"),D(0.0))?;
c.set(v_obj_52,S("activeProfile"),Null)?;
c.set(v_obj_52,S("batteryPercent"),c.get(this,S("batteryPercent"))?)?;
c.set(v_obj_52,S("batteryState"),S("Unknown"))?;
c.set(v_obj_52,S("liftOffDistance"),Null)?;
c.set(v_obj_52,S("connectionType"),{if c.truth(c.get(this,S("wireless"))?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_52,S("connectionDetail"),{if c.truth(c.get(this,S("wireless"))?){S("2.4 GHz receiver")}else{S("USB")}})?;
c.set(v_obj_52,S("firmware"),c.list(&[]))?;
c.copy(v_obj_52,v_settings_50.get())?;v_obj_52});
}
Ok(U)
}
// RapooVt2HidClient_readStatus @ 65
fn v_RapooVt2HidClient_readStatus_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_49,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 103
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_55=caps[0];
let v_dpiY_56=caps[1];
let v_base_59=Cell::new(U);
store(&v_base_59,arg(args,0));
{
let v_stage_60=Cell::new(U);
store(&v_stage_60,c.get(c.wait(c.method(this,S("read"),&[c.add(v_base_59.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?),D(1.0)])?)?,D(0.0))?);
let _=c.wait(c.method(this,S("writeStage"),&[v_base_59.get(),v_stage_60.get(),c.val(v_dpi_55),c.val(v_dpiY_56)])?)?;
return Ok(c.val(v_dpi_55));
}
Ok(U)
}
// RapooVt2HidClient_setDpi @ 102
fn v_RapooVt2HidClient_setDpi_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_55=c.slot(U);
let v_dpiY_56=c.slot(U);
c.assign(v_dpi_55,arg(args,0));
let v_v_57=arg(args,1);c.assign(v_dpiY_56,if v_v_57.undef(){c.val(v_dpi_55)}else{v_v_57});
{

return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_58,true,Some(this),&[v_dpi_55,v_dpiY_56])])?);
}
Ok(U)
}
// callback @ 110
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_62=caps[0];
let v_x_63=caps[1];
let v_y_64=caps[2];
let v_base_66=Cell::new(U);
store(&v_base_66,arg(args,0));
Ok(c.method(this,S("writeStage"),&[v_base_66.get(),c.val(v_stage_62),c.val(v_x_63),c.val(v_y_64)])?)
}
// RapooVt2HidClient_setDpiStageAxes @ 109
fn v_RapooVt2HidClient_setDpiStageAxes_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_62=c.slot(U);
let v_x_63=c.slot(U);
let v_y_64=c.slot(U);
c.assign(v_stage_62,arg(args,0));
c.assign(v_x_63,arg(args,1));
c.assign(v_y_64,arg(args,2));
{

return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_65,false,Some(this),&[v_stage_62,v_x_63,v_y_64])])?);
}
Ok(U)
}
// callback @ 113
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_68=caps[0];
let v_base_70=Cell::new(U);
store(&v_base_70,arg(args,0));
{

let _=c.wait(c.method(this,S("checkStage"),&[v_base_70.get(),c.val(v_stage_68)])?)?;
let _=c.wait(c.method(this,S("write"),&[c.add(v_base_70.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?),c.list(&[c.val(v_stage_68)])])?)?;
return Ok(c.val(v_stage_68));
}
Ok(U)
}
// RapooVt2HidClient_setActiveDpiStage @ 112
fn v_RapooVt2HidClient_setActiveDpiStage_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_68=c.slot(U);
c.assign(v_stage_68,arg(args,0));
{

return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_69,true,Some(this),&[v_stage_68])])?);
}
Ok(U)
}
// callback @ 123
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_72=caps[0];
let v_base_74=Cell::new(U);
store(&v_base_74,arg(args,0));
{
let v_activeAddress_75=Cell::new(U);
let v_countAddress_76=Cell::new(U);
let v_active_77=Cell::new(U);
let v_highest_78=Cell::new(U);
let v_changes_79=Cell::new(U);
store(&v_activeAddress_75,c.add(v_base_74.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?));
store(&v_countAddress_76,c.add(c.add(v_base_74.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?),D(14.0)));
store(&v_active_77,c.get(c.wait(c.method(this,S("read"),&[v_activeAddress_75.get(),D(1.0)])?)?,D(0.0))?);
let v_v_80=c.wait(c.method(this,S("read"),&[v_countAddress_76.get(),D(1.0)])?)?;store(&v_highest_78,c.get(v_v_80,D(0.0))?);
if c.truth({let left=B(c.cmp(v_active_77.get(),v_highest_78.get())>0.0);if !c.truth(left){B(c.cmp(v_highest_78.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("stages"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid Rapoo VT2 DPI stage indices.")])?);}
store(&v_changes_79,c.list(&[]));
if c.truth(B(c.cmp(v_active_77.get(),c.val(v_count_72))>=0.0)){let _=c.method(v_changes_79.get(),S("push"),&[c.obj(&[(S("address"),v_activeAddress_75.get()),
(S("previous"),c.list(&[v_active_77.get()])),
(S("next"),c.list(&[D(c.num(c.val(v_count_72))-c.num(D(1.0)))]))])])?;}
if c.truth(B(c.cmp(D(c.num(c.val(v_count_72))-c.num(D(1.0))),v_highest_78.get())>0.0)){{

{'v_loop_81: for elem in c.items(c.list(&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?,c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiY"))?]))?{c.step()?;let v_axis_82=Cell::new(U);store(&v_axis_82,elem);'v_loop_81_next: {{
let v_address_83=Cell::new(U);
let v_values_84=Cell::new(U);
let v_view_85=Cell::new(U);
store(&v_address_83,c.add(v_base_74.get(),v_axis_82.get()));
store(&v_values_84,c.wait(c.method(this,S("read"),&[v_address_83.get(),D(c.num(c.val(v_count_72))*c.num(D(2.0)))])?)?);
store(&v_view_85,c.new_(c.global("DataView"),&[c.get(v_values_84.get(),S("buffer"))?,c.get(v_values_84.get(),S("byteOffset"))?,c.get(v_values_84.get(),S("byteLength"))?])?);
{let v_stage_87=Cell::new(U);store(&v_stage_87,c.add(v_highest_78.get(),D(1.0)));'v_loop_86: while c.truth(B(c.cmp(v_stage_87.get(),c.val(v_count_72))<0.0)){c.step()?;'v_loop_86_next: {{
let v_offset_88=Cell::new(U);
let v_dpi_89=Cell::new(U);
store(&v_offset_88,D(c.num(v_stage_87.get())*c.num(D(2.0))));
store(&v_dpi_89,c.method(v_view_85.get(),S("getUint16"),&[v_offset_88.get(),B(true)])?);
if c.truth({let left=B(c.cmp(v_dpi_89.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("min"))?)>=0.0);if c.truth(left){B(c.cmp(v_dpi_89.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("max"))?)<=0.0)}else{left}}){break 'v_loop_86_next;}
let _=c.method(v_changes_79.get(),S("push"),&[c.obj(&[(S("address"),c.add(v_address_83.get(),v_offset_88.get())),
(S("previous"),c.list(&{let mut v_v_90=Vec::new();v_v_90.extend(c.items(c.method(v_values_84.get(),S("subarray"),&[v_offset_88.get(),c.add(v_offset_88.get(),D(2.0))])?)?);v_v_90})),
(S("next"),c.list(&{let mut v_v_91=Vec::new();v_v_91.extend(c.items(c.method(v_values_84.get(),S("subarray"),&[D(c.num(v_highest_78.get())*c.num(D(2.0))),c.add(D(c.num(v_highest_78.get())*c.num(D(2.0))),D(2.0))])?)?);v_v_91}))])])?;
}}let _={let old=v_stage_87.get();let new=c.add(old,D(1.0));store(&v_stage_87,new);new};}}
}}}}
}}
if c.truth(B(!c.eq(D(c.num(c.val(v_count_72))-c.num(D(1.0))),v_highest_78.get()))){let _=c.method(v_changes_79.get(),S("push"),&[c.obj(&[(S("address"),v_countAddress_76.get()),
(S("previous"),c.list(&[v_highest_78.get()])),
(S("next"),c.list(&[D(c.num(c.val(v_count_72))-c.num(D(1.0)))]))])])?;}
let _=c.wait(c.method(this,S("writeChanges"),&[v_changes_79.get()])?)?;
return Ok(c.val(v_count_72));
}
Ok(U)
}
// RapooVt2HidClient_setDpiStageCount @ 119
fn v_RapooVt2HidClient_setDpiStageCount_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_72=c.slot(U);
c.assign(v_count_72,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_72)])?));if !c.truth(left){B(c.cmp(c.val(v_count_72),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_72),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("stages"))?)>0.0)}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 DPI stage count: "),c.val(v_count_72),S("")])])?])?);
}}
return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_73,true,Some(this),&[v_count_72])])?);
}
Ok(U)
}
// callback @ 163
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_94=caps[0];
let v_hz_93=caps[1];
let v_base_96=Cell::new(U);
store(&v_base_96,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.add(v_base_96.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("performance"))?),c.list(&[c.val(v_code_94)])])?)?;
return Ok(c.val(v_hz_93));
}
Ok(U)
}
// RapooVt2HidClient_setPollingRate @ 159
fn v_RapooVt2HidClient_setPollingRate_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_93=c.slot(U);
c.assign(v_hz_93,arg(args,0));
{
let v_code_94=c.slot(U);
c.assign(v_code_94,c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"pollingCodes")?,S("get"),&[c.val(v_hz_93)])?);
if c.truth(B(c.eq(c.val(v_code_94),U))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 polling rate: "),c.val(v_hz_93),S("")])])?])?);}
return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_95,true,Some(this),&[v_code_94,v_hz_93])])?);
}
Ok(U)
}
// callback @ 169
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_98=caps[0];
let v_base_100=Cell::new(U);
store(&v_base_100,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.add(c.add(v_base_100.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("sensor"))?),D(1.0)),c.list(&[{if c.truth(c.val(v_enabled_98)){D(1.0)}else{D(0.0)}}])])?)?;
return Ok(c.val(v_enabled_98));
}
Ok(U)
}
// RapooVt2HidClient_setMotionSync @ 168
fn v_RapooVt2HidClient_setMotionSync_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_98=c.slot(U);
c.assign(v_enabled_98,arg(args,0));
{

return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_99,true,Some(this),&[v_enabled_98])])?);
}
Ok(U)
}
// RapooVt2HidClient_setAngleSnapping @ 174
fn v_RapooVt2HidClient_setAngleSnapping_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_102=Cell::new(U);
store(&v_enabled_102,arg(args,0));
{

return Ok(c.method(this,S("setCorrection"),&[D(1.0),v_enabled_102.get()])?);
}
Ok(U)
}
// RapooVt2HidClient_setRippleControl @ 175
fn v_RapooVt2HidClient_setRippleControl_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_104=Cell::new(U);
store(&v_enabled_104,arg(args,0));
{

return Ok(c.method(this,S("setCorrection"),&[D(2.0),v_enabled_104.get()])?);
}
Ok(U)
}
// callback @ 180
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_106=caps[0];
let v_base_108=Cell::new(U);
store(&v_base_108,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.add(v_base_108.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("angle"))?),c.list(&[D((c.int(c.val(v_degrees_106))&c.int(D(255.0)))as f64)])])?)?;
return Ok(c.val(v_degrees_106));
}
Ok(U)
}
// RapooVt2HidClient_setAngleTuning @ 176
fn v_RapooVt2HidClient_setAngleTuning_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_106=c.slot(U);
c.assign(v_degrees_106,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_degrees_106)])?));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[c.val(v_degrees_106)])?,D(30.0))>0.0)}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 sensor angle: "),c.val(v_degrees_106),S("")])])?])?);
}}
return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_107,true,Some(this),&[v_degrees_106])])?);
}
Ok(U)
}
// callback @ 189
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_110=caps[0];
let v_base_112=Cell::new(U);
store(&v_base_112,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.add(c.add(v_base_112.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?),D(2.0)),c.list(&[D(c.num(c.val(v_seconds_110))/c.num(D(60.0)))])])?)?;
return Ok(c.val(v_seconds_110));
}
Ok(U)
}
// RapooVt2HidClient_setSleepTimeout @ 185
fn v_RapooVt2HidClient_setSleepTimeout_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_110=c.slot(U);
c.assign(v_seconds_110,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"sleepOptions")?,S("includes"),&[c.val(v_seconds_110)])?))){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 sleep timeout: "),c.val(v_seconds_110),S("")])])?])?);
}}
return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_111,true,Some(this),&[v_seconds_110])])?);
}
Ok(U)
}
// callback @ 197
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_114=caps[0];
let v_base_116=Cell::new(U);
store(&v_base_116,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.add(v_base_116.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?),c.list(&[c.val(v_ms_114)])])?)?;
return Ok(c.val(v_ms_114));
}
Ok(U)
}
// RapooVt2HidClient_setDebounceTime @ 194
fn v_RapooVt2HidClient_setDebounceTime_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_114=c.slot(U);
c.assign(v_ms_114,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"debounceOptions")?,S("includes"),&[c.val(v_ms_114)])?))){return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 debounce: "),c.val(v_ms_114),S("")])])?])?);}
return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_115,true,Some(this),&[v_ms_114])])?);
}
Ok(U)
}
// callback @ 205
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RapooVt2HidClient_run @ 203
fn v_RapooVt2HidClient_run_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_118=Cell::new(U);
store(&v_operation_118,arg(args,0));
{
let v_next_119=Cell::new(U);
store(&v_next_119,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_118.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_119.get(),S("catch"),&[c.func(v_callback_120,false,Some(this),&[])])?)?};
return Ok(v_next_119.get());
}
Ok(U)
}
// callback @ 209
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_update_122=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.call(c.val(v_update_122),U,&[c.wait(c.method(this,S("profileOffset"),&[])?)?])?);
}
Ok(U)
}
// RapooVt2HidClient_updateProfile @ 208
fn v_RapooVt2HidClient_updateProfile_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_update_122=c.slot(U);
c.assign(v_update_122,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_123,true,Some(this),&[v_update_122])])?);
}
Ok(U)
}
// RapooVt2HidClient_profileOffset @ 214
fn v_RapooVt2HidClient_profileOffset_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_125=Cell::new(U);
let v_v_126=c.wait(c.method(this,S("read"),&[c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_ACTIVE_PROFILE")?,D(1.0)])?)?;store(&v_profile_125,c.get(v_v_126,D(0.0))?);
if c.truth(B(c.cmp(v_profile_125.get(),c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_PROFILE_COUNT")?)>=0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid Rapoo VT2 profile: "),v_profile_125.get(),S("")])])?);}
return Ok(D(c.num(v_profile_125.get())*c.num(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_PROFILE_STRIDE")?)));
}
Ok(U)
}
// callback @ 229
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RapooVt2HidClient_readSettings @ 220
fn v_RapooVt2HidClient_readSettings_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_base_128=Cell::new(U);
let v_performance_129=Cell::new(U);
let v_x_130=Cell::new(U);
let v_y_131=Cell::new(U);
let v_dpi_132=Cell::new(U);
let v_pollingRateHz_133=Cell::new(U);
let v_timing_134=Cell::new(U);
store(&v_base_128,c.wait(c.method(this,S("profileOffset"),&[])?)?);
store(&v_performance_129,c.wait(c.method(this,S("read"),&[c.add(v_base_128.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("performance"))?),D(6.0)])?)?);
store(&v_x_130,c.wait(c.method(this,S("read"),&[c.add(v_base_128.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?),D(17.0)])?)?);
store(&v_y_131,c.wait(c.method(this,S("read"),&[c.add(v_base_128.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiY"))?),D(14.0)])?)?);
store(&v_dpi_132,c.call(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"decodeRapooVt2Dpi")?,U,&[v_x_130.get(),v_y_131.get()])?);
store(&v_pollingRateHz_133,c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooPollingRateHz")?,U,&[c.get(v_performance_129.get(),D(0.0))?])?);
if c.truth({let left=B(!c.truth(v_dpi_132.get()));if !c.truth(left){B(c.eq(v_pollingRateHz_133.get(),Null))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid Rapoo VT2 settings reply.")])?);}
store(&v_timing_134,c.wait(c.method(c.method(this,S("read"),&[c.add(v_base_128.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?),D(5.0)])?,S("catch"),&[c.func(v_callback_135,false,Some(this),&[])])?)?);
if c.truth(B(!c.eq(c.wait(c.method(this,S("profileOffset"),&[])?)?,v_base_128.get()))){return Err(c.new_(c.global("Error"),&[S("The Rapoo VT2 profile changed during the read.")])?);}
return Ok({let v_obj_136=c.obj(&[]);c.set(v_obj_136,S("dpi"),c.get(c.get(v_dpi_132.get(),S("x"))?,c.get(v_dpi_132.get(),S("active"))?)?)?;
c.set(v_obj_136,S("dpiStages"),c.get(v_dpi_132.get(),S("x"))?)?;
c.set(v_obj_136,S("dpiStagesY"),c.get(v_dpi_132.get(),S("y"))?)?;
c.set(v_obj_136,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_136,S("activeDpiStage"),c.get(v_dpi_132.get(),S("active"))?)?;
c.set(v_obj_136,S("pollingRateHz"),v_pollingRateHz_133.get())?;
c.set(v_obj_136,S("supportedPollingRates"),c.method(this,S("getPollingRateOptions"),&[])?)?;
c.set(v_obj_136,S("motionSync"),B(!c.eq(c.get(v_performance_129.get(),D(5.0))?,D(0.0))))?;
c.copy(v_obj_136,{if c.truth(v_timing_134.get()){c.obj(&[(S("debounceMs"),c.get(v_timing_134.get(),D(0.0))?),
(S("sleepTimeout"),D(c.num(c.get(v_timing_134.get(),D(2.0))?)*c.num(D(60.0)))),
(S("angleSnapping"),B(c.eq(D((c.int(c.get(v_timing_134.get(),D(3.0))?)&c.int(D(1.0)))as f64),D(0.0)))),
(S("rippleControl"),B(c.eq(D((c.int(c.get(v_timing_134.get(),D(3.0))?)&c.int(D(2.0)))as f64),D(0.0)))),
(S("angleTuning"),c.method(c.new_(c.global("DataView"),&[c.get(v_timing_134.get(),S("buffer"))?,c.get(v_timing_134.get(),S("byteOffset"))?,c.get(v_timing_134.get(),S("byteLength"))?])?,S("getInt8"),&[D(4.0)])?)])}else{c.obj(&[])}})?;v_obj_136});
}
Ok(U)
}
// RapooVt2HidClient_checkStage @ 250
fn v_RapooVt2HidClient_checkStage_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_base_138=Cell::new(U);
let v_stage_139=Cell::new(U);
store(&v_base_138,arg(args,0));
store(&v_stage_139,arg(args,1));
{
let v_highestStage_140=Cell::new(U);
let v_v_141=c.wait(c.method(this,S("read"),&[c.add(c.add(v_base_138.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?),D(14.0)),D(1.0)])?)?;store(&v_highestStage_140,c.get(v_v_141,D(0.0))?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_139.get()])?));if !c.truth(left){B(c.cmp(v_stage_139.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_139.get(),v_highestStage_140.get())>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_139.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("stages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 DPI stage: "),v_stage_139.get(),S("")])])?);
}}
}
Ok(U)
}
// RapooVt2HidClient_writeStage @ 256
fn v_RapooVt2HidClient_writeStage_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_base_143=Cell::new(U);
let v_stage_144=Cell::new(U);
let v_dpiX_145=Cell::new(U);
let v_dpiY_146=Cell::new(U);
store(&v_base_143,arg(args,0));
store(&v_stage_144,arg(args,1));
store(&v_dpiX_145,arg(args,2));
store(&v_dpiY_146,arg(args,3));
{
let v_x_147=Cell::new(U);
let v_y_148=Cell::new(U);
let v_xAddress_149=Cell::new(U);
let v_yAddress_150=Cell::new(U);
let v_oldX_151=Cell::new(U);
let v_oldY_152=Cell::new(U);
let v_changes_153=Cell::new(U);
store(&v_x_147,c.call(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"encodeRapooVt2Dpi")?,U,&[v_dpiX_145.get()])?);
store(&v_y_148,c.call(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"encodeRapooVt2Dpi")?,U,&[v_dpiY_146.get()])?);
let _=c.wait(c.method(this,S("checkStage"),&[v_base_143.get(),v_stage_144.get()])?)?;
store(&v_xAddress_149,c.add(c.add(v_base_143.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?),D(c.num(v_stage_144.get())*c.num(D(2.0)))));
store(&v_yAddress_150,c.add(c.add(v_base_143.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiY"))?),D(c.num(v_stage_144.get())*c.num(D(2.0)))));
store(&v_oldX_151,c.wait(c.method(this,S("read"),&[v_xAddress_149.get(),D(2.0)])?)?);
store(&v_oldY_152,c.wait(c.method(this,S("read"),&[v_yAddress_150.get(),D(2.0)])?)?);
store(&v_changes_153,c.list(&[]));
if c.truth(B(!c.truth(c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"matches")?,U,&[v_oldX_151.get(),v_x_147.get()])?))){let _=c.method(v_changes_153.get(),S("push"),&[c.obj(&[(S("address"),v_xAddress_149.get()),
(S("previous"),c.list(&{let mut v_v_154=Vec::new();v_v_154.extend(c.items(v_oldX_151.get())?);v_v_154})),
(S("next"),v_x_147.get())])])?;}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"matches")?,U,&[v_oldY_152.get(),v_y_148.get()])?))){let _=c.method(v_changes_153.get(),S("push"),&[c.obj(&[(S("address"),v_yAddress_150.get()),
(S("previous"),c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(v_oldY_152.get())?);v_v_155})),
(S("next"),v_y_148.get())])])?;}
let _=c.wait(c.method(this,S("writeChanges"),&[v_changes_153.get()])?)?;
}
Ok(U)
}
// RapooVt2HidClient_writeChanges @ 271
fn v_RapooVt2HidClient_writeChanges_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_157=Cell::new(U);
store(&v_changes_157,arg(args,0));
{
let v_attempted_158=Cell::new(U);
store(&v_attempted_158,c.list(&[]));
{let result=match (||->Result<Flow,V>{{

{'v_loop_159: for elem in c.items(v_changes_157.get())?{c.step()?;let v_change_160=Cell::new(U);store(&v_change_160,elem);'v_loop_159_next: {{

let _=c.method(v_attempted_158.get(),S("push"),&[v_change_160.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(v_change_160.get(),S("address"))?,c.get(v_change_160.get(),S("next"))?])?)?;
}}}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_161=Cell::new(U);store(&v_error_161,caught);{
let v_errors_162=Cell::new(U);
store(&v_errors_162,c.list(&[v_error_161.get()]));
{'v_loop_163: for elem in c.items(c.method(v_attempted_158.get(),S("reverse"),&[])?)?{c.step()?;let v_change_164=Cell::new(U);store(&v_change_164,elem);'v_loop_163_next: {{

{let result=match (||->Result<Flow,V>{{
let v_current_165=Cell::new(U);
store(&v_current_165,c.wait(c.method(this,S("read"),&[c.get(v_change_164.get(),S("address"))?,c.get(c.get(v_change_164.get(),S("previous"))?,S("length"))?])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"matches")?,U,&[v_current_165.get(),c.get(v_change_164.get(),S("previous"))?])?))){let _=c.wait(c.method(this,S("write"),&[c.get(v_change_164.get(),S("address"))?,c.get(v_change_164.get(),S("previous"))?])?)?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_rollbackError_166=Cell::new(U);store(&v_rollbackError_166,caught);{

let _=c.method(v_errors_162.get(),S("push"),&[v_rollbackError_166.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{break 'v_loop_163;},Flow::Continue=>{break 'v_loop_163_next;}}}
}}}}
if c.truth(B(c.cmp(c.get(v_errors_162.get(),S("length"))?,D(1.0))>0.0)){{

return Err(c.new_(c.global("AggregateError"),&[v_errors_162.get(),S("The Rapoo VT2 write failed and could not be fully restored.")])?);
}}
return Err(v_error_161.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 298
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_169=caps[0];
let v_mask_168=caps[1];
let v_base_171=Cell::new(U);
store(&v_base_171,arg(args,0));
{
let v_address_172=Cell::new(U);
let v_flags_173=Cell::new(U);
store(&v_address_172,c.add(c.add(v_base_171.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?),D(3.0)));
let v_v_174=c.wait(c.method(this,S("read"),&[v_address_172.get(),D(1.0)])?)?;store(&v_flags_173,c.get(v_v_174,D(0.0))?);
let _=c.wait(c.method(this,S("write"),&[v_address_172.get(),c.list(&[{if c.truth(c.val(v_enabled_169)){D((c.int(v_flags_173.get())&c.int(D((!c.int(c.val(v_mask_168)))as f64)))as f64)}else{D((c.int(v_flags_173.get())|c.int(c.val(v_mask_168)))as f64)}}])])?)?;
return Ok(c.val(v_enabled_169));
}
Ok(U)
}
// RapooVt2HidClient_setCorrection @ 297
fn v_RapooVt2HidClient_setCorrection_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_168=c.slot(U);
let v_enabled_169=c.slot(U);
c.assign(v_mask_168,arg(args,0));
c.assign(v_enabled_169,arg(args,1));
{

return Ok(c.method(this,S("updateProfile"),&[c.func(v_callback_170,true,Some(this),&[v_enabled_169,v_mask_168])])?);
}
Ok(U)
}
// RapooVt2HidClient_read @ 305
fn v_RapooVt2HidClient_read_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_176=Cell::new(U);
let v_length_177=Cell::new(U);
store(&v_address_176,arg(args,0));
store(&v_length_177,arg(args,1));
{

return Ok(c.method(this,S("exchange"),&[c.method(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooRead")?,U,&[v_address_176.get(),v_length_177.get(),c.get(this,S("link"))?])?,S("slice"),&[D(0.0),c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"REPORT_HEADER_LENGTH")?])?,v_length_177.get()])?);
}
Ok(U)
}
// RapooVt2HidClient_write @ 308
fn v_RapooVt2HidClient_write_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_179=Cell::new(U);
let v_data_180=Cell::new(U);
store(&v_address_179,arg(args,0));
store(&v_data_180,arg(args,1));
{
let v_frame_181=Cell::new(U);
store(&v_frame_181,c.method(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooWrite")?,U,&[v_address_179.get(),v_data_180.get(),c.get(this,S("link"))?])?,S("slice"),&[D(0.0),c.add(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"REPORT_HEADER_LENGTH")?,c.get(v_data_180.get(),S("length"))?)])?);
let _=c.wait(c.method(this,S("exchange"),&[v_frame_181.get(),D(0.0)])?)?;
if c.truth(B(!c.truth(c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"matches")?,U,&[c.wait(c.method(this,S("read"),&[v_address_179.get(),c.get(v_data_180.get(),S("length"))?])?)?,v_data_180.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Rapoo VT2 write did not verify at 0x"),c.method(v_address_179.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 319
fn v_callback_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RapooVt2HidClient_exchange @ 315
fn v_RapooVt2HidClient_exchange_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_183=Cell::new(U);
let v_length_184=Cell::new(U);
store(&v_frame_183,arg(args,0));
store(&v_length_184,arg(args,1));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_OUTPUT_REPORT_ID")?,c.get(v_frame_183.get(),S("buffer"))?])?)?;
{let v_attempt_186=Cell::new(U);store(&v_attempt_186,D(0.0));'v_loop_185: while c.truth(B(c.cmp(v_attempt_186.get(),D(5.0))<0.0)){c.step()?;'v_loop_185_next: {{
let v_report_187=Cell::new(U);
let v_data_188=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"wait")?,U,&[{if c.truth(B(c.cmp(v_attempt_186.get(),D(0.0))>0.0)){D(100.0)}else{{if c.truth(c.get(this,S("wireless"))?){D(10.0)}else{D(1.0)}}}}])?)?;
store(&v_report_187,c.wait(c.method(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_FEATURE_REPORT_ID")?])?,S("catch"),&[c.func(v_callback_189,false,Some(this),&[])])?)?);
store(&v_data_188,{if c.truth(v_report_187.get()){c.call(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"rapooVt2FeatureData")?,U,&[c.call(c.load("m_drivers_rapoo_vt2_hid",super::m_drivers_rapoo_vt2_hid::init,"bytes")?,U,&[v_report_187.get()])?,v_length_184.get()])?}else{Null}});
if c.truth(v_data_188.get()){return Ok(v_data_188.get());}
}}let _={let old=v_attempt_186.get();let new=c.add(old,D(1.0));store(&v_attempt_186,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The Rapoo VT2 did not return a valid feature report.")])?);
}
Ok(U)
}
// callback @ 34
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_192=Cell::new(U);
store(&v_event_192,arg(args,0));
{
let v_percent_193=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_event_192.get(),S("reportId"))?,c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_INPUT_REPORT_ID")?));if !c.truth(left){B(c.cmp(c.get(c.get(v_event_192.get(),S("data"))?,S("byteLength"))?,D(8.0))<0.0)}else{left}}){return Ok(U);}
store(&v_percent_193,c.method(c.get(v_event_192.get(),S("data"))?,S("getUint8"),&[D(7.0)])?);
if c.truth(B(c.cmp(v_percent_193.get(),D(100.0))<=0.0)){let _={let obj=this;let key=S("batteryPercent");c.set(obj,key,v_percent_193.get())?};}
}
Ok(U)
}
// RapooVt2HidClient_fields @ 0
fn v_RapooVt2HidClient_fields_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("wireless");c.set(obj,key,U)?};
let _={let obj=this;let key=S("link");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("batteryPercent");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_191,false,Some(this),&[]))?};
}
Ok(U)
}
