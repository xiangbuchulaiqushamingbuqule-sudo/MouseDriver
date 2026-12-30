// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gearhub/ry6601-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gearhub_ry6601_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_gearhub_ry6601_hid","RELAY_TARGET_NONE",D(0.0));
c.define("m_drivers_gearhub_ry6601_hid","RELAY_ATTEMPTS",D(3.0));
c.define("m_drivers_gearhub_ry6601_hid","BLUETOOTH_TIMEOUT_MS",D(3000.0));
c.define("m_drivers_gearhub_ry6601_hid","BLUETOOTH_WRITE_ACK",D(102.0));
c.define("m_drivers_gearhub_ry6601_hid","BLUETOOTH_WRITE_ACK_WAIT_MS",D(600.0));
c.define("m_drivers_gearhub_ry6601_hid","GearHubRy6601HidClient",{let class=c.class("GearHubRy6601HidClient",U,c.func(v_GearHubRy6601HidClient_fields_389,false,None,&[]),c.func(v_GearHubRy6601HidClient_constructor_9,false,None,&[]),&[(false,false,"enqueue",c.func(v_GearHubRy6601HidClient_enqueue_5,false,None,&[])),
(true,false,"isSupported",c.func(v_GearHubRy6601HidClient_isSupported_11,false,None,&[])),
(false,true,"transport",c.func(v_GearHubRy6601HidClient_transport_20,false,None,&[])),
(false,true,"activeProfile",c.func(v_GearHubRy6601HidClient_activeProfile_22,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_GearHubRy6601HidClient_supportedPollingRates_23,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GearHubRy6601HidClient_getDpiOptions_29,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_GearHubRy6601HidClient_getDebounceMaxMs_37,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_GearHubRy6601HidClient_getDebounceOptions_38,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_GearHubRy6601HidClient_getSleepOptions_45,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_GearHubRy6601HidClient_getButtonOptions_47,false,None,&[])),
(false,false,"open",c.func(v_GearHubRy6601HidClient_open_51,true,None,&[])),
(false,false,"close",c.func(v_GearHubRy6601HidClient_close_52,true,None,&[])),
(false,false,"rawSend",c.func(v_GearHubRy6601HidClient_rawSend_54,true,None,&[])),
(false,false,"rawRead",c.func(v_GearHubRy6601HidClient_rawRead_57,true,None,&[])),
(false,false,"pollStatusLocked",c.func(v_GearHubRy6601HidClient_pollStatusLocked_59,true,None,&[])),
(false,false,"readDongleStatus",c.func(v_GearHubRy6601HidClient_readDongleStatus_61,true,None,&[])),
(false,false,"selectMouseLocked",c.func(v_GearHubRy6601HidClient_selectMouseLocked_63,true,None,&[])),
(false,false,"releaseRelayLocked",c.func(v_GearHubRy6601HidClient_releaseRelayLocked_64,true,None,&[])),
(false,false,"waitReadyLocked",c.func(v_GearHubRy6601HidClient_waitReadyLocked_65,true,None,&[])),
(false,false,"verifyReply",c.func(v_GearHubRy6601HidClient_verifyReply_70,false,None,&[])),
(false,false,"requestBluetoothLocked",c.func(v_GearHubRy6601HidClient_requestBluetoothLocked_75,false,None,&[])),
(false,false,"exchangeBluetoothLocked",c.func(v_GearHubRy6601HidClient_exchangeBluetoothLocked_93,false,None,&[])),
(false,false,"writeBluetoothLocked",c.func(v_GearHubRy6601HidClient_writeBluetoothLocked_100,true,None,&[])),
(false,false,"getBluetoothBatteryLocked",c.func(v_GearHubRy6601HidClient_getBluetoothBatteryLocked_116,true,None,&[])),
(false,false,"getBluetoothBattery",c.func(v_GearHubRy6601HidClient_getBluetoothBattery_123,true,None,&[])),
(false,false,"exchangeLocked",c.func(v_GearHubRy6601HidClient_exchangeLocked_125,true,None,&[])),
(false,false,"writeFrameLocked",c.func(v_GearHubRy6601HidClient_writeFrameLocked_135,true,None,&[])),
(false,false,"requireVerifiedProfile",c.func(v_GearHubRy6601HidClient_requireVerifiedProfile_142,false,None,&[])),
(false,false,"getIdentityLocked",c.func(v_GearHubRy6601HidClient_getIdentityLocked_143,true,None,&[])),
(false,false,"getIdentity",c.func(v_GearHubRy6601HidClient_getIdentity_145,true,None,&[])),
(false,false,"getAllParamsLocked",c.func(v_GearHubRy6601HidClient_getAllParamsLocked_147,true,None,&[])),
(false,false,"getAllParams",c.func(v_GearHubRy6601HidClient_getAllParams_149,true,None,&[])),
(false,false,"getDpiLocked",c.func(v_GearHubRy6601HidClient_getDpiLocked_151,true,None,&[])),
(false,false,"getDpi",c.func(v_GearHubRy6601HidClient_getDpi_155,true,None,&[])),
(false,false,"getKeyMatrixLocked",c.func(v_GearHubRy6601HidClient_getKeyMatrixLocked_159,true,None,&[])),
(false,false,"getKeyMatrix",c.func(v_GearHubRy6601HidClient_getKeyMatrix_162,true,None,&[])),
(false,false,"buttonMappingsFrom",c.func(v_GearHubRy6601HidClient_buttonMappingsFrom_166,false,None,&[])),
(false,false,"computeVisibleDpiSlots",c.func(v_GearHubRy6601HidClient_computeVisibleDpiSlots_175,false,None,&[])),
(false,false,"visibleSlotsFor",c.func(v_GearHubRy6601HidClient_visibleSlotsFor_187,false,None,&[])),
(false,false,"requireVisibleWireSlot",c.func(v_GearHubRy6601HidClient_requireVisibleWireSlot_191,false,None,&[])),
(false,false,"readStatus",c.func(v_GearHubRy6601HidClient_readStatus_197,true,None,&[])),
(false,false,"setReportRate",c.func(v_GearHubRy6601HidClient_setReportRate_234,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GearHubRy6601HidClient_setPollingRate_239,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GearHubRy6601HidClient_setDebounceTime_241,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GearHubRy6601HidClient_setSleepTimeout_247,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_GearHubRy6601HidClient_setAngleSnapping_256,true,None,&[])),
(false,false,"setRippleControl",c.func(v_GearHubRy6601HidClient_setRippleControl_260,true,None,&[])),
(false,false,"validateDpiPair",c.func(v_GearHubRy6601HidClient_validateDpiPair_264,false,None,&[])),
(false,false,"writeDpiSlotLocked",c.func(v_GearHubRy6601HidClient_writeDpiSlotLocked_274,true,None,&[])),
(false,false,"setVisibleDpiStageLocked",c.func(v_GearHubRy6601HidClient_setVisibleDpiStageLocked_289,true,None,&[])),
(false,false,"setDpiForStage",c.func(v_GearHubRy6601HidClient_setDpiForStage_298,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GearHubRy6601HidClient_setDpiStageValue_303,true,None,&[])),
(false,false,"setDpi",c.func(v_GearHubRy6601HidClient_setDpi_307,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_GearHubRy6601HidClient_setDpiStageColor_316,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GearHubRy6601HidClient_setActiveDpiStage_334,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_GearHubRy6601HidClient_setDpiStageCount_344,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_GearHubRy6601HidClient_setButtonMapping_374,true,None,&[]))]);class});
Ok(U)
}
// callback @ 3
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// callback @ 3
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// callback @ 34
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GearHubRy6601HidClient_enqueue @ 32
fn v_GearHubRy6601HidClient_enqueue_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// GearHubRy6601HidClient_constructor @ 37
fn v_GearHubRy6601HidClient_constructor_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_10.get())?};
let _={let obj=this;let key=S("transportEntry");c.set(obj,key,c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_RY6601_PRODUCTS")?,S("get"),&[c.get(v_device_10.get(),S("productId"))?])?)?};
}
Ok(U)
}
// callback @ 48
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bluetooth_14=caps[0];
let v_hasControl_15=caps[1];
let v_collection_19=Cell::new(U);
store(&v_collection_19,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_19.get(),S("usagePage"))?,{if c.truth(c.val(v_bluetooth_14)){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_USAGE_PAGE")?}else{D(65535.0)}}));if c.truth(left){B(c.eq(c.get(v_collection_19.get(),S("usage"))?,{if c.truth(c.val(v_bluetooth_14)){c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_USAGE")?}else{D(2.0)}}))}else{left}};if !c.truth(left){c.call(c.val(v_hasControl_15),U,&[{let left=c.get(v_collection_19.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// callback @ 48
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bluetooth_14=caps[0];
let v_hasControl_15=caps[1];
let v_collections_17=Cell::new(U);
store(&v_collections_17,arg(args,0));
Ok(c.method(v_collections_17.get(),S("some"),&[c.func(v_callback_18,false,Some(this),&[v_bluetooth_14,v_hasControl_15])])?)
}
// GearHubRy6601HidClient_isSupported @ 41
fn v_GearHubRy6601HidClient_isSupported_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{
let v_entry_13=Cell::new(U);
let v_bluetooth_14=c.slot(U);
let v_hasControl_15=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_12.get(),S("vendorId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_VENDOR_ID")?))){return Ok(B(false));}
store(&v_entry_13,c.method(c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_RY6601_PRODUCTS")?,S("get"),&[c.get(v_device_12.get(),S("productId"))?])?);
if c.truth(B(!c.truth(v_entry_13.get()))){return Ok(B(false));}
c.assign(v_bluetooth_14,B(c.eq(c.get(v_entry_13.get(),S("transport"))?,S("bluetooth"))));
c.assign(v_hasControl_15,c.func(v_callback_16,false,Some(this),&[v_bluetooth_14,v_hasControl_15]));
return Ok(c.call(c.val(v_hasControl_15),U,&[c.get(v_device_12.get(),S("collections"))?])?);
}
Ok(U)
}
// GearHubRy6601HidClient_transport @ 53
fn v_GearHubRy6601HidClient_transport_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_21: {c.get({let optional=c.get(this,S("transportEntry"))?;if optional.nil(){break 'v_opt_21 U;}optional},S("transport"))?};if left.nil(){S("direct")}else{left}});
}
Ok(U)
}
// GearHubRy6601HidClient_activeProfile @ 56
fn v_GearHubRy6601HidClient_activeProfile_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("resolvedProfile"))?;if left.nil(){c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_FALLBACK_PROFILE")?}else{left}});
}
Ok(U)
}
// callback @ 62
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ceiling_25=caps[0];
let v_hz_28=Cell::new(U);
store(&v_hz_28,arg(args,0));
Ok(B(c.cmp(v_hz_28.get(),c.val(v_ceiling_25))<=0.0))
}
// GearHubRy6601HidClient_supportedPollingRates @ 59
fn v_GearHubRy6601HidClient_supportedPollingRates_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_24=Cell::new(U);
let v_ceiling_25=c.slot(U);
store(&v_profile_24,c.get(this,S("activeProfile"))?);
c.assign(v_ceiling_25,c.method(c.global("Math"),S("min"),&[c.get(v_profile_24.get(),S("maxPollingHz"))?,{let left='v_opt_26: {c.get({let optional=c.get(this,S("transportEntry"))?;if optional.nil(){break 'v_opt_26 U;}optional},S("maxPollingHz"))?};if left.nil(){D(1000.0)}else{left}}])?);
return Ok(c.method(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_RATES")?,S("filter"),&[c.func(v_callback_27,false,Some(this),&[v_ceiling_25])])?);
}
Ok(U)
}
// callback @ 66
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_30=caps[0];
let v_dpiStep_32=caps[1];
let v___35=Cell::new(U);
let v_index_36=Cell::new(U);
store(&v___35,arg(args,0));
store(&v_index_36,arg(args,1));
Ok(c.add(c.val(v_minDpi_30),D(c.num(v_index_36.get())*c.num(c.val(v_dpiStep_32)))))
}
// GearHubRy6601HidClient_getDpiOptions @ 64
fn v_GearHubRy6601HidClient_getDpiOptions_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_minDpi_30=c.slot(U);
let v_maxDpi_31=Cell::new(U);
let v_dpiStep_32=c.slot(U);
let v_v_33=c.get(this,S("activeProfile"))?;c.assign(v_minDpi_30,c.get(v_v_33,S("minDpi"))?);store(&v_maxDpi_31,c.get(v_v_33,S("maxDpi"))?);c.assign(v_dpiStep_32,c.get(v_v_33,S("dpiStep"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_maxDpi_31.get())-c.num(c.val(v_minDpi_30))))/c.num(c.val(v_dpiStep_32)))])?,D(1.0)))]),c.func(v_callback_34,false,Some(this),&[v_minDpi_30,v_dpiStep_32])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_getDebounceMaxMs @ 68
fn v_GearHubRy6601HidClient_getDebounceMaxMs_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("activeProfile"))?,S("debounceMaxMs"))?);
}
Ok(U)
}
// callback @ 73
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_debounceMinMs_39=caps[0];
let v___43=Cell::new(U);
let v_index_44=Cell::new(U);
store(&v___43,arg(args,0));
store(&v_index_44,arg(args,1));
Ok(c.add(c.val(v_debounceMinMs_39),v_index_44.get()))
}
// GearHubRy6601HidClient_getDebounceOptions @ 71
fn v_GearHubRy6601HidClient_getDebounceOptions_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_debounceMinMs_39=c.slot(U);
let v_debounceMaxMs_40=Cell::new(U);
let v_v_41=c.get(this,S("activeProfile"))?;c.assign(v_debounceMinMs_39,c.get(v_v_41,S("debounceMinMs"))?);store(&v_debounceMaxMs_40,c.get(v_v_41,S("debounceMaxMs"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(v_debounceMaxMs_40.get())-c.num(c.val(v_debounceMinMs_39))),D(1.0)))]),c.func(v_callback_42,false,Some(this),&[v_debounceMinMs_39])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_getSleepOptions @ 75
fn v_GearHubRy6601HidClient_getSleepOptions_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_SLEEP_OPTIONS")?)?);v_v_46}));
}
Ok(U)
}
// callback @ 79
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_49=Cell::new(U);
let v_v_50=arg(args,0);store(&v_label_49,c.get(v_v_50,D(0.0))?);
Ok(v_label_49.get())
}
// GearHubRy6601HidClient_getButtonOptions @ 78
fn v_GearHubRy6601HidClient_getButtonOptions_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_48,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_open @ 81
fn v_GearHubRy6601HidClient_open_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 86
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GearHubRy6601HidClient_close @ 85
fn v_GearHubRy6601HidClient_close_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("enqueue"),&[c.func(v_callback_53,true,Some(this),&[])])?)?;
}
Ok(U)
}
// GearHubRy6601HidClient_rawSend @ 94
fn v_GearHubRy6601HidClient_rawSend_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_55=Cell::new(U);
store(&v_bytes_55,arg(args,0));
{
let v_buf_56=Cell::new(U);
store(&v_buf_56,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?);
let _=c.method(v_buf_56.get(),S("set"),&[{if c.truth(B(c.is_a(v_bytes_55.get(),c.global("Uint8Array")))){c.method(v_bytes_55.get(),S("subarray"),&[D(0.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?}else{c.method(v_bytes_55.get(),S("slice"),&[D(0.0),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?])?}}])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_ID")?,v_buf_56.get()])?)?;
}
Ok(U)
}
// GearHubRy6601HidClient_rawRead @ 101
fn v_GearHubRy6601HidClient_rawRead_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_58=Cell::new(U);
store(&v_view_58,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_ID")?])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_58.get(),S("buffer"))?,S("slice"),&[c.get(v_view_58.get(),S("byteOffset"))?,c.add(c.get(v_view_58.get(),S("byteOffset"))?,c.get(v_view_58.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// GearHubRy6601HidClient_pollStatusLocked @ 105
fn v_GearHubRy6601HidClient_pollStatusLocked_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_r_60=Cell::new(U);
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("GET_STATUS"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(15.0)])?)?;
store(&v_r_60,c.wait(c.method(this,S("rawRead"),&[])?)?);
return Ok(c.obj(&[(S("canRead"),B(c.eq(c.get(v_r_60.get(),D(0.0))?,D(1.0)))),
(S("keyboardBattery"),c.get(v_r_60.get(),D(1.0))?),
(S("mouseBattery"),c.get(v_r_60.get(),D(2.0))?),
(S("keyboardOnline"),B(c.eq(c.get(v_r_60.get(),D(3.0))?,D(0.0)))),
(S("mouseOnline"),B(c.eq(c.get(v_r_60.get(),D(4.0))?,D(0.0)))),
(S("canSend"),B(c.eq(c.get(v_r_60.get(),D(5.0))?,D(1.0))))]));
}
Ok(U)
}
// callback @ 119
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.method(this,S("pollStatusLocked"),&[])?);
}
Ok(U)
}
// GearHubRy6601HidClient_readDongleStatus @ 118
fn v_GearHubRy6601HidClient_readDongleStatus_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_62,true,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_selectMouseLocked @ 124
fn v_GearHubRy6601HidClient_selectMouseLocked_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("targetSelected"))?){return Ok(U);}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("SELECT_TARGET"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"TARGET_MOUSE")?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(50.0)])?)?;
let _={let obj=this;let key=S("targetSelected");c.set(obj,key,B(true))?};
}
Ok(U)
}
// GearHubRy6601HidClient_releaseRelayLocked @ 131
fn v_GearHubRy6601HidClient_releaseRelayLocked_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("SELECT_TARGET"))?,c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"RELAY_TARGET_NONE")?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(20.0)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("targetSelected");c.set(obj,key,B(false))?};
}
Ok(U)
}
// GearHubRy6601HidClient_waitReadyLocked @ 141
fn v_GearHubRy6601HidClient_waitReadyLocked_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_66=Cell::new(U);
store(&v_direction_66,arg(args,0));
{

{let v_attempt_68=Cell::new(U);store(&v_attempt_68,D(0.0));'v_loop_67: while c.truth(B(c.cmp(v_attempt_68.get(),D(8.0))<0.0)){c.step()?;'v_loop_67_next: {{
let v_status_69=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(100.0)])?)?;
store(&v_status_69,c.wait(c.method(this,S("pollStatusLocked"),&[])?)?);
if c.truth({if c.truth(B(c.eq(v_direction_66.get(),S("send")))){c.get(v_status_69.get(),S("canSend"))?}else{c.get(v_status_69.get(),S("canRead"))?}}){return Ok(B(true));}
}}let _={let old=v_attempt_68.get();let new=c.add(old,D(1.0));store(&v_attempt_68,new);old};}}
return Ok(B(false));
}
Ok(U)
}
// GearHubRy6601HidClient_verifyReply @ 150
fn v_GearHubRy6601HidClient_verifyReply_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resp_71=Cell::new(U);
let v_req_72=Cell::new(U);
let v_cmd_73=Cell::new(U);
let v_echoes_74=Cell::new(U);
store(&v_resp_71,arg(args,0));
store(&v_req_72,arg(args,1));
store(&v_cmd_73,arg(args,2));
store(&v_echoes_74,arg(args,3));
{

if c.truth(B(c.cmp(c.get(v_resp_71.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?)<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 command 0x"),c.method(v_cmd_73.get(),S("toString"),&[D(16.0)])?,S(" returned "),c.get(v_resp_71.get(),S("length"))?,S(" bytes, expected "),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_REPORT_SIZE")?,S(".")])])?);
}}
if c.truth(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"isRy6601Unanswered")?,U,&[v_resp_71.get(),v_req_72.get()])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 command 0x"),c.method(v_cmd_73.get(),S("toString"),&[D(16.0)])?,S(" was not answered.")])])?);
}}
if c.truth({let left=v_echoes_74.get();if c.truth(left){B(!c.eq(c.get(v_resp_71.get(),D(0.0))?,v_cmd_73.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 command 0x"),c.method(v_cmd_73.get(),S("toString"),&[D(16.0)])?,S(" answered with id 0x"),c.method(c.get(v_resp_71.get(),D(0.0))?,S("toString"),&[D(16.0)])?,S(".")])])?);
}}
if c.truth({let left=B(!c.truth(v_echoes_74.get()));if c.truth(left){B(c.cmp(c.get(v_resp_71.get(),D(0.0))?,D(128.0))>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 command 0x"),c.method(v_cmd_73.get(),S("toString"),&[D(16.0)])?,S(" returned a stale command reply.")])])?);
}}
return Ok(v_resp_71.get());
}
Ok(U)
}
// callback @ 170
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_83=caps[0];
let v_onReport_82=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_83)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_82)])?;
}
Ok(U)
}
// callback @ 174
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_77=caps[0];
let v_cleanup_81=caps[1];
let v_resolve_79=caps[2];
let v_reject_80=caps[3];
let v_event_86=Cell::new(U);
store(&v_event_86,arg(args,0));
{
let v_packet_87=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_86.get(),S("reportId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?))){return Ok(U);}
store(&v_packet_87,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_86.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_86.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_86.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(B(!c.eq(c.get(v_packet_87.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?))){return Ok(U);}
{let result=match (||->Result<Flow,V>{{
let v_result_88=Cell::new(U);
store(&v_result_88,c.call(c.val(v_decode_77),U,&[v_packet_87.get()])?);
if c.truth(B(c.eq(v_result_88.get(),Null))){return Ok(Flow::Return(U));}
let _=c.call(c.val(v_cleanup_81),U,&[])?;
let _=c.call(c.val(v_resolve_79),U,&[v_result_88.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_89=Cell::new(U);store(&v_error_89,caught);{

let _=c.call(c.val(v_cleanup_81),U,&[])?;
let _=c.call(c.val(v_reject_80),U,&[v_error_89.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 192
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_81=caps[0];
let v_reject_80=caps[1];


{

let _=c.call(c.val(v_cleanup_81),U,&[])?;
let _=c.call(c.val(v_reject_80),U,&[c.new_(c.global("Error"),&[S("RY6601 Bluetooth did not answer. Move the mouse and retry.")])?])?;
}
Ok(U)
}
// callback @ 197
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_81=caps[0];
let v_reject_80=caps[1];
let v_error_92=Cell::new(U);
store(&v_error_92,arg(args,0));
{

let _=c.call(c.val(v_cleanup_81),U,&[])?;
let _=c.call(c.val(v_reject_80),U,&[v_error_92.get()])?;
}
Ok(U)
}
// callback @ 169
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_decode_77=caps[0];
let v_request_76=caps[1];
let v_resolve_79=c.slot(U);
let v_reject_80=c.slot(U);
c.assign(v_resolve_79,arg(args,0));
c.assign(v_reject_80,arg(args,1));
{
let v_cleanup_81=c.slot(U);
let v_onReport_82=c.slot(U);
let v_timer_83=c.slot(U);
c.assign(v_cleanup_81,c.func(v_callback_84,false,Some(this),&[v_timer_83,v_onReport_82]));
c.assign(v_onReport_82,c.func(v_callback_85,false,Some(this),&[v_decode_77,v_cleanup_81,v_resolve_79,v_reject_80]));
c.assign(v_timer_83,c.call(c.global("setTimeout"),U,&[c.func(v_callback_90,false,Some(this),&[v_cleanup_81,v_reject_80]),c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"BLUETOOTH_TIMEOUT_MS")?])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_82)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?,c.val(v_request_76)])?,S("catch"),&[c.func(v_callback_91,false,Some(this),&[v_cleanup_81,v_reject_80])])?;
}
Ok(U)
}
// GearHubRy6601HidClient_requestBluetoothLocked @ 168
fn v_GearHubRy6601HidClient_requestBluetoothLocked_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_76=c.slot(U);
let v_decode_77=c.slot(U);
c.assign(v_request_76,arg(args,0));
c.assign(v_decode_77,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_78,false,Some(this),&[v_decode_77,v_request_76])])?);
}
Ok(U)
}
// callback @ 204
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_echoes_96=caps[0];
let v_cmd_95=caps[1];
let v_req_94=caps[2];
let v_packet_98=Cell::new(U);
store(&v_packet_98,arg(args,0));
{
let v_reply_99=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_98.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_ENVELOPE")?))){return Ok(Null);}
store(&v_reply_99,c.method(v_packet_98.get(),S("slice"),&[D(1.0)])?);
if c.truth({let left=c.val(v_echoes_96);if c.truth(left){B(!c.eq(c.get(v_reply_99.get(),D(0.0))?,c.val(v_cmd_95)))}else{left}}){return Ok(Null);}
return Ok(c.method(this,S("verifyReply"),&[v_reply_99.get(),c.val(v_req_94),c.val(v_cmd_95),c.val(v_echoes_96)])?);
}
Ok(U)
}
// GearHubRy6601HidClient_exchangeBluetoothLocked @ 203
fn v_GearHubRy6601HidClient_exchangeBluetoothLocked_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_req_94=c.slot(U);
let v_cmd_95=c.slot(U);
let v_echoes_96=c.slot(U);
c.assign(v_req_94,arg(args,0));
c.assign(v_cmd_95,arg(args,1));
c.assign(v_echoes_96,arg(args,2));
{

return Ok(c.method(this,S("requestBluetoothLocked"),&[c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"gearHubBluetoothPacket")?,U,&[c.val(v_req_94)])?,c.func(v_callback_97,false,Some(this),&[v_echoes_96,v_cmd_95,v_req_94])])?);
}
Ok(U)
}
// callback @ 216
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_108=caps[0];
let v_onReport_107=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_108)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_107)])?;
}
Ok(U)
}
// callback @ 220
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_106=caps[0];
let v_resolve_104=caps[1];
let v_event_111=Cell::new(U);
store(&v_event_111,arg(args,0));
{
let v_data_112=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_111.get(),S("reportId"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?))){return Ok(U);}
store(&v_data_112,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_111.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_111.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_111.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(B(!c.eq(c.get(v_data_112.get(),S("length"))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?))){return Ok(U);}
if c.truth(B(!c.eq(c.get(v_data_112.get(),D(0.0))?,c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"BLUETOOTH_WRITE_ACK")?))){return Ok(U);}
let _=c.call(c.val(v_cleanup_106),U,&[])?;
let _=c.call(c.val(v_resolve_104),U,&[])?;
}
Ok(U)
}
// callback @ 231
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_106=caps[0];
let v_resolve_104=caps[1];


