// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/aula/sc590-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_aula_sc590_pro_hid","SC590_PRO_WIRED_FILTER",c.obj(&[(S("vendorId"),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_VENDOR_ID")?),
(S("productId"),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_WIRED_ID")?),
(S("usagePage"),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_USAGE_PAGE")?),
(S("usage"),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_USAGE")?)]));
c.define("m_drivers_aula_sc590_pro_hid","SC590_PRO_RECEIVER_FILTER",{let v_obj_1=c.obj(&[]);c.copy(v_obj_1,c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_WIRED_FILTER")?)?;
c.set(v_obj_1,S("productId"),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_RECEIVER_ID")?)?;v_obj_1});
c.define("m_drivers_aula_sc590_pro_hid","NAME",S("AULA SC590 Pro"));
c.define("m_drivers_aula_sc590_pro_hid","delay",c.func(v_callback_2,false,Some(this),&[]));
c.define("m_drivers_aula_sc590_pro_hid","AulaSc590ProHidClient",{let class=c.class("AulaSc590ProHidClient",U,c.func(v_AulaSc590ProHidClient_fields_102,false,None,&[]),c.func(v_AulaSc590ProHidClient_constructor_6,false,None,&[]),&[(false,true,"wired",c.func(v_AulaSc590ProHidClient_wired_8,false,None,&[])),
(true,false,"isSupported",c.func(v_AulaSc590ProHidClient_isSupported_9,false,None,&[])),
(false,false,"open",c.func(v_AulaSc590ProHidClient_open_22,true,None,&[])),
(false,false,"close",c.func(v_AulaSc590ProHidClient_close_23,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AulaSc590ProHidClient_getDpiOptions_25,false,None,&[])),
(false,false,"readStatus",c.func(v_AulaSc590ProHidClient_readStatus_27,false,None,&[])),
(false,false,"setPollingRate",c.func(v_AulaSc590ProHidClient_setPollingRate_44,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AulaSc590ProHidClient_setActiveDpiStage_50,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AulaSc590ProHidClient_setDpiStageValue_54,false,None,&[])),
(false,false,"setDpi",c.func(v_AulaSc590ProHidClient_setDpi_59,false,None,&[])),
(false,false,"updateDpi",c.func(v_AulaSc590ProHidClient_updateDpi_63,false,None,&[])),
(false,false,"readDeviceStatus",c.func(v_AulaSc590ProHidClient_readDeviceStatus_79,true,None,&[])),
(false,false,"readPollingCode",c.func(v_AulaSc590ProHidClient_readPollingCode_80,true,None,&[])),
(false,false,"report",c.func(v_AulaSc590ProHidClient_report_83,false,None,&[])),
(false,false,"read",c.func(v_AulaSc590ProHidClient_read_87,true,None,&[])),
(false,false,"write",c.func(v_AulaSc590ProHidClient_write_95,true,None,&[])),
(false,false,"run",c.func(v_AulaSc590ProHidClient_run_98,false,None,&[]))]);class});
Ok(U)
}
// callback @ 10
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_3=caps[0];
let v_resolve_5=Cell::new(U);
store(&v_resolve_5,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_5.get(),c.val(v_ms_3)])?)
}
// callback @ 10
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_3=c.slot(U);
c.assign(v_ms_3,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_4,false,Some(this),&[v_ms_3])])?)
}
// AulaSc590ProHidClient_constructor @ 15
fn v_AulaSc590ProHidClient_constructor_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=Cell::new(U);
store(&v_device_7,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_7.get())?};
}
Ok(U)
}
// AulaSc590ProHidClient_wired @ 18
fn v_AulaSc590ProHidClient_wired_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.get(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_WIRED_FILTER")?,S("productId"))?)));
}
Ok(U)
}
// callback @ 27
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_20=Cell::new(U);
let v_item_21=Cell::new(U);
store(&v_bits_20,arg(args,0));
store(&v_item_21,arg(args,1));
Ok(c.add(v_bits_20.get(),D(c.num(c.get(v_item_21.get(),S("reportSize"))?)*c.num(c.get(v_item_21.get(),S("reportCount"))?))))
}
// callback @ 26
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_18=Cell::new(U);
store(&v_report_18,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_18.get(),S("reportId"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_18.get(),S("items"))?,S("reduce"),&[c.func(v_callback_19,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?)*c.num(D(8.0)))))}else{left}})
}
// callback @ 25
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usagePage_12=caps[0];
let v_usage_13=caps[1];
let v_collection_16=Cell::new(U);
store(&v_collection_16,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_16.get(),S("usagePage"))?,c.val(v_usagePage_12)));if c.truth(left){B(c.eq(c.get(v_collection_16.get(),S("usage"))?,c.val(v_usage_13)))}else{left}};if c.truth(left){c.method(c.get(v_collection_16.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_17,false,Some(this),&[])])?}else{left}})
}
// AulaSc590ProHidClient_isSupported @ 21
fn v_AulaSc590ProHidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{
let v_vendorId_11=Cell::new(U);
let v_usagePage_12=c.slot(U);
let v_usage_13=c.slot(U);
let v_v_14=c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_WIRED_FILTER")?;store(&v_vendorId_11,c.get(v_v_14,S("vendorId"))?);c.assign(v_usagePage_12,c.get(v_v_14,S("usagePage"))?);c.assign(v_usage_13,c.get(v_v_14,S("usage"))?);
return Ok({let left={let left=B(c.eq(c.get(v_device_10.get(),S("vendorId"))?,v_vendorId_11.get()));if c.truth(left){{let left=B(c.eq(c.get(v_device_10.get(),S("productId"))?,c.get(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_WIRED_FILTER")?,S("productId"))?));if !c.truth(left){B(c.eq(c.get(v_device_10.get(),S("productId"))?,c.get(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_RECEIVER_FILTER")?,S("productId"))?))}else{left}}}else{left}};if c.truth(left){c.method(c.get(v_device_10.get(),S("collections"))?,S("some"),&[c.func(v_callback_15,false,Some(this),&[v_usagePage_12,v_usage_13])])?}else{left}});
}
Ok(U)
}
// AulaSc590ProHidClient_open @ 29
fn v_AulaSc590ProHidClient_open_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"AulaSc590ProHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The AULA SC590 Pro status collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 37
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AulaSc590ProHidClient_close @ 36
fn v_AulaSc590ProHidClient_close_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_24,true,Some(this),&[])])?);
}
Ok(U)
}
// AulaSc590ProHidClient_getDpiOptions @ 42
fn v_AulaSc590ProHidClient_getDpiOptions_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_OPTIONS")?)?);v_v_26}));
}
Ok(U)
}
// callback @ 49
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 51
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 46
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_batteryPercent_29=Cell::new(U);
let v_chip_30=Cell::new(U);
let v_polling_31=Cell::new(U);
let v_dpi_32=Cell::new(U);
let v_ready_33=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_34=c.wait(c.method(this,S("readDeviceStatus"),&[])?)?;store(&v_batteryPercent_29,c.get(v_v_34,S("batteryPercent"))?);store(&v_chip_30,c.get(v_v_34,S("chip"))?);
store(&v_polling_31,c.wait(c.method(c.method(this,S("readPollingCode"),&[])?,S("catch"),&[c.func(v_callback_35,false,Some(this),&[])])?)?);
store(&v_dpi_32,{if c.truth(B(c.eq(v_chip_30.get(),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_CHIP_3311")?))){c.wait(c.method(c.method(c.method(this,S("read"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("readDpi"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_BLOCK_BYTES")?])?,S("then"),&[c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"decodeSc590ProDpi")?])?,S("catch"),&[c.func(v_callback_36,false,Some(this),&[])])?)?}else{Null}});
store(&v_ready_33,{let left=B(!c.eq(v_polling_31.get(),Null));if c.truth(left){B(!c.eq(v_dpi_32.get(),Null))}else{left}});
return Ok(c.obj(&[(S("brand"),S("AULA")),
(S("name"),c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"NAME")?),
(S("ui"),{let v_obj_37=c.obj(&[]);c.set(v_obj_37,S("family"),S("aula-sc590-pro"))?;
c.set(v_obj_37,S("defaultDisplayName"),c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"NAME")?)?;
c.set(v_obj_37,S("settingsReady"),v_ready_33.get())?;
c.set(v_obj_37,S("forceShowBattery"),B(true))?;
c.set(v_obj_37,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_37,S("hideProcessingCard"),B(true))?;
c.set(v_obj_37,S("hideSleepCard"),B(true))?;
c.set(v_obj_37,S("hideSignalCard"),B(true))?;
c.copy(v_obj_37,{if c.truth(v_ready_33.get()){c.obj(&[(S("dpiStageEditor"),{let v_obj_38=c.obj(&[]);c.set(v_obj_38,S("maxStages"),c.get(c.get(v_dpi_32.get(),S("stages"))?,S("length"))?)?;
c.set(v_obj_38,S("countEditable"),B(false))?;
c.copy(v_obj_38,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_LIMITS")?)?;
c.copy(v_obj_38,{if c.truth(B(c.cmp(c.get(c.get(v_dpi_32.get(),S("stages"))?,S("length"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_STAGE")?)>0.0)){c.obj(&[(S("stageLimits"),c.obj(&[(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_STAGE")?,{let v_obj_39=c.obj(&[]);c.copy(v_obj_39,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_LIMITS")?)?;v_obj_39})]))])}else{c.obj(&[])}})?;v_obj_38})])}else{c.obj(&[(S("statusNote"),S("Could not read supported mouse settings."))])}})?;v_obj_37}),
(S("batteryPercent"),v_batteryPercent_29.get()),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left='v_opt_40: {c.get(c.get({let optional=v_dpi_32.get();if optional.nil(){break 'v_opt_40 U;}optional},S("stages"))?,c.get(v_dpi_32.get(),S("active"))?)?};if left.nil(){D(0.0)}else{left}}),
(S("dpiStages"),'v_opt_41: {c.get({let optional=v_dpi_32.get();if optional.nil(){break 'v_opt_41 U;}optional},S("stages"))?}),
(S("activeDpiStage"),'v_opt_42: {c.get({let optional=v_dpi_32.get();if optional.nil(){break 'v_opt_42 U;}optional},S("active"))?}),
(S("pollingRateHz"),{if c.truth(B(c.eq(v_polling_31.get(),Null))){D(0.0)}else{c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_RATES")?,c.method(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_CODES")?,S("indexOf"),&[v_polling_31.get()])?)?}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_RATES")?)?);v_v_43})),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.get(this,S("wired"))?){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth(c.get(this,S("wired"))?){S("Wired USB")}else{S("2.4 GHz receiver")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// AulaSc590ProHidClient_readStatus @ 45
fn v_AulaSc590ProHidClient_readStatus_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_28,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 96
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_45=caps[0];
let v_rate_49=Cell::new(U);
store(&v_rate_49,arg(args,0));
Ok(B(c.eq(v_rate_49.get(),c.val(v_hz_45))))
}
// callback @ 95
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_45=caps[0];


{
let v_code_47=Cell::new(U);
store(&v_code_47,c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_CODES")?,c.method(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_RATES")?,S("findIndex"),&[c.func(v_callback_48,false,Some(this),&[v_hz_45])])?)?);
if c.truth(B(c.eq(v_code_47.get(),U))){return Err(c.new_(c.global("Error"),&[S("Unsupported AULA SC590 Pro polling rate.")])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.wait(c.method(this,S("readPollingCode"),&[])?)?,v_code_47.get()))){return Ok(U);}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("writePolling"))?,c.method(c.global("Uint8Array"),S("of"),&[v_code_47.get()])?])?)?;
if c.truth(B(!c.eq(c.wait(c.method(this,S("readPollingCode"),&[])?)?,v_code_47.get()))){{

return Err(c.new_(c.global("Error"),&[S("AULA SC590 Pro polling rate did not match on read-back.")])?);
}}
}
Ok(U)
}
// AulaSc590ProHidClient_setPollingRate @ 94
fn v_AulaSc590ProHidClient_setPollingRate_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_45=c.slot(U);
c.assign(v_hz_45,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[v_hz_45])])?);
}
Ok(U)
}
// callback @ 109
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_51=caps[0];
let v_block_53=Cell::new(U);
store(&v_block_53,arg(args,0));
Ok(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"setSc590ProActiveDpiStage")?,U,&[v_block_53.get(),c.val(v_stage_51)])?)
}
// AulaSc590ProHidClient_setActiveDpiStage @ 108
fn v_AulaSc590ProHidClient_setActiveDpiStage_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_51=c.slot(U);
c.assign(v_stage_51,arg(args,0));
{

return Ok(c.method(this,S("updateDpi"),&[c.func(v_callback_52,false,Some(this),&[v_stage_51])])?);
}
Ok(U)
}
// callback @ 112
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_55=caps[0];
let v_dpi_56=caps[1];
let v_block_58=Cell::new(U);
store(&v_block_58,arg(args,0));
Ok(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"setSc590ProStageDpi")?,U,&[v_block_58.get(),c.val(v_stage_55),c.val(v_dpi_56)])?)
}
// AulaSc590ProHidClient_setDpiStageValue @ 111
fn v_AulaSc590ProHidClient_setDpiStageValue_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=c.slot(U);
let v_dpi_56=c.slot(U);
c.assign(v_stage_55,arg(args,0));
c.assign(v_dpi_56,arg(args,1));
{

return Ok(c.method(this,S("updateDpi"),&[c.func(v_callback_57,false,Some(this),&[v_stage_55,v_dpi_56])])?);
}
Ok(U)
}
// callback @ 115
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_60=caps[0];
let v_block_62=Cell::new(U);
store(&v_block_62,arg(args,0));
Ok(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"setSc590ProStageDpi")?,U,&[v_block_62.get(),S("active"),c.val(v_dpi_60)])?)
}
// AulaSc590ProHidClient_setDpi @ 114
fn v_AulaSc590ProHidClient_setDpi_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_60=c.slot(U);
c.assign(v_dpi_60,arg(args,0));
{

return Ok(c.method(this,S("updateDpi"),&[c.func(v_callback_61,false,Some(this),&[v_dpi_60])])?);
}
Ok(U)
}
// callback @ 127
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_75=caps[0];
let v_start_68=caps[1];
let v_byte_77=Cell::new(U);
let v_index_78=Cell::new(U);
store(&v_byte_77,arg(args,0));
store(&v_index_78,arg(args,1));
Ok(B(c.eq(v_byte_77.get(),c.get(c.val(v_block_75),c.add(c.val(v_start_68),v_index_78.get()))?)))
}
// callback @ 127
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_start_68=caps[0];
let v_target_70=caps[1];
let v_block_75=c.slot(U);
c.assign(v_block_75,arg(args,0));
Ok(c.method(c.val(v_target_70),S("every"),&[c.func(v_callback_76,false,Some(this),&[v_block_75,v_start_68])])?)
}
// callback @ 118
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_64=caps[0];


