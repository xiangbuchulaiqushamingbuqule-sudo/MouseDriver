// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/steelseries/rival3-wireless-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_steelseries_rival3_wireless_hid","COMMAND_DELAY_MS",D(50.0));
c.define("m_drivers_steelseries_rival3_wireless_hid","RESPONSE_TIMEOUT_MS",D(500.0));
c.define("m_drivers_steelseries_rival3_wireless_hid","DEFAULT_DPI",D(400.0));
c.define("m_drivers_steelseries_rival3_wireless_hid","DEFAULT_POLLING_HZ",D(1000.0));
c.define("m_drivers_steelseries_rival3_wireless_hid","SteelSeriesRival3WirelessHidClient",{let class=c.class("SteelSeriesRival3WirelessHidClient",U,c.func(v_SteelSeriesRival3WirelessHidClient_fields_57,false,None,&[]),c.func(v_SteelSeriesRival3WirelessHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_SteelSeriesRival3WirelessHidClient_isSupported_3,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_SteelSeriesRival3WirelessHidClient_pollIntervalMs_6,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_SteelSeriesRival3WirelessHidClient_supportedPollingRates_7,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_SteelSeriesRival3WirelessHidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_SteelSeriesRival3WirelessHidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_SteelSeriesRival3WirelessHidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_SteelSeriesRival3WirelessHidClient_readStatus_12,true,None,&[])),
(false,false,"setDpi",c.func(v_SteelSeriesRival3WirelessHidClient_setDpi_20,true,None,&[])),
(false,false,"setPollingRate",c.func(v_SteelSeriesRival3WirelessHidClient_setPollingRate_24,true,None,&[])),
(false,false,"setButtonsMapping",c.func(v_SteelSeriesRival3WirelessHidClient_setButtonsMapping_28,true,None,&[])),
(false,false,"probeBattery",c.func(v_SteelSeriesRival3WirelessHidClient_probeBattery_32,true,None,&[])),
(false,false,"probeFirmware",c.func(v_SteelSeriesRival3WirelessHidClient_probeFirmware_34,true,None,&[])),
(false,false,"awaitResponse",c.func(v_SteelSeriesRival3WirelessHidClient_awaitResponse_36,true,None,&[])),
(false,false,"write",c.func(v_SteelSeriesRival3WirelessHidClient_write_46,true,None,&[])),
(false,false,"delay",c.func(v_SteelSeriesRival3WirelessHidClient_delay_48,false,None,&[])),
(false,false,"run",c.func(v_SteelSeriesRival3WirelessHidClient_run_52,true,None,&[]))]);class});
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_constructor @ 44
fn v_SteelSeriesRival3WirelessHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_isSupported @ 47
fn v_SteelSeriesRival3WirelessHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?))){return Ok(B(false));}
return Ok(B(c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("family"))?},S("rival3-wireless"))));
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_pollIntervalMs @ 52
fn v_SteelSeriesRival3WirelessHidClient_pollIntervalMs_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_supportedPollingRates @ 53
fn v_SteelSeriesRival3WirelessHidClient_supportedPollingRates_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_POLLING_RATES")?)?);v_v_8}));
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_getDpiOptions @ 54
fn v_SteelSeriesRival3WirelessHidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessDpiOptions")?,U,&[])?);
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_open @ 55
fn v_SteelSeriesRival3WirelessHidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_close @ 63
fn v_SteelSeriesRival3WirelessHidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 72
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_battery_14=Cell::new(U);
let v_firmware_15=Cell::new(U);
let v_product_16=Cell::new(U);
let v_name_17=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_14,c.wait(c.method(this,S("probeBattery"),&[])?)?);
store(&v_firmware_15,c.wait(c.method(this,S("probeFirmware"),&[])?)?);
store(&v_product_16,c.method(c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_name_17,{let left='v_opt_18: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_18 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("SteelSeries "),{let left='v_opt_19: {c.get({let optional=v_product_16.get();if optional.nil(){break 'v_opt_19 U;}optional},S("model"))?};if left.nil(){S("Rival 3 Wireless")}else{left}},S("")])}else{left}});
return Ok(c.obj(&[(S("brand"),S("SteelSeries")),
(S("name"),v_name_17.get()),
(S("ui"),c.literal("{\"family\":\"steelseries-rival3-wireless\",\"settingsReady\":true,\"valuesVerified\":false,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"pollingNote\":\"The Rival 3 Wireless cannot report its current DPI or polling rate; values shown are the last written by this app, or assumed defaults.\",\"defaultDisplayName\":\"SteelSeries Rival 3 Wireless\"}")?),
(S("batteryPercent"),c.get(v_battery_14.get(),S("level"))?),
(S("batteryState"),{if c.truth(c.get(v_battery_14.get(),S("isCharging"))?){S("Charging")}else{S("Discharging")}}),
(S("dpi"),{let left=c.get(c.get(this,S("lastWritten"))?,S("dpi"))?;if left.nil(){c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"DEFAULT_DPI")?}else{left}}),
(S("pollingRateHz"),{let left=c.get(c.get(this,S("lastWritten"))?,S("pollingRateHz"))?;if left.nil(){c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"DEFAULT_POLLING_HZ")?}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.get(v_firmware_15.get(),S("display"))?]))]));
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_readStatus @ 71
fn v_SteelSeriesRival3WirelessHidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_13,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 110
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_22=caps[0];
let v_dpi_21=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_22)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("dpi");c.set(obj,key,c.val(v_dpi_21))?};
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_setDpi @ 108
fn v_SteelSeriesRival3WirelessHidClient_setDpi_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=c.slot(U);
c.assign(v_dpi_21,arg(args,0));
{
let v_report_22=c.slot(U);
c.assign(v_report_22,c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessEncodeDpiPresets")?,U,&[c.list(&[c.val(v_dpi_21)]),D(0.0)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_23,true,Some(this),&[v_report_22,v_dpi_21])])?)?;
return Ok(c.val(v_dpi_21));
}
Ok(U)
}
// callback @ 121
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_26=caps[0];
let v_pollingRateHz_25=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_26)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessSaveCommand")?,U,&[])?])?)?;
let _={let obj=c.get(this,S("lastWritten"))?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_25))?};
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_setPollingRate @ 119
fn v_SteelSeriesRival3WirelessHidClient_setPollingRate_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_25=c.slot(U);
c.assign(v_pollingRateHz_25,arg(args,0));
{
let v_report_26=c.slot(U);
c.assign(v_report_26,c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessEncodePollingRate")?,U,&[c.val(v_pollingRateHz_25)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_27,true,Some(this),&[v_report_26,v_pollingRateHz_25])])?)?;
return Ok(c.val(v_pollingRateHz_25));
}
Ok(U)
}
// callback @ 132
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_30=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.val(v_report_30)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessSaveCommand")?,U,&[])?])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_setButtonsMapping @ 130
fn v_SteelSeriesRival3WirelessHidClient_setButtonsMapping_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_29=Cell::new(U);
store(&v_mapping_29,arg(args,0));
{
let v_report_30=c.slot(U);
c.assign(v_report_30,c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessEncodeButtonsMapping")?,U,&[v_mapping_29.get()])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_31,true,Some(this),&[v_report_30])])?)?;
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_probeBattery @ 144
fn v_SteelSeriesRival3WirelessHidClient_probeBattery_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_33=Cell::new(U);
store(&v_payload_33,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessBatteryQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_33.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 Wireless did not answer on this interface. Close SteelSeries GG (and the SteelSeriesEngine service); if it still does not answer, add the device again and choose another entry.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessDecodeBattery")?,U,&[v_payload_33.get()])?);
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_probeFirmware @ 152
fn v_SteelSeriesRival3WirelessHidClient_probeFirmware_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_35=Cell::new(U);
store(&v_payload_35,c.wait(c.method(this,S("awaitResponse"),&[c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessFirmwareQuery")?,U,&[])?])?)?);
if c.truth(B(!c.truth(v_payload_35.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Rival 3 Wireless did not answer the firmware query on this interface.")])?);
}}
return Ok(c.call(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"steelseriesRival3WirelessDecodeFirmware")?,U,&[v_payload_35.get()])?);
}
Ok(U)
}
// callback @ 162
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_41=caps[0];
let v_finish_42=caps[1];
let v_resolve_40=caps[2];
let v_payload_44=Cell::new(U);
store(&v_payload_44,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_41)])?;
let _=c.method(c.get(this,S("inputWaiters"))?,S("delete"),&[c.val(v_finish_42)])?;
let _=c.call(c.val(v_resolve_40),U,&[v_payload_44.get()])?;
}
Ok(U)
}
// callback @ 167
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_42=caps[0];


Ok(c.call(c.val(v_finish_42),U,&[Null])?)
}
// callback @ 160
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_40=c.slot(U);
c.assign(v_resolve_40,arg(args,0));
{
let v_timer_41=c.slot(U);
let v_finish_42=c.slot(U);
c.assign(v_timer_41,U);
c.assign(v_finish_42,c.func(v_callback_43,false,Some(this),&[v_timer_41,v_finish_42,v_resolve_40]));
let _={c.assign(v_timer_41,c.call(c.global("setTimeout"),U,&[c.func(v_callback_45,false,Some(this),&[v_finish_42]),c.load("m_drivers_steelseries_rival3_wireless_hid",super::m_drivers_steelseries_rival3_wireless_hid::init,"RESPONSE_TIMEOUT_MS")?])?)};
let _=c.method(c.get(this,S("inputWaiters"))?,S("add"),&[c.val(v_finish_42)])?;
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_awaitResponse @ 159
fn v_SteelSeriesRival3WirelessHidClient_awaitResponse_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_37=Cell::new(U);
store(&v_query_37,arg(args,0));
{
let v_response_38=Cell::new(U);
store(&v_response_38,c.new_(c.global("Promise"),&[c.func(v_callback_39,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("write"),&[v_query_37.get()])?)?;
return Ok(c.wait(v_response_38.get())?);
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_write @ 173
fn v_SteelSeriesRival3WirelessHidClient_write_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=Cell::new(U);
store(&v_payload_47,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"RIVAL3_WIRELESS_REPORT_ID")?,c.get(v_payload_47.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 177
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_49=caps[0];
let v_resolve_51=Cell::new(U);
store(&v_resolve_51,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_51.get(),c.val(v_milliseconds_49)])?)
}
// SteelSeriesRival3WirelessHidClient_delay @ 176
fn v_SteelSeriesRival3WirelessHidClient_delay_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_49=c.slot(U);
c.assign(v_milliseconds_49,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_50,false,Some(this),&[v_milliseconds_49])])?);
}
Ok(U)
}
// callback @ 181
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 181
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// SteelSeriesRival3WirelessHidClient_run @ 179
fn v_SteelSeriesRival3WirelessHidClient_run_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_53=Cell::new(U);
store(&v_operation_53,arg(args,0));
{
let v_result_54=Cell::new(U);
store(&v_result_54,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_53.get(),v_operation_53.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_54.get(),S("then"),&[c.func(v_callback_55,false,Some(this),&[]),c.func(v_callback_56,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_54.get())?);
}
Ok(U)
}
// callback @ 39
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_59=Cell::new(U);
store(&v_event_59,arg(args,0));
{
let v_payload_60=Cell::new(U);
store(&v_payload_60,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_59.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_59.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_59.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_59.get(),S("data"))?,S("byteLength"))?)])?])?);
{'v_loop_61: for elem in c.items(c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.get(this,S("inputWaiters"))?)?);v_v_63}))?{c.step()?;let v_finish_62=Cell::new(U);store(&v_finish_62,elem);'v_loop_61_next: {let _=c.call(v_finish_62.get(),U,&[v_payload_60.get()])?;}}}
}
Ok(U)
}
// SteelSeriesRival3WirelessHidClient_fields @ 0
fn v_SteelSeriesRival3WirelessHidClient_fields_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("inputWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastWritten");c.set(obj,key,c.obj(&[(S("dpi"),Null),
(S("pollingRateHz"),Null)]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_58,false,Some(this),&[]))?};
}
Ok(U)
}