{

let _=c.call(c.val(v_cleanup_106),U,&[])?;
let _=c.call(c.val(v_resolve_104),U,&[])?;
}
Ok(U)
}
// callback @ 236
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_106=caps[0];
let v_reject_105=caps[1];
let v_error_115=Cell::new(U);
store(&v_error_115,arg(args,0));
{

let _=c.call(c.val(v_cleanup_106),U,&[])?;
let _=c.call(c.val(v_reject_105),U,&[v_error_115.get()])?;
}
Ok(U)
}
// callback @ 215
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_102=caps[0];
let v_resolve_104=c.slot(U);
let v_reject_105=c.slot(U);
c.assign(v_resolve_104,arg(args,0));
c.assign(v_reject_105,arg(args,1));
{
let v_cleanup_106=c.slot(U);
let v_onReport_107=c.slot(U);
let v_timer_108=c.slot(U);
c.assign(v_cleanup_106,c.func(v_callback_109,false,Some(this),&[v_timer_108,v_onReport_107]));
c.assign(v_onReport_107,c.func(v_callback_110,false,Some(this),&[v_cleanup_106,v_resolve_104]));
c.assign(v_timer_108,c.call(c.global("setTimeout"),U,&[c.func(v_callback_113,false,Some(this),&[v_cleanup_106,v_resolve_104]),c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"BLUETOOTH_WRITE_ACK_WAIT_MS")?])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_107)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_ID")?,c.val(v_packet_102)])?,S("catch"),&[c.func(v_callback_114,false,Some(this),&[v_cleanup_106,v_reject_105])])?;
}
Ok(U)
}
// GearHubRy6601HidClient_writeBluetoothLocked @ 213
fn v_GearHubRy6601HidClient_writeBluetoothLocked_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_101=Cell::new(U);
store(&v_frame_101,arg(args,0));
{
let v_packet_102=c.slot(U);
c.assign(v_packet_102,c.call(c.load("m_gearhub_index",super::m_gearhub_index::init,"gearHubBluetoothPacket")?,U,&[v_frame_101.get()])?);
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_103,false,Some(this),&[v_packet_102])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(30.0)])?)?;
}
Ok(U)
}
// callback @ 257
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_117=caps[0];
let v_value_121=Cell::new(U);
let v_i_122=Cell::new(U);
store(&v_value_121,arg(args,0));
store(&v_i_122,arg(args,1));
Ok(B(c.eq(v_value_121.get(),c.get(c.val(v_request_117),v_i_122.get())?)))
}
// callback @ 250
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_117=caps[0];
let v_packet_119=Cell::new(U);
store(&v_packet_119,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_packet_119.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_BATTERY")?));if c.truth(left){B(!c.eq(c.get(v_packet_119.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_SLEEPING")?))}else{left}}){{

return Ok(Null);
}}
if c.truth(B(c.eq(c.get(v_packet_119.get(),D(0.0))?,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_SLEEPING")?))){{

return Err(c.new_(c.global("Error"),&[S("RY6601 Bluetooth is sleeping.")])?);
}}
if c.truth(c.method(v_packet_119.get(),S("every"),&[c.func(v_callback_120,false,Some(this),&[v_request_117])])?){{

return Err(c.new_(c.global("Error"),&[S("RY6601 Bluetooth battery request was echoed without data.")])?);
}}
if c.truth(B(c.cmp(c.get(v_packet_119.get(),D(1.0))?,D(100.0))>0.0)){{

return Err(c.new_(c.global("Error"),&[S("RY6601 Bluetooth returned an invalid battery percentage.")])?);
}}
return Ok(c.get(v_packet_119.get(),D(1.0))?);
}
Ok(U)
}
// GearHubRy6601HidClient_getBluetoothBatteryLocked @ 243
fn v_GearHubRy6601HidClient_getBluetoothBatteryLocked_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_request_117=c.slot(U);
if c.truth(B(!c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

return Err(c.new_(c.global("Error"),&[S("RY6601 Bluetooth battery requires a Bluetooth connection.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_request_117,c.new_(c.global("Uint8Array"),&[c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_REPORT_SIZE")?])?);
let _={let obj=c.val(v_request_117);let key=D(0.0);c.set(obj,key,c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_BLUETOOTH_BATTERY")?)?};
return Ok(c.method(this,S("requestBluetoothLocked"),&[c.val(v_request_117),c.func(v_callback_118,false,Some(this),&[v_request_117])])?);
}
Ok(U)
}
// callback @ 267
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("getBluetoothBatteryLocked"),&[])?)
}
// GearHubRy6601HidClient_getBluetoothBattery @ 266
fn v_GearHubRy6601HidClient_getBluetoothBattery_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_124,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_exchangeLocked @ 269
fn v_GearHubRy6601HidClient_exchangeLocked_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_126=Cell::new(U);
let v_echoes_127=Cell::new(U);
store(&v_bytes_126,arg(args,0));
let v_v_128=arg(args,1);store(&v_echoes_127,if v_v_128.undef(){B(true)}else{v_v_128});
{
let v_req_129=Cell::new(U);
let v_cmd_130=Cell::new(U);
let v_lastError_131=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_req_129,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601Command")?,U,&[v_bytes_126.get()])?);
store(&v_cmd_130,c.get(v_bytes_126.get(),D(0.0))?);
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

return Ok(c.method(this,S("exchangeBluetoothLocked"),&[v_req_129.get(),v_cmd_130.get(),v_echoes_127.get()])?);
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[v_req_129.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(25.0)])?)?;
return Ok(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,v_req_129.get(),v_cmd_130.get(),v_echoes_127.get()])?);
}}
store(&v_lastError_131,U);
{let v_attempt_133=Cell::new(U);store(&v_attempt_133,D(0.0));'v_loop_132: while c.truth(B(c.cmp(v_attempt_133.get(),c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"RELAY_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_132_next: {{

if c.truth(B(c.cmp(v_attempt_133.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(100.0)])?)?;}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("selectMouseLocked"),&[])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReadyLocked"),&[S("send")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to send.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[v_req_129.get()])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReadyLocked"),&[S("read")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to read.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[c.list(&[c.get(c.load("m_gearhub_index",super::m_gearhub_index::init,"DONGLE_CMD")?,S("NOTICE_READ"))?])])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(15.0)])?)?;
return Ok(Flow::Return(c.method(this,S("verifyReply"),&[c.wait(c.method(this,S("rawRead"),&[])?)?,v_req_129.get(),v_cmd_130.get(),v_echoes_127.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_134=Cell::new(U);store(&v_error_134,caught);{

let _={store(&v_lastError_131,v_error_134.get())};
let _=c.wait(c.method(this,S("releaseRelayLocked"),&[])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_132;},Flow::Continue=>{break 'v_loop_132_next;}}}
}}let _={let old=v_attempt_133.get();let new=c.add(old,D(1.0));store(&v_attempt_133,new);old};}}
return Err(v_lastError_131.get());
}
Ok(U)
}
// GearHubRy6601HidClient_writeFrameLocked @ 305
fn v_GearHubRy6601HidClient_writeFrameLocked_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_136=Cell::new(U);
store(&v_frame_136,arg(args,0));
{
let v_lastError_137=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

let _=c.wait(c.method(this,S("writeBluetoothLocked"),&[v_frame_136.get()])?)?;
return Ok(U);
}}
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("direct")))){{

let _=c.wait(c.method(this,S("rawSend"),&[v_frame_136.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(60.0)])?)?;
return Ok(U);
}}
store(&v_lastError_137,U);
{let v_attempt_139=Cell::new(U);store(&v_attempt_139,D(0.0));'v_loop_138: while c.truth(B(c.cmp(v_attempt_139.get(),c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"RELAY_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_138_next: {{
let v_sent_140=Cell::new(U);
if c.truth(B(c.cmp(v_attempt_139.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(100.0)])?)?;}
store(&v_sent_140,B(false));
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("selectMouseLocked"),&[])?)?;
if c.truth(B(!c.truth(c.wait(c.method(this,S("waitReadyLocked"),&[S("send")])?)?))){{

return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver never became ready to send.")])?);
}}
let _=c.wait(c.method(this,S("rawSend"),&[v_frame_136.get()])?)?;
let _={store(&v_sent_140,B(true))};
let _=c.wait(c.call(c.load("m_drivers_gearhub_ry6601_hid",super::m_drivers_gearhub_ry6601_hid::init,"delay")?,U,&[D(80.0)])?)?;
return Ok(Flow::Return(U));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_141=Cell::new(U);store(&v_error_141,caught);{

let _={store(&v_lastError_137,v_error_141.get())};
let _=c.wait(c.method(this,S("releaseRelayLocked"),&[])?)?;
if c.truth(v_sent_140.get()){return Err(v_error_141.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_138;},Flow::Continue=>{break 'v_loop_138_next;}}}
}}let _={let old=v_attempt_139.get();let new=c.add(old,D(1.0));store(&v_attempt_139,new);old};}}
return Err(v_lastError_137.get());
}
Ok(U)
}
// GearHubRy6601HidClient_requireVerifiedProfile @ 340
fn v_GearHubRy6601HidClient_requireVerifiedProfile_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=B(!c.truth(c.get(this,S("resolvedProfile"))?));if !c.truth(left){B(!c.truth(c.get(c.get(this,S("resolvedProfile"))?,S("verified"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("RY6601 writes require a verified device id from readStatus(); refusing to write to an unverified device.")])?);
}}
return Ok(c.get(this,S("resolvedProfile"))?);
}
Ok(U)
}
// GearHubRy6601HidClient_getIdentityLocked @ 349
fn v_GearHubRy6601HidClient_getIdentityLocked_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_144=Cell::new(U);
store(&v_resp_144,c.wait(c.method(this,S("exchangeLocked"),&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_USB_VERSION"))?]),B(true)])?)?);
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"parseRy6601Identity")?,U,&[v_resp_144.get()])?);
}
Ok(U)
}
// callback @ 354
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("getIdentityLocked"),&[])?)
}
// GearHubRy6601HidClient_getIdentity @ 353
fn v_GearHubRy6601HidClient_getIdentity_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_146,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_getAllParamsLocked @ 356
fn v_GearHubRy6601HidClient_getAllParamsLocked_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_resp_148=Cell::new(U);
store(&v_resp_148,c.wait(c.method(this,S("exchangeLocked"),&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_ALL_PARAMS"))?]),B(true)])?)?);
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"parseRy6601AllParams")?,U,&[v_resp_148.get()])?);
}
Ok(U)
}
// callback @ 361
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("getAllParamsLocked"),&[])?)
}
// GearHubRy6601HidClient_getAllParams @ 360
fn v_GearHubRy6601HidClient_getAllParams_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_150,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_getDpiLocked @ 363
fn v_GearHubRy6601HidClient_getDpiLocked_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_152=Cell::new(U);
let v_v_153=arg(args,0);store(&v_profile_152,if v_v_153.undef(){c.get(this,S("currentProfile"))?}else{v_v_153});
{
let v_resp_154=Cell::new(U);
store(&v_resp_154,c.wait(c.method(this,S("exchangeLocked"),&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_DPI"))?,v_profile_152.get()]),B(true)])?)?);
return Ok(c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"parseRy6601Dpi")?,U,&[v_resp_154.get()])?);
}
Ok(U)
}
// callback @ 368
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_156=caps[0];


