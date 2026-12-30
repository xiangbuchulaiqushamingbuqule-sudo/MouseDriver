// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/vgn/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_vgn_hid","VGN_VENDOR_ID",D(13652.0));
c.define("m_drivers_vgn_hid","VGN_RECEIVER_PID",D(64342.0));
c.define("m_drivers_vgn_hid","VGN_WIRED_PID",D(64343.0));
c.define("m_drivers_vgn_hid","RESPONSE_TIMEOUT_MS",D(700.0));
c.define("m_drivers_vgn_hid","SUPPORTED_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_vgn_hid","VgnF2HidClient",{let class=c.class("VgnF2HidClient",U,c.func(v_VgnF2HidClient_fields_123,false,None,&[]),c.func(v_VgnF2HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_VgnF2HidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_VgnF2HidClient_pollIntervalMs_11,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_VgnF2HidClient_isWirelessPath_12,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_VgnF2HidClient_getDpiOptions_13,false,None,&[])),
(false,false,"open",c.func(v_VgnF2HidClient_open_17,true,None,&[])),
(false,false,"readStatus",c.func(v_VgnF2HidClient_readStatus_18,true,None,&[])),
(false,false,"setDpi",c.func(v_VgnF2HidClient_setDpi_34,true,None,&[])),
(false,false,"setPollingRate",c.func(v_VgnF2HidClient_setPollingRate_40,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_VgnF2HidClient_setLiftOffDistance_43,true,None,&[])),
(false,false,"setMotionSync",c.func(v_VgnF2HidClient_setMotionSync_47,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_VgnF2HidClient_setAngleSnapping_49,true,None,&[])),
(false,false,"setRippleControl",c.func(v_VgnF2HidClient_setRippleControl_51,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_VgnF2HidClient_setPerformanceMode_53,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_VgnF2HidClient_setDebounceTime_55,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_VgnF2HidClient_setSleepTimeout_57,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_VgnF2HidClient_setButtonMapping_59,true,None,&[])),
(false,false,"close",c.func(v_VgnF2HidClient_close_69,true,None,&[])),
(false,false,"setBoolean",c.func(v_VgnF2HidClient_setBoolean_70,true,None,&[])),
(false,false,"readProfile",c.func(v_VgnF2HidClient_readProfile_73,true,None,&[])),
(false,false,"readPaced",c.func(v_VgnF2HidClient_readPaced_82,true,None,&[])),
(false,false,"read",c.func(v_VgnF2HidClient_read_88,true,None,&[])),
(false,false,"writeScalar",c.func(v_VgnF2HidClient_writeScalar_93,true,None,&[])),
(false,false,"write",c.func(v_VgnF2HidClient_write_98,true,None,&[])),
(false,false,"transact",c.func(v_VgnF2HidClient_transact_102,true,None,&[])),
(false,false,"version",c.func(v_VgnF2HidClient_version_113,false,None,&[])),
(false,false,"failWaiter",c.func(v_VgnF2HidClient_failWaiter_115,false,None,&[])),
(true,false,"reportLength",c.func(v_VgnF2HidClient_reportLength_118,false,None,&[]))]);class});
Ok(U)
}
// VgnF2HidClient_constructor @ 22
fn v_VgnF2HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 31
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_8=Cell::new(U);
store(&v_report_8,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_8.get(),S("reportId"))?,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_8.get()])?,D(16.0)))}else{left}})
}
// callback @ 32
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_10.get()])?,D(16.0)))}else{left}})
}
// callback @ 30
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,D(65282.0)));if c.truth(left){c.method(c.get(v_collection_6.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_6.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}})
}
// VgnF2HidClient_isSupported @ 25
fn v_VgnF2HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VGN_VENDOR_ID")?))){return Ok(B(false));}
if c.truth({let left=B(!c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VGN_RECEIVER_PID")?));if c.truth(left){B(!c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VGN_WIRED_PID")?))}else{left}}){return Ok(B(false));}
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// VgnF2HidClient_pollIntervalMs @ 34
fn v_VgnF2HidClient_pollIntervalMs_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// VgnF2HidClient_isWirelessPath @ 37
fn v_VgnF2HidClient_isWirelessPath_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"VGN_RECEIVER_PID")?)));
}
Ok(U)
}
// VgnF2HidClient_getDpiOptions @ 40
fn v_VgnF2HidClient_getDpiOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_14=Cell::new(U);
store(&v_values_14,c.list(&[]));
{let v_dpi_16=Cell::new(U);store(&v_dpi_16,D(50.0));'v_loop_15: while c.truth(B(c.cmp(v_dpi_16.get(),D(26000.0))<=0.0)){c.step()?;'v_loop_15_next: {let _=c.method(v_values_14.get(),S("push"),&[v_dpi_16.get()])?;}let _={let old=v_dpi_16.get();let new=c.add(old,D(50.0));store(&v_dpi_16,new);new};}}
return Ok(v_values_14.get());
}
Ok(U)
}
// VgnF2HidClient_open @ 46
fn v_VgnF2HidClient_open_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 58
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 58
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_29=Cell::new(U);
let v_length_30=Cell::new(U);
store(&v_address_29,arg(args,0));
store(&v_length_30,arg(args,1));
Ok(c.method(this,S("readPaced"),&[v_address_29.get(),v_length_30.get()])?)
}
// VgnF2HidClient_readStatus @ 52
fn v_VgnF2HidClient_readStatus_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_batteryResponse_19=Cell::new(U);
let v_firmwareResponse_20=Cell::new(U);
let v_profile_21=Cell::new(U);
let v_keys_22=Cell::new(U);
let v_battery_23=Cell::new(U);
let v_settings_24=Cell::new(U);
let v_firmware_25=Cell::new(U);
let v_wireless_26=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_batteryResponse_19,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildSimplePayload")?,U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("battery"))?])?])?)?);
store(&v_firmwareResponse_20,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildSimplePayload")?,U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("firmware"))?])?])?)?);
store(&v_profile_21,c.wait(c.method(this,S("readProfile"),&[])?)?);
store(&v_keys_22,c.wait(c.method(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionReadKeyTable")?,U,&[c.func(v_callback_28,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_27,false,Some(this),&[])])?)?);
store(&v_battery_23,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnParseBattery")?,U,&[v_batteryResponse_19.get()])?);
store(&v_settings_24,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeProfile")?,U,&[v_profile_21.get()])?);
store(&v_firmware_25,c.method(this,S("version"),&[v_firmwareResponse_20.get()])?);
store(&v_wireless_26,c.method(this,S("isWirelessPath"),&[])?);
return Ok({let v_obj_31=c.obj(&[]);c.set(v_obj_31,S("brand"),S("VGN"))?;
c.set(v_obj_31,S("name"),S("VGN Dragonfly F2 Master+"))?;
c.set(v_obj_31,S("batteryPercent"),{let left='v_opt_32: {c.get({let optional=v_battery_23.get();if optional.nil(){break 'v_opt_32 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_31,S("batteryVoltageMv"),{let left='v_opt_33: {c.get({let optional=v_battery_23.get();if optional.nil(){break 'v_opt_33 U;}optional},S("voltageMv"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_31,S("batteryState"),{if c.truth(v_battery_23.get()){{if c.truth(c.get(v_battery_23.get(),S("charging"))?){{if c.truth(B(c.cmp(c.get(v_battery_23.get(),S("percent"))?,D(99.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_31,S("dpi"),c.get(v_settings_24.get(),S("dpi"))?)?;
c.set(v_obj_31,S("pollingRateHz"),c.get(v_settings_24.get(),S("pollingRateHz"))?)?;
c.set(v_obj_31,S("supportedPollingRates"),c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"SUPPORTED_POLLING_RATES")?)?;
c.set(v_obj_31,S("activeProfile"),Null)?;
c.set(v_obj_31,S("connectionType"),{if c.truth(v_wireless_26.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_31,S("connectionDetail"),{if c.truth(v_wireless_26.get()){S("2.4 GHz receiver · 8K protocol")}else{S("USB · 8K protocol")}})?;
c.set(v_obj_31,S("motionSync"),c.get(v_settings_24.get(),S("motionSync"))?)?;
c.set(v_obj_31,S("debounceMs"),c.get(v_settings_24.get(),S("debounceMs"))?)?;
c.set(v_obj_31,S("sleepTimeout"),{if c.truth(B(c.eq(c.get(v_settings_24.get(),S("sleepTimeout"))?,Null))){Null}else{D(c.num(c.get(v_settings_24.get(),S("sleepTimeout"))?)/c.num(D(10.0)))}})?;
c.set(v_obj_31,S("angleSnapping"),c.get(v_settings_24.get(),S("angleSnapping"))?)?;
c.set(v_obj_31,S("rippleControl"),c.get(v_settings_24.get(),S("rippleControl"))?)?;
c.set(v_obj_31,S("performanceMode"),c.get(v_settings_24.get(),S("performanceMode"))?)?;
c.set(v_obj_31,S("liftOffDistance"),c.get(v_settings_24.get(),S("liftOffDistance"))?)?;
c.copy(v_obj_31,{if c.truth(v_keys_22.get()){c.obj(&[(S("buttonMappings"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeButtonMappings")?,U,&[v_keys_22.get(),D(0.0)])?),
(S("buttonOptions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)])}else{c.obj(&[])}})?;
c.set(v_obj_31,S("firmware"),{if c.truth(v_firmware_25.get()){c.list(&[c.concat(&[S("Mouse "),v_firmware_25.get(),S("")])])}else{c.list(&[])}})?;
c.set(v_obj_31,S("ui"),c.literal("{\"family\":\"vgn-f2\",\"hideUnsupportedPollingRates\":true,\"forceShowBattery\":true,\"pollingNote\":\"F2 Master+ supports 125 Hz through 8,000 Hz over its captured 8K protocol.\",\"defaultDisplayName\":\"VGN Dragonfly F2 Master+\"}")?)?;v_obj_31});
}
Ok(U)
}
// VgnF2HidClient_setDpi @ 95
fn v_VgnF2HidClient_setDpi_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_35=Cell::new(U);
store(&v_dpi_35,arg(args,0));
{
let v_profile_36=Cell::new(U);
let v_address_37=Cell::new(U);
let v_confirmed_38=Cell::new(U);
store(&v_profile_36,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?);
store(&v_address_37,c.add(c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("dpiStages"))?,D(c.num(c.get(v_profile_36.get(),S("activeDpiStage"))?)*c.num(D(4.0)))));
let _=c.wait(c.method(this,S("write"),&[v_address_37.get(),c.list(&{let mut v_v_39=Vec::new();v_v_39.extend(c.items(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnEncodeDpi")?,U,&[v_dpi_35.get()])?)?);v_v_39})])?)?;
store(&v_confirmed_38,c.get(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("dpi"))?);
if c.truth(B(!c.eq(v_confirmed_38.get(),v_dpi_35.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The VGN mouse kept "),v_confirmed_38.get(),S(" DPI instead of "),v_dpi_35.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_38.get());
}
Ok(U)
}
// VgnF2HidClient_setPollingRate @ 104
fn v_VgnF2HidClient_setPollingRate_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_41=Cell::new(U);
store(&v_rate_41,arg(args,0));
{
let v_confirmed_42=Cell::new(U);
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("pollingRate"))?,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnEncodePollingRate")?,U,&[v_rate_41.get()])?])?)?;
store(&v_confirmed_42,c.get(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("pollingRateHz"))?);
if c.truth(B(!c.eq(v_confirmed_42.get(),v_rate_41.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The VGN mouse kept "),v_confirmed_42.get(),S(" Hz instead of "),v_rate_41.get(),S(" Hz.")])])?);}
return Ok(v_confirmed_42.get());
}
Ok(U)
}
// VgnF2HidClient_setLiftOffDistance @ 111
fn v_VgnF2HidClient_setLiftOffDistance_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_44=Cell::new(U);
store(&v_value_44,arg(args,0));
{
let v_raw_45=Cell::new(U);
let v_confirmed_46=Cell::new(U);
store(&v_raw_45,{if c.truth(B(c.eq(v_value_44.get(),S("Low")))){D(3.0)}else{{if c.truth(B(c.eq(v_value_44.get(),S("Medium")))){D(1.0)}else{D(2.0)}}}});
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("lod"))?,v_raw_45.get()])?)?;
store(&v_confirmed_46,c.get(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("liftOffDistance"))?);
if c.truth(B(!c.eq(v_confirmed_46.get(),v_value_44.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The VGN mouse kept "),{let left=v_confirmed_46.get();if left.nil(){S("unknown")}else{left}},S(" LOD instead of "),v_value_44.get(),S(".")])])?);}
return Ok(v_confirmed_46.get());
}
Ok(U)
}
// VgnF2HidClient_setMotionSync @ 119
fn v_VgnF2HidClient_setMotionSync_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_48=Cell::new(U);
store(&v_enabled_48,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("motionSync"))?,v_enabled_48.get()])?);
}
Ok(U)
}
// VgnF2HidClient_setAngleSnapping @ 120
fn v_VgnF2HidClient_setAngleSnapping_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_50=Cell::new(U);
store(&v_enabled_50,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("angleSnapping"))?,v_enabled_50.get()])?);
}
Ok(U)
}
// VgnF2HidClient_setRippleControl @ 121
fn v_VgnF2HidClient_setRippleControl_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_52=Cell::new(U);
store(&v_enabled_52,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("rippleControl"))?,v_enabled_52.get()])?);
}
Ok(U)
}
// VgnF2HidClient_setPerformanceMode @ 122
fn v_VgnF2HidClient_setPerformanceMode_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_54=Cell::new(U);
store(&v_enabled_54,arg(args,0));
{

return Ok(c.method(this,S("setBoolean"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("performanceMode"))?,v_enabled_54.get()])?);
}
Ok(U)
}
// VgnF2HidClient_setDebounceTime @ 123
fn v_VgnF2HidClient_setDebounceTime_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_56=Cell::new(U);
store(&v_value_56,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_56.get()])?));if !c.truth(left){B(c.cmp(v_value_56.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_56.get(),D(30.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("VGN debounce must be 0–30 ms.")])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("debounce"))?,v_value_56.get()])?)?;
return Ok(v_value_56.get());
}
Ok(U)
}
// VgnF2HidClient_setSleepTimeout @ 129
fn v_VgnF2HidClient_setSleepTimeout_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_58=Cell::new(U);
store(&v_value_58,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(1.0),D(3.0),D(6.0),D(12.0),D(30.0),D(60.0),D(180.0)]),S("includes"),&[v_value_58.get()])?))){return Err(c.new_(c.global("Error"),&[S("VGN sleep timeout is not supported.")])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("sleep"))?,v_value_58.get()])?)?;
return Ok(v_value_58.get());
}
Ok(U)
}
// callback @ 142
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_63=Cell::new(U);
let v_length_64=Cell::new(U);
store(&v_address_63,arg(args,0));
store(&v_length_64,arg(args,1));
Ok(c.method(this,S("readPaced"),&[v_address_63.get(),v_length_64.get()])?)
}
// callback @ 142
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_66=Cell::new(U);
let v_data_67=Cell::new(U);
store(&v_address_66,arg(args,0));
store(&v_data_67,arg(args,1));
Ok(c.method(this,S("write"),&[v_address_66.get(),c.list(&{let mut v_v_68=Vec::new();v_v_68.extend(c.items(v_data_67.get())?);v_v_68})])?)
}
// VgnF2HidClient_setButtonMapping @ 141
fn v_VgnF2HidClient_setButtonMapping_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_60=Cell::new(U);
let v_action_61=Cell::new(U);
store(&v_button_60,arg(args,0));
store(&v_action_61,arg(args,1));
{

let _=c.wait(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionRemapButton")?,U,&[c.func(v_callback_62,false,Some(this),&[]),c.func(v_callback_65,false,Some(this),&[]),v_button_60.get(),v_action_61.get(),c.obj(&[(S("actions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)])])?)?;
}
Ok(U)
}
// VgnF2HidClient_close @ 144
fn v_VgnF2HidClient_close_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("The VGN device was closed.")])?])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// VgnF2HidClient_setBoolean @ 150
fn v_VgnF2HidClient_setBoolean_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_71=Cell::new(U);
let v_enabled_72=Cell::new(U);
store(&v_address_71,arg(args,0));
store(&v_enabled_72,arg(args,1));
{

let _=c.wait(c.method(this,S("writeScalar"),&[v_address_71.get(),{if c.truth(v_enabled_72.get()){D(1.0)}else{D(0.0)}}])?)?;
return Ok(v_enabled_72.get());
}
Ok(U)
}
// VgnF2HidClient_readProfile @ 154
fn v_VgnF2HidClient_readProfile_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_74=Cell::new(U);
store(&v_profile_74,c.new_(c.global("Uint8Array"),&[D(183.0)])?);
{'v_loop_75: for elem in c.items(c.list(&[c.list(&[D(0.0),D(44.0)]),c.list(&[D(168.0),D(183.0)])]))?{c.step()?;let v_start_76=Cell::new(U);
let v_end_77=Cell::new(U);let v_v_78=elem;store(&v_start_76,c.get(v_v_78,D(0.0))?);store(&v_end_77,c.get(v_v_78,D(1.0))?);'v_loop_75_next: {{

{let v_address_80=Cell::new(U);store(&v_address_80,v_start_76.get());'v_loop_79: while c.truth(B(c.cmp(v_address_80.get(),v_end_77.get())<0.0)){c.step()?;'v_loop_79_next: {{
let v_length_81=Cell::new(U);
store(&v_length_81,c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_end_77.get())-c.num(v_address_80.get()))])?);
let _=c.method(v_profile_74.get(),S("set"),&[c.wait(c.method(this,S("readPaced"),&[v_address_80.get(),v_length_81.get()])?)?,v_address_80.get()])?;
}}let _={let old=v_address_80.get();let new=c.add(old,D(10.0));store(&v_address_80,new);new};}}
}}}}
return Ok(v_profile_74.get());
}
Ok(U)
}
// callback @ 168
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_87=Cell::new(U);
store(&v_resolve_87,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_87.get(),D(10.0)])?)
}
// VgnF2HidClient_readPaced @ 165
fn v_VgnF2HidClient_readPaced_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_83=Cell::new(U);
let v_length_84=Cell::new(U);
store(&v_address_83,arg(args,0));
store(&v_length_84,arg(args,1));
{
let v_data_85=Cell::new(U);
store(&v_data_85,c.wait(c.method(this,S("read"),&[v_address_83.get(),v_length_84.get()])?)?);
if c.truth(c.method(this,S("isWirelessPath"),&[])?){let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_86,false,Some(this),&[])])?)?;}
return Ok(v_data_85.get());
}
Ok(U)
}
// VgnF2HidClient_read @ 171
fn v_VgnF2HidClient_read_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_89=Cell::new(U);
let v_length_90=Cell::new(U);
store(&v_address_89,arg(args,0));
store(&v_length_90,arg(args,1));
{
let v_response_91=Cell::new(U);
let v_data_92=Cell::new(U);
store(&v_response_91,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildReadPayload")?,U,&[v_address_89.get(),v_length_90.get()])?])?)?);
store(&v_data_92,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnParseReadResponse")?,U,&[v_response_91.get(),v_address_89.get(),v_length_90.get()])?);
if c.truth(B(!c.truth(v_data_92.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("VGN flash read failed at 0x"),c.method(v_address_89.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_data_92.get());
}
Ok(U)
}
// VgnF2HidClient_writeScalar @ 178
fn v_VgnF2HidClient_writeScalar_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_94=Cell::new(U);
let v_value_95=Cell::new(U);
store(&v_address_94,arg(args,0));
store(&v_value_95,arg(args,1));
{
let v_response_96=Cell::new(U);
let v_confirmed_97=Cell::new(U);
store(&v_response_96,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildWriteScalarPayload")?,U,&[v_address_94.get(),v_value_95.get()])?])?)?);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksumIsValid")?,U,&[v_response_96.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_96.get(),D(0.0))?,c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("write"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_96.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("VGN flash write failed at 0x"),c.method(v_address_94.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
store(&v_confirmed_97,c.wait(c.method(this,S("read"),&[v_address_94.get(),D(2.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_97.get(),D(0.0))?,v_value_95.get()));if !c.truth(left){B(!c.eq(D((c.int(c.add(c.get(v_confirmed_97.get(),D(0.0))?,c.get(v_confirmed_97.get(),D(1.0))?))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The VGN mouse did not retain the value written at 0x"),c.method(v_address_94.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
}
Ok(U)
}
// VgnF2HidClient_write @ 188
fn v_VgnF2HidClient_write_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_99=Cell::new(U);
let v_data_100=Cell::new(U);
store(&v_address_99,arg(args,0));
store(&v_data_100,arg(args,1));
{
let v_response_101=Cell::new(U);
store(&v_response_101,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildWritePayload")?,U,&[v_address_99.get(),v_data_100.get()])?])?)?);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksumIsValid")?,U,&[v_response_101.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_101.get(),D(0.0))?,c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("write"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_101.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("VGN flash write failed at 0x"),c.method(v_address_99.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 199
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_107=caps[0];
let v_command_104=caps[1];
let v_reject_108=caps[2];


{

if c.truth(B(c.eq('v_opt_111: {c.get({let optional=c.get(this,S("waiter"))?;if optional.nil(){break 'v_opt_111 U;}optional},S("resolve"))?},c.val(v_resolve_107)))){let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};}
let _=c.call(c.val(v_reject_108),U,&[c.new_(c.global("Error"),&[c.concat(&[S("Timed out waiting for VGN command 0x"),c.method(c.val(v_command_104),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 198
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_104=caps[0];
let v_resolve_107=c.slot(U);
let v_reject_108=c.slot(U);
c.assign(v_resolve_107,arg(args,0));
c.assign(v_reject_108,arg(args,1));
{
let v_timer_109=Cell::new(U);
store(&v_timer_109,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_110,false,Some(this),&[v_resolve_107,v_command_104,v_reject_108]),c.load("m_drivers_vgn_hid",super::m_drivers_vgn_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_104)),
(S("resolve"),c.val(v_resolve_107)),
(S("reject"),c.val(v_reject_108)),
(S("timer"),v_timer_109.get())]))?};
}
Ok(U)
}
// VgnF2HidClient_transact @ 194
fn v_VgnF2HidClient_transact_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_103=Cell::new(U);
store(&v_payload_103,arg(args,0));
{
let v_command_104=c.slot(U);
let v_response_105=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("Superseded by another VGN request.")])?])?;
c.assign(v_command_104,c.get(v_payload_103.get(),D(0.0))?);
store(&v_response_105,c.new_(c.global("Promise"),&[c.func(v_callback_106,false,Some(this),&[v_command_104])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[v_payload_103.get()])?,S("buffer"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_112=Cell::new(U);store(&v_error_112,caught);{

let _=c.method(this,S("failWaiter"),&[{if c.truth(B(c.is_a(v_error_112.get(),c.global("Error")))){v_error_112.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_112.get()])?])?}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_response_105.get());
}
Ok(U)
}
// VgnF2HidClient_version @ 214
fn v_VgnF2HidClient_version_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_114=Cell::new(U);
store(&v_response_114,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksumIsValid")?,U,&[v_response_114.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_114.get(),D(0.0))?,c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("firmware"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_114.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S("v"),{let left=c.get(v_response_114.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},S("."),c.method(c.method({let left=c.get(v_response_114.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// VgnF2HidClient_failWaiter @ 219
fn v_VgnF2HidClient_failWaiter_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_116=Cell::new(U);
store(&v_error_116,arg(args,0));
{
let v_waiter_117=Cell::new(U);
store(&v_waiter_117,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_117.get()))){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_117.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_117.get(),S("reject"),&[v_error_116.get()])?;
}
Ok(U)
}
// callback @ 228
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_121=Cell::new(U);
let v_item_122=Cell::new(U);
store(&v_sum_121,arg(args,0));
store(&v_item_122,arg(args,1));
Ok(c.add(v_sum_121.get(),D(c.num(c.get(v_item_122.get(),S("reportSize"))?)*c.num(c.get(v_item_122.get(),S("reportCount"))?))))
}
// VgnF2HidClient_reportLength @ 227
fn v_VgnF2HidClient_reportLength_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_119=Cell::new(U);
store(&v_report_119,arg(args,0));
{

return Ok(D(c.num(c.method(c.get(v_report_119.get(),S("items"))?,S("reduce"),&[c.func(v_callback_120,false,Some(this),&[]),D(0.0)])?)/c.num(D(8.0))));
}
Ok(U)
}
// callback @ 11
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_125=Cell::new(U);
store(&v_event_125,arg(args,0));
{
let v_response_126=Cell::new(U);
let v_waiter_127=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_125.get(),S("reportId"))?,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?))){return Ok(U);}
store(&v_response_126,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_125.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_125.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_125.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_125.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_waiter_127,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_127.get()));if !c.truth(left){B(!c.eq(c.get(v_response_126.get(),D(0.0))?,c.get(v_waiter_127.get(),S("command"))?))}else{left}}){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_127.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_127.get(),S("resolve"),&[v_response_126.get()])?;
}
Ok(U)
}
// VgnF2HidClient_fields @ 0
fn v_VgnF2HidClient_fields_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_124,false,Some(this),&[]))?};
}
Ok(U)
}