{
let v_before_66=Cell::new(U);
let v_updated_67=Cell::new(U);
let v_start_68=c.slot(U);
let v_end_69=Cell::new(U);
let v_target_70=c.slot(U);
let v_matchesTarget_71=Cell::new(U);
let v_actual_72=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readDeviceStatus"),&[])?)?,S("chip"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_CHIP_3311")?))){{

return Err(c.new_(c.global("Error"),&[S("Unsupported AULA SC590 Pro DPI sensor.")])?);
}}
store(&v_before_66,c.wait(c.method(this,S("read"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("readDpi"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_BLOCK_BYTES")?])?)?);
store(&v_updated_67,c.method(v_before_66.get(),S("slice"),&[])?);
let v_v_73=c.call(c.val(v_edit_64),U,&[v_updated_67.get()])?;c.assign(v_start_68,c.get(v_v_73,D(0.0))?);store(&v_end_69,c.get(v_v_73,D(1.0))?);
c.assign(v_target_70,c.method(v_updated_67.get(),S("subarray"),&[c.val(v_start_68),v_end_69.get()])?);
store(&v_matchesTarget_71,c.func(v_callback_74,false,Some(this),&[v_start_68,v_target_70]));
if c.truth(c.call(v_matchesTarget_71.get(),U,&[v_before_66.get()])?){return Ok(U);}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("writeDpi"))?,v_updated_67.get()])?)?;
store(&v_actual_72,c.wait(c.method(this,S("read"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("readDpi"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_BLOCK_BYTES")?])?)?);
if c.truth(B(!c.truth(c.call(v_matchesTarget_71.get(),U,&[v_actual_72.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("AULA SC590 Pro DPI settings did not match on read-back.")])?);
}}
}
Ok(U)
}
// AulaSc590ProHidClient_updateDpi @ 117
fn v_AulaSc590ProHidClient_updateDpi_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_64=c.slot(U);
c.assign(v_edit_64,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_65,true,Some(this),&[v_edit_64])])?);
}
Ok(U)
}
// AulaSc590ProHidClient_readDeviceStatus @ 137
fn v_AulaSc590ProHidClient_readDeviceStatus_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"decodeSc590ProStatus")?,U,&[c.wait(c.method(this,S("read"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("readStatus"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_STATUS_BYTES")?])?)?])?);
}
Ok(U)
}
// AulaSc590ProHidClient_readPollingCode @ 140
fn v_AulaSc590ProHidClient_readPollingCode_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_code_81=Cell::new(U);
let v_v_82=c.wait(c.method(this,S("read"),&[c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_COMMAND")?,S("readPolling"))?,D(1.0)])?)?;store(&v_code_81,c.get(v_v_82,D(0.0))?);
if c.truth({let left=B(c.eq(v_code_81.get(),U));if !c.truth(left){B(!c.truth(c.method(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_POLLING_CODES")?,S("includes"),&[v_code_81.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unknown AULA SC590 Pro polling rate.")])?);
}}
return Ok(v_code_81.get());
}
Ok(U)
}
// AulaSc590ProHidClient_report @ 147
fn v_AulaSc590ProHidClient_report_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_84=Cell::new(U);
let v_length_85=Cell::new(U);
let v_data_86=Cell::new(U);
store(&v_opcode_84,arg(args,0));
store(&v_length_85,arg(args,1));
store(&v_data_86,arg(args,2));
{

let _={let obj=this;let key=S("sequence");c.set(obj,key,D((c.int(c.add(c.get(this,S("sequence"))?,D(1.0)))&c.int(D(255.0)))as f64))?};
return Ok(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"encodeSc590ProReport")?,U,&[v_opcode_84.get(),c.get(this,S("sequence"))?,v_length_85.get(),v_data_86.get()])?);
}
Ok(U)
}
// AulaSc590ProHidClient_read @ 151
fn v_AulaSc590ProHidClient_read_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_88=Cell::new(U);
let v_length_89=Cell::new(U);
store(&v_opcode_88,arg(args,0));
store(&v_length_89,arg(args,1));
{

{let v_retries_91=Cell::new(U);store(&v_retries_91,{if c.truth(c.get(this,S("wired"))?){D(0.0)}else{D(2.0)}});'v_loop_90: while true{c.step()?;'v_loop_90_next: {{
let v_payload_92=Cell::new(U);
let v_reply_93=Cell::new(U);
store(&v_payload_92,c.method(this,S("report"),&[v_opcode_88.get(),v_length_89.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_REPORT_ID")?,v_payload_92.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"delay")?,U,&[D(180.0)])?)?;
store(&v_reply_93,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_REPORT_ID")?])?)?);
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"decodeSc590ProReply")?,U,&[v_reply_93.get(),v_payload_92.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_94=Cell::new(U);store(&v_error_94,caught);{

if c.truth(B(c.eq(v_retries_91.get(),D(0.0)))){return Err(v_error_94.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_90;},Flow::Continue=>{break 'v_loop_90_next;}}}
}}let _={let old=v_retries_91.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_retries_91,new);old};}}
}
Ok(U)
}
// AulaSc590ProHidClient_write @ 166
fn v_AulaSc590ProHidClient_write_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_96=Cell::new(U);
let v_data_97=Cell::new(U);
store(&v_opcode_96,arg(args,0));
store(&v_data_97,arg(args,1));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_REPORT_ID")?,c.method(this,S("report"),&[v_opcode_96.get(),c.get(v_data_97.get(),S("length"))?,v_data_97.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"delay")?,U,&[D(240.0)])?)?;
}
Ok(U)
}
// callback @ 172
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AulaSc590ProHidClient_run @ 170
fn v_AulaSc590ProHidClient_run_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_99=Cell::new(U);
store(&v_operation_99,arg(args,0));
{
let v_result_100=Cell::new(U);
store(&v_result_100,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_99.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_100.get(),S("catch"),&[c.func(v_callback_101,false,Some(this),&[])])?)?};
return Ok(v_result_100.get());
}
Ok(U)
}
// AulaSc590ProHidClient_fields @ 0
fn v_AulaSc590ProHidClient_fields_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("sequence");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