Ok(c.method(this,S("getDpiLocked"),&[c.val(v_profile_156)])?)
}
// GearHubRy6601HidClient_getDpi @ 367
fn v_GearHubRy6601HidClient_getDpi_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_156=c.slot(U);
let v_v_157=arg(args,0);c.assign(v_profile_156,if v_v_157.undef(){c.get(this,S("currentProfile"))?}else{v_v_157});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_158,false,Some(this),&[v_profile_156])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_getKeyMatrixLocked @ 370
fn v_GearHubRy6601HidClient_getKeyMatrixLocked_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_160=Cell::new(U);
let v_v_161=arg(args,0);store(&v_profile_160,if v_v_161.undef(){c.get(this,S("currentProfile"))?}else{v_v_161});
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("exchangeLocked"),&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_ALL_KEYS"))?,v_profile_160.get(),D(1.0)]),B(false)])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("exchangeLocked"),&[c.list(&[c.get(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"RY6601_CMD")?,S("GET_ALL_KEYS"))?,v_profile_160.get(),D(1.0)]),B(false)])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 379
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_163=caps[0];


Ok(c.method(this,S("getKeyMatrixLocked"),&[c.val(v_profile_163)])?)
}
// GearHubRy6601HidClient_getKeyMatrix @ 378
fn v_GearHubRy6601HidClient_getKeyMatrix_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_163=c.slot(U);
let v_v_164=arg(args,0);c.assign(v_profile_163,if v_v_164.undef(){c.get(this,S("currentProfile"))?}else{v_v_164});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_165,false,Some(this),&[v_profile_163])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_buttonMappingsFrom @ 381
fn v_GearHubRy6601HidClient_buttonMappingsFrom_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_167=Cell::new(U);
let v_profile_168=Cell::new(U);
store(&v_reply_167,arg(args,0));
store(&v_profile_168,arg(args,1));
{
let v_out_169=Cell::new(U);
store(&v_out_169,c.obj(&[]));
{'v_loop_170: for elem in c.items(c.get(v_profile_168.get(),S("buttons"))?)?{c.step()?;let v_name_171=Cell::new(U);
let v_slot_172=Cell::new(U);let v_v_173=elem;store(&v_name_171,c.get(v_v_173,S("name"))?);store(&v_slot_172,c.get(v_v_173,S("slot"))?);'v_loop_170_next: {{
let v_offset_174=Cell::new(U);
store(&v_offset_174,D(c.num(v_slot_172.get())*c.num(D(4.0))));
let _={let obj=v_out_169.get();let key=v_name_171.get();c.set(obj,key,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"decodeRy6601ButtonAction")?,U,&[c.list(&[c.get(v_reply_167.get(),v_offset_174.get())?,c.get(v_reply_167.get(),c.add(v_offset_174.get(),D(1.0)))?,c.get(v_reply_167.get(),c.add(v_offset_174.get(),D(2.0)))?,c.get(v_reply_167.get(),c.add(v_offset_174.get(),D(3.0)))?])])?)?};
}}}}
return Ok(v_out_169.get());
}
Ok(U)
}
// callback @ 398
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_180=Cell::new(U);
store(&v_index_180,arg(args,0));
Ok(B(c.cmp(v_index_180.get(),D(0.0))>=0.0))
}
// callback @ 397
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_182=Cell::new(U);
let v_index_183=Cell::new(U);
store(&v_stage_182,arg(args,0));
store(&v_index_183,arg(args,1));
Ok({if c.truth({let left=B(!c.eq(c.get(v_stage_182.get(),S("x"))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_stage_182.get(),S("y"))?,D(0.0)))}else{left}}){v_index_183.get()}else{D(-c.num(D(1.0)))}})
}
// callback @ 402
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___185=Cell::new(U);
let v_index_186=Cell::new(U);
store(&v___185,arg(args,0));
store(&v_index_186,arg(args,1));
Ok(v_index_186.get())
}
// GearHubRy6601HidClient_computeVisibleDpiSlots @ 394
fn v_GearHubRy6601HidClient_computeVisibleDpiSlots_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_176=Cell::new(U);
let v_profile_177=Cell::new(U);
store(&v_stages_176,arg(args,0));
store(&v_profile_177,arg(args,1));
{

if c.truth(c.get(v_profile_177.get(),S("dpiStageCountIsCapacity"))?){{
let v_enabledIndices_178=Cell::new(U);
store(&v_enabledIndices_178,c.method(c.method(v_stages_176.get(),S("map"),&[c.func(v_callback_181,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_179,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_enabledIndices_178.get(),S("length"))?,D(0.0))>0.0)){return Ok(v_enabledIndices_178.get());}
}}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(v_stages_176.get(),S("length"))?)]),c.func(v_callback_184,false,Some(this),&[])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_visibleSlotsFor @ 404
fn v_GearHubRy6601HidClient_visibleSlotsFor_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_188=Cell::new(U);
let v_profile_189=Cell::new(U);
store(&v_stages_188,arg(args,0));
store(&v_profile_189,arg(args,1));
{
let v_slots_190=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("visibleDpiSlots"))?,Null))){return Ok(c.get(this,S("visibleDpiSlots"))?);}
store(&v_slots_190,c.method(this,S("computeVisibleDpiSlots"),&[v_stages_188.get(),v_profile_189.get()])?);
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,{if c.truth(c.get(v_profile_189.get(),S("dpiStageCountIsCapacity"))?){v_slots_190.get()}else{Null}})?};
return Ok(v_slots_190.get());
}
Ok(U)
}
// GearHubRy6601HidClient_requireVisibleWireSlot @ 411
fn v_GearHubRy6601HidClient_requireVisibleWireSlot_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_uiIndex_192=Cell::new(U);
let v_stages_193=Cell::new(U);
let v_profile_194=Cell::new(U);
store(&v_uiIndex_192,arg(args,0));
store(&v_stages_193,arg(args,1));
store(&v_profile_194,arg(args,2));
{
let v_slots_195=Cell::new(U);
let v_wireSlot_196=Cell::new(U);
store(&v_slots_195,c.method(this,S("visibleSlotsFor"),&[v_stages_193.get(),v_profile_194.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_uiIndex_192.get()])?));if !c.truth(left){B(c.cmp(v_uiIndex_192.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_uiIndex_192.get(),c.get(v_slots_195.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI stage index "),v_uiIndex_192.get(),S(" is out of range for "),c.get(v_slots_195.get(),S("length"))?,S(" visible stage(s).")])])?);
}}
store(&v_wireSlot_196,c.get(v_slots_195.get(),v_uiIndex_192.get())?);
if c.truth({let left=B(c.cmp(v_wireSlot_196.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_wireSlot_196.get(),c.get(v_stages_193.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 mapped DPI wire slot "),v_wireSlot_196.get(),S(" is out of range.")])])?);
}}
return Ok(v_wireSlot_196.get());
}
Ok(U)
}
// callback @ 474
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_220=Cell::new(U);
store(&v_index_220,arg(args,0));
Ok(B(c.cmp(v_index_220.get(),D(0.0))>=0.0))
}
// callback @ 473
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_222=Cell::new(U);
let v_index_223=Cell::new(U);
store(&v_stage_222,arg(args,0));
store(&v_index_223,arg(args,1));
Ok({if c.truth({let left=B(!c.eq(c.get(v_stage_222.get(),S("x"))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_stage_222.get(),S("y"))?,D(0.0)))}else{left}}){v_index_223.get()}else{D(-c.num(D(1.0)))}})
}
// callback @ 477
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_206=caps[0];
let v_index_226=Cell::new(U);
store(&v_index_226,arg(args,0));
Ok(c.get(c.get(c.val(v_dpi_206),S("stages"))?,v_index_226.get())?)
}
// callback @ 533
fn v_callback_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_231=Cell::new(U);
store(&v_stage_231,arg(args,0));
Ok(c.get(v_stage_231.get(),S("x"))?)
}
// callback @ 534
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_233=Cell::new(U);
store(&v_stage_233,arg(args,0));
Ok(c.concat(&[S("#"),c.method(c.method(D((c.int(c.get(v_stage_233.get(),S("rgb"))?)&c.int(D(16777215.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]))
}
// callback @ 423
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_199=Cell::new(U);
let v_connectionType_200=Cell::new(U);
let v_connectionDetail_201=Cell::new(U);
let v_identity_202=Cell::new(U);
let v_profile_203=Cell::new(U);
let v_displayName_204=Cell::new(U);
let v_allParams_205=Cell::new(U);
let v_dpi_206=c.slot(U);
let v_keyMatrix_207=Cell::new(U);
let v_activeSlotVerified_208=Cell::new(U);
let v_visibleStages_209=Cell::new(U);
let v_visibleActiveIndex_210=Cell::new(U);
let v_active_211=Cell::new(U);
let v_firmware_212=Cell::new(U);
let v_statusNote_213=Cell::new(U);
let v_buttonMappings_214=Cell::new(U);
let v_pollingNote_215=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_199,Null);
store(&v_connectionType_200,S("Wired"));
store(&v_connectionDetail_201,S("USB"));
if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){{

let _={store(&v_connectionType_200,S("Wireless"))};
let _={store(&v_connectionDetail_201,S("Bluetooth"))};
{let result=match (||->Result<Flow,V>{{

let _={store(&v_battery_199,c.wait(c.method(this,S("getBluetoothBatteryLocked"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_battery_199,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}else{if c.truth(B(c.eq(c.get(this,S("transport"))?,S("dongle")))){{
let v_status_216=Cell::new(U);
let _={store(&v_connectionType_200,S("Wireless"))};
let _={store(&v_connectionDetail_201,S("2.4 GHz"))};
store(&v_status_216,c.wait(c.method(this,S("pollStatusLocked"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_status_216.get(),S("mouseOnline"))?))){{

let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,Null)?};
return Err(c.new_(c.global("Error"),&[S("The 2.4 GHz receiver is present but no mouse is linked to it — the mouse is asleep, powered off, or switched to wired/Bluetooth mode. Move the mouse and try again.")])?);
}}
let _={store(&v_battery_199,{if c.truth({let left=B(c.cmp(c.get(v_status_216.get(),S("mouseBattery"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_status_216.get(),S("mouseBattery"))?,D(100.0))<=0.0)}else{left}}){c.get(v_status_216.get(),S("mouseBattery"))?}else{Null}})};
}}}
store(&v_identity_202,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_identity_202,c.wait(c.method(this,S("getIdentityLocked"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_identity_202,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("resolvedProfile");c.set(obj,key,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"ry6601ProfileFor")?,U,&['v_opt_217: {c.get({let optional=v_identity_202.get();if optional.nil(){break 'v_opt_217 U;}optional},S("deviceId"))?}])?)?};
store(&v_profile_203,c.get(this,S("activeProfile"))?);
store(&v_displayName_204,c.concat(&[S(""),c.get(v_profile_203.get(),S("brand"))?,S(" "),c.get(v_profile_203.get(),S("model"))?,S("")]));
store(&v_allParams_205,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
let _={let obj=this;let key=S("currentProfile");c.set(obj,key,c.get(v_allParams_205.get(),S("currentProfile"))?)?};
c.assign(v_dpi_206,c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?);
store(&v_keyMatrix_207,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_keyMatrix_207,c.wait(c.method(this,S("getKeyMatrixLocked"),&[c.get(this,S("currentProfile"))?])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_keyMatrix_207,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_activeSlotVerified_208,B(c.cmp(c.get(c.val(v_dpi_206),S("activeIndex"))?,c.get(c.get(c.val(v_dpi_206),S("stages"))?,S("length"))?)<0.0));
store(&v_visibleStages_209,c.get(c.val(v_dpi_206),S("stages"))?);
store(&v_visibleActiveIndex_210,{if c.truth(v_activeSlotVerified_208.get()){c.get(c.val(v_dpi_206),S("activeIndex"))?}else{D(0.0)}});
if c.truth(c.get(v_profile_203.get(),S("dpiStageCountIsCapacity"))?){{
let v_enabledIndices_218=Cell::new(U);
store(&v_enabledIndices_218,c.method(c.method(c.get(c.val(v_dpi_206),S("stages"))?,S("map"),&[c.func(v_callback_221,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_219,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_enabledIndices_218.get(),S("length"))?,D(0.0))>0.0)){{
let v_mappedActive_224=Cell::new(U);
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,v_enabledIndices_218.get())?};
let _={store(&v_visibleStages_209,c.method(v_enabledIndices_218.get(),S("map"),&[c.func(v_callback_225,false,Some(this),&[v_dpi_206])])?)};
store(&v_mappedActive_224,{if c.truth(v_activeSlotVerified_208.get()){c.method(v_enabledIndices_218.get(),S("indexOf"),&[c.get(c.val(v_dpi_206),S("activeIndex"))?])?}else{D(-c.num(D(1.0)))}});
if c.truth(B(c.cmp(v_mappedActive_224.get(),D(0.0))>=0.0)){{

let _={store(&v_visibleActiveIndex_210,v_mappedActive_224.get())};
}}else{{

let _={store(&v_visibleActiveIndex_210,D(0.0))};
let _={store(&v_activeSlotVerified_208,B(false))};
}}
}}else{{

let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
}}
}}else{{

let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
}}
store(&v_active_211,{let left=c.get(v_visibleStages_209.get(),v_visibleActiveIndex_210.get())?;if left.nil(){c.get(v_visibleStages_209.get(),D(0.0))?}else{left}});
store(&v_firmware_212,c.list(&{let mut v_v_227=Vec::new();v_v_227.extend(c.items({if c.truth({let left=v_identity_202.get();if c.truth(left){B(c.cmp(c.get(v_identity_202.get(),S("usbVersion"))?,D(0.0))>0.0)}else{left}}){c.list(&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"formatRy6601UsbVersion")?,U,&[c.get(v_identity_202.get(),S("usbVersion"))?])?])}else{c.list(&[])}})?);v_v_227.push(c.get(v_profile_203.get(),S("sensor"))?);v_v_227}));
store(&v_statusNote_213,{if c.truth(B(c.eq(c.get(this,S("resolvedProfile"))?,Null))){{if c.truth(v_identity_202.get()){c.concat(&[S("Unrecognized RY6601 device id "),c.get(v_identity_202.get(),S("deviceId"))?,S("; settings are read-only until verified.")])}else{S("Could not read RY6601 device id; settings are read-only.")}}}else{U}});
store(&v_buttonMappings_214,{if c.truth(v_keyMatrix_207.get()){c.method(this,S("buttonMappingsFrom"),&[v_keyMatrix_207.get(),v_profile_203.get()])?}else{U}});
store(&v_pollingNote_215,{if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){S("Updates the mouse's stored profile rate; Bluetooth operates at a lower physical report rate.")}else{U}});
return Ok({let v_obj_228=c.obj(&[]);c.set(v_obj_228,S("brand"),c.get(v_profile_203.get(),S("brand"))?)?;
c.set(v_obj_228,S("name"),v_displayName_204.get())?;
c.set(v_obj_228,S("ui"),{let v_obj_229=c.obj(&[]);c.set(v_obj_229,S("family"),S("gearhub"))?;
c.set(v_obj_229,S("settingsReady"),B(!c.eq(c.get(this,S("resolvedProfile"))?,Null)))?;
c.set(v_obj_229,S("valuesVerified"),{let left=B(!c.eq(c.get(v_allParams_205.get(),S("pollingRateHz"))?,Null));if c.truth(left){v_activeSlotVerified_208.get()}else{left}})?;
c.set(v_obj_229,S("hideMotionSync"),B(!c.truth(c.get(v_profile_203.get(),S("supportsMotionSync"))?)))?;
c.set(v_obj_229,S("defaultDisplayName"),v_displayName_204.get())?;
c.set(v_obj_229,S("sleepNote"),S("Applies the same standby timeout to both 2.4 GHz and Bluetooth."))?;
c.copy(v_obj_229,{if c.truth(v_pollingNote_215.get()){c.obj(&[(S("pollingNote"),v_pollingNote_215.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_229,{if c.truth(v_statusNote_213.get()){c.obj(&[(S("statusNote"),v_statusNote_213.get())])}else{c.obj(&[])}})?;
c.set(v_obj_229,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?),
(S("countEditable"),B(!c.eq(c.get(this,S("resolvedProfile"))?,Null))),
(S("minDpi"),c.get(v_profile_203.get(),S("minDpi"))?),
(S("maxDpi"),c.get(v_profile_203.get(),S("maxDpi"))?),
(S("stepDpi"),c.get(v_profile_203.get(),S("dpiStep"))?)]))?;v_obj_229})?;
c.set(v_obj_228,S("batteryPercent"),v_battery_199.get())?;
c.set(v_obj_228,S("batteryState"),S("Unknown"))?;
c.set(v_obj_228,S("dpi"),c.get(v_active_211.get(),S("x"))?)?;
c.set(v_obj_228,S("dpiY"),c.get(v_active_211.get(),S("y"))?)?;
c.set(v_obj_228,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_228,S("dpiStages"),c.method(v_visibleStages_209.get(),S("map"),&[c.func(v_callback_230,false,Some(this),&[])])?)?;
c.set(v_obj_228,S("dpiStageColors"),c.method(v_visibleStages_209.get(),S("map"),&[c.func(v_callback_232,false,Some(this),&[])])?)?;
c.set(v_obj_228,S("activeDpiStage"),v_visibleActiveIndex_210.get())?;
c.set(v_obj_228,S("pollingRateHz"),{let left=c.get(v_allParams_205.get(),S("pollingRateHz"))?;if left.nil(){D(1000.0)}else{left}})?;
c.set(v_obj_228,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_228,S("activeProfile"),c.get(this,S("currentProfile"))?)?;
c.set(v_obj_228,S("connectionType"),v_connectionType_200.get())?;
c.set(v_obj_228,S("connectionDetail"),v_connectionDetail_201.get())?;
c.set(v_obj_228,S("liftOffDistance"),Null)?;
c.set(v_obj_228,S("supportedLiftOffDistances"),c.list(&[]))?;
c.set(v_obj_228,S("debounceMs"),c.get(v_allParams_205.get(),S("debounceMs"))?)?;
c.set(v_obj_228,S("angleSnapping"),c.get(v_allParams_205.get(),S("angleSnapping"))?)?;
c.set(v_obj_228,S("rippleControl"),c.get(v_allParams_205.get(),S("rippleControl"))?)?;
c.set(v_obj_228,S("sleepTimeout"),{if c.truth(B(c.eq(c.get(this,S("transport"))?,S("bluetooth")))){c.get(v_allParams_205.get(),S("sleepBtSeconds"))?}else{c.get(v_allParams_205.get(),S("sleep24gSeconds"))?}})?;
c.copy(v_obj_228,{if c.truth(v_buttonMappings_214.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_214.get()),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?)])}else{c.obj(&[])}})?;
c.set(v_obj_228,S("firmware"),v_firmware_212.get())?;v_obj_228});
}
Ok(U)
}
// GearHubRy6601HidClient_readStatus @ 422
fn v_GearHubRy6601HidClient_readStatus_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_198,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 556
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_235=caps[0];


{
let v_frame_237=Cell::new(U);
let v_readback_238=Cell::new(U);
let _=c.method(this,S("requireVerifiedProfile"),&[])?;
store(&v_frame_237,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetReportRate")?,U,&[c.val(v_hz_235),c.get(this,S("supportedPollingRates"))?])?);
let _=c.wait(c.method(this,S("writeFrameLocked"),&[v_frame_237.get()])?)?;
store(&v_readback_238,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_readback_238.get(),S("pollingRateHz"))?,c.val(v_hz_235)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 polling rate write "),c.val(v_hz_235),S(" Hz was not kept (read back "),{let left=c.get(v_readback_238.get(),S("pollingRateHz"))?;if left.nil(){S("unknown")}else{left}},S(").")])])?);
}}
return Ok(c.val(v_hz_235));
}
Ok(U)
}
// GearHubRy6601HidClient_setReportRate @ 555
fn v_GearHubRy6601HidClient_setReportRate_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_235=c.slot(U);
c.assign(v_hz_235,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_236,true,Some(this),&[v_hz_235])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_setPollingRate @ 567
fn v_GearHubRy6601HidClient_setPollingRate_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_240=Cell::new(U);
store(&v_rate_240,arg(args,0));
{

return Ok(c.method(this,S("setReportRate"),&[v_rate_240.get()])?);
}
Ok(U)
}
// callback @ 571
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_242=caps[0];


