// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gearhub/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gearhub_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_gearhub_hid","GearHubHidClient",{let class=c.class("GearHubHidClient",U,c.func(v_GearHubHidClient_fields_289,false,None,&[]),c.func(v_GearHubHidClient_constructor_9,false,None,&[]),&[(false,false,"enqueue",c.func(v_GearHubHidClient_enqueue_5,false,None,&[])),
(true,false,"isSupported",c.func(v_GearHubHidClient_isSupported_11,false,None,&[])),
(false,true,"transport",c.func(v_GearHubHidClient_transport_20,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_GearHubHidClient_supportedPollingRates_22,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GearHubHidClient_getDpiOptions_29,false,None,&[])),
(false,false,"open",c.func(v_GearHubHidClient_open_37,true,None,&[])),
(false,false,"close",c.func(v_GearHubHidClient_close_38,true,None,&[])),
(false,false,"rawSend",c.func(v_GearHubHidClient_rawSend_39,true,None,&[])),
(false,false,"rawRead",c.func(v_GearHubHidClient_rawRead_42,true,None,&[])),
(false,false,"readDongleStatus",c.func(v_GearHubHidClient_readDongleStatus_44,true,None,&[])),
(false,false,"pollStatus",c.func(v_GearHubHidClient_pollStatus_46,true,None,&[])),
(false,false,"selectMouse",c.func(v_GearHubHidClient_selectMouse_48,true,None,&[])),
(false,false,"waitReady",c.func(v_GearHubHidClient_waitReady_49,true,None,&[])),
(false,false,"command",c.func(v_GearHubHidClient_command_54,true,None,&[])),
(false,false,"exchange",c.func(v_GearHubHidClient_exchange_59,true,None,&[])),
(false,false,"requestBluetooth",c.func(v_GearHubHidClient_requestBluetooth_63,false,None,&[])),
(false,false,"exchangeBluetooth",c.func(v_GearHubHidClient_exchangeBluetooth_81,false,None,&[])),
(false,false,"getBluetoothBattery",c.func(v_GearHubHidClient_getBluetoothBattery_91,true,None,&[])),
(false,false,"verifyReply",c.func(v_GearHubHidClient_verifyReply_99,false,None,&[])),
(false,false,"getDeviceId",c.func(v_GearHubHidClient_getDeviceId_105,true,None,&[])),
(false,false,"getFirmwareVersion",c.func(v_GearHubHidClient_getFirmwareVersion_107,true,None,&[])),
(false,false,"getOptionParam0",c.func(v_GearHubHidClient_getOptionParam0_109,true,None,&[])),
(false,false,"getReportRate",c.func(v_GearHubHidClient_getReportRate_110,true,None,&[])),
(false,false,"liftOffLevels",c.func(v_GearHubHidClient_liftOffLevels_113,false,None,&[])),
(false,false,"getDpi",c.func(v_GearHubHidClient_getDpi_115,true,None,&[])),
(false,false,"patchOptionParam0",c.func(v_GearHubHidClient_patchOptionParam0_122,true,None,&[])),
(false,false,"setReportRate",c.func(v_GearHubHidClient_setReportRate_131,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GearHubHidClient_setLiftOffDistance_134,true,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_GearHubHidClient_getDebounceMaxMs_137,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_GearHubHidClient_getDebounceOptions_138,false,None,&[])),
(false,false,"setDebounceTime",c.func(v_GearHubHidClient_setDebounceTime_142,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_GearHubHidClient_getSleepOptions_145,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GearHubHidClient_setSleepTimeout_147,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_GearHubHidClient_setAngleSnapping_150,true,None,&[])),
(false,false,"setRippleControl",c.func(v_GearHubHidClient_setRippleControl_152,true,None,&[])),
(false,false,"getKeyMatrix",c.func(v_GearHubHidClient_getKeyMatrix_156,true,None,&[])),
(false,false,"buttonMappingsFrom",c.func(v_GearHubHidClient_buttonMappingsFrom_162,false,None,&[])),
(false,false,"buttons",c.func(v_GearHubHidClient_buttons_170,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_GearHubHidClient_getButtonOptions_172,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_GearHubHidClient_setButtonMapping_176,true,None,&[])),
(false,false,"setDpiForStage",c.func(v_GearHubHidClient_setDpiForStage_184,true,None,&[])),
(false,false,"resolveWireDpiSlot",c.func(v_GearHubHidClient_resolveWireDpiSlot_199,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GearHubHidClient_setDpiStageValue_204,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_GearHubHidClient_setDpiStageColor_208,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GearHubHidClient_setActiveDpiStage_217,true,None,&[])),
(false,false,"writeDpiTable",c.func(v_GearHubHidClient_writeDpiTable_223,true,None,&[])),
(false,false,"sendWrite",c.func(v_GearHubHidClient_sendWrite_230,true,None,&[])),
(false,false,"writeThrough",c.func(v_GearHubHidClient_writeThrough_233,true,None,&[])),
(false,false,"readStatus",c.func(v_GearHubHidClient_readStatus_237,true,None,&[])),
(false,false,"setDpi",c.func(v_GearHubHidClient_setDpi_281,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GearHubHidClient_setPollingRate_287,true,None,&[]))]);class});
Ok(U)
}
// callback @ 2
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// callback @ 2
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// callback @ 22
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GearHubHidClient_enqueue @ 20
fn v_GearHubHidClient_enqueue_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_6=Cell::new(U);
store(&v_task_6,arg(args,0));
{
let v_run_7=Cell::new(U);
store(&v_run_7,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_6.get(),v_task_6.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_7.get(),S("catch"),&[c.func(v_callback_8,false,Some(this),&[])])?)?};
return Ok(v_run_7.get());
}
Ok(U)
}
// GearHubHidClient_constructor @ 25
fn v_GearHubHidClient_constructor_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_10.get())?};
let _={let obj=this;let key=S("transportEntry");c.set(obj,key,c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_PRODUCTS")?,S("get"),&[c.get(v_device_10.get(),S("productId"))?])?)?};
}
Ok(U)
}
// callback @ 35
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bluetooth_13=caps[0];
let v_hasControl_14=caps[1];
let v_collection_19=Cell::new(U);
store(&v_collection_19,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_19.get(),S("usagePage"))?,{if c.truth(c.val(v_bluetooth_13)){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_USAGE_PAGE")?}else{D(65535.0)}}));if c.truth(left){B(c.eq(c.get(v_collection_19.get(),S("usage"))?,{if c.truth(c.val(v_bluetooth_13)){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_USAGE")?}else{D(2.0)}}))}else{left}};if !c.truth(left){c.call(c.val(v_hasControl_14),U,&[{let left=c.get(v_collection_19.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 35
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bluetooth_13=caps[0];
let v_hasControl_14=caps[1];
let v_collections_17=Cell::new(U);
store(&v_collections_17,arg(args,0));
Ok(c.method(v_collections_17.get(),S("some"),&[c.func(v_callback_18,false,Some(this),&[v_bluetooth_13,v_hasControl_14])])?)
}
// GearHubHidClient_isSupported @ 29
fn v_GearHubHidClient_isSupported_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{
let v_bluetooth_13=c.slot(U);
let v_hasControl_14=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_12.get(),S("vendorId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_PRODUCTS")?,S("has"),&[c.get(v_device_12.get(),S("productId"))?])?))){return Ok(B(false));}
c.assign(v_bluetooth_13,B(c.eq('v_opt_15: {c.get({let optional=c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_PRODUCTS")?,S("get"),&[c.get(v_device_12.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_15 U;}optional},S("transport"))?},S("bluetooth"))));
c.assign(v_hasControl_14,c.func(v_callback_16,false,Some(this),&[v_bluetooth_13,v_hasControl_14]));
return Ok(c.call(c.val(v_hasControl_14),U,&[c.get(v_device_12.get(),S("collections"))?])?);
}
Ok(U)
}
// GearHubHidClient_transport @ 41
fn v_GearHubHidClient_transport_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_21: {c.get({let optional=c.get(this,S("transportEntry"))?;if optional.nil(){break 'v_opt_21 U;}optional},S("transport"))?};if left.nil(){S("direct")}else{left}});
}
Ok(U)
}
// callback @ 48
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ceiling_25=caps[0];
let v_hz_28=Cell::new(U);
store(&v_hz_28,arg(args,0));
Ok(B(c.cmp(v_hz_28.get(),c.val(v_ceiling_25))<=0.0))
}
// GearHubHidClient_supportedPollingRates @ 44
fn v_GearHubHidClient_supportedPollingRates_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_23=Cell::new(U);
let v_linkCeiling_24=Cell::new(U);
let v_ceiling_25=c.slot(U);
store(&v_profile_23,{let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_FALLBACK_PROFILE")?}else{left}});
store(&v_linkCeiling_24,{let left='v_opt_26: {c.get({let optional=c.get(this,S("transportEntry"))?;if optional.nil(){break 'v_opt_26 U;}optional},S("wiredPollingCeilingHz"))?};if left.nil(){D(f64::INFINITY)}else{left}});
c.assign(v_ceiling_25,c.method(c.global("Math"),S("min"),&[c.get(v_profile_23.get(),S("maxPollingHz"))?,v_linkCeiling_24.get()])?);
return Ok(c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_RATES")?,S("filter"),&[c.func(v_callback_27,false,Some(this),&[v_ceiling_25])])?);
}
Ok(U)
}
// callback @ 54
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_30=caps[0];
let v_dpiStep_32=caps[1];
let v___35=Cell::new(U);
let v_index_36=Cell::new(U);
store(&v___35,arg(args,0));
store(&v_index_36,arg(args,1));
Ok(c.add(c.val(v_minDpi_30),D(c.num(v_index_36.get())*c.num(c.val(v_dpiStep_32)))))
}
// GearHubHidClient_getDpiOptions @ 52
fn v_GearHubHidClient_getDpiOptions_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_minDpi_30=c.slot(U);
let v_maxDpi_31=Cell::new(U);
let v_dpiStep_32=c.slot(U);
let v_v_33={let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_FALLBACK_PROFILE")?}else{left}};c.assign(v_minDpi_30,c.get(v_v_33,S("minDpi"))?);store(&v_maxDpi_31,c.get(v_v_33,S("maxDpi"))?);c.assign(v_dpiStep_32,c.get(v_v_33,S("dpiStep"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_maxDpi_31.get())-c.num(c.val(v_minDpi_30))))/c.num(c.val(v_dpiStep_32)))])?,D(1.0)))]),c.func(v_callback_34,false,Some(this),&[v_minDpi_30,v_dpiStep_32])])?);
}
Ok(U)
}
// GearHubHidClient_open @ 56
fn v_GearHubHidClient_open_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GearHubHidClient_close @ 60
fn v_GearHubHidClient_close_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GearHubHidClient_rawSend @ 67
fn v_GearHubHidClient_rawSend_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_40=Cell::new(U);
store(&v_bytes_40,arg(args,0));
{
let v_buf_41=Cell::new(U);
store(&v_buf_41,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _=c.method(v_buf_41.get(),S("set"),&[{if c.truth(B(c.is_a(v_bytes_40.get(),c.global("Uint8Array")))){c.method(v_bytes_40.get(),S("subarray"),&[D(0.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?}else{c.method(v_bytes_40.get(),S("slice"),&[D(0.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?}}])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_ID")?,v_buf_41.get()])?)?;
}
Ok(U)
}
// GearHubHidClient_rawRead @ 74
fn v_GearHubHidClient_rawRead_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_43=Cell::new(U);
store(&v_view_43,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_ID")?])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_43.get(),S("buffer"))?,S("slice"),&[c.get(v_view_43.get(),S("byteOffset"))?,c.add(c.get(v_view_43.get(),S("byteOffset"))?,c.get(v_view_43.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 88
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("pollStatus"),&[])?)
}
// GearHubHidClient_readDongleStatus @ 87
fn v_GearHubHidClient_readDongleStatus_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_45,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubHidClient_pollStatus @ 91
fn v_GearHubHidClient_pollStatus_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_r_47=Cell::new(U);
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("GET_STATUS"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(10.0)])?)?;
store(&v_r_47,c.wait(c.method(this,S("rawRead"),&[])?)?);
return Ok(c.obj(&[(S("canRead"),B(c.eq(c.get(v_r_47.get(),D(0.0))?,D(1.0)))),
(S("keyboardBattery"),c.get(v_r_47.get(),D(1.0))?),
(S("mouseBattery"),c.get(v_r_47.get(),D(2.0))?),
(S("keyboardOnline"),B(c.eq(c.get(v_r_47.get(),D(3.0))?,D(0.0)))),
(S("mouseOnline"),B(c.eq(c.get(v_r_47.get(),D(4.0))?,D(0.0)))),
(S("canSend"),B(c.eq(c.get(v_r_47.get(),D(5.0))?,D(1.0))))]));
}
Ok(U)
}
// GearHubHidClient_selectMouse @ 104
fn v_GearHubHidClient_selectMouse_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("targetSelected"))?){return Ok(U);}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("SELECT_TARGET"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"TARGET_MOUSE")?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(50.0)])?)?;
let _={let obj=this;let key=S("targetSelected");c.set(obj,key,B(true))?};
}
Ok(U)
}
// GearHubHidClient_waitReady @ 111
fn v_GearHubHidClient_waitReady_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_50=Cell::new(U);
store(&v_direction_50,arg(args,0));
{

{let v_attempt_52=Cell::new(U);store(&v_attempt_52,D(0.0));'v_loop_51: while c.truth(B(c.cmp(v_attempt_52.get(),D(8.0))<0.0)){c.step()?;'v_loop_51_next: {{
let v_status_53=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(100.0)])?)?;
store(&v_status_53,c.wait(c.method(this,S("pollStatus"),&[])?)?);
if c.truth({if c.truth(B(c.eq(v_direction_50.get(),S("send")))){c.get(v_status_53.get(),S("canSend"))?}else{c.get(v_status_53.get(),S("canRead"))?}}){return Ok(B(true));}
}}let _={let old=v_attempt_52.get();let new=c.add(old,D(1.0));store(&v_attempt_52,new);old};}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 131
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_55=caps[0];
let v_opts_56=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_bytes_55),{let left=c.get(c.val(v_opts_56),S("echoes"))?;if left.nil(){B(true)}else{left}}])?)
}
// GearHubHidClient_command @ 130
fn v_GearHubHidClient_command_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_55=c.slot(U);
let v_opts_56=c.slot(U);
c.assign(v_bytes_55,arg(args,0));
let v_v_57=arg(args,1);c.assign(v_opts_56,if v_v_57.undef(){c.obj(&[])}else{v_v_57});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_58,false,Some(this),&[v_bytes_55,v_opts_56])])?);
}
Ok(U)
}
// GearHubHidClient_exchange @ 133
fn v_GearHubHidClient_exchange_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_60=Cell::new(U);
let v_echoes_61=Cell::new(U);
store(&v_bytes_60,arg(args,0));
store(&v_echoes_61,arg(args,1));
{
let v_encoded_62=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_encoded_62,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"encodeCommand")?,U,&[v_bytes_60.get()])?);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

