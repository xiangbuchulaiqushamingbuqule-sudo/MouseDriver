// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gwolves/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gwolves_hid","RESPONSE_TIMEOUT_MS",D(700.0));
c.define("m_drivers_gwolves_hid","BUTTON_LIMITS",c.obj(&[(S("buttons"),D(5.0)),
(S("actions"),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_SHARED_BUTTON_OPTIONS")?)]));
c.define("m_drivers_gwolves_hid","SUPPORTED_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_gwolves_hid","CALIBRATION_TIMING",c.obj(&[(S("settleMs"),D(2000.0)),
(S("noReadingsMs"),D(8000.0)),
(S("idleMs"),D(30000.0)),
(S("maxMs"),D(90000.0))]));
c.define("m_drivers_gwolves_hid","MAGNETIC_ADDRESS",c.obj(&[(S("trigger"),c.list(&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("leftTrigger"))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("rightTrigger"))?])),
(S("rapidTrigger"),c.list(&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("leftRapidTrigger"))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("rightRapidTrigger"))?]))]));
c.define("m_drivers_gwolves_hid","GWolvesHidClient",{let class=c.class("GWolvesHidClient",U,c.func(v_GWolvesHidClient_fields_161,false,None,&[]),c.func(v_GWolvesHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_GWolvesHidClient_isSupported_3,false,None,&[])),
(false,true,"product",c.func(v_GWolvesHidClient_product_12,false,None,&[])),
(false,true,"model",c.func(v_GWolvesHidClient_model_14,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_GWolvesHidClient_isWirelessPath_15,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_GWolvesHidClient_pollIntervalMs_16,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GWolvesHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"open",c.func(v_GWolvesHidClient_open_21,true,None,&[])),
(false,false,"readStatus",c.func(v_GWolvesHidClient_readStatus_22,true,None,&[])),
(false,false,"setDpi",c.func(v_GWolvesHidClient_setDpi_42,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GWolvesHidClient_setPollingRate_48,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GWolvesHidClient_setLiftOffDistance_52,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_GWolvesHidClient_setButtonMapping_56,true,None,&[])),
(false,false,"isMagnetic",c.func(v_GWolvesHidClient_isMagnetic_66,true,None,&[])),
(false,false,"readMagnetic",c.func(v_GWolvesHidClient_readMagnetic_72,true,None,&[])),
(false,false,"setMagneticTriggerPoint",c.func(v_GWolvesHidClient_setMagneticTriggerPoint_79,true,None,&[])),
(false,false,"setMagneticRapidTrigger",c.func(v_GWolvesHidClient_setMagneticRapidTrigger_83,true,None,&[])),
(false,false,"onButtonDepth",c.func(v_GWolvesHidClient_onButtonDepth_88,false,None,&[])),
(false,false,"calibrateMagneticButtons",c.func(v_GWolvesHidClient_calibrateMagneticButtons_91,true,None,&[])),
(false,false,"close",c.func(v_GWolvesHidClient_close_116,true,None,&[])),
(false,false,"readProfile",c.func(v_GWolvesHidClient_readProfile_117,true,None,&[])),
(false,false,"read",c.func(v_GWolvesHidClient_read_126,true,None,&[])),
(false,false,"writeScalar",c.func(v_GWolvesHidClient_writeScalar_131,true,None,&[])),
(false,false,"write",c.func(v_GWolvesHidClient_write_136,true,None,&[])),
(false,false,"transact",c.func(v_GWolvesHidClient_transact_140,true,None,&[])),
(false,false,"version",c.func(v_GWolvesHidClient_version_151,false,None,&[])),
(false,false,"failWaiter",c.func(v_GWolvesHidClient_failWaiter_153,false,None,&[])),
(true,false,"reportLength",c.func(v_GWolvesHidClient_reportLength_156,false,None,&[]))]);class});
Ok(U)
}
// GWolvesHidClient_constructor @ 57
fn v_GWolvesHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 69
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_9=Cell::new(U);
store(&v_report_9,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_9.get(),S("reportId"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_9.get()])?,D(16.0)))}else{left}})
}
// callback @ 70
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_11.get(),S("reportId"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?));if c.truth(left){B(c.eq(c.method(this,S("reportLength"),&[v_report_11.get()])?,D(16.0)))}else{left}})
}
// callback @ 68
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_7.get(),S("usagePage"))?,D(65282.0)));if c.truth(left){c.method(c.get(v_collection_7.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_7.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}})
}
// GWolvesHidClient_isSupported @ 63
fn v_GWolvesHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.eq('v_opt_5: {c.get({let optional=c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(v_device_4.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_5 U;}optional},S("protocol"))?},S("gwolves")))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_6,false,Some(this),&[])])?);
}
Ok(U)
}
// GWolvesHidClient_product @ 72
fn v_GWolvesHidClient_product_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_13=Cell::new(U);
store(&v_product_13,c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_product_13.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unrecognized G-Wolves product id 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_product_13.get());
}
Ok(U)
}
// GWolvesHidClient_model @ 81
fn v_GWolvesHidClient_model_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("product"))?,S("wireless"))?))){return Ok(c.get(c.get(this,S("product"))?,S("model"))?);}
return Ok({let left=c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_RECEIVER_MODELS")?,S("get"),&[{let left=c.get(this,S("receiverModelId"))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?;if left.nil(){S("8K receiver")}else{left}});
}
Ok(U)
}
// GWolvesHidClient_isWirelessPath @ 86
fn v_GWolvesHidClient_isWirelessPath_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("product"))?,S("wireless"))?);
}
Ok(U)
}
// GWolvesHidClient_pollIntervalMs @ 89
fn v_GWolvesHidClient_pollIntervalMs_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// GWolvesHidClient_getDpiOptions @ 92
fn v_GWolvesHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_18=Cell::new(U);
store(&v_values_18,c.list(&[]));
{let v_dpi_20=Cell::new(U);store(&v_dpi_20,D(50.0));'v_loop_19: while c.truth(B(c.cmp(v_dpi_20.get(),D(26000.0))<=0.0)){c.step()?;'v_loop_19_next: {let _=c.method(v_values_18.get(),S("push"),&[v_dpi_20.get()])?;}let _={let old=v_dpi_20.get();let new=c.add(old,D(50.0));store(&v_dpi_20,new);new};}}
return Ok(v_values_18.get());
}
Ok(U)
}
// GWolvesHidClient_open @ 98
fn v_GWolvesHidClient_open_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 113
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 113
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_36=Cell::new(U);
let v_length_37=Cell::new(U);
store(&v_address_36,arg(args,0));
store(&v_length_37,arg(args,1));
Ok(c.method(this,S("read"),&[v_address_36.get(),v_length_37.get()])?)
}
// callback @ 138
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GWolvesHidClient_readStatus @ 104
fn v_GWolvesHidClient_readStatus_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wireless_23=Cell::new(U);
let v_magnetic_24=Cell::new(U);
let v_model_25=Cell::new(U);
let v_batteryResponse_26=Cell::new(U);
let v_firmwareResponse_27=Cell::new(U);
let v_profile_28=Cell::new(U);
let v_keys_29=Cell::new(U);
let v_battery_30=Cell::new(U);
let v_settings_31=Cell::new(U);
let v_firmware_32=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_33=c.get(this,S("product"))?;store(&v_wireless_23,c.get(v_v_33,S("wireless"))?);
store(&v_magnetic_24,c.wait(c.method(this,S("isMagnetic"),&[])?)?);
store(&v_model_25,c.get(this,S("model"))?);
store(&v_batteryResponse_26,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("battery"))?])?])?)?);
store(&v_firmwareResponse_27,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("firmware"))?])?])?)?);
store(&v_profile_28,c.wait(c.method(this,S("readProfile"),&[])?)?);
store(&v_keys_29,c.wait(c.method(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionReadKeyTable")?,U,&[c.func(v_callback_35,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_34,false,Some(this),&[])])?)?);
store(&v_battery_30,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesParseBattery")?,U,&[v_batteryResponse_26.get()])?);
store(&v_settings_31,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeProfile")?,U,&[v_profile_28.get()])?);
store(&v_firmware_32,c.method(this,S("version"),&[v_firmwareResponse_27.get()])?);
return Ok({let v_obj_38=c.obj(&[]);c.set(v_obj_38,S("brand"),S("G-Wolves"))?;
c.set(v_obj_38,S("name"),c.concat(&[S("G-Wolves "),v_model_25.get(),S("")]))?;
c.set(v_obj_38,S("batteryPercent"),{let left='v_opt_39: {c.get({let optional=v_battery_30.get();if optional.nil(){break 'v_opt_39 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_38,S("batteryVoltageMv"),{let left='v_opt_40: {c.get({let optional=v_battery_30.get();if optional.nil(){break 'v_opt_40 U;}optional},S("voltageMv"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_38,S("batteryState"),{if c.truth(v_battery_30.get()){{if c.truth(c.get(v_battery_30.get(),S("charging"))?){{if c.truth(B(c.cmp(c.get(v_battery_30.get(),S("percent"))?,D(99.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}}}else{S("Unknown")}})?;
c.set(v_obj_38,S("dpi"),c.get(v_settings_31.get(),S("dpi"))?)?;
c.set(v_obj_38,S("pollingRateHz"),c.get(v_settings_31.get(),S("pollingRateHz"))?)?;
c.set(v_obj_38,S("supportedPollingRates"),c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"SUPPORTED_POLLING_RATES")?)?;
c.set(v_obj_38,S("activeProfile"),Null)?;
c.set(v_obj_38,S("connectionType"),{if c.truth(v_wireless_23.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_38,S("connectionDetail"),{if c.truth(v_wireless_23.get()){S("2.4 GHz receiver · 8K protocol")}else{S("USB · 8K protocol")}})?;
c.set(v_obj_38,S("motionSync"),c.get(v_settings_31.get(),S("motionSync"))?)?;
c.set(v_obj_38,S("debounceMs"),c.get(v_settings_31.get(),S("debounceMs"))?)?;
c.set(v_obj_38,S("sleepTimeout"),{if c.truth(B(c.eq(c.get(v_settings_31.get(),S("sleepTimeout"))?,Null))){Null}else{D(c.num(c.get(v_settings_31.get(),S("sleepTimeout"))?)/c.num(D(10.0)))}})?;
c.set(v_obj_38,S("angleSnapping"),c.get(v_settings_31.get(),S("angleSnapping"))?)?;
c.set(v_obj_38,S("rippleControl"),c.get(v_settings_31.get(),S("rippleControl"))?)?;
c.set(v_obj_38,S("performanceMode"),c.get(v_settings_31.get(),S("performanceMode"))?)?;
c.set(v_obj_38,S("liftOffDistance"),c.get(v_settings_31.get(),S("liftOffDistance"))?)?;
c.copy(v_obj_38,{if c.truth(v_magnetic_24.get()){c.obj(&[(S("magneticButtons"),c.wait(c.method(c.method(this,S("readMagnetic"),&[])?,S("catch"),&[c.func(v_callback_41,false,Some(this),&[])])?)?)])}else{c.obj(&[])}})?;
c.copy(v_obj_38,{if c.truth(v_keys_29.get()){c.obj(&[(S("buttonMappings"),c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeButtonMappings")?,U,&[v_keys_29.get(),D(0.0),c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"BUTTON_LIMITS")?,S("buttons"))?])?),
(S("buttonOptions"),c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"BUTTON_LIMITS")?,S("actions"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_38,S("firmware"),{if c.truth(v_firmware_32.get()){c.list(&[c.concat(&[S("Mouse "),v_firmware_32.get(),S("")])])}else{c.list(&[])}})?;
c.set(v_obj_38,S("ui"),c.obj(&[(S("family"),S("gwolves")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(false)),
(S("pollingNote"),c.concat(&[S(""),v_model_25.get(),S(" supports 125 Hz through 8,000 Hz over its G-Wolves XVI:0 protocol.")])),
(S("defaultDisplayName"),c.concat(&[S("G-Wolves "),v_model_25.get(),S("")]))]))?;v_obj_38});
}
Ok(U)
}
// GWolvesHidClient_setDpi @ 150
fn v_GWolvesHidClient_setDpi_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_43=Cell::new(U);
store(&v_dpi_43,arg(args,0));
{
let v_profile_44=Cell::new(U);
let v_address_45=Cell::new(U);
let v_confirmed_46=Cell::new(U);
store(&v_profile_44,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?);
store(&v_address_45,c.add(c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("dpiStages"))?,D(c.num(c.get(v_profile_44.get(),S("activeDpiStage"))?)*c.num(D(4.0)))));
let _=c.wait(c.method(this,S("write"),&[v_address_45.get(),c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesEncodeDpi")?,U,&[v_dpi_43.get()])?)?);v_v_47})])?)?;
store(&v_confirmed_46,c.get(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("dpi"))?);
if c.truth(B(!c.eq(v_confirmed_46.get(),v_dpi_43.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" kept "),v_confirmed_46.get(),S(" DPI instead of "),v_dpi_43.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_46.get());
}
Ok(U)
}
// GWolvesHidClient_setPollingRate @ 159
fn v_GWolvesHidClient_setPollingRate_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_49=Cell::new(U);
store(&v_rate_49,arg(args,0));
{
let v_confirmed_50=Cell::new(U);
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("pollingRate"))?,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesEncodePollingRate")?,U,&[v_rate_49.get()])?])?)?;
store(&v_confirmed_50,c.get(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("pollingRateHz"))?);
if c.truth(B(!c.eq(v_confirmed_50.get(),v_rate_49.get()))){{
let v_hint_51=Cell::new(U);
store(&v_hint_51,{if c.truth(c.method(this,S("isWirelessPath"),&[])?){S(" (on the wireless path, the mouse must be actively awake — try moving it first)")}else{S("")}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" kept "),v_confirmed_50.get(),S(" Hz instead of "),v_rate_49.get(),S(" Hz."),v_hint_51.get(),S("")])])?);
}}
return Ok(v_confirmed_50.get());
}
Ok(U)
}
// GWolvesHidClient_setLiftOffDistance @ 170
fn v_GWolvesHidClient_setLiftOffDistance_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_53=Cell::new(U);
store(&v_value_53,arg(args,0));
{
let v_raw_54=Cell::new(U);
let v_confirmed_55=Cell::new(U);
store(&v_raw_54,{if c.truth(B(c.eq(v_value_53.get(),S("Low")))){D(3.0)}else{{if c.truth(B(c.eq(v_value_53.get(),S("Medium")))){D(1.0)}else{D(2.0)}}}});
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("lod"))?,v_raw_54.get()])?)?;
store(&v_confirmed_55,c.get(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfile"),&[])?)?])?,S("liftOffDistance"))?);
if c.truth(B(!c.eq(v_confirmed_55.get(),v_value_53.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" kept "),{let left=v_confirmed_55.get();if left.nil(){S("unknown")}else{left}},S(" LOD instead of "),v_value_53.get(),S(".")])])?);}
return Ok(v_confirmed_55.get());
}
Ok(U)
}
// callback @ 184
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_60=Cell::new(U);
let v_length_61=Cell::new(U);
store(&v_address_60,arg(args,0));
store(&v_length_61,arg(args,1));
Ok(c.method(this,S("read"),&[v_address_60.get(),v_length_61.get()])?)
}
// callback @ 184
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_63=Cell::new(U);
let v_data_64=Cell::new(U);
store(&v_address_63,arg(args,0));
store(&v_data_64,arg(args,1));
Ok(c.method(this,S("write"),&[v_address_63.get(),c.list(&{let mut v_v_65=Vec::new();v_v_65.extend(c.items(v_data_64.get())?);v_v_65})])?)
}
// GWolvesHidClient_setButtonMapping @ 183
fn v_GWolvesHidClient_setButtonMapping_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_57=Cell::new(U);
let v_action_58=Cell::new(U);
store(&v_button_57,arg(args,0));
store(&v_action_58,arg(args,1));
{

let _=c.wait(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionRemapButton")?,U,&[c.func(v_callback_59,false,Some(this),&[]),c.func(v_callback_62,false,Some(this),&[]),v_button_57.get(),v_action_58.get(),c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"BUTTON_LIMITS")?])?)?;
}
Ok(U)
}
// callback @ 193
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 192
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_69=Cell::new(U);
store(&v_response_69,arg(args,0));
Ok({let left='v_opt_70: {c.get({let optional=c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesParseModelId")?,U,&[v_response_69.get()])?;if optional.nil(){break 'v_opt_70 U;}optional},S("modelId"))?};if left.nil(){Null}else{left}})
}
// callback @ 191
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.global("Math"),S("floor"),&[D(c.num(c.method(c.global("Math"),S("random"),&[])?)*c.num(D(256.0)))])?)
}
// GWolvesHidClient_isMagnetic @ 187
fn v_GWolvesHidClient_isMagnetic_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("product"))?,S("wireless"))?))){return Ok(B(c.eq(c.get(c.get(this,S("product"))?,S("magnetic"))?,B(true))));}
if c.truth(B(c.eq(c.get(this,S("receiverModelId"))?,U))){{

let _={let obj=this;let key=S("receiverModelId");c.set(obj,key,c.wait(c.method(c.method(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildModelPayload")?,U,&[c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(4.0))]),c.func(v_callback_71,false,Some(this),&[])])?])?])?,S("then"),&[c.func(v_callback_68,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_67,false,Some(this),&[])])?)?)?};
}}
return Ok(B(c.eq(c.get(this,S("receiverModelId"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_HTS_PLUS_PRO_MODEL_ID")?)));
}
Ok(U)
}
// GWolvesHidClient_readMagnetic @ 197
fn v_GWolvesHidClient_readMagnetic_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wired_73=Cell::new(U);
let v_buttons_74=Cell::new(U);
store(&v_wired_73,B(!c.truth(c.get(c.get(this,S("product"))?,S("wireless"))?)));
store(&v_buttons_74,c.list(&[]));
{'v_loop_75: for elem in c.items(c.list(&[D(0.0),D(1.0)]))?{c.step()?;let v_side_76=Cell::new(U);store(&v_side_76,elem);'v_loop_75_next: {{
let v_triggerPoint_77=Cell::new(U);
let v_rapid_78=Cell::new(U);
store(&v_triggerPoint_77,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeTriggerPoint")?,U,&[c.wait(c.method(this,S("read"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("trigger"))?,v_side_76.get())?,D(2.0)])?)?])?);
store(&v_rapid_78,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeRapidTrigger")?,U,&[c.wait(c.method(this,S("read"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("rapidTrigger"))?,v_side_76.get())?,D(2.0)])?)?])?);
let _=c.method(v_buttons_74.get(),S("push"),&[c.obj(&[(S("switchType"),S("magnetic")),
(S("triggerPoint"),v_triggerPoint_77.get()),
(S("rapidTrigger"),{if c.truth({let left={let left=v_rapid_78.get();if c.truth(left){B(c.cmp(c.get(v_rapid_78.get(),S("level"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_rapid_78.get(),S("level"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_RAPID_TRIGGER_MAX")?)<=0.0)}else{left}}){c.get(v_rapid_78.get(),S("level"))?}else{Null}}),
(S("rapidTriggerEnabled"),{if c.truth(v_rapid_78.get()){c.get(v_rapid_78.get(),S("enabled"))?}else{Null}})])])?;
}}}}
return Ok(c.obj(&[(S("buttons"),v_buttons_74.get()),
(S("triggerPointRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_TRIGGER_POINT_MAX")?)])),
(S("rapidTriggerRange"),{if c.truth(v_wired_73.get()){c.obj(&[(S("min"),D(1.0)),
(S("max"),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_RAPID_TRIGGER_MAX")?)])}else{Null}}),
(S("rapidTriggerUnit"),S("level")),
(S("rapidTriggerSwitch"),B(true)),
(S("canChooseSwitchType"),B(false)),
(S("calibration"),{if c.truth(v_wired_73.get()){S("unknown")}else{Null}}),
(S("liveDepth"),B(true))]));
}
Ok(U)
}
// GWolvesHidClient_setMagneticTriggerPoint @ 222
fn v_GWolvesHidClient_setMagneticTriggerPoint_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_80=Cell::new(U);
let v_point_81=Cell::new(U);
store(&v_button_80,arg(args,0));
store(&v_point_81,arg(args,1));
{
let v_confirmed_82=Cell::new(U);
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("trigger"))?,v_button_80.get())?,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesEncodeTriggerPoint")?,U,&[v_point_81.get()])?])?)?;
store(&v_confirmed_82,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeTriggerPoint")?,U,&[c.wait(c.method(this,S("read"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("trigger"))?,v_button_80.get())?,D(2.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_82.get(),v_point_81.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" kept trigger point "),{let left=v_confirmed_82.get();if left.nil(){S("unknown")}else{left}},S(" instead of "),v_point_81.get(),S(".")])])?);}
return Ok(v_confirmed_82.get());
}
Ok(U)
}
// GWolvesHidClient_setMagneticRapidTrigger @ 229
fn v_GWolvesHidClient_setMagneticRapidTrigger_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_84=Cell::new(U);
let v_enabled_85=Cell::new(U);
let v_level_86=Cell::new(U);
store(&v_button_84,arg(args,0));
store(&v_enabled_85,arg(args,1));
store(&v_level_86,arg(args,2));
{
let v_confirmed_87=Cell::new(U);
if c.truth(c.get(c.get(this,S("product"))?,S("wireless"))?){return Err(c.new_(c.global("Error"),&[S("Rapid trigger can only be changed with the mouse on its cable.")])?);}
let _=c.wait(c.method(this,S("writeScalar"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("rapidTrigger"))?,v_button_84.get())?,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesEncodeRapidTrigger")?,U,&[v_enabled_85.get(),v_level_86.get()])?])?)?;
store(&v_confirmed_87,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeRapidTrigger")?,U,&[c.wait(c.method(this,S("read"),&[c.get(c.get(c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"MAGNETIC_ADDRESS")?,S("rapidTrigger"))?,v_button_84.get())?,D(2.0)])?)?])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_87.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_87.get(),S("enabled"))?,v_enabled_85.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_87.get(),S("level"))?,v_level_86.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" did not keep the rapid trigger setting.")])])?);
}}
return Ok(v_confirmed_87.get());
}
Ok(U)
}
// callback @ 242
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_89=caps[0];


{

let _=c.method(c.get(this,S("depthListeners"))?,S("delete"),&[c.val(v_listener_89)])?;
}
Ok(U)
}
// GWolvesHidClient_onButtonDepth @ 240
fn v_GWolvesHidClient_onButtonDepth_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_89=c.slot(U);
c.assign(v_listener_89,arg(args,0));
{

let _=c.method(c.get(this,S("depthListeners"))?,S("add"),&[c.val(v_listener_89)])?;
return Ok(c.func(v_callback_90,false,Some(this),&[v_listener_89]));
}
Ok(U)
}
// callback @ 257
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_depth_98=caps[0];
let v_stage_94=caps[1];
let v_onProgress_92=caps[2];


Ok(c.call(c.val(v_onProgress_92),U,&[{let v_obj_102=c.obj(&[]);c.copy(v_obj_102,c.val(v_depth_98))?;
c.set(v_obj_102,S("step"),{if c.truth(B(c.eq(c.val(v_stage_94),S("pressBoth")))){D(2.0)}else{D(3.0)}})?;
c.set(v_obj_102,S("steps"),D(3.0))?;
c.set(v_obj_102,S("message"),{if c.truth(B(c.eq(c.val(v_stage_94),S("pressBoth")))){S("Press and hold both the left and right buttons fully for 2 seconds.")}else{{if c.truth(B(c.eq(c.val(v_stage_94),S("releaseBoth")))){S("Release both the left and right buttons.")}else{S("Calibration Successful")}}}})?;v_obj_102}])?)
}
// callback @ 265
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seen_96=caps[0];
let v_last_97=caps[1];
let v_depth_98=caps[2];
let v_settled_95=caps[3];
let v_stage_94=caps[4];
let v_report_99=caps[5];
let v_left_104=Cell::new(U);
let v_right_105=Cell::new(U);
store(&v_left_104,arg(args,0));
store(&v_right_105,arg(args,1));
{

let _={c.assign(v_seen_96,B(true))};
let _={c.assign(v_last_97,c.method(c.global("Date"),S("now"),&[])?)};
let _={c.assign(v_depth_98,c.obj(&[(S("left"),v_left_104.get()),
(S("right"),v_right_105.get())]))};
if c.truth(B(!c.truth(c.val(v_settled_95)))){return Ok(U);}
let _={c.assign(v_stage_94,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesAdvanceCalibration")?,U,&[c.val(v_stage_94),c.val(v_depth_98)])?)};
let _=c.call(c.val(v_report_99),U,&[])?;
}
Ok(U)
}
// callback @ 279
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_110=Cell::new(U);
store(&v_resolve_110,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_110.get(),c.get(c.get(this,S("calibrationTiming"))?,S("settleMs"))?])?)
}
// callback @ 286
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_114=Cell::new(U);
store(&v_resolve_114,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_114.get(),D(50.0)])?)
}
// GWolvesHidClient_calibrateMagneticButtons @ 249
fn v_GWolvesHidClient_calibrateMagneticButtons_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onProgress_92=c.slot(U);
let v_signal_93=Cell::new(U);
c.assign(v_onProgress_92,arg(args,0));
store(&v_signal_93,arg(args,1));
{
let v_stage_94=c.slot(U);
let v_settled_95=c.slot(U);
let v_seen_96=c.slot(U);
let v_last_97=c.slot(U);
let v_depth_98=c.slot(U);
let v_report_99=c.slot(U);
let v_stop_100=Cell::new(U);
if c.truth(c.get(c.get(this,S("product"))?,S("wireless"))?){return Err(c.new_(c.global("Error"),&[S("Calibrate the magnetic switches with the mouse on its cable.")])?);}
c.assign(v_stage_94,S("pressBoth"));
c.assign(v_settled_95,B(false));
c.assign(v_seen_96,B(false));
c.assign(v_last_97,c.method(c.global("Date"),S("now"),&[])?);
c.assign(v_depth_98,c.obj(&[(S("left"),D(0.0)),
(S("right"),D(0.0))]));
c.assign(v_report_99,c.func(v_callback_101,false,Some(this),&[v_depth_98,v_stage_94,v_onProgress_92]));
store(&v_stop_100,c.method(this,S("onButtonDepth"),&[c.func(v_callback_103,false,Some(this),&[v_seen_96,v_last_97,v_depth_98,v_settled_95,v_stage_94,v_report_99])])?);
{let result=(||->Result<Flow,V>{{
let v_response_106=Cell::new(U);
let v_started_107=Cell::new(U);
let _=c.call(c.val(v_onProgress_92),U,&[{let v_obj_108=c.obj(&[]);c.copy(v_obj_108,c.val(v_depth_98))?;
c.set(v_obj_108,S("step"),D(1.0))?;
c.set(v_obj_108,S("steps"),D(3.0))?;
c.set(v_obj_108,S("message"),S("Do not press any buttons until the white LED stops blinking and turns solid green."))?;v_obj_108}])?;
store(&v_response_106,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildCalibrationPayload")?,U,&[])?])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_106.get()])?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not answer the calibration request.")])?);}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_109,false,Some(this),&[])])?)?;
let _={c.assign(v_settled_95,B(true))};
let _={c.assign(v_seen_96,B(false))};
store(&v_started_107,c.method(c.global("Date"),S("now"),&[])?);
let _={c.assign(v_last_97,v_started_107.get())};
let _=c.call(c.val(v_report_99),U,&[])?;
{'v_loop_111: while c.truth(B(!c.eq(c.val(v_stage_94),S("done")))){c.step()?;'v_loop_111_next: {{
let v_now_112=Cell::new(U);
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_113,false,Some(this),&[])])?)?;
if c.truth('v_opt_115: {c.get({let optional=v_signal_93.get();if optional.nil(){break 'v_opt_115 U;}optional},S("aborted"))?}){return Err(c.new_(c.global("Error"),&[S("Calibration cancelled.")])?);}
store(&v_now_112,c.method(c.global("Date"),S("now"),&[])?);
if c.truth({let left=B(!c.truth(c.val(v_seen_96)));if c.truth(left){B(c.cmp(D(c.num(v_now_112.get())-c.num(v_started_107.get())),c.get(c.get(this,S("calibrationTiming"))?,S("noReadingsMs"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("No live button readings arrived from the mouse, so the calibration could not be followed.")])?);
}}
if c.truth({let left=B(c.cmp(D(c.num(v_now_112.get())-c.num(v_started_107.get())),c.get(c.get(this,S("calibrationTiming"))?,S("maxMs"))?)>0.0);if !c.truth(left){{let left=c.val(v_seen_96);if c.truth(left){B(c.cmp(D(c.num(v_now_112.get())-c.num(c.val(v_last_97))),c.get(c.get(this,S("calibrationTiming"))?,S("idleMs"))?)>0.0)}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Calibration did not finish. Fully press and release both buttons as prompted, then try again.")])?);
}}
}}}}
let _=c.call(c.val(v_report_99),U,&[])?;
}Ok(Flow::Next)})();{

let _=c.call(v_stop_100.get(),U,&[])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GWolvesHidClient_close @ 303
fn v_GWolvesHidClient_close_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("depthListeners"))?,S("clear"),&[])?;
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("The G-Wolves device was closed.")])?])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GWolvesHidClient_readProfile @ 310
fn v_GWolvesHidClient_readProfile_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_118=Cell::new(U);
store(&v_profile_118,c.new_(c.global("Uint8Array"),&[D(183.0)])?);
{'v_loop_119: for elem in c.items(c.list(&[c.list(&[D(0.0),D(44.0)]),c.list(&[D(168.0),D(183.0)])]))?{c.step()?;let v_start_120=Cell::new(U);
let v_end_121=Cell::new(U);let v_v_122=elem;store(&v_start_120,c.get(v_v_122,D(0.0))?);store(&v_end_121,c.get(v_v_122,D(1.0))?);'v_loop_119_next: {{

{let v_address_124=Cell::new(U);store(&v_address_124,v_start_120.get());'v_loop_123: while c.truth(B(c.cmp(v_address_124.get(),v_end_121.get())<0.0)){c.step()?;'v_loop_123_next: {{
let v_length_125=Cell::new(U);
store(&v_length_125,c.method(c.global("Math"),S("min"),&[D(10.0),D(c.num(v_end_121.get())-c.num(v_address_124.get()))])?);
let _=c.method(v_profile_118.get(),S("set"),&[c.wait(c.method(this,S("read"),&[v_address_124.get(),v_length_125.get()])?)?,v_address_124.get()])?;
}}let _={let old=v_address_124.get();let new=c.add(old,D(10.0));store(&v_address_124,new);new};}}
}}}}
return Ok(v_profile_118.get());
}
Ok(U)
}
// GWolvesHidClient_read @ 320
fn v_GWolvesHidClient_read_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_127=Cell::new(U);
let v_length_128=Cell::new(U);
store(&v_address_127,arg(args,0));
store(&v_length_128,arg(args,1));
{
let v_response_129=Cell::new(U);
let v_data_130=Cell::new(U);
store(&v_response_129,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildReadPayload")?,U,&[v_address_127.get(),v_length_128.get()])?])?)?);
store(&v_data_130,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesParseReadResponse")?,U,&[v_response_129.get(),v_address_127.get(),v_length_128.get()])?);
if c.truth(B(!c.truth(v_data_130.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("model"))?,S(" flash read failed at 0x"),c.method(v_address_127.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_data_130.get());
}
Ok(U)
}
// GWolvesHidClient_writeScalar @ 327
fn v_GWolvesHidClient_writeScalar_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_132=Cell::new(U);
let v_value_133=Cell::new(U);
store(&v_address_132,arg(args,0));
store(&v_value_133,arg(args,1));
{
let v_response_134=Cell::new(U);
let v_confirmed_135=Cell::new(U);
store(&v_response_134,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildWriteScalarPayload")?,U,&[v_address_132.get(),v_value_133.get()])?])?)?);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_134.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_134.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("write"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_134.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("model"))?,S(" flash write failed at 0x"),c.method(v_address_132.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
store(&v_confirmed_135,c.wait(c.method(this,S("read"),&[v_address_132.get(),D(2.0)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_135.get(),D(0.0))?,v_value_133.get()));if !c.truth(left){B(!c.eq(D((c.int(c.add(c.get(v_confirmed_135.get(),D(0.0))?,c.get(v_confirmed_135.get(),D(1.0))?))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("model"))?,S(" did not retain the value written at 0x"),c.method(v_address_132.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
}
Ok(U)
}
// GWolvesHidClient_write @ 337
fn v_GWolvesHidClient_write_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_137=Cell::new(U);
let v_data_138=Cell::new(U);
store(&v_address_137,arg(args,0));
store(&v_data_138,arg(args,1));
{
let v_response_139=Cell::new(U);
store(&v_response_139,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildWritePayload")?,U,&[v_address_137.get(),v_data_138.get()])?])?)?);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_139.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_139.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("write"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_139.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("model"))?,S(" flash write failed at 0x"),c.method(v_address_137.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 348
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_145=caps[0];
let v_command_142=caps[1];
let v_reject_146=caps[2];


{

if c.truth(B(c.eq('v_opt_149: {c.get({let optional=c.get(this,S("waiter"))?;if optional.nil(){break 'v_opt_149 U;}optional},S("resolve"))?},c.val(v_resolve_145)))){let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};}
let _=c.call(c.val(v_reject_146),U,&[c.new_(c.global("Error"),&[c.concat(&[S("Timed out waiting for G-Wolves command 0x"),c.method(c.val(v_command_142),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 347
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_142=caps[0];
let v_resolve_145=c.slot(U);
let v_reject_146=c.slot(U);
c.assign(v_resolve_145,arg(args,0));
c.assign(v_reject_146,arg(args,1));
{
let v_timer_147=Cell::new(U);
store(&v_timer_147,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_148,false,Some(this),&[v_resolve_145,v_command_142,v_reject_146]),c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_142)),
(S("resolve"),c.val(v_resolve_145)),
(S("reject"),c.val(v_reject_146)),
(S("timer"),v_timer_147.get())]))?};
}
Ok(U)
}
// GWolvesHidClient_transact @ 343
fn v_GWolvesHidClient_transact_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_141=Cell::new(U);
store(&v_payload_141,arg(args,0));
{
let v_command_142=c.slot(U);
let v_response_143=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("Superseded by another G-Wolves request.")])?])?;
c.assign(v_command_142,c.get(v_payload_141.get(),D(0.0))?);
store(&v_response_143,c.new_(c.global("Promise"),&[c.func(v_callback_144,false,Some(this),&[v_command_142])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[v_payload_141.get()])?,S("buffer"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_150=Cell::new(U);store(&v_error_150,caught);{

let _=c.method(this,S("failWaiter"),&[{if c.truth(B(c.is_a(v_error_150.get(),c.global("Error")))){v_error_150.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_150.get()])?])?}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_response_143.get());
}
Ok(U)
}
// GWolvesHidClient_version @ 363
fn v_GWolvesHidClient_version_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_152=Cell::new(U);
store(&v_response_152,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_152.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_152.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("firmware"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_152.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S("v"),{let left=c.get(v_response_152.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},S("."),c.method(c.method({let left=c.get(v_response_152.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// GWolvesHidClient_failWaiter @ 368
fn v_GWolvesHidClient_failWaiter_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_154=Cell::new(U);
store(&v_error_154,arg(args,0));
{
let v_waiter_155=Cell::new(U);
store(&v_waiter_155,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_155.get()))){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_155.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_155.get(),S("reject"),&[v_error_154.get()])?;
}
Ok(U)
}
// callback @ 377
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_159=Cell::new(U);
let v_item_160=Cell::new(U);
store(&v_sum_159,arg(args,0));
store(&v_item_160,arg(args,1));
Ok(c.add(v_sum_159.get(),D(c.num(c.get(v_item_160.get(),S("reportSize"))?)*c.num(c.get(v_item_160.get(),S("reportCount"))?))))
}
// GWolvesHidClient_reportLength @ 376
fn v_GWolvesHidClient_reportLength_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_157=Cell::new(U);
store(&v_report_157,arg(args,0));
{

return Ok(D(c.num(c.method(c.get(v_report_157.get(),S("items"))?,S("reduce"),&[c.func(v_callback_158,false,Some(this),&[]),D(0.0)])?)/c.num(D(8.0))));
}
Ok(U)
}
// callback @ 39
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_164=Cell::new(U);
store(&v_event_164,arg(args,0));
{
let v_response_165=Cell::new(U);
let v_waiter_166=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_164.get(),S("reportId"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?))){return Ok(U);}
store(&v_response_165,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_164.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_164.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_164.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_164.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(B(c.eq(c.get(v_response_165.get(),D(0.0))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_NOTIFICATION")?))){{
let v_depth_167=Cell::new(U);
store(&v_depth_167,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesParseButtonDepth")?,U,&[v_response_165.get()])?);
if c.truth(v_depth_167.get()){{'v_loop_168: for elem in c.items(c.get(this,S("depthListeners"))?)?{c.step()?;let v_listener_169=Cell::new(U);store(&v_listener_169,elem);'v_loop_168_next: {let _=c.call(v_listener_169.get(),U,&[c.get(v_depth_167.get(),S("left"))?,c.get(v_depth_167.get(),S("right"))?])?;}}}}
return Ok(U);
}}
store(&v_waiter_166,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_166.get()));if !c.truth(left){B(!c.eq(c.get(v_response_165.get(),D(0.0))?,c.get(v_waiter_166.get(),S("command"))?))}else{left}}){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_166.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_166.get(),S("resolve"),&[v_response_165.get()])?;
}
Ok(U)
}
// GWolvesHidClient_fields @ 0
fn v_GWolvesHidClient_fields_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("calibrationTiming");c.set(obj,key,{let v_obj_162=c.obj(&[]);c.copy(v_obj_162,c.load("m_drivers_gwolves_hid",super::m_drivers_gwolves_hid::init,"CALIBRATION_TIMING")?)?;v_obj_162})?};
let _={let obj=this;let key=S("receiverModelId");c.set(obj,key,U)?};
let _={let obj=this;let key=S("depthListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_163,false,Some(this),&[]))?};
}
Ok(U)
}