{
let v_profile_244=Cell::new(U);
let v_frame_245=Cell::new(U);
let v_readback_246=Cell::new(U);
store(&v_profile_244,c.method(this,S("requireVerifiedProfile"),&[])?);
store(&v_frame_245,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetDebounce")?,U,&[c.val(v_ms_242),c.get(v_profile_244.get(),S("debounceMinMs"))?,c.get(v_profile_244.get(),S("debounceMaxMs"))?])?);
let _=c.wait(c.method(this,S("writeFrameLocked"),&[v_frame_245.get()])?)?;
store(&v_readback_246,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_readback_246.get(),S("debounceMs"))?,c.val(v_ms_242)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 debounce write "),c.val(v_ms_242),S(" ms was not kept (read back "),c.get(v_readback_246.get(),S("debounceMs"))?,S(" ms).")])])?);
}}
return Ok(c.val(v_ms_242));
}
Ok(U)
}
// GearHubRy6601HidClient_setDebounceTime @ 570
fn v_GearHubRy6601HidClient_setDebounceTime_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_242=c.slot(U);
c.assign(v_ms_242,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_243,true,Some(this),&[v_ms_242])])?);
}
Ok(U)
}
// callback @ 583
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_248=caps[0];


{
let v_frame24g_250=Cell::new(U);
let v_frameBt_251=Cell::new(U);
let v_readback_252=Cell::new(U);
let _=c.method(this,S("requireVerifiedProfile"),&[])?;
store(&v_frame24g_250,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetSleep24g")?,U,&[c.val(v_seconds_248)])?);
store(&v_frameBt_251,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetSleepBt")?,U,&[c.val(v_seconds_248)])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("writeFrameLocked"),&[v_frame24g_250.get()])?)?;
let _=c.wait(c.method(this,S("writeFrameLocked"),&[v_frameBt_251.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_writeError_253=Cell::new(U);store(&v_writeError_253,caught);{
let v_reason_254=Cell::new(U);
let v_readback_255=Cell::new(U);
store(&v_reason_254,{if c.truth(B(c.is_a(v_writeError_253.get(),c.global("Error")))){c.get(v_writeError_253.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_writeError_253.get()])?}});
store(&v_readback_255,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_readback_255,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 sleep timeout write ("),c.val(v_seconds_248),S(" s) failed ("),v_reason_254.get(),S("); current 2.4 GHz and Bluetooth timer state is unknown.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
if c.truth(B(!c.eq(c.get(v_readback_255.get(),S("sleep24gSeconds"))?,c.get(v_readback_255.get(),S("sleepBtSeconds"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 sleep timeout write ("),c.val(v_seconds_248),S(" s) partially applied ("),v_reason_254.get(),S("; read back 2.4G="),c.get(v_readback_255.get(),S("sleep24gSeconds"))?,S(" s, BT="),c.get(v_readback_255.get(),S("sleepBtSeconds"))?,S(" s).")])])?);
}}
return Err(v_writeError_253.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_readback_252,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
if c.truth({let left=B(!c.eq(c.get(v_readback_252.get(),S("sleep24gSeconds"))?,c.val(v_seconds_248)));if !c.truth(left){B(!c.eq(c.get(v_readback_252.get(),S("sleepBtSeconds"))?,c.val(v_seconds_248)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 sleep timeout write "),c.val(v_seconds_248),S(" s was not kept (read back 2.4G="),c.get(v_readback_252.get(),S("sleep24gSeconds"))?,S(" s, BT="),c.get(v_readback_252.get(),S("sleepBtSeconds"))?,S(" s).")])])?);
}}
return Ok(c.val(v_seconds_248));
}
Ok(U)
}
// GearHubRy6601HidClient_setSleepTimeout @ 582
fn v_GearHubRy6601HidClient_setSleepTimeout_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_248=c.slot(U);
c.assign(v_seconds_248,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_249,true,Some(this),&[v_seconds_248])])?);
}
Ok(U)
}
// callback @ 613
fn v_callback_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_257=caps[0];


{
let v_readback_259=Cell::new(U);
let _=c.method(this,S("requireVerifiedProfile"),&[])?;
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetAngleSnapping")?,U,&[c.val(v_enabled_257)])?])?)?;
store(&v_readback_259,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_readback_259.get(),S("angleSnapping"))?,c.val(v_enabled_257)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 angle snapping write ("),c.val(v_enabled_257),S(") was not kept.")])])?);
}}
return Ok(c.val(v_enabled_257));
}
Ok(U)
}
// GearHubRy6601HidClient_setAngleSnapping @ 612
fn v_GearHubRy6601HidClient_setAngleSnapping_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_257=c.slot(U);
c.assign(v_enabled_257,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_258,true,Some(this),&[v_enabled_257])])?);
}
Ok(U)
}
// callback @ 624
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_261=caps[0];