return Ok(c.method(this,S("exchangeBluetooth"),&[v_encoded_62.get(),c.get(v_bytes_60.get(),D(0.0))?,v_echoes_61.get()])?);
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_62.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,c.get(v_bytes_60.get(),D(0.0))?,v_echoes_61.get()])?);
}}
let _=c.wait(c.method(this,S("selectMouse"),&[])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReady"),&[S("send")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to send.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_62.get()])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReady"),&[S("read")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to read.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("NOTICE_READ"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,c.get(v_bytes_60.get(),D(0.0))?,v_echoes_61.get()])?);
}
Ok(U)
}
// callback @ 161
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_71=caps[0];
let v_onReport_70=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_71)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_70)])?;
}
Ok(U)
}
// callback @ 165
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_65=caps[0];
let v_cleanup_69=caps[1];
let v_resolve_67=caps[2];
let v_reject_68=caps[3];
let v_event_74=Cell::new(U);
store(&v_event_74,arg(args,0));
{
let v_packet_75=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_74.get(),S("reportId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?))){return Ok(U);}
store(&v_packet_75,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_74.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_74.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_74.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(B(!c.eq(c.get(v_packet_75.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?))){return Ok(U);}
{let result=match (||->Result<Flow,V>{{
let v_result_76=Cell::new(U);
store(&v_result_76,c.call(c.val(v_decode_65),U,&[v_packet_75.get()])?);
if c.truth(B(c.eq(v_result_76.get(),Null))){return Ok(Flow::Return(U));}
let _=c.call(c.val(v_cleanup_69),U,&[])?;
let _=c.call(c.val(v_resolve_67),U,&[v_result_76.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_77=Cell::new(U);store(&v_error_77,caught);{

let _=c.call(c.val(v_cleanup_69),U,&[])?;
let _=c.call(c.val(v_reject_68),U,&[v_error_77.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 183
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_69=caps[0];
let v_reject_68=caps[1];


{

let _=c.call(c.val(v_cleanup_69),U,&[])?;
let _=c.call(c.val(v_reject_68),U,&[c.new_(c.global("Error"),&[S("GearHub Bluetooth did not answer. Move the mouse and retry.")])?])?;
}
Ok(U)
}
// callback @ 188
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_69=caps[0];
let v_reject_68=caps[1];
let v_error_80=Cell::new(U);
store(&v_error_80,arg(args,0));
{

let _=c.call(c.val(v_cleanup_69),U,&[])?;
let _=c.call(c.val(v_reject_68),U,&[v_error_80.get()])?;
}
Ok(U)
}
// callback @ 160
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_65=caps[0];
let v_request_64=caps[1];
let v_resolve_67=c.slot(U);
let v_reject_68=c.slot(U);
c.assign(v_resolve_67,arg(args,0));
c.assign(v_reject_68,arg(args,1));
{
let v_cleanup_69=c.slot(U);
let v_onReport_70=c.slot(U);
let v_timer_71=c.slot(U);
c.assign(v_cleanup_69,c.func(v_callback_72,false,Some(this),&[v_timer_71,v_onReport_70]));
c.assign(v_onReport_70,c.func(v_callback_73,false,Some(this),&[v_decode_65,v_cleanup_69,v_resolve_67,v_reject_68]));
c.assign(v_timer_71,c.call(c.global("setTimeout"),U,&[c.func(v_callback_78,false,Some(this),&[v_cleanup_69,v_reject_68]),D(2000.0)])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_70)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?,c.val(v_request_64)])?,S("catch"),&[c.func(v_callback_79,false,Some(this),&[v_cleanup_69,v_reject_68])])?;
}
Ok(U)
}
// GearHubHidClient_requestBluetooth @ 159
fn v_GearHubHidClient_requestBluetooth_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_64=c.slot(U);
let v_decode_65=c.slot(U);
c.assign(v_request_64,arg(args,0));
c.assign(v_decode_65,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_66,false,Some(this),&[v_decode_65,v_request_64])])?);
}
Ok(U)
}
// callback @ 201
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_82=caps[0];
let v_value_89=Cell::new(U);
let v_i_90=Cell::new(U);
store(&v_value_89,arg(args,0));
store(&v_i_90,arg(args,1));
Ok(B(c.eq(v_value_89.get(),{let left=c.get(c.val(v_encoded_82),v_i_90.get())?;if left.nil(){D(0.0)}else{left}})))
}
// callback @ 195
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_echoes_84=caps[0];
let v_command_83=caps[1];
let v_encoded_82=caps[2];
let v_packet_86=Cell::new(U);
store(&v_packet_86,arg(args,0));
{
let v_reply_87=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_86.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_ENVELOPE")?))){return Ok(Null);}
store(&v_reply_87,c.method(v_packet_86.get(),S("slice"),&[D(1.0)])?);
if c.truth({let left=c.val(v_echoes_84);if c.truth(left){B(!c.eq(c.get(v_reply_87.get(),D(0.0))?,c.val(v_command_83)))}else{left}}){return Ok(Null);}
if c.truth(c.method(v_reply_87.get(),S("every"),&[c.func(v_callback_88,false,Some(this),&[v_encoded_82])])?){{

return Err(c.new_(c.global("Error"),&[S("Bluetooth command was echoed without device data.")])?);
}}
return Ok(c.method(this,S("verifyReply"),&[v_reply_87.get(),c.val(v_command_83),c.val(v_echoes_84)])?);
}
Ok(U)
}
// GearHubHidClient_exchangeBluetooth @ 194
fn v_GearHubHidClient_exchangeBluetooth_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_82=c.slot(U);
let v_command_83=c.slot(U);
let v_echoes_84=c.slot(U);
c.assign(v_encoded_82,arg(args,0));
c.assign(v_command_83,arg(args,1));
c.assign(v_echoes_84,arg(args,2));
{

return Ok(c.method(this,S("requestBluetooth"),&[c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"gearHubBluetoothPacket")?,U,&[c.val(v_encoded_82)])?,c.func(v_callback_85,false,Some(this),&[v_echoes_84,v_command_83,v_encoded_82])])?);
}
Ok(U)
}
// callback @ 223
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_93=caps[0];
let v_value_97=Cell::new(U);
let v_i_98=Cell::new(U);
store(&v_value_97,arg(args,0));
store(&v_i_98,arg(args,1));
Ok(B(c.eq(v_value_97.get(),c.get(c.val(v_request_93),v_i_98.get())?)))
}
// callback @ 218
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_93=caps[0];
let v_packet_95=Cell::new(U);
store(&v_packet_95,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_packet_95.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_BATTERY")?));if c.truth(left){B(!c.eq(c.get(v_packet_95.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_SLEEPING")?))}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_packet_95.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_SLEEPING")?))){return Err(c.new_(c.global("Error"),&[S("GearHub Bluetooth is sleeping.")])?);}
if c.truth(c.method(v_packet_95.get(),S("every"),&[c.func(v_callback_96,false,Some(this),&[v_request_93])])?){{

return Err(c.new_(c.global("Error"),&[S("Bluetooth battery request was echoed without data.")])?);
}}
if c.truth(B(c.cmp(c.get(v_packet_95.get(),D(1.0))?,D(100.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("GearHub Bluetooth returned an invalid battery percentage.")])?);}
return Ok(c.get(v_packet_95.get(),D(1.0))?);
}
Ok(U)
}
// callback @ 212
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_request_93=c.slot(U);
if c.truth(B(!c.eq(c.get(this,S("transport"))?,S("bluetooth")))){return Err(c.new_(c.global("Error"),&[S("Bluetooth battery requires a Bluetooth connection.")])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_request_93,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?])?);
let _={let obj=c.val(v_request_93);let key=D(0.0);c.set(obj,key,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_BATTERY")?)?};
return Ok(c.method(this,S("requestBluetooth"),&[c.val(v_request_93),c.func(v_callback_94,false,Some(this),&[v_request_93])])?);
}
Ok(U)
}
// GearHubHidClient_getBluetoothBattery @ 211
fn v_GearHubHidClient_getBluetoothBattery_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_92,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 236
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_104=Cell::new(U);
store(&v_byte_104,arg(args,0));
Ok(B(c.eq(v_byte_104.get(),D(0.0))))
}
// GearHubHidClient_verifyReply @ 232
fn v_GearHubHidClient_verifyReply_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_100=Cell::new(U);
let v_cmd_101=Cell::new(U);
let v_echoes_102=Cell::new(U);
store(&v_resp_100,arg(args,0));
store(&v_cmd_101,arg(args,1));
store(&v_echoes_102,arg(args,2));
{

if c.truth(B(c.cmp(c.get(v_resp_100.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub command 0x"),c.method(v_cmd_101.get(),S("toString"),&[D(16.0)])?,S(" returned "),c.get(v_resp_100.get(),S("length"))?,S(" bytes, expected "),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?,S(".")])])?);
}}
if c.truth(c.method(v_resp_100.get(),S("every"),&[c.func(v_callback_103,false,Some(this),&[])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub command 0x"),c.method(v_cmd_101.get(),S("toString"),&[D(16.0)])?,S(" was not answered (all-zero response).")])])?);
}}
if c.truth({let left=v_echoes_102.get();if c.truth(left){B(!c.eq(c.get(v_resp_100.get(),D(0.0))?,v_cmd_101.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub command 0x"),c.method(v_cmd_101.get(),S("toString"),&[D(16.0)])?,S(" answered with id 0x"),c.method(c.get(v_resp_100.get(),D(0.0))?,S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_resp_100.get());
}
Ok(U)
}
// GearHubHidClient_getDeviceId @ 248
fn v_GearHubHidClient_getDeviceId_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_106=Cell::new(U);
store(&v_resp_106,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("GET_USB_VERSION"))?])])?)?);
return Ok(D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_resp_106.get(),D(1.0))?)|c.int(D((c.int(c.get(v_resp_106.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_resp_106.get(),D(3.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_resp_106.get(),D(4.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// GearHubHidClient_getFirmwareVersion @ 253
fn v_GearHubHidClient_getFirmwareVersion_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_108=Cell::new(U);
store(&v_resp_108,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("GET_FIRMWARE"))?])])?)?);
return Ok(D((c.int(D((c.int(c.get(v_resp_108.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_resp_108.get(),D(1.0))?))as f64));
}
Ok(U)
}
// GearHubHidClient_getOptionParam0 @ 262
fn v_GearHubHidClient_getOptionParam0_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("GET_OPTIONPARAM0"))?])])?);
}
Ok(U)
}
// GearHubHidClient_getReportRate @ 265
fn v_GearHubHidClient_getReportRate_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_opt0_111=Cell::new(U);
let v_hz_112=Cell::new(U);
store(&v_opt0_111,c.wait(c.method(this,S("getOptionParam0"),&[])?)?);
store(&v_hz_112,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_DECODE")?,c.get(v_opt0_111.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_REPORT_RATE")?)?)?);
if c.truth(B(c.eq(v_hz_112.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub OPTIONPARAM0 held an unknown report-rate code "),c.get(v_opt0_111.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_REPORT_RATE")?)?,S(".")])])?);
}}
return Ok(v_hz_112.get());
}
Ok(U)
}
// GearHubHidClient_liftOffLevels @ 274
fn v_GearHubHidClient_liftOffLevels_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_114=Cell::new(U);
store(&v_profile_114,{let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_FALLBACK_PROFILE")?}else{left}});
return Ok({let left=c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_LIFT_OFF_LEVELS")?,c.get(v_profile_114.get(),S("sensor"))?)?;if left.nil(){c.list(&[])}else{left}});
}
Ok(U)
}
// GearHubHidClient_getDpi @ 279
fn v_GearHubHidClient_getDpi_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_116=Cell::new(U);
let v_activeIndex_117=Cell::new(U);
let v_count_118=Cell::new(U);
let v_stages_119=Cell::new(U);
store(&v_resp_116,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("GET_DPI"))?,c.get(this,S("currentProfile"))?])])?)?);
store(&v_activeIndex_117,{if c.truth(B(c.cmp(c.get(v_resp_116.get(),D(2.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?)>=0.0)){D(0.0)}else{c.get(v_resp_116.get(),D(2.0))?}});
store(&v_count_118,c.method(c.global("Math"),S("min"),&[c.get(v_resp_116.get(),D(3.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?])?);
if c.truth(B(c.eq(v_count_118.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("GearHub GET_DPI reported no DPI stages.")])?);}
store(&v_stages_119,c.list(&[]));
{let v_i_121=Cell::new(U);store(&v_i_121,D(0.0));'v_loop_120: while c.truth(B(c.cmp(v_i_121.get(),v_count_118.get())<0.0)){c.step()?;'v_loop_120_next: {{

let _=c.method(v_stages_119.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(c.get(v_resp_116.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(c.num(v_i_121.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_116.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_i_121.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(c.get(v_resp_116.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(c.num(v_i_121.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_resp_116.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_i_121.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("rgb"),D((c.int(D((c.int(D((c.int(c.get(v_resp_116.get(),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(c.num(v_i_121.get())*c.num(D(3.0)))))?)<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(c.get(v_resp_116.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(1.0)),D(c.num(v_i_121.get())*c.num(D(3.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(c.get(v_resp_116.get(),c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(2.0)),D(c.num(v_i_121.get())*c.num(D(3.0)))))?))as f64))])])?;
}}let _={let old=v_i_121.get();let new=c.add(old,D(1.0));store(&v_i_121,new);old};}}
return Ok(c.obj(&[(S("stages"),v_stages_119.get()),
(S("activeIndex"),v_activeIndex_117.get())]));
}
Ok(U)
}
// GearHubHidClient_patchOptionParam0 @ 306
fn v_GearHubHidClient_patchOptionParam0_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_overrides_123=Cell::new(U);
store(&v_overrides_123,arg(args,0));
{
let v_current_124=Cell::new(U);
let v_block_125=Cell::new(U);
store(&v_current_124,c.wait(c.method(this,S("getOptionParam0"),&[])?)?);
store(&v_block_125,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _=c.method(v_block_125.get(),S("set"),&[c.method(v_current_124.get(),S("subarray"),&[D(8.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?,D(8.0)])?;
let _={let obj=v_block_125.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("SET_OPTIONPARAM0"))?)?};
let _={let obj=v_block_125.get();let key=D(17.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_block_125.get();let key=D(18.0);c.set(obj,key,D(8.0))?};
{'v_loop_126: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_overrides_123.get()])?)?{c.step()?;let v_offset_127=Cell::new(U);
let v_value_128=Cell::new(U);let v_v_129=elem;store(&v_offset_127,c.get(v_v_129,D(0.0))?);store(&v_value_128,c.get(v_v_129,D(1.0))?);'v_loop_126_next: {{
let v_i_130=Cell::new(U);
store(&v_i_130,c.call(c.global("Number"),U,&[v_offset_127.get()])?);
let _={let obj=v_block_125.get();let key=v_i_130.get();c.set(obj,key,D((c.int({if c.truth(B(c.eq(S(c.typeof_(v_value_128.get())),S("function")))){c.call(v_value_128.get(),U,&[c.get(v_current_124.get(),v_i_130.get())?])?}else{v_value_128.get()}})&c.int(D(255.0)))as f64))?};
}}}}
let _=c.wait(c.method(this,S("sendWrite"),&[v_block_125.get()])?)?;
}
Ok(U)
}
// GearHubHidClient_setReportRate @ 319
fn v_GearHubHidClient_setReportRate_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_132=Cell::new(U);
store(&v_hz_132,arg(args,0));
{
let v_code_133=Cell::new(U);
store(&v_code_133,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_ENCODE")?,v_hz_132.get())?);
if c.truth({let left=B(c.eq(v_code_133.get(),U));if !c.truth(left){B(!c.truth(c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[v_hz_132.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported rate "),v_hz_132.get(),S(" Hz. Supported: "),c.method(c.get(this,S("supportedPollingRates"))?,S("join"),&[S(", ")])?,S("")])])?);
}}
let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_REPORT_RATE")?,v_code_133.get())])])?)?;
return Ok(v_hz_132.get());
}
Ok(U)
}
// GearHubHidClient_setLiftOffDistance @ 328
fn v_GearHubHidClient_setLiftOffDistance_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_135=Cell::new(U);
store(&v_level_135,arg(args,0));
{
let v_index_136=Cell::new(U);
store(&v_index_136,c.method(c.method(this,S("liftOffLevels"),&[])?,S("indexOf"),&[v_level_135.get()])?);
if c.truth(B(c.cmp(v_index_136.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Lift-off level \""),v_level_135.get(),S("\" is not available on this model.")])])?);
}}
let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SILENT_HEIGHT")?,v_index_136.get())])])?)?;
return Ok(v_level_135.get());
}
Ok(U)
}
// GearHubHidClient_getDebounceMaxMs @ 337
fn v_GearHubHidClient_getDebounceMaxMs_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 343
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___140=Cell::new(U);
let v_ms_141=Cell::new(U);
store(&v___140,arg(args,0));
store(&v_ms_141,arg(args,1));
Ok(v_ms_141.get())
}
// GearHubHidClient_getDebounceOptions @ 342
fn v_GearHubHidClient_getDebounceOptions_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_139,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubHidClient_setDebounceTime @ 345
fn v_GearHubHidClient_setDebounceTime_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_143=Cell::new(U);
store(&v_ms_143,arg(args,0));
{
let v_clamped_144=Cell::new(U);
store(&v_clamped_144,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_DEBOUNCE_MAX_MS")?,c.method(c.global("Math"),S("round"),&[v_ms_143.get()])?])?])?);
let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_DEBOUNCE")?,v_clamped_144.get())])])?)?;
return Ok(v_clamped_144.get());
}
Ok(U)
}
// GearHubHidClient_getSleepOptions @ 351
fn v_GearHubHidClient_getSleepOptions_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_146=Vec::new();v_v_146.extend(c.items(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_SLEEP_OPTIONS")?)?);v_v_146}));
}
Ok(U)
}
// GearHubHidClient_setSleepTimeout @ 358
fn v_GearHubHidClient_setSleepTimeout_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_148=Cell::new(U);
store(&v_seconds_148,arg(args,0));
{
let v_s_149=Cell::new(U);
store(&v_s_149,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(65535.0),c.method(c.global("Math"),S("round"),&[v_seconds_148.get()])?])?])?);
let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_24G")?,D((c.int(v_s_149.get())&c.int(D(255.0)))as f64)),
(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_24G")?,D(1.0)),D((c.int(D((c.int(v_s_149.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)),
(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_BT")?,D((c.int(v_s_149.get())&c.int(D(255.0)))as f64)),
(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_BT")?,D(1.0)),D((c.int(D((c.int(v_s_149.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))])])?)?;
return Ok(v_s_149.get());
}
Ok(U)
}
// GearHubHidClient_setAngleSnapping @ 369
fn v_GearHubHidClient_setAngleSnapping_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_151=Cell::new(U);
store(&v_enabled_151,arg(args,0));
{

let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_STRAIGHT_CORRECTION")?,{if c.truth(v_enabled_151.get()){D(1.0)}else{D(0.0)}})])])?)?;
return Ok(v_enabled_151.get());
}
Ok(U)
}
// callback @ 376
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_153=caps[0];
let v_current_155=Cell::new(U);
store(&v_current_155,arg(args,0));
Ok({if c.truth(c.val(v_enabled_153)){D((c.int(v_current_155.get())|c.int(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_FLAG_RIPPLE")?))as f64)}else{D((c.int(v_current_155.get())&c.int(D((!c.int(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_FLAG_RIPPLE")?))as f64)))as f64)}})
}
// GearHubHidClient_setRippleControl @ 374
fn v_GearHubHidClient_setRippleControl_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_153=c.slot(U);
c.assign(v_enabled_153,arg(args,0));
{

let _=c.wait(c.method(this,S("patchOptionParam0"),&[c.obj(&[(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_FLAGS")?,c.func(v_callback_154,false,Some(this),&[v_enabled_153]))])])?)?;
return Ok(c.val(v_enabled_153));
}
Ok(U)
}
// callback @ 387
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_157=caps[0];


{
let v_reply_161=Cell::new(U);
store(&v_reply_161,c.wait(c.method(this,S("command"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("GET_KEYMATRIX"))?,c.val(v_profile_157)]),c.obj(&[(S("echoes"),B(false))])])?)?);
if c.truth(B(c.cmp(c.get(v_reply_161.get(),D(0.0))?,D(128.0))>=0.0)){return Err(c.new_(c.global("Error"),&[S("GearHub returned a stale command instead of button mappings.")])?);}
return Ok(v_reply_161.get());
}
Ok(U)
}
// GearHubHidClient_getKeyMatrix @ 386
fn v_GearHubHidClient_getKeyMatrix_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_157=c.slot(U);
let v_v_158=arg(args,0);c.assign(v_profile_157,if v_v_158.undef(){D(0.0)}else{v_v_158});
{
let v_read_159=Cell::new(U);
store(&v_read_159,c.func(v_callback_160,true,Some(this),&[v_profile_157]));
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_159.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(v_read_159.get(),U,&[])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GearHubHidClient_buttonMappingsFrom @ 402
fn v_GearHubHidClient_buttonMappingsFrom_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_163=Cell::new(U);
store(&v_reply_163,arg(args,0));
{
let v_out_164=Cell::new(U);
store(&v_out_164,c.obj(&[]));
{'v_loop_165: for elem in c.items(c.method(this,S("buttons"),&[])?)?{c.step()?;let v_name_166=Cell::new(U);
let v_slot_167=Cell::new(U);let v_v_168=elem;store(&v_name_166,c.get(v_v_168,S("name"))?);store(&v_slot_167,c.get(v_v_168,S("slot"))?);'v_loop_165_next: {{
let v_o_169=Cell::new(U);
store(&v_o_169,D(c.num(v_slot_167.get())*c.num(D(4.0))));
let _={let obj=v_out_164.get();let key=v_name_166.get();c.set(obj,key,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"decodeButtonAction")?,U,&[c.list(&[c.get(v_reply_163.get(),v_o_169.get())?,c.get(v_reply_163.get(),c.add(v_o_169.get(),D(1.0)))?,c.get(v_reply_163.get(),c.add(v_o_169.get(),D(2.0)))?,c.get(v_reply_163.get(),c.add(v_o_169.get(),D(3.0)))?])])?)?};
}}}}
return Ok(v_out_164.get());
}
Ok(U)
}
// GearHubHidClient_buttons @ 410
fn v_GearHubHidClient_buttons_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_171: {c.get({let optional=c.get(this,S("resolvedProfile"))?;if optional.nil(){break 'v_opt_171 U;}optional},S("buttons"))?};if left.nil(){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTONS")?}else{left}});
}
Ok(U)
}
// callback @ 415
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_174=Cell::new(U);
let v_v_175=arg(args,0);store(&v_label_174,c.get(v_v_175,D(0.0))?);
Ok(v_label_174.get())
}
// GearHubHidClient_getButtonOptions @ 414
fn v_GearHubHidClient_getButtonOptions_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_173,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 419
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_177=caps[0];
let v_b_183=Cell::new(U);
store(&v_b_183,arg(args,0));
Ok(B(c.eq(c.get(v_b_183.get(),S("name"))?,c.val(v_button_177))))
}
// GearHubHidClient_setButtonMapping @ 418
fn v_GearHubHidClient_setButtonMapping_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_177=c.slot(U);
let v_action_178=Cell::new(U);
c.assign(v_button_177,arg(args,0));
store(&v_action_178,arg(args,1));
{
let v_target_179=Cell::new(U);
let v_value_180=Cell::new(U);
let v_cmd_181=Cell::new(U);
store(&v_target_179,c.method(c.method(this,S("buttons"),&[])?,S("find"),&[c.func(v_callback_182,false,Some(this),&[v_button_177])])?);
if c.truth(B(!c.truth(v_target_179.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button \""),c.val(v_button_177),S("\".")])])?);}
store(&v_value_180,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"encodeButtonAction")?,U,&[v_action_178.get()])?);
if c.truth(B(!c.truth(v_value_180.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported button action \""),v_action_178.get(),S("\".")])])?);}
store(&v_cmd_181,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _={let obj=v_cmd_181.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("SET_KEYMATRIX"))?)?};
let _={let obj=v_cmd_181.get();let key=D(1.0);c.set(obj,key,c.get(this,S("currentProfile"))?)?};
let _={let obj=v_cmd_181.get();let key=D(2.0);c.set(obj,key,c.get(v_target_179.get(),S("slot"))?)?};
let _={let obj=v_cmd_181.get();let key=D(8.0);c.set(obj,key,c.get(v_value_180.get(),D(0.0))?)?};
let _={let obj=v_cmd_181.get();let key=D(9.0);c.set(obj,key,c.get(v_value_180.get(),D(1.0))?)?};
let _={let obj=v_cmd_181.get();let key=D(10.0);c.set(obj,key,c.get(v_value_180.get(),D(2.0))?)?};
let _={let obj=v_cmd_181.get();let key=D(11.0);c.set(obj,key,c.get(v_value_180.get(),D(3.0))?)?};
let _=c.wait(c.method(this,S("sendWrite"),&[v_cmd_181.get()])?)?;
}
Ok(U)
}
// callback @ 443
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_191=caps[0];
let v_maxDpi_192=caps[1];
let v_dpiStep_193=caps[2];
let v_value_196=Cell::new(U);
store(&v_value_196,arg(args,0));
Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_196.get()])?;if c.truth(left){B(c.cmp(v_value_196.get(),c.val(v_minDpi_191))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_196.get(),c.val(v_maxDpi_192))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_value_196.get())-c.num(c.val(v_minDpi_191))))%c.num(c.val(v_dpiStep_193))),D(0.0)))}else{left}})
}
// GearHubHidClient_setDpiForStage @ 440
fn v_GearHubHidClient_setDpiForStage_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_185=Cell::new(U);
let v_y_186=Cell::new(U);
let v_index_187=Cell::new(U);
store(&v_x_185,arg(args,0));
store(&v_y_186,arg(args,1));
store(&v_index_187,arg(args,2));
{
let v_stages_188=Cell::new(U);
let v_activeIndex_189=Cell::new(U);
let v_target_190=Cell::new(U);
if c.truth(c.get(this,S("resolvedProfile"))?){{
let v_minDpi_191=c.slot(U);
let v_maxDpi_192=c.slot(U);
let v_dpiStep_193=c.slot(U);
let v_v_194=c.get(this,S("resolvedProfile"))?;c.assign(v_minDpi_191,c.get(v_v_194,S("minDpi"))?);c.assign(v_maxDpi_192,c.get(v_v_194,S("maxDpi"))?);c.assign(v_dpiStep_193,c.get(v_v_194,S("dpiStep"))?);
if c.truth(B(!c.truth(c.method(c.list(&[v_x_185.get(),v_y_186.get()]),S("every"),&[c.func(v_callback_195,false,Some(this),&[v_minDpi_191,v_maxDpi_192,v_dpiStep_193])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("GearHub DPI must be "),c.val(v_minDpi_191),S(".."),c.val(v_maxDpi_192),S(" in "),c.val(v_dpiStep_193),S(" DPI steps.")])])?);
}}
}}
let v_v_197=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_188,c.get(v_v_197,S("stages"))?);store(&v_activeIndex_189,c.get(v_v_197,S("activeIndex"))?);
store(&v_target_190,{if c.truth({let left=B(c.cmp(v_index_187.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_index_187.get(),c.get(v_stages_188.get(),S("length"))?)<0.0)}else{left}}){v_index_187.get()}else{v_activeIndex_189.get()}});
let _={let obj=v_stages_188.get();let key=v_target_190.get();c.set(obj,key,{let v_obj_198=c.obj(&[]);c.copy(v_obj_198,c.get(v_stages_188.get(),v_target_190.get())?)?;
c.set(v_obj_198,S("x"),v_x_185.get())?;
c.set(v_obj_198,S("y"),v_y_186.get())?;v_obj_198})?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_188.get(),v_activeIndex_189.get()])?)?;
return Ok(v_x_185.get());
}
Ok(U)
}
// GearHubHidClient_resolveWireDpiSlot @ 453
fn v_GearHubHidClient_resolveWireDpiSlot_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_200=Cell::new(U);
let v_wireCount_201=Cell::new(U);
let v_fallback_202=Cell::new(U);
store(&v_index_200,arg(args,0));
store(&v_wireCount_201,arg(args,1));
store(&v_fallback_202,arg(args,2));
{
let v_mapped_203=Cell::new(U);
store(&v_mapped_203,{if c.truth(c.get(this,S("visibleDpiSlots"))?){c.get(c.get(this,S("visibleDpiSlots"))?,v_index_200.get())?}else{v_index_200.get()}});
return Ok({if c.truth({let left={let left=B(!c.eq(v_mapped_203.get(),U));if c.truth(left){B(c.cmp(v_mapped_203.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_mapped_203.get(),v_wireCount_201.get())<0.0)}else{left}}){v_mapped_203.get()}else{v_fallback_202.get()}});
}
Ok(U)
}
// GearHubHidClient_setDpiStageValue @ 463
fn v_GearHubHidClient_setDpiStageValue_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_205=Cell::new(U);
let v_dpi_206=Cell::new(U);
store(&v_stage_205,arg(args,0));
store(&v_dpi_206,arg(args,1));
{
let v_target_207=Cell::new(U);
store(&v_target_207,{if c.truth(c.get(this,S("visibleDpiSlots"))?){{let left=c.get(c.get(this,S("visibleDpiSlots"))?,v_stage_205.get())?;if left.nil(){v_stage_205.get()}else{left}}}else{v_stage_205.get()}});
return Ok(c.method(this,S("setDpiForStage"),&[v_dpi_206.get(),v_dpi_206.get(),v_target_207.get()])?);
}
Ok(U)
}
// GearHubHidClient_setDpiStageColor @ 472
fn v_GearHubHidClient_setDpiStageColor_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_209=Cell::new(U);
let v_color_210=Cell::new(U);
store(&v_index_209,arg(args,0));
store(&v_color_210,arg(args,1));
{
let v_rgb_211=Cell::new(U);
let v_stages_212=Cell::new(U);
let v_activeIndex_213=Cell::new(U);
let v_target_214=Cell::new(U);
store(&v_rgb_211,c.method(c.global("Number"),S("parseInt"),&[c.method(v_color_210.get(),S("replace"),&[c.pattern("^#",""),S("")])?,D(16.0)])?);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_rgb_211.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid DPI stage colour \""),v_color_210.get(),S("\".")])])?);}
let v_v_215=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_212,c.get(v_v_215,S("stages"))?);store(&v_activeIndex_213,c.get(v_v_215,S("activeIndex"))?);
store(&v_target_214,c.method(this,S("resolveWireDpiSlot"),&[v_index_209.get(),c.get(v_stages_212.get(),S("length"))?,v_activeIndex_213.get()])?);
let _={let obj=v_stages_212.get();let key=v_target_214.get();c.set(obj,key,{let v_obj_216=c.obj(&[]);c.copy(v_obj_216,c.get(v_stages_212.get(),v_target_214.get())?)?;
c.set(v_obj_216,S("rgb"),D((c.int(v_rgb_211.get())&c.int(D(16777215.0)))as f64))?;v_obj_216})?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_212.get(),v_activeIndex_213.get()])?)?;
return Ok(c.concat(&[S("#"),c.method(c.method(D((c.int(v_rgb_211.get())&c.int(D(16777215.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]));
}
Ok(U)
}
// GearHubHidClient_setActiveDpiStage @ 486
fn v_GearHubHidClient_setActiveDpiStage_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_218=Cell::new(U);
store(&v_index_218,arg(args,0));
{
let v_stages_219=Cell::new(U);
let v_clampedUi_220=Cell::new(U);
let v_target_221=Cell::new(U);
let v_v_222=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_stages_219,c.get(v_v_222,S("stages"))?);
if c.truth(B(c.eq(c.get(v_stages_219.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("GearHub reported no DPI stages.")])?);}
store(&v_clampedUi_220,{if c.truth(c.get(this,S("visibleDpiSlots"))?){c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_index_218.get(),D(c.num(c.get(c.get(this,S("visibleDpiSlots"))?,S("length"))?)-c.num(D(1.0)))])?])?}else{c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_index_218.get(),D(c.num(c.get(v_stages_219.get(),S("length"))?)-c.num(D(1.0)))])?])?}});
store(&v_target_221,c.method(this,S("resolveWireDpiSlot"),&[v_clampedUi_220.get(),c.get(v_stages_219.get(),S("length"))?,D(c.num(c.get(v_stages_219.get(),S("length"))?)-c.num(D(1.0)))])?);
let _=c.wait(c.method(this,S("writeDpiTable"),&[v_stages_219.get(),v_target_221.get()])?)?;
return Ok(v_clampedUi_220.get());
}
Ok(U)
}
// callback @ 504
fn v_callback_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cmd_226=caps[0];
let v_stage_228=Cell::new(U);
let v_i_229=Cell::new(U);
store(&v_stage_228,arg(args,0));
store(&v_i_229,arg(args,1));
{

let _={let obj=c.val(v_cmd_226);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(c.num(v_i_229.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(c.get(v_stage_228.get(),S("x"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_X_OFFSET")?,D(1.0)),D(c.num(v_i_229.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_228.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(c.num(v_i_229.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(c.get(v_stage_228.get(),S("y"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_Y_OFFSET")?,D(1.0)),D(c.num(v_i_229.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_228.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(c.num(v_i_229.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_228.get(),S("rgb"))?)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(1.0)),D(c.num(v_i_229.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(D((c.int(c.get(v_stage_228.get(),S("rgb"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_cmd_226);let key=c.add(c.add(c.load("m_gearhub_index",super::m_gearhub_index::init,"DPI_RGB_OFFSET")?,D(2.0)),D(c.num(v_i_229.get())*c.num(D(3.0))));c.set(obj,key,D((c.int(c.get(v_stage_228.get(),S("rgb"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// GearHubHidClient_writeDpiTable @ 498
fn v_GearHubHidClient_writeDpiTable_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_224=Cell::new(U);
let v_active_225=Cell::new(U);
store(&v_stages_224,arg(args,0));
store(&v_active_225,arg(args,1));
{
let v_cmd_226=c.slot(U);
c.assign(v_cmd_226,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _={let obj=c.val(v_cmd_226);let key=D(0.0);c.set(obj,key,c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=c.val(v_cmd_226);let key=D(1.0);c.set(obj,key,c.get(this,S("currentProfile"))?)?};
let _={let obj=c.val(v_cmd_226);let key=D(2.0);c.set(obj,key,v_active_225.get())?};
let _={let obj=c.val(v_cmd_226);let key=D(3.0);c.set(obj,key,c.get(v_stages_224.get(),S("length"))?)?};
let _=c.method(v_stages_224.get(),S("forEach"),&[c.func(v_callback_227,false,Some(this),&[v_cmd_226])])?;
let _=c.wait(c.method(this,S("sendWrite"),&[c.val(v_cmd_226)])?)?;
}
Ok(U)
}
// callback @ 517
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cmd_231=caps[0];


Ok(c.method(this,S("writeThrough"),&[c.val(v_cmd_231)])?)
}
// GearHubHidClient_sendWrite @ 516
fn v_GearHubHidClient_sendWrite_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_231=c.slot(U);
c.assign(v_cmd_231,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_232,false,Some(this),&[v_cmd_231])])?);
}
Ok(U)
}
// GearHubHidClient_writeThrough @ 519
fn v_GearHubHidClient_writeThrough_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_234=Cell::new(U);
store(&v_cmd_234,arg(args,0));
{
let v_encoded_235=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_encoded_235,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"encodeCommand")?,U,&[c.list(&{let mut v_v_236=Vec::new();v_v_236.extend(c.items(v_cmd_234.get())?);v_v_236})])?);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"gearHubBluetoothPacket")?,U,&[v_encoded_235.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(60.0)])?)?;
return Ok(U);
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_235.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(10.0)])?)?;
return Ok(U);
}}
let _=c.wait(c.method(this,S("selectMouse"),&[])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReady"),&[S("send")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to send.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[v_encoded_235.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_hid",super::m_drivers_gearhub_hid::init,"delay")?,U,&[D(50.0)])?)?;
}
Ok(U)
}
// callback @ 589
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_263=Cell::new(U);
store(&v_index_263,arg(args,0));
Ok(B(c.cmp(v_index_263.get(),D(0.0))>=0.0))
}
// callback @ 588
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_265=Cell::new(U);
let v_index_266=Cell::new(U);
store(&v_stage_265,arg(args,0));
store(&v_index_266,arg(args,1));
Ok({if c.truth({let left=B(!c.eq(c.get(v_stage_265.get(),S("x"))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_stage_265.get(),S("y"))?,D(0.0)))}else{left}}){v_index_266.get()}else{D(-c.num(D(1.0)))}})
}
// callback @ 592
fn v_callback_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_244=caps[0];
let v_index_269=Cell::new(U);
store(&v_index_269,arg(args,0));
Ok(c.get(c.get(c.val(v_dpi_244),S("stages"))?,v_index_269.get())?)
}
// callback @ 662
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_277=Cell::new(U);
store(&v_stage_277,arg(args,0));
Ok(c.get(v_stage_277.get(),S("x"))?)
}
// callback @ 663
fn v_callback_278(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_279=Cell::new(U);
store(&v_stage_279,arg(args,0));
Ok(c.concat(&[S("#"),c.method(c.method(D((c.int(c.get(v_stage_279.get(),S("rgb"))?)&c.int(D(16777215.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]))
}
// GearHubHidClient_readStatus @ 542
fn v_GearHubHidClient_readStatus_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_238=Cell::new(U);
let v_connectionType_239=Cell::new(U);
let v_connectionDetail_240=Cell::new(U);
let v_deviceId_241=Cell::new(U);
let v_profile_242=Cell::new(U);
let v_displayName_243=Cell::new(U);
let v_dpi_244=c.slot(U);
let v_visibleStages_245=Cell::new(U);
let v_visibleActiveIndex_246=Cell::new(U);
let v_active_247=Cell::new(U);
let v_opt0Result_248=Cell::new(U);
let v_keyMatrixResult_249=Cell::new(U);
let v_firmwareResult_250=Cell::new(U);
let v_pollingRateHz_251=Cell::new(U);
let v_liftOffDistance_252=Cell::new(U);
let v_supportedLiftOffDistances_253=Cell::new(U);
let v_debounceMs_254=Cell::new(U);
let v_angleSnapping_255=Cell::new(U);
let v_rippleControl_256=Cell::new(U);
let v_sleepTimeout_257=Cell::new(U);
let v_firmware_258=Cell::new(U);
let v_buttonMappings_259=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_238,Null);
store(&v_connectionType_239,S("Wired"));
store(&v_connectionDetail_240,S("USB"));
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

let _={store(&v_connectionType_239,S("Wireless"))};
let _={store(&v_connectionDetail_240,S("Bluetooth"))};
{let result=match (||->Result<Flow,V>{{

let _={store(&v_battery_238,c.wait(c.method(this,S("getBluetoothBattery"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("dongle")))){{
let v_status_260=Cell::new(U);
let _={store(&v_connectionType_239,S("Wireless"))};
let _={store(&v_connectionDetail_240,S("2.4 GHz"))};
store(&v_status_260,c.wait(c.method(this,S("readDongleStatus"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_status_260.get(),S("mouseOnline"))?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver is present but no mouse is linked to it — the mouse is asleep, powered off, or switched to Bluetooth/wired mode. Move the mouse and try again.")])?);
}}
let _={store(&v_battery_238,{if c.truth({let left=B(c.cmp(c.get(v_status_260.get(),S("mouseBattery"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_status_260.get(),S("mouseBattery"))?,D(100.0))<=0.0)}else{left}}){c.get(v_status_260.get(),S("mouseBattery"))?}else{Null}})};
}}
store(&v_deviceId_241,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_deviceId_241,c.wait(c.method(this,S("getDeviceId"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_deviceId_241,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,{if c.truth(B(!c.eq(v_deviceId_241.get(),Null))){c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"gearHubProfileFor")?,U,&[v_deviceId_241.get()])?}else{Null}})?};
store(&v_profile_242,{let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_FALLBACK_PROFILE")?}else{left}});
store(&v_displayName_243,c.concat(&[S(""),c.get(v_profile_242.get(),S("brand"))?,S(" "),c.get(v_profile_242.get(),S("model"))?,S("")]));
c.assign(v_dpi_244,c.wait(c.method(this,S("getDpi"),&[])?)?);
store(&v_visibleStages_245,c.get(c.val(v_dpi_244),S("stages"))?);
store(&v_visibleActiveIndex_246,c.get(c.val(v_dpi_244),S("activeIndex"))?);
if c.truth(c.get(v_profile_242.get(),S("dpiStageCountIsCapacity"))?){{
let v_enabledIndices_261=Cell::new(U);
store(&v_enabledIndices_261,c.method(c.method(c.get(c.val(v_dpi_244),S("stages"))?,S("map"),&[c.func(v_callback_264,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_262,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_enabledIndices_261.get(),S("length"))?,D(0.0))>0.0)){{
let v_mappedActive_267=Cell::new(U);
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,v_enabledIndices_261.get())?};
let _={store(&v_visibleStages_245,c.method(v_enabledIndices_261.get(),S("map"),&[c.func(v_callback_268,false,Some(this),&[v_dpi_244])])?)};
store(&v_mappedActive_267,c.method(v_enabledIndices_261.get(),S("indexOf"),&[c.get(c.val(v_dpi_244),S("activeIndex"))?])?);
let _={store(&v_visibleActiveIndex_246,{if c.truth(B(c.cmp(v_mappedActive_267.get(),D(0.0))>=0.0)){v_mappedActive_267.get()}else{D(0.0)}})};
}}else{{

let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
}}
}}else{{

let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
}}
store(&v_active_247,{let left=c.get(v_visibleStages_245.get(),v_visibleActiveIndex_246.get())?;if left.nil(){c.get(v_visibleStages_245.get(),D(0.0))?}else{left}});
let v_v_270=c.wait(c.method(c.global("Promise"),S("allSettled"),&[c.list(&[c.method(this,S("getOptionParam0"),&[])?,c.method(this,S("getKeyMatrix"),&[c.get(this,S("currentProfile"))?])?,c.method(this,S("getFirmwareVersion"),&[])?])])?)?;store(&v_opt0Result_248,c.get(v_v_270,D(0.0))?);store(&v_keyMatrixResult_249,c.get(v_v_270,D(1.0))?);store(&v_firmwareResult_250,c.get(v_v_270,D(2.0))?);
store(&v_pollingRateHz_251,D(1000.0));
store(&v_liftOffDistance_252,Null);
store(&v_supportedLiftOffDistances_253,U);
store(&v_debounceMs_254,Null);
store(&v_angleSnapping_255,Null);
store(&v_rippleControl_256,Null);
store(&v_sleepTimeout_257,Null);
if c.truth(B(c.eq(c.get(v_opt0Result_248.get(),S("status"))?,S("fulfilled")))){{
let v_opt0_271=Cell::new(U);
let v_sleepOffset_272=Cell::new(U);
let v_levels_273=Cell::new(U);
store(&v_opt0_271,c.get(v_opt0Result_248.get(),S("value"))?);
let _={store(&v_pollingRateHz_251,{let left=c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"REPORT_RATE_DECODE")?,c.get(v_opt0_271.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_REPORT_RATE")?)?)?;if left.nil(){v_pollingRateHz_251.get()}else{left}})};
let _={store(&v_debounceMs_254,c.get(v_opt0_271.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_DEBOUNCE")?)?)};
let _={store(&v_angleSnapping_255,B(!c.eq(c.get(v_opt0_271.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_STRAIGHT_CORRECTION")?)?,D(0.0))))};
let _={store(&v_rippleControl_256,B(!c.eq(D((c.int(c.get(v_opt0_271.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_FLAGS")?)?)&c.int(c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_FLAG_RIPPLE")?))as f64),D(0.0))))};
store(&v_sleepOffset_272,{if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_BT")?}else{c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SLEEP_24G")?}});
let _={store(&v_sleepTimeout_257,D((c.int(c.get(v_opt0_271.get(),v_sleepOffset_272.get())?)|c.int(D((c.int(c.get(v_opt0_271.get(),c.add(v_sleepOffset_272.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))};
store(&v_levels_273,c.method(this,S("liftOffLevels"),&[])?);
if c.truth(B(c.cmp(c.get(v_levels_273.get(),S("length"))?,D(0.0))>0.0)){{

let _={store(&v_liftOffDistance_252,{let left=c.get(v_levels_273.get(),c.get(v_opt0_271.get(),c.load("m_gearhub_index",super::m_gearhub_index::init,"OPT0_SILENT_HEIGHT")?)?)?;if left.nil(){c.get(v_levels_273.get(),D(0.0))?}else{left}})};
if c.truth(B(c.cmp(c.get(v_levels_273.get(),S("length"))?,D(3.0))<0.0)){let _={store(&v_supportedLiftOffDistances_253,c.list(&{let mut v_v_274=Vec::new();v_v_274.extend(c.items(v_levels_273.get())?);v_v_274}))};}
}}
}}
store(&v_firmware_258,{if c.truth({let left=B(c.eq(c.get(v_firmwareResult_250.get(),S("status"))?,S("fulfilled")));if c.truth(left){B(!c.eq(c.get(v_firmwareResult_250.get(),S("value"))?,D(0.0)))}else{left}}){c.list(&[c.concat(&[S("v"),D((c.int(D((c.int(c.get(v_firmwareResult_250.get(),S("value"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),S("."),c.method(c.call(c.global("String"),U,&[D((c.int(c.get(v_firmwareResult_250.get(),S("value"))?)&c.int(D(255.0)))as f64)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])])}else{c.list(&[])}});
store(&v_buttonMappings_259,{if c.truth(B(c.eq(c.get(v_keyMatrixResult_249.get(),S("status"))?,S("fulfilled")))){c.method(this,S("buttonMappingsFrom"),&[c.get(v_keyMatrixResult_249.get(),S("value"))?])?}else{U}});
return Ok({let v_obj_275=c.obj(&[]);c.set(v_obj_275,S("brand"),c.get(v_profile_242.get(),S("brand"))?)?;
c.set(v_obj_275,S("name"),v_displayName_243.get())?;
c.set(v_obj_275,S("ui"),c.obj(&[(S("family"),S("gearhub")),
(S("settingsReady"),B(true)),
(S("defaultDisplayName"),v_displayName_243.get()),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(v_visibleStages_245.get(),S("length"))?),
(S("minDpi"),c.get(v_profile_242.get(),S("minDpi"))?),
(S("maxDpi"),c.get(v_profile_242.get(),S("maxDpi"))?),
(S("stepDpi"),c.get(v_profile_242.get(),S("dpiStep"))?)]))]))?;
c.set(v_obj_275,S("batteryPercent"),v_battery_238.get())?;
c.set(v_obj_275,S("batteryState"),{if c.truth({let left=B(c.eq(v_battery_238.get(),Null));if !c.truth(left){c.get(v_profile_242.get(),S("batteryPercentageOnly"))?}else{left}}){S("Unknown")}else{S("Discharging")}})?;
c.set(v_obj_275,S("dpi"),c.get(v_active_247.get(),S("x"))?)?;
c.set(v_obj_275,S("dpiY"),c.get(v_active_247.get(),S("y"))?)?;
c.set(v_obj_275,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_275,S("dpiStages"),c.method(v_visibleStages_245.get(),S("map"),&[c.func(v_callback_276,false,Some(this),&[])])?)?;
c.set(v_obj_275,S("dpiStageColors"),c.method(v_visibleStages_245.get(),S("map"),&[c.func(v_callback_278,false,Some(this),&[])])?)?;
c.set(v_obj_275,S("activeDpiStage"),v_visibleActiveIndex_246.get())?;
c.set(v_obj_275,S("pollingRateHz"),v_pollingRateHz_251.get())?;
c.set(v_obj_275,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_275,S("activeProfile"),c.get(this,S("currentProfile"))?)?;
c.set(v_obj_275,S("connectionType"),v_connectionType_239.get())?;
c.set(v_obj_275,S("connectionDetail"),v_connectionDetail_240.get())?;
c.set(v_obj_275,S("liftOffDistance"),v_liftOffDistance_252.get())?;
c.copy(v_obj_275,{if c.truth(v_supportedLiftOffDistances_253.get()){c.obj(&[(S("supportedLiftOffDistances"),v_supportedLiftOffDistances_253.get())])}else{c.obj(&[])}})?;
c.set(v_obj_275,S("debounceMs"),v_debounceMs_254.get())?;
c.set(v_obj_275,S("angleSnapping"),v_angleSnapping_255.get())?;
c.set(v_obj_275,S("rippleControl"),v_rippleControl_256.get())?;
c.set(v_obj_275,S("sleepTimeout"),v_sleepTimeout_257.get())?;
c.copy(v_obj_275,{if c.truth(v_buttonMappings_259.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_259.get()),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?)])}else{c.obj(&[])}})?;
c.set(v_obj_275,S("firmware"),c.list(&{let mut v_v_280=Vec::new();v_v_280.extend(c.items(v_firmware_258.get())?);v_v_280.push(c.get(v_profile_242.get(),S("sensor"))?);v_v_280}))?;v_obj_275});
}
Ok(U)
}
// GearHubHidClient_setDpi @ 680
fn v_GearHubHidClient_setDpi_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_282=Cell::new(U);
let v_dpiY_283=Cell::new(U);
store(&v_dpi_282,arg(args,0));
let v_v_284=arg(args,1);store(&v_dpiY_283,if v_v_284.undef(){v_dpi_282.get()}else{v_v_284});
{
let v_activeIndex_285=Cell::new(U);
let v_v_286=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_activeIndex_285,c.get(v_v_286,S("activeIndex"))?);
let _=c.wait(c.method(this,S("setDpiForStage"),&[v_dpi_282.get(),v_dpiY_283.get(),v_activeIndex_285.get()])?)?;
return Ok(v_dpi_282.get());
}
Ok(U)
}
// GearHubHidClient_setPollingRate @ 685
fn v_GearHubHidClient_setPollingRate_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_288=Cell::new(U);
store(&v_rate_288,arg(args,0));
{

return Ok(c.method(this,S("setReportRate"),&[v_rate_288.get()])?);
}
Ok(U)
}
// GearHubHidClient_fields @ 0
fn v_GearHubHidClient_fields_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("currentProfile");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("transportEntry");c.set(obj,key,U)?};
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("targetSelected");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