{
let v_readback_263=Cell::new(U);
let _=c.method(this,S("requireVerifiedProfile"),&[])?;
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetRippleControl")?,U,&[c.val(v_enabled_261)])?])?)?;
store(&v_readback_263,c.wait(c.method(this,S("getAllParamsLocked"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_readback_263.get(),S("rippleControl"))?,c.val(v_enabled_261)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 ripple control write ("),c.val(v_enabled_261),S(") was not kept.")])])?);
}}
return Ok(c.val(v_enabled_261));
}
Ok(U)
}
// GearHubRy6601HidClient_setRippleControl @ 623
fn v_GearHubRy6601HidClient_setRippleControl_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_261=c.slot(U);
c.assign(v_enabled_261,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_262,true,Some(this),&[v_enabled_261])])?);
}
Ok(U)
}
// callback @ 636
fn v_callback_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minDpi_268=caps[0];
let v_maxDpi_269=caps[1];
let v_dpiStep_270=caps[2];
let v_value_273=Cell::new(U);
store(&v_value_273,arg(args,0));
Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_value_273.get()])?;if c.truth(left){B(c.cmp(v_value_273.get(),c.val(v_minDpi_268))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_value_273.get(),c.val(v_maxDpi_269))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_value_273.get())-c.num(c.val(v_minDpi_268))))%c.num(c.val(v_dpiStep_270))),D(0.0)))}else{left}})
}
// GearHubRy6601HidClient_validateDpiPair @ 634
fn v_GearHubRy6601HidClient_validateDpiPair_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_265=Cell::new(U);
let v_y_266=Cell::new(U);
let v_profile_267=Cell::new(U);
store(&v_x_265,arg(args,0));
store(&v_y_266,arg(args,1));
store(&v_profile_267,arg(args,2));
{
let v_minDpi_268=c.slot(U);
let v_maxDpi_269=c.slot(U);
let v_dpiStep_270=c.slot(U);
let v_v_271=v_profile_267.get();c.assign(v_minDpi_268,c.get(v_v_271,S("minDpi"))?);c.assign(v_maxDpi_269,c.get(v_v_271,S("maxDpi"))?);c.assign(v_dpiStep_270,c.get(v_v_271,S("dpiStep"))?);
if c.truth(B(!c.truth(c.method(c.list(&[v_x_265.get(),v_y_266.get()]),S("every"),&[c.func(v_callback_272,false,Some(this),&[v_minDpi_268,v_maxDpi_269,v_dpiStep_270])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI must be "),c.val(v_minDpi_268),S(".."),c.val(v_maxDpi_269),S(" in "),c.val(v_dpiStep_270),S(" DPI steps.")])])?);
}}
}
Ok(U)
}
// callback @ 650
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_279=caps[0];
let v_x_275=caps[1];
let v_y_276=caps[2];
let v_stage_284=Cell::new(U);
let v_i_285=Cell::new(U);
store(&v_stage_284,arg(args,0));
store(&v_i_285,arg(args,1));
Ok({if c.truth(B(c.eq(v_i_285.get(),c.val(v_target_279)))){{let v_obj_286=c.obj(&[]);c.copy(v_obj_286,v_stage_284.get())?;
c.set(v_obj_286,S("x"),c.val(v_x_275))?;
c.set(v_obj_286,S("y"),c.val(v_y_276))?;v_obj_286}}else{v_stage_284.get()}})
}
// GearHubRy6601HidClient_writeDpiSlotLocked @ 643
fn v_GearHubRy6601HidClient_writeDpiSlotLocked_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_275=c.slot(U);
let v_y_276=c.slot(U);
let v_stages_277=Cell::new(U);
let v_activeIndex_278=Cell::new(U);
let v_target_279=c.slot(U);
c.assign(v_x_275,arg(args,0));
c.assign(v_y_276,arg(args,1));
store(&v_stages_277,arg(args,2));
store(&v_activeIndex_278,arg(args,3));
c.assign(v_target_279,arg(args,4));
{
let v_updated_280=Cell::new(U);
let v_readback_281=Cell::new(U);
let v_confirmed_282=Cell::new(U);
if c.truth(B(c.cmp(v_activeIndex_278.get(),c.get(v_stages_277.get(),S("length"))?)>=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 GET_DPI reported invalid active stage "),v_activeIndex_278.get(),S(" for "),c.get(v_stages_277.get(),S("length"))?,S(" slots.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_target_279)])?));if !c.truth(left){B(c.cmp(c.val(v_target_279),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_target_279),c.get(v_stages_277.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI wire slot "),c.val(v_target_279),S(" is out of range for "),c.get(v_stages_277.get(),S("length"))?,S(" slots.")])])?);
}}
store(&v_updated_280,c.method(v_stages_277.get(),S("map"),&[c.func(v_callback_283,false,Some(this),&[v_target_279,v_x_275,v_y_276])])?);
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetDpi")?,U,&[c.get(this,S("currentProfile"))?,v_activeIndex_278.get(),v_updated_280.get()])?])?)?;
store(&v_readback_281,c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?);
store(&v_confirmed_282,c.get(c.get(v_readback_281.get(),S("stages"))?,c.val(v_target_279))?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_282.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_282.get(),S("x"))?,c.val(v_x_275)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_282.get(),S("y"))?,c.val(v_y_276)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI write ("),c.val(v_x_275),S("x"),c.val(v_y_276),S(") for slot "),c.val(v_target_279),S(" was not kept (read back "),'v_opt_287: {c.get({let optional=v_confirmed_282.get();if optional.nil(){break 'v_opt_287 U;}optional},S("x"))?},S("x"),'v_opt_288: {c.get({let optional=v_confirmed_282.get();if optional.nil(){break 'v_opt_288 U;}optional},S("y"))?},S(").")])])?);
}}
return Ok(c.val(v_x_275));
}
Ok(U)
}
// GearHubRy6601HidClient_setVisibleDpiStageLocked @ 659
fn v_GearHubRy6601HidClient_setVisibleDpiStageLocked_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_290=Cell::new(U);
let v_y_291=Cell::new(U);
let v_uiIndex_292=Cell::new(U);
store(&v_x_290,arg(args,0));
store(&v_y_291,arg(args,1));
store(&v_uiIndex_292,arg(args,2));
{
let v_profile_293=Cell::new(U);
let v_stages_294=Cell::new(U);
let v_activeIndex_295=Cell::new(U);
let v_target_296=Cell::new(U);
store(&v_profile_293,c.method(this,S("requireVerifiedProfile"),&[])?);
let _=c.method(this,S("validateDpiPair"),&[v_x_290.get(),v_y_291.get(),v_profile_293.get()])?;
let v_v_297=c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?;store(&v_stages_294,c.get(v_v_297,S("stages"))?);store(&v_activeIndex_295,c.get(v_v_297,S("activeIndex"))?);
store(&v_target_296,c.method(this,S("requireVisibleWireSlot"),&[v_uiIndex_292.get(),v_stages_294.get(),v_profile_293.get()])?);
return Ok(c.method(this,S("writeDpiSlotLocked"),&[v_x_290.get(),v_y_291.get(),v_stages_294.get(),v_activeIndex_295.get(),v_target_296.get()])?);
}
Ok(U)
}
// callback @ 667
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_x_299=caps[0];
let v_y_300=caps[1];
let v_index_301=caps[2];


Ok(c.method(this,S("setVisibleDpiStageLocked"),&[c.val(v_x_299),c.val(v_y_300),c.val(v_index_301)])?)
}
// GearHubRy6601HidClient_setDpiForStage @ 666
fn v_GearHubRy6601HidClient_setDpiForStage_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_299=c.slot(U);
let v_y_300=c.slot(U);
let v_index_301=c.slot(U);
c.assign(v_x_299,arg(args,0));
c.assign(v_y_300,arg(args,1));
c.assign(v_index_301,arg(args,2));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_302,false,Some(this),&[v_x_299,v_y_300,v_index_301])])?);
}
Ok(U)
}
// callback @ 670
fn v_callback_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_305=caps[0];
let v_stage_304=caps[1];


Ok(c.method(this,S("setVisibleDpiStageLocked"),&[c.val(v_dpi_305),c.val(v_dpi_305),c.val(v_stage_304)])?)
}
// GearHubRy6601HidClient_setDpiStageValue @ 669
fn v_GearHubRy6601HidClient_setDpiStageValue_303(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_304=c.slot(U);
let v_dpi_305=c.slot(U);
c.assign(v_stage_304,arg(args,0));
c.assign(v_dpi_305,arg(args,1));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_306,false,Some(this),&[v_dpi_305,v_stage_304])])?);
}
Ok(U)
}
// callback @ 673
fn v_callback_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_308=caps[0];
let v_dpiY_309=caps[1];


{
let v_profile_312=Cell::new(U);
let v_stages_313=Cell::new(U);
let v_activeIndex_314=Cell::new(U);
store(&v_profile_312,c.method(this,S("requireVerifiedProfile"),&[])?);
let _=c.method(this,S("validateDpiPair"),&[c.val(v_dpi_308),c.val(v_dpiY_309),v_profile_312.get()])?;
let v_v_315=c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?;store(&v_stages_313,c.get(v_v_315,S("stages"))?);store(&v_activeIndex_314,c.get(v_v_315,S("activeIndex"))?);
return Ok(c.method(this,S("writeDpiSlotLocked"),&[c.val(v_dpi_308),c.val(v_dpiY_309),v_stages_313.get(),v_activeIndex_314.get(),v_activeIndex_314.get()])?);
}
Ok(U)
}
// GearHubRy6601HidClient_setDpi @ 672
fn v_GearHubRy6601HidClient_setDpi_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_308=c.slot(U);
let v_dpiY_309=c.slot(U);
c.assign(v_dpi_308,arg(args,0));
let v_v_310=arg(args,1);c.assign(v_dpiY_309,if v_v_310.undef(){c.val(v_dpi_308)}else{v_v_310});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_311,true,Some(this),&[v_dpi_308,v_dpiY_309])])?);
}
Ok(U)
}
// callback @ 692
fn v_callback_329(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_325=caps[0];
let v_rgb_322=caps[1];
let v_stage_330=Cell::new(U);
let v_i_331=Cell::new(U);
store(&v_stage_330,arg(args,0));
store(&v_i_331,arg(args,1));
Ok({if c.truth(B(c.eq(v_i_331.get(),c.val(v_target_325)))){{let v_obj_332=c.obj(&[]);c.copy(v_obj_332,v_stage_330.get())?;
c.set(v_obj_332,S("rgb"),c.val(v_rgb_322))?;v_obj_332}}else{v_stage_330.get()}})
}
// callback @ 681
fn v_callback_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_318=caps[0];
let v_index_317=caps[1];


{
let v_profile_320=Cell::new(U);
let v_match_321=Cell::new(U);
let v_rgb_322=c.slot(U);
let v_stages_323=Cell::new(U);
let v_activeIndex_324=Cell::new(U);
let v_target_325=c.slot(U);
let v_updated_326=Cell::new(U);
let v_readback_327=Cell::new(U);
store(&v_profile_320,c.method(this,S("requireVerifiedProfile"),&[])?);
store(&v_match_321,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.val(v_color_318)])?);
if c.truth(B(!c.truth(v_match_321.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid DPI stage colour \""),c.val(v_color_318),S("\".")])])?);}
c.assign(v_rgb_322,D((c.int(c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_321.get(),D(1.0))?,D(16.0)])?)&c.int(D(16777215.0)))as f64));
let v_v_328=c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?;store(&v_stages_323,c.get(v_v_328,S("stages"))?);store(&v_activeIndex_324,c.get(v_v_328,S("activeIndex"))?);
if c.truth(B(c.cmp(v_activeIndex_324.get(),c.get(v_stages_323.get(),S("length"))?)>=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 GET_DPI reported invalid active stage "),v_activeIndex_324.get(),S(" for "),c.get(v_stages_323.get(),S("length"))?,S(" slots.")])])?);
}}
c.assign(v_target_325,c.method(this,S("requireVisibleWireSlot"),&[c.val(v_index_317),v_stages_323.get(),v_profile_320.get()])?);
store(&v_updated_326,c.method(v_stages_323.get(),S("map"),&[c.func(v_callback_329,false,Some(this),&[v_target_325,v_rgb_322])])?);
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetDpi")?,U,&[c.get(this,S("currentProfile"))?,v_activeIndex_324.get(),v_updated_326.get()])?])?)?;
store(&v_readback_327,c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?);
if c.truth(B(!c.eq('v_opt_333: {c.get({let optional=c.get(c.get(v_readback_327.get(),S("stages"))?,c.val(v_target_325))?;if optional.nil(){break 'v_opt_333 U;}optional},S("rgb"))?},c.val(v_rgb_322)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI colour write for slot "),c.val(v_target_325),S(" was not kept.")])])?);
}}
return Ok(c.concat(&[S("#"),c.method(c.method(c.val(v_rgb_322),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]));
}
Ok(U)
}
// GearHubRy6601HidClient_setDpiStageColor @ 680
fn v_GearHubRy6601HidClient_setDpiStageColor_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_317=c.slot(U);
let v_color_318=c.slot(U);
c.assign(v_index_317,arg(args,0));
c.assign(v_color_318,arg(args,1));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_319,true,Some(this),&[v_color_318,v_index_317])])?);
}
Ok(U)
}
// callback @ 702
fn v_callback_336(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_335=caps[0];


{
let v_profile_337=Cell::new(U);
let v_stages_338=Cell::new(U);
let v_slots_339=Cell::new(U);
let v_clampedUi_340=Cell::new(U);
let v_target_341=Cell::new(U);
let v_readback_342=Cell::new(U);
store(&v_profile_337,c.method(this,S("requireVerifiedProfile"),&[])?);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_index_335)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 active DPI stage index must be an integer (got "),c.val(v_index_335),S(").")])])?);
}}
let v_v_343=c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?;store(&v_stages_338,c.get(v_v_343,S("stages"))?);
store(&v_slots_339,c.method(this,S("visibleSlotsFor"),&[v_stages_338.get(),v_profile_337.get()])?);
store(&v_clampedUi_340,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.val(v_index_335),D(c.num(c.get(v_slots_339.get(),S("length"))?)-c.num(D(1.0)))])?])?);
store(&v_target_341,c.get(v_slots_339.get(),v_clampedUi_340.get())?);
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetDpi")?,U,&[c.get(this,S("currentProfile"))?,v_target_341.get(),v_stages_338.get()])?])?)?;
store(&v_readback_342,c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?);
if c.truth(B(!c.eq(c.get(v_readback_342.get(),S("activeIndex"))?,v_target_341.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 active DPI stage write ("),v_target_341.get(),S(") was not kept (read back "),c.get(v_readback_342.get(),S("activeIndex"))?,S(").")])])?);
}}
return Ok(v_clampedUi_340.get());
}
Ok(U)
}
// GearHubRy6601HidClient_setActiveDpiStage @ 701
fn v_GearHubRy6601HidClient_setActiveDpiStage_334(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_335=c.slot(U);
c.assign(v_index_335,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_336,true,Some(this),&[v_index_335])])?);
}
Ok(U)
}
// callback @ 731
fn v_callback_358(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_359=Cell::new(U);
store(&v_index_359,arg(args,0));
Ok(B(c.cmp(v_index_359.get(),D(0.0))>=0.0))
}
// callback @ 730
fn v_callback_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_361=Cell::new(U);
let v_index_362=Cell::new(U);
store(&v_stage_361,arg(args,0));
store(&v_index_362,arg(args,1));
Ok({if c.truth({let left=B(!c.eq(c.get(v_stage_361.get(),S("x"))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_stage_361.get(),S("y"))?,D(0.0)))}else{left}}){v_index_362.get()}else{D(-c.num(D(1.0)))}})
}
// callback @ 732
fn v_callback_363(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stages_347=caps[0];
let v_index_364=Cell::new(U);
store(&v_index_364,arg(args,0));
Ok(c.get(c.val(v_stages_347),v_index_364.get())?)
}
// callback @ 736
fn v_callback_365(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_345=caps[0];
let v_enabled_350=caps[1];
let v_seed_351=caps[2];
let v_stage_366=Cell::new(U);
let v_index_367=Cell::new(U);
store(&v_stage_366,arg(args,0));
store(&v_index_367,arg(args,1));
{

if c.truth(B(c.cmp(v_index_367.get(),c.val(v_count_345))<0.0)){{
let v_src_368=Cell::new(U);
store(&v_src_368,{if c.truth(B(c.cmp(v_index_367.get(),c.get(c.val(v_enabled_350),S("length"))?)<0.0)){c.get(c.val(v_enabled_350),v_index_367.get())?}else{c.val(v_seed_351)}});
return Ok(c.obj(&[(S("x"),c.get(v_src_368.get(),S("x"))?),
(S("y"),c.get(v_src_368.get(),S("y"))?),
(S("rgb"),c.get(v_stage_366.get(),S("rgb"))?)]));
}}
return Ok(c.obj(&[(S("x"),D(0.0)),
(S("y"),D(0.0)),
(S("rgb"),c.get(v_stage_366.get(),S("rgb"))?)]));
}
Ok(U)
}
// callback @ 746
fn v_callback_369(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_370=Cell::new(U);
store(&v_stage_370,arg(args,0));
Ok({let left=B(!c.eq(c.get(v_stage_370.get(),S("x"))?,D(0.0)));if !c.truth(left){B(!c.eq(c.get(v_stage_370.get(),S("y"))?,D(0.0)))}else{left}})
}
// callback @ 750
fn v_callback_371(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___372=Cell::new(U);
let v_index_373=Cell::new(U);
store(&v___372,arg(args,0));
store(&v_index_373,arg(args,1));
Ok(v_index_373.get())
}
// callback @ 720
fn v_callback_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_345=caps[0];


{
let v_stages_347=c.slot(U);
let v_activeIndex_348=Cell::new(U);
let v_enabledIndices_349=Cell::new(U);
let v_enabled_350=c.slot(U);
let v_seed_351=c.slot(U);
let v_activeUi_352=Cell::new(U);
let v_nextActive_353=Cell::new(U);
let v_updated_354=Cell::new(U);
let v_readback_355=Cell::new(U);
let v_readbackEnabled_356=Cell::new(U);
let _=c.method(this,S("requireVerifiedProfile"),&[])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_345)])?));if !c.truth(left){B(c.cmp(c.val(v_count_345),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_345),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI stage count must be an integer between 1 and "),c.load("m_gearhub_index",super::m_gearhub_index::init,"GEARHUB_MAX_DPI_STAGES")?,S(".")])])?);
}}
let v_v_357=c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?;c.assign(v_stages_347,c.get(v_v_357,S("stages"))?);store(&v_activeIndex_348,c.get(v_v_357,S("activeIndex"))?);
if c.truth(B(c.cmp(v_activeIndex_348.get(),c.get(c.val(v_stages_347),S("length"))?)>=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 GET_DPI reported invalid active stage "),v_activeIndex_348.get(),S(" for "),c.get(c.val(v_stages_347),S("length"))?,S(" slots.")])])?);
}}
store(&v_enabledIndices_349,c.method(c.method(c.val(v_stages_347),S("map"),&[c.func(v_callback_360,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_358,false,Some(this),&[])])?);
c.assign(v_enabled_350,c.method(v_enabledIndices_349.get(),S("map"),&[c.func(v_callback_363,false,Some(this),&[v_stages_347])])?);
c.assign(v_seed_351,{let left=c.method(c.val(v_enabled_350),S("at"),&[D(-c.num(D(1.0)))])?;if left.nil(){c.obj(&[(S("x"),D(800.0)),
(S("y"),D(800.0)),
(S("rgb"),D(0.0))])}else{left}});
store(&v_activeUi_352,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(v_enabledIndices_349.get(),S("indexOf"),&[v_activeIndex_348.get()])?])?);
store(&v_nextActive_353,c.method(c.global("Math"),S("min"),&[v_activeUi_352.get(),D(c.num(c.val(v_count_345))-c.num(D(1.0)))])?);
store(&v_updated_354,c.method(c.val(v_stages_347),S("map"),&[c.func(v_callback_365,false,Some(this),&[v_count_345,v_enabled_350,v_seed_351])])?);
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetDpi")?,U,&[c.get(this,S("currentProfile"))?,v_nextActive_353.get(),v_updated_354.get()])?])?)?;
store(&v_readback_355,c.wait(c.method(this,S("getDpiLocked"),&[c.get(this,S("currentProfile"))?])?)?);
store(&v_readbackEnabled_356,c.get(c.method(c.get(v_readback_355.get(),S("stages"))?,S("filter"),&[c.func(v_callback_369,false,Some(this),&[])])?,S("length"))?);
if c.truth({let left=B(!c.eq(v_readbackEnabled_356.get(),c.val(v_count_345)));if !c.truth(left){B(!c.eq(c.get(v_readback_355.get(),S("activeIndex"))?,v_nextActive_353.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 DPI stage count write ("),c.val(v_count_345),S(") was not kept (read back "),v_readbackEnabled_356.get(),S(" stages, active "),c.get(v_readback_355.get(),S("activeIndex"))?,S(").")])])?);
}}
let _={let obj=this;let key=S("visibleDpiSlots");c.set(obj,key,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_count_345))]),c.func(v_callback_371,false,Some(this),&[])])?)?};
return Ok(c.val(v_count_345));
}
Ok(U)
}
// GearHubRy6601HidClient_setDpiStageCount @ 719
fn v_GearHubRy6601HidClient_setDpiStageCount_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_345=c.slot(U);
c.assign(v_count_345,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_346,true,Some(this),&[v_count_345])])?);
}
Ok(U)
}
// callback @ 757
fn v_callback_384(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_375=caps[0];
let v_b_385=Cell::new(U);
store(&v_b_385,arg(args,0));
Ok(B(c.eq(c.get(v_b_385.get(),S("name"))?,c.val(v_button_375))))
}
// callback @ 766
fn v_callback_386(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_readback_381=caps[0];
let v_offset_382=caps[1];
let v_byte_387=Cell::new(U);
let v_i_388=Cell::new(U);
store(&v_byte_387,arg(args,0));
store(&v_i_388,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_readback_381),c.add(c.val(v_offset_382),v_i_388.get()))?,v_byte_387.get())))
}
// callback @ 755
fn v_callback_377(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_375=caps[0];
let v_action_376=caps[1];


{
let v_profile_378=Cell::new(U);
let v_target_379=Cell::new(U);
let v_value_380=Cell::new(U);
let v_readback_381=c.slot(U);
let v_offset_382=c.slot(U);
let v_confirmed_383=Cell::new(U);
store(&v_profile_378,c.method(this,S("requireVerifiedProfile"),&[])?);
store(&v_target_379,c.method(c.get(v_profile_378.get(),S("buttons"))?,S("find"),&[c.func(v_callback_384,false,Some(this),&[v_button_375])])?);
if c.truth(B(!c.truth(v_target_379.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button \""),c.val(v_button_375),S("\".")])])?);}
store(&v_value_380,c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601ButtonAction")?,U,&[c.val(v_action_376)])?);
if c.truth(B(!c.truth(v_value_380.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported button action \""),c.val(v_action_376),S("\".")])])?);}
let _=c.wait(c.method(this,S("writeFrameLocked"),&[c.call(c.load("m_gearhub_ry6601",super::m_gearhub_ry6601::init,"encodeRy6601SetKey")?,U,&[c.get(v_target_379.get(),S("slot"))?,v_value_380.get()])?])?)?;
c.assign(v_readback_381,c.wait(c.method(this,S("getKeyMatrixLocked"),&[c.get(this,S("currentProfile"))?])?)?);
c.assign(v_offset_382,D(c.num(c.get(v_target_379.get(),S("slot"))?)*c.num(D(4.0))));
store(&v_confirmed_383,c.method(v_value_380.get(),S("every"),&[c.func(v_callback_386,false,Some(this),&[v_readback_381,v_offset_382])])?);
if c.truth(B(!c.truth(v_confirmed_383.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("RY6601 button mapping write for \""),c.val(v_button_375),S("\" (slot "),c.get(v_target_379.get(),S("slot"))?,S(") was not kept.")])])?);
}}
}
Ok(U)
}
// GearHubRy6601HidClient_setButtonMapping @ 754
fn v_GearHubRy6601HidClient_setButtonMapping_374(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_375=c.slot(U);
let v_action_376=c.slot(U);
c.assign(v_button_375,arg(args,0));
c.assign(v_action_376,arg(args,1));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_377,true,Some(this),&[v_button_375,v_action_376])])?);
}
Ok(U)
}
// GearHubRy6601HidClient_fields @ 0
fn v_GearHubRy6601HidClient_fields_389(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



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
