// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gwolves/xvi-new-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gwolves_xvi_new_hid","xviNewFrame",c.func(v_xviNewFrame_1,false,None,&[]));
c.define("m_drivers_gwolves_xvi_new_hid","xviNewNormalize",c.func(v_xviNewNormalize_11,false,None,&[]));
c.define("m_drivers_gwolves_xvi_new_hid","REPORT_ID",D(0.0));
c.define("m_drivers_gwolves_xvi_new_hid","PACKET_LENGTH",D(64.0));
c.define("m_drivers_gwolves_xvi_new_hid","STATUS_OK",D(161.0));
c.define("m_drivers_gwolves_xvi_new_hid","STATUS_ASLEEP",D(2.0));
c.define("m_drivers_gwolves_xvi_new_hid","PROFILE",D(1.0));
c.define("m_drivers_gwolves_xvi_new_hid","MAX_STAGES",D(7.0));
c.define("m_drivers_gwolves_xvi_new_hid","POLL_DELAY_MS",D(20.0));
c.define("m_drivers_gwolves_xvi_new_hid","POLLS_PER_SEND",D(30.0));
c.define("m_drivers_gwolves_xvi_new_hid","SENDS",D(5.0));
c.define("m_drivers_gwolves_xvi_new_hid","POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(32.0)]),c.list(&[D(4000.0),D(64.0)]),c.list(&[D(8000.0),D(128.0)])])])?);
c.define("m_drivers_gwolves_xvi_new_hid","BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward")]));
c.define("m_drivers_gwolves_xvi_new_hid","BUTTON_ACTIONS",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Left Click"),D(1.0)]),c.list(&[S("Right Click"),D(2.0)]),c.list(&[S("Middle Click"),D(4.0)]),c.list(&[S("Backward"),D(8.0)]),c.list(&[S("Forward"),D(16.0)])])])?);
c.define("m_drivers_gwolves_xvi_new_hid","BUTTON_QUERY_TYPE",D(255.0));
c.define("m_drivers_gwolves_xvi_new_hid","BUTTON_QUERY_LEN",D(10.0));
c.define("m_drivers_gwolves_xvi_new_hid","DPI_STEP",D(50.0));
c.define("m_drivers_gwolves_xvi_new_hid","DPI_MAX",D(30000.0));
c.define("m_drivers_gwolves_xvi_new_hid","LOD_LEVELS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_gwolves_xvi_new_hid","LOD_RAW",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Low"),D(0.7)]),c.list(&[S("Medium"),D(1.0)]),c.list(&[S("High"),D(2.0)])])])?);
c.define("m_drivers_gwolves_xvi_new_hid","SLEEP_MIN_S",D(30.0));
c.define("m_drivers_gwolves_xvi_new_hid","SLEEP_MAX_S",D(600.0));
c.define("m_drivers_gwolves_xvi_new_hid","SLEEP_OFF",c.new_(c.global("Set"),&[c.list(&[D(0.0),D(65280.0),D(65535.0)])])?);
c.define("m_drivers_gwolves_xvi_new_hid","DEBOUNCE_MAX_MS",D(50.0));
c.define("m_drivers_gwolves_xvi_new_hid","GWolvesXviNewHidClient",{let class=c.class("GWolvesXviNewHidClient",U,c.func(v_GWolvesXviNewHidClient_fields_204,false,None,&[]),c.func(v_GWolvesXviNewHidClient_constructor_13,false,None,&[]),&[(true,false,"isSupported",c.func(v_GWolvesXviNewHidClient_isSupported_15,false,None,&[])),
(false,true,"product",c.func(v_GWolvesXviNewHidClient_product_25,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_GWolvesXviNewHidClient_isWirelessPath_27,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_GWolvesXviNewHidClient_pollIntervalMs_28,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GWolvesXviNewHidClient_getDpiOptions_29,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_GWolvesXviNewHidClient_supportedPollingRates_33,false,None,&[])),
(false,false,"open",c.func(v_GWolvesXviNewHidClient_open_35,true,None,&[])),
(false,false,"close",c.func(v_GWolvesXviNewHidClient_close_36,true,None,&[])),
(false,false,"readStatus",c.func(v_GWolvesXviNewHidClient_readStatus_37,true,None,&[])),
(false,false,"setDpi",c.func(v_GWolvesXviNewHidClient_setDpi_68,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GWolvesXviNewHidClient_setPollingRate_81,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GWolvesXviNewHidClient_setLiftOffDistance_85,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_GWolvesXviNewHidClient_getSleepOptions_90,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GWolvesXviNewHidClient_setSleepTimeout_91,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GWolvesXviNewHidClient_setDebounceTime_94,true,None,&[])),
(false,false,"setMotionSync",c.func(v_GWolvesXviNewHidClient_setMotionSync_101,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_GWolvesXviNewHidClient_setAngleSnapping_103,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_GWolvesXviNewHidClient_setButtonMapping_105,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GWolvesXviNewHidClient_setDpiStageValue_114,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GWolvesXviNewHidClient_setActiveDpiStage_130,true,None,&[])),
(false,false,"decodeButtons",c.func(v_GWolvesXviNewHidClient_decodeButtons_135,false,None,&[])),
(false,false,"readButtons",c.func(v_GWolvesXviNewHidClient_readButtons_148,true,None,&[])),
(false,false,"optional",c.func(v_GWolvesXviNewHidClient_optional_153,true,None,&[])),
(false,false,"readFirmware",c.func(v_GWolvesXviNewHidClient_readFirmware_155,true,None,&[])),
(false,false,"readPollingRate",c.func(v_GWolvesXviNewHidClient_readPollingRate_157,true,None,&[])),
(false,false,"readLiftOffDistance",c.func(v_GWolvesXviNewHidClient_readLiftOffDistance_164,true,None,&[])),
(false,false,"readSleep",c.func(v_GWolvesXviNewHidClient_readSleep_167,true,None,&[])),
(false,false,"readDebounce",c.func(v_GWolvesXviNewHidClient_readDebounce_170,true,None,&[])),
(false,false,"readDebounceTimings",c.func(v_GWolvesXviNewHidClient_readDebounceTimings_173,true,None,&[])),
(false,false,"readDpiStages",c.func(v_GWolvesXviNewHidClient_readDpiStages_174,true,None,&[])),
(false,false,"readFlag",c.func(v_GWolvesXviNewHidClient_readFlag_185,true,None,&[])),
(false,false,"writeFlag",c.func(v_GWolvesXviNewHidClient_writeFlag_187,true,None,&[])),
(false,false,"transact",c.func(v_GWolvesXviNewHidClient_transact_193,true,None,&[]))]);class});
Ok(U)
}
// xviNewFrame @ 74
fn v_xviNewFrame_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_2=Cell::new(U);
let v_commandClass_3=Cell::new(U);
let v_command_4=Cell::new(U);
let v_data_5=Cell::new(U);
let v_profile_6=Cell::new(U);
store(&v_length_2,arg(args,0));
store(&v_commandClass_3,arg(args,1));
store(&v_command_4,arg(args,2));
let v_v_7=arg(args,3);store(&v_data_5,if v_v_7.undef(){c.list(&[])}else{v_v_7});
let v_v_8=arg(args,4);store(&v_profile_6,if v_v_8.undef(){c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"PROFILE")?}else{v_v_8});
{
let v_packet_9=Cell::new(U);
store(&v_packet_9,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"PACKET_LENGTH")?])?);
let _=c.method(v_packet_9.get(),S("set"),&[c.list(&{let mut v_v_10=Vec::new();v_v_10.push(D(2.0));v_v_10.push(v_length_2.get());v_v_10.push(v_commandClass_3.get());v_v_10.push(v_command_4.get());v_v_10.extend(c.items({if c.truth(B(c.eq(v_profile_6.get(),Null))){c.list(&[])}else{c.list(&[v_profile_6.get()])}})?);v_v_10.extend(c.items(v_data_5.get())?);v_v_10}),D(2.0)])?;
return Ok(v_packet_9.get());
}
Ok(U)
}
// xviNewNormalize @ 80
fn v_xviNewNormalize_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_12=Cell::new(U);
store(&v_reply_12,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(c.get(v_reply_12.get(),S("length"))?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"PACKET_LENGTH")?)>0.0);if !c.truth(left){B(c.eq(c.get(v_reply_12.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"REPORT_ID")?))}else{left}}){c.method(v_reply_12.get(),S("subarray"),&[D(1.0)])?}else{v_reply_12.get()}});
}
Ok(U)
}
// GWolvesXviNewHidClient_constructor @ 85
fn v_GWolvesXviNewHidClient_constructor_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
store(&v_device_14,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_14.get())?};
}
Ok(U)
}
// callback @ 94
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_23=Cell::new(U);
let v_item_24=Cell::new(U);
store(&v_bits_23,arg(args,0));
store(&v_item_24,arg(args,1));
Ok(c.add(v_bits_23.get(),D(c.num(c.get(v_item_24.get(),S("reportSize"))?)*c.num(c.get(v_item_24.get(),S("reportCount"))?))))
}
// callback @ 93
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_21=Cell::new(U);
store(&v_report_21,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_21.get(),S("reportId"))?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_21.get(),S("items"))?,S("reduce"),&[c.func(v_callback_22,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"PACKET_LENGTH")?)*c.num(D(8.0)))))}else{left}})
}
// callback @ 93
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_19=Cell::new(U);
store(&v_collection_19,arg(args,0));
Ok(c.method(c.get(v_collection_19.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_20,false,Some(this),&[])])?)
}
// GWolvesXviNewHidClient_isSupported @ 88
fn v_GWolvesXviNewHidClient_isSupported_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_16.get(),S("vendorId"))?,c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.eq('v_opt_17: {c.get({let optional=c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(v_device_16.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_17 U;}optional},S("protocol"))?},S("xvi-new")))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_16.get(),S("collections"))?,S("some"),&[c.func(v_callback_18,false,Some(this),&[])])?);
}
Ok(U)
}
// GWolvesXviNewHidClient_product @ 96
fn v_GWolvesXviNewHidClient_product_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_26=Cell::new(U);
store(&v_product_26,c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_product_26.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unrecognized G-Wolves product id 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_product_26.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_isWirelessPath @ 102
fn v_GWolvesXviNewHidClient_isWirelessPath_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("product"))?,S("wireless"))?);
}
Ok(U)
}
// GWolvesXviNewHidClient_pollIntervalMs @ 105
fn v_GWolvesXviNewHidClient_pollIntervalMs_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// GWolvesXviNewHidClient_getDpiOptions @ 108
fn v_GWolvesXviNewHidClient_getDpiOptions_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_30=Cell::new(U);
store(&v_values_30,c.list(&[]));
{let v_dpi_32=Cell::new(U);store(&v_dpi_32,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?);'v_loop_31: while c.truth(B(c.cmp(v_dpi_32.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_MAX")?)<=0.0)){c.step()?;'v_loop_31_next: {let _=c.method(v_values_30.get(),S("push"),&[v_dpi_32.get()])?;}let _={let old=v_dpi_32.get();let new=c.add(old,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?);store(&v_dpi_32,new);new};}}
return Ok(v_values_30.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_supportedPollingRates @ 114
fn v_GWolvesXviNewHidClient_supportedPollingRates_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_34=Vec::new();v_v_34.extend(c.items(c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"POLLING_CODES")?,S("keys"),&[])?)?);v_v_34}));
}
Ok(U)
}
// GWolvesXviNewHidClient_open @ 117
fn v_GWolvesXviNewHidClient_open_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GWolvesXviNewHidClient_close @ 121
fn v_GWolvesXviNewHidClient_close_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 134
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readSleep"),&[])?)
}
// callback @ 135
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDebounceTimings"),&[])?)
}
// callback @ 136
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[D(137.0)])?)
}
// callback @ 137
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[D(132.0)])?)
}
// callback @ 138
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readButtons"),&[])?)
}
// callback @ 162
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_66=Cell::new(U);
let v_v_67=arg(args,0);store(&v_x_66,c.get(v_v_67,D(0.0))?);
Ok(v_x_66.get())
}
// GWolvesXviNewHidClient_readStatus @ 125
fn v_GWolvesXviNewHidClient_readStatus_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_38=Cell::new(U);
let v_wireless_39=Cell::new(U);
let v_firmware_40=Cell::new(U);
let v_battery_41=Cell::new(U);
let v_pollingRateHz_42=Cell::new(U);
let v_stages_43=Cell::new(U);
let v_active_44=Cell::new(U);
let v_liftOffDistance_45=Cell::new(U);
let v_sleep_46=Cell::new(U);
let v_debounce_47=Cell::new(U);
let v_motionSync_48=Cell::new(U);
let v_angleSnapping_49=Cell::new(U);
let v_buttons_50=Cell::new(U);
let v_charging_51=Cell::new(U);
let v_percent_52=Cell::new(U);
let v_v_53=c.get(this,S("product"))?;store(&v_model_38,c.get(v_v_53,S("model"))?);store(&v_wireless_39,c.get(v_v_53,S("wireless"))?);
store(&v_firmware_40,c.wait(c.method(this,S("readFirmware"),&[])?)?);
store(&v_battery_41,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(0.0),D(131.0),c.list(&[]),Null])?])?)?);
store(&v_pollingRateHz_42,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
let v_v_54=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_43,c.get(v_v_54,S("stages"))?);store(&v_active_44,c.get(v_v_54,S("active"))?);
store(&v_liftOffDistance_45,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
store(&v_sleep_46,c.wait(c.method(this,S("optional"),&[c.func(v_callback_55,false,Some(this),&[])])?)?);
store(&v_debounce_47,c.wait(c.method(this,S("optional"),&[c.func(v_callback_56,false,Some(this),&[])])?)?);
store(&v_motionSync_48,c.wait(c.method(this,S("optional"),&[c.func(v_callback_57,false,Some(this),&[])])?)?);
store(&v_angleSnapping_49,c.wait(c.method(this,S("optional"),&[c.func(v_callback_58,false,Some(this),&[])])?)?);
store(&v_buttons_50,c.wait(c.method(this,S("optional"),&[c.func(v_callback_59,false,Some(this),&[])])?)?);
store(&v_charging_51,B(c.eq(c.get(v_battery_41.get(),D(6.0))?,D(1.0))));
store(&v_percent_52,{let left=c.get(v_battery_41.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}});
return Ok({let v_obj_60=c.obj(&[]);c.set(v_obj_60,S("brand"),S("G-Wolves"))?;
c.set(v_obj_60,S("name"),c.concat(&[S("G-Wolves "),v_model_38.get(),S("")]))?;
c.set(v_obj_60,S("batteryPercent"),{if c.truth(B(c.cmp(v_percent_52.get(),D(100.0))<=0.0)){v_percent_52.get()}else{Null}})?;
c.set(v_obj_60,S("batteryState"),{if c.truth(v_charging_51.get()){{if c.truth(B(c.cmp(v_percent_52.get(),D(100.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}})?;
c.set(v_obj_60,S("dpi"),{let left='v_opt_61: {c.get({let optional=c.get(v_stages_43.get(),D(c.num(v_active_44.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_61 U;}optional},D(0.0))?};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_60,S("pollingRateHz"),v_pollingRateHz_42.get())?;
c.set(v_obj_60,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_60,S("activeProfile"),Null)?;
c.set(v_obj_60,S("connectionType"),{if c.truth(v_wireless_39.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_60,S("connectionDetail"),{if c.truth(v_wireless_39.get()){S("2.4 GHz receiver · XVI-new protocol")}else{S("USB · XVI-new protocol")}})?;
c.set(v_obj_60,S("motionSync"),v_motionSync_48.get())?;
c.set(v_obj_60,S("debounceMs"),{let left='v_opt_62: {c.get({let optional=v_debounce_47.get();if optional.nil(){break 'v_opt_62 U;}optional},D(0.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_60,S("sleepTimeout"),v_sleep_46.get())?;
c.set(v_obj_60,S("angleSnapping"),v_angleSnapping_49.get())?;
c.set(v_obj_60,S("rippleControl"),Null)?;
c.set(v_obj_60,S("performanceMode"),Null)?;
c.set(v_obj_60,S("liftOffDistance"),v_liftOffDistance_45.get())?;
c.set(v_obj_60,S("supportedLiftOffDistances"),c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"LOD_LEVELS")?)?);v_v_63}))?;
c.set(v_obj_60,S("firmware"),{if c.truth(v_firmware_40.get()){c.list(&[c.concat(&[S("Mouse "),v_firmware_40.get(),S("")])])}else{c.list(&[])}})?;
c.copy(v_obj_60,{if c.truth(v_buttons_50.get()){c.obj(&[(S("buttonMappings"),c.method(this,S("decodeButtons"),&[v_buttons_50.get()])?),
(S("buttonOptions"),c.list(&{let mut v_v_64=Vec::new();v_v_64.extend(c.items(c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_ACTIONS")?,S("keys"),&[])?)?);v_v_64.push(S("Disable"));v_v_64}))])}else{c.obj(&[])}})?;
c.set(v_obj_60,S("dpiStages"),c.method(v_stages_43.get(),S("map"),&[c.func(v_callback_65,false,Some(this),&[])])?)?;
c.set(v_obj_60,S("activeDpiStage"),D(c.num(v_active_44.get())-c.num(D(1.0))))?;
c.set(v_obj_60,S("ui"),c.obj(&[(S("family"),S("gwolves-xvi")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideRippleControl"),B(true)),
(S("forceShowBattery"),B(false)),
(S("defaultDisplayName"),c.concat(&[S("G-Wolves "),v_model_38.get(),S("")])),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"MAX_STAGES")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?),
(S("maxDpi"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_MAX")?),
(S("stepDpi"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?)]))]))?;v_obj_60});
}
Ok(U)
}
// callback @ 181
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_76=Cell::new(U);
let v_y_77=Cell::new(U);
let v_v_78=arg(args,0);store(&v_x_76,c.get(v_v_78,D(0.0))?);store(&v_y_77,c.get(v_v_78,D(1.0))?);
Ok(c.list(&[D((c.int(v_x_76.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_x_76.get())&c.int(D(255.0)))as f64),D((c.int(v_y_77.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_y_77.get())&c.int(D(255.0)))as f64)]))
}
// GWolvesXviNewHidClient_setDpi @ 174
fn v_GWolvesXviNewHidClient_setDpi_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_69=Cell::new(U);
store(&v_dpi_69,arg(args,0));
{
let v_stages_70=Cell::new(U);
let v_active_71=Cell::new(U);
let v_bytes_72=Cell::new(U);
let v_confirmed_73=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_69.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 50-30,000 DPI in steps of 50.")])])?);}
let v_v_74=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_70,c.get(v_v_74,S("stages"))?);store(&v_active_71,c.get(v_v_74,S("active"))?);
if c.truth(B(c.eq(c.get(v_stages_70.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" reported no DPI stages.")])])?);}
let _={let obj=v_stages_70.get();let key=D(c.num(v_active_71.get())-c.num(D(1.0)));c.set(obj,key,c.list(&[v_dpi_69.get(),v_dpi_69.get()]))?};
store(&v_bytes_72,c.method(v_stages_70.get(),S("flatMap"),&[c.func(v_callback_75,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(30.0),D(1.0),D(1.0),c.list(&{let mut v_v_79=Vec::new();v_v_79.push(c.get(v_stages_70.get(),S("length"))?);v_v_79.extend(c.items(v_bytes_72.get())?);v_v_79})])?])?)?;
store(&v_confirmed_73,'v_opt_80: {c.get({let optional=c.get(c.get(c.wait(c.method(this,S("readDpiStages"),&[])?)?,S("stages"))?,D(c.num(v_active_71.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_80 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_confirmed_73.get(),v_dpi_69.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_73.get();if left.nil(){S("an unknown")}else{left}},S(" DPI instead of "),v_dpi_69.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_73.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_setPollingRate @ 188
fn v_GWolvesXviNewHidClient_setPollingRate_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_82=Cell::new(U);
store(&v_rate_82,arg(args,0));
{
let v_code_83=Cell::new(U);
let v_confirmed_84=Cell::new(U);
store(&v_code_83,c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"POLLING_CODES")?,S("get"),&[v_rate_82.get()])?);
if c.truth({let left=B(c.eq(v_code_83.get(),U));if !c.truth(left){B(!c.truth(c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[v_rate_82.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" does not support "),v_rate_82.get(),S(" Hz on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(0.0),c.list(&[v_code_83.get()])])?])?)?;
store(&v_confirmed_84,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_84.get(),v_rate_82.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_84.get(),S(" Hz instead of "),v_rate_82.get(),S(" Hz.")])])?);}
return Ok(v_confirmed_84.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_setLiftOffDistance @ 199
fn v_GWolvesXviNewHidClient_setLiftOffDistance_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_86=Cell::new(U);
store(&v_value_86,arg(args,0));
{
let v_mm_87=Cell::new(U);
let v_encoded_88=Cell::new(U);
let v_confirmed_89=Cell::new(U);
store(&v_mm_87,c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"LOD_RAW")?,S("get"),&[v_value_86.get()])?);
if c.truth(B(c.eq(v_mm_87.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" offers only the 0.7 mm, 1 mm and 2 mm lift-off distances.")])])?);}
store(&v_encoded_88,{if c.truth(B(c.cmp(v_mm_87.get(),D(1.0))>=0.0)){v_mm_87.get()}else{D((c.int(c.method(c.global("Math"),S("round"),&[D(c.num(v_mm_87.get())*c.num(D(10.0)))])?)|c.int(D(128.0)))as f64)}});
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(8.0),c.list(&[v_encoded_88.get()])])?])?)?;
store(&v_confirmed_89,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_89.get(),v_value_86.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_89.get();if left.nil(){S("an unknown")}else{left}},S(" LOD instead of "),v_value_86.get(),S(".")])])?);}
return Ok(v_confirmed_89.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_getSleepOptions @ 211
fn v_GWolvesXviNewHidClient_getSleepOptions_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(30.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0)]));
}
Ok(U)
}
// GWolvesXviNewHidClient_setSleepTimeout @ 214
fn v_GWolvesXviNewHidClient_setSleepTimeout_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_92=Cell::new(U);
store(&v_seconds_92,arg(args,0));
{
let v_confirmed_93=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_92.get()])?));if !c.truth(left){B(c.cmp(v_seconds_92.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SLEEP_MIN_S")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_92.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SLEEP_MAX_S")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" sleeps after "),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SLEEP_MIN_S")?,S("-"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SLEEP_MAX_S")?,S(" seconds.")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(3.0),D(0.0),D(7.0),c.list(&[D((c.int(v_seconds_92.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_seconds_92.get())&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_93,c.wait(c.method(this,S("readSleep"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_93.get(),v_seconds_92.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_93.get();if left.nil(){S("no")}else{left}},S(" sleep timeout instead of "),v_seconds_92.get(),S(" s.")])])?);}
return Ok(v_confirmed_93.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_setDebounceTime @ 224
fn v_GWolvesXviNewHidClient_setDebounceTime_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_95=Cell::new(U);
store(&v_milliseconds_95,arg(args,0));
{
let v_select_96=Cell::new(U);
let v_timings_97=Cell::new(U);
let v_confirmed_98=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_95.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_95.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_95.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 0-"),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DEBOUNCE_MAX_MS")?,S(" ms of debounce.")])])?);
}}
let v_v_99=c.wait(c.method(this,S("readDebounce"),&[])?)?;store(&v_select_96,c.get(v_v_99,S("select"))?);store(&v_timings_97,c.get(v_v_99,S("timings"))?);
let _={let obj=v_timings_97.get();let key=D(0.0);c.set(obj,key,v_milliseconds_95.get())?};
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(5.0),D(0.0),D(8.0),c.list(&{let mut v_v_100=Vec::new();v_v_100.push(v_select_96.get());v_v_100.extend(c.items(v_timings_97.get())?);v_v_100})])?])?)?;
store(&v_confirmed_98,c.get(c.wait(c.method(this,S("readDebounceTimings"),&[])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_98.get(),v_milliseconds_95.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_98.get(),S(" ms debounce instead of "),v_milliseconds_95.get(),S(" ms.")])])?);}
return Ok(v_confirmed_98.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_setMotionSync @ 236
fn v_GWolvesXviNewHidClient_setMotionSync_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_102=Cell::new(U);
store(&v_enabled_102,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[D(9.0),D(137.0),v_enabled_102.get(),S("Motion Sync")])?);
}
Ok(U)
}
// GWolvesXviNewHidClient_setAngleSnapping @ 239
fn v_GWolvesXviNewHidClient_setAngleSnapping_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_104=Cell::new(U);
store(&v_enabled_104,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[D(4.0),D(132.0),v_enabled_104.get(),S("angle snapping")])?);
}
Ok(U)
}
// GWolvesXviNewHidClient_setButtonMapping @ 243
fn v_GWolvesXviNewHidClient_setButtonMapping_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_106=Cell::new(U);
let v_action_107=Cell::new(U);
store(&v_button_106,arg(args,0));
store(&v_action_107,arg(args,1));
{
let v_index_108=Cell::new(U);
let v_table_109=Cell::new(U);
let v_current_110=Cell::new(U);
let v_slot_111=Cell::new(U);
let v_confirmed_112=Cell::new(U);
store(&v_index_108,c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTONS")?,S("indexOf"),&[v_button_106.get()])?);
if c.truth(B(c.cmp(v_index_108.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" has no \""),v_button_106.get(),S("\" button.")])])?);}
store(&v_table_109,c.wait(c.method(this,S("readButtons"),&[])?)?);
store(&v_current_110,c.method(this,S("decodeButtons"),&[v_table_109.get()])?);
if c.truth({let left=B(!c.eq(v_action_107.get(),S("Disable")));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_ACTIONS")?,S("has"),&[v_action_107.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_107.get(),S("\".")])])?);
}}
let _={let obj=v_current_110.get();let key=v_button_106.get();c.set(obj,key,v_action_107.get())?};
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[v_current_110.get()])?,S("includes"),&[S("Left Click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
store(&v_slot_111,c.add(v_index_108.get(),D(1.0)));
if c.truth(B(c.eq(v_action_107.get(),S("Disable")))){{

let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(5.0),D(3.0),D(0.0),c.list(&[v_slot_111.get(),D(0.0),D(0.0),D(0.0)])])?])?)?;
}}else{{
let v_code_113=Cell::new(U);
store(&v_code_113,c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_ACTIONS")?,S("get"),&[v_action_107.get()])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(6.0),D(3.0),D(0.0),c.list(&[v_slot_111.get(),D(0.0),D(1.0),D(1.0),v_code_113.get()])])?])?)?;
}}
store(&v_confirmed_112,c.get(c.method(this,S("decodeButtons"),&[c.wait(c.method(this,S("readButtons"),&[])?)?])?,v_button_106.get())?);
if c.truth(B(!c.eq(v_confirmed_112.get(),v_action_107.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_112.get(),S(" on "),v_button_106.get(),S(" instead of "),v_action_107.get(),S(".")])])?);}
}
Ok(U)
}
// callback @ 279
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_115=caps[0];
let v_dpi_116=caps[1];
let v_x_122=Cell::new(U);
let v_yy_123=Cell::new(U);
let v_at_124=Cell::new(U);
let v_v_125=arg(args,0);store(&v_x_122,c.get(v_v_125,D(0.0))?);store(&v_yy_123,c.get(v_v_125,D(1.0))?);
store(&v_at_124,arg(args,1));
{
let v_next_126=Cell::new(U);
let v_keepY_127=Cell::new(U);
store(&v_next_126,{if c.truth(B(c.eq(v_at_124.get(),c.val(v_stage_115)))){c.val(v_dpi_116)}else{v_x_122.get()}});
store(&v_keepY_127,{if c.truth(B(c.eq(v_at_124.get(),c.val(v_stage_115)))){{if c.truth(B(c.eq(v_yy_123.get(),v_x_122.get()))){c.val(v_dpi_116)}else{v_yy_123.get()}}}else{v_yy_123.get()}});
return Ok(c.list(&[D((c.int(v_next_126.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_next_126.get())&c.int(D(255.0)))as f64),D((c.int(v_keepY_127.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_keepY_127.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// GWolvesXviNewHidClient_setDpiStageValue @ 272
fn v_GWolvesXviNewHidClient_setDpiStageValue_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_115=c.slot(U);
let v_dpi_116=c.slot(U);
c.assign(v_stage_115,arg(args,0));
c.assign(v_dpi_116,arg(args,1));
{
let v_stages_117=Cell::new(U);
let v_bytes_118=Cell::new(U);
let v_confirmed_119=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_dpi_116)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_116),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_116),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.val(v_dpi_116))%c.num(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 50-30,000 DPI in steps of 50.")])])?);
}}
let v_v_120=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_117,c.get(v_v_120,S("stages"))?);
if c.truth({let left=B(c.cmp(c.val(v_stage_115),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.val(v_stage_115),c.get(v_stages_117.get(),S("length"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(c.val(v_stage_115),D(1.0)),S(".")])])?);}
store(&v_bytes_118,c.method(v_stages_117.get(),S("flatMap"),&[c.func(v_callback_121,false,Some(this),&[v_stage_115,v_dpi_116])])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(30.0),D(1.0),D(1.0),c.list(&{let mut v_v_128=Vec::new();v_v_128.push(c.get(v_stages_117.get(),S("length"))?);v_v_128.extend(c.items(v_bytes_118.get())?);v_v_128})])?])?)?;
store(&v_confirmed_119,'v_opt_129: {c.get({let optional=c.get(c.get(c.wait(c.method(this,S("readDpiStages"),&[])?)?,S("stages"))?,c.val(v_stage_115))?;if optional.nil(){break 'v_opt_129 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_confirmed_119.get(),c.val(v_dpi_116)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_119.get();if left.nil(){S("an unknown")}else{left}},S(" DPI on stage "),c.add(c.val(v_stage_115),D(1.0)),S(" instead of "),c.val(v_dpi_116),S(" DPI.")])])?);}
return Ok(v_confirmed_119.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_setActiveDpiStage @ 291
fn v_GWolvesXviNewHidClient_setActiveDpiStage_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_131=Cell::new(U);
store(&v_stage_131,arg(args,0));
{
let v_stages_132=Cell::new(U);
let v_confirmed_133=Cell::new(U);
let v_v_134=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_132,c.get(v_v_134,S("stages"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_131.get()])?));if !c.truth(left){B(c.cmp(v_stage_131.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_131.get(),c.get(v_stages_132.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(v_stage_131.get(),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(2.0),c.list(&[c.add(v_stage_131.get(),D(1.0))])])?])?)?;
store(&v_confirmed_133,D(c.num({let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(130.0)])?])?)?,D(7.0))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0))));
if c.truth(B(!c.eq(v_confirmed_133.get(),v_stage_131.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept DPI stage "),c.add(v_confirmed_133.get(),D(1.0)),S(" active instead of stage "),c.add(v_stage_131.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_133.get());
}
Ok(U)
}
// callback @ 303
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_139=Cell::new(U);
let v_code_140=Cell::new(U);
let v_v_141=arg(args,0);store(&v_label_139,c.get(v_v_141,D(0.0))?);store(&v_code_140,c.get(v_v_141,D(1.0))?);
Ok(c.list(&[v_code_140.get(),v_label_139.get()]))
}
// callback @ 304
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_136=caps[0];
let v_labels_137=caps[1];
let v_name_144=Cell::new(U);
let v_slot_145=Cell::new(U);
store(&v_name_144,arg(args,0));
store(&v_slot_145,arg(args,1));
{
let v_type_146=Cell::new(U);
let v_code_147=Cell::new(U);
store(&v_type_146,c.get(c.val(v_table_136),D(c.num(v_slot_145.get())*c.num(D(2.0))))?);
store(&v_code_147,c.get(c.val(v_table_136),c.add(D(c.num(v_slot_145.get())*c.num(D(2.0))),D(1.0)))?);
if c.truth(B(c.eq(v_type_146.get(),D(0.0)))){return Ok(c.list(&[v_name_144.get(),S("Disable")]));}
if c.truth(B(c.eq(v_type_146.get(),D(1.0)))){return Ok(c.list(&[v_name_144.get(),{let left=c.method(c.val(v_labels_137),S("get"),&[v_code_147.get()])?;if left.nil(){S("Custom")}else{left}}]));}
return Ok(c.list(&[v_name_144.get(),S("Custom")]));
}
Ok(U)
}
// GWolvesXviNewHidClient_decodeButtons @ 302
fn v_GWolvesXviNewHidClient_decodeButtons_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_136=c.slot(U);
c.assign(v_table_136,arg(args,0));
{
let v_labels_137=c.slot(U);
c.assign(v_labels_137,c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_142=Vec::new();v_v_142.extend(c.items(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_ACTIONS")?)?);v_v_142}),S("map"),&[c.func(v_callback_138,false,Some(this),&[])])?])?);
return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTONS")?,S("map"),&[c.func(v_callback_143,false,Some(this),&[v_table_136,v_labels_137])])?])?);
}
Ok(U)
}
// GWolvesXviNewHidClient_readButtons @ 315
fn v_GWolvesXviNewHidClient_readButtons_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_149=Cell::new(U);
store(&v_table_149,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTONS")?,S("length"))?)*c.num(D(2.0)))])?);
{let v_slot_151=Cell::new(U);store(&v_slot_151,D(0.0));'v_loop_150: while c.truth(B(c.cmp(v_slot_151.get(),c.get(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTONS")?,S("length"))?)<0.0)){c.step()?;'v_loop_150_next: {{
let v_reply_152=Cell::new(U);
store(&v_reply_152,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(15.0),D(3.0),D(128.0),c.list(&[c.add(v_slot_151.get(),D(1.0)),D(0.0),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_QUERY_TYPE")?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"BUTTON_QUERY_LEN")?])])?])?)?);
let _={let obj=v_table_149.get();let key=D(c.num(v_slot_151.get())*c.num(D(2.0)));c.set(obj,key,{let left=c.get(v_reply_152.get(),D(9.0))?;if left.nil(){D(255.0)}else{left}})?};
let _={let obj=v_table_149.get();let key=c.add(D(c.num(v_slot_151.get())*c.num(D(2.0))),D(1.0));c.set(obj,key,{let left=c.get(v_reply_152.get(),D(11.0))?;if left.nil(){D(0.0)}else{left}})?};
}}let _={let old=v_slot_151.get();let new=c.add(old,D(1.0));store(&v_slot_151,new);new};}}
return Ok(v_table_149.get());
}
Ok(U)
}
// GWolvesXviNewHidClient_optional @ 325
fn v_GWolvesXviNewHidClient_optional_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_154=Cell::new(U);
store(&v_read_154,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_154.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GWolvesXviNewHidClient_readFirmware @ 333
fn v_GWolvesXviNewHidClient_readFirmware_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_156=Cell::new(U);
store(&v_reply_156,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(16.0),D(0.0),D(129.0),c.list(&[]),Null])?])?)?);
if c.truth(B(!c.eq(c.get(v_reply_156.get(),D(5.0))?,D(129.0)))){return Ok(Null);}
return Ok(c.concat(&[S(""),c.get(v_reply_156.get(),D(6.0))?,S("."),c.get(v_reply_156.get(),D(7.0))?,S("."),c.get(v_reply_156.get(),D(8.0))?,S("."),c.get(v_reply_156.get(),D(9.0))?,S("")]));
}
Ok(U)
}
// callback @ 346
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_158=caps[0];
let v_value_161=Cell::new(U);
let v_v_162=arg(args,0);store(&v_value_161,c.get(v_v_162,D(1.0))?);
Ok(B(c.eq(v_value_161.get(),c.val(v_code_158))))
}
// GWolvesXviNewHidClient_readPollingRate @ 341
fn v_GWolvesXviNewHidClient_readPollingRate_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_code_158=c.slot(U);
c.assign(v_code_158,c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(128.0)])?])?)?,D(7.0))?);
if c.truth(B(c.eq(c.val(v_code_158),D(16.0)))){let _={c.assign(v_code_158,D(1.0))};}
return Ok({let left='v_opt_159: {c.get({let optional=c.method(c.list(&{let mut v_v_163=Vec::new();v_v_163.extend(c.items(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"POLLING_CODES")?)?);v_v_163}),S("find"),&[c.func(v_callback_160,false,Some(this),&[v_code_158])])?;if optional.nil(){break 'v_opt_159 U;}optional},D(0.0))?};if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// GWolvesXviNewHidClient_readLiftOffDistance @ 348
fn v_GWolvesXviNewHidClient_readLiftOffDistance_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_raw_165=Cell::new(U);
let v_mm_166=Cell::new(U);
store(&v_raw_165,c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(136.0)])?])?)?,D(7.0))?);
store(&v_mm_166,{if c.truth(B(c.cmp(v_raw_165.get(),D(128.0))>=0.0)){D(c.num(D((c.int(v_raw_165.get())&c.int(D(127.0)))as f64))/c.num(D(10.0)))}else{v_raw_165.get()}});
return Ok({if c.truth(B(c.eq(v_mm_166.get(),D(0.7)))){S("Low")}else{{if c.truth(B(c.eq(v_mm_166.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_mm_166.get(),D(2.0)))){S("High")}else{Null}}}}}});
}
Ok(U)
}
// GWolvesXviNewHidClient_readSleep @ 353
fn v_GWolvesXviNewHidClient_readSleep_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_168=Cell::new(U);
let v_seconds_169=Cell::new(U);
store(&v_reply_168,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(3.0),D(0.0),D(135.0)])?])?)?);
store(&v_seconds_169,D((c.int(D((c.int({let left=c.get(v_reply_168.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_168.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok({if c.truth(c.method(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SLEEP_OFF")?,S("has"),&[v_seconds_169.get()])?){Null}else{v_seconds_169.get()}});
}
Ok(U)
}
// GWolvesXviNewHidClient_readDebounce @ 358
fn v_GWolvesXviNewHidClient_readDebounce_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_171=Cell::new(U);
store(&v_reply_171,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(5.0),D(0.0),D(136.0)])?])?)?);
return Ok(c.obj(&[(S("select"),{let left=c.get(v_reply_171.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}),
(S("timings"),c.list(&{let mut v_v_172=Vec::new();v_v_172.extend(c.items(c.method(v_reply_171.get(),S("slice"),&[D(8.0),D(11.0)])?)?);v_v_172}))]));
}
Ok(U)
}
// GWolvesXviNewHidClient_readDebounceTimings @ 363
fn v_GWolvesXviNewHidClient_readDebounceTimings_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.wait(c.method(this,S("readDebounce"),&[])?)?,S("timings"))?);
}
Ok(U)
}
// callback @ 369
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_175=caps[0];
let v_index_181=Cell::new(U);
store(&v_index_181,arg(args,0));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_table_175),v_index_181.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_table_175),c.add(v_index_181.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))
}
// callback @ 370
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_word_177=caps[0];
let v___183=Cell::new(U);
let v_stage_184=Cell::new(U);
store(&v___183,arg(args,0));
store(&v_stage_184,arg(args,1));
Ok(c.list(&[c.call(c.val(v_word_177),U,&[c.add(D(8.0),D(c.num(v_stage_184.get())*c.num(D(4.0))))])?,c.call(c.val(v_word_177),U,&[c.add(D(10.0),D(c.num(v_stage_184.get())*c.num(D(4.0))))])?]))
}
// GWolvesXviNewHidClient_readDpiStages @ 366
fn v_GWolvesXviNewHidClient_readDpiStages_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_175=c.slot(U);
let v_count_176=Cell::new(U);
let v_word_177=c.slot(U);
let v_stages_178=Cell::new(U);
let v_active_179=Cell::new(U);
c.assign(v_table_175,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(10.0),D(1.0),D(129.0),c.list(&[c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"MAX_STAGES")?])])?])?)?);
store(&v_count_176,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_table_175),D(7.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"MAX_STAGES")?])?);
c.assign(v_word_177,c.func(v_callback_180,false,Some(this),&[v_table_175]));
store(&v_stages_178,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_176.get())]),c.func(v_callback_182,false,Some(this),&[v_word_177])])?);
store(&v_active_179,{let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),D(130.0)])?])?)?,D(7.0))?;if left.nil(){D(1.0)}else{left}});
return Ok(c.obj(&[(S("stages"),v_stages_178.get()),
(S("active"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_active_179.get(),D(1.0)])?,c.method(c.global("Math"),S("max"),&[v_count_176.get(),D(1.0)])?])?)]));
}
Ok(U)
}
// GWolvesXviNewHidClient_readFlag @ 374
fn v_GWolvesXviNewHidClient_readFlag_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_186=Cell::new(U);
store(&v_command_186,arg(args,0));
{

return Ok(B(c.eq(c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),v_command_186.get()])?])?)?,D(7.0))?,D(1.0))));
}
Ok(U)
}
// GWolvesXviNewHidClient_writeFlag @ 377
fn v_GWolvesXviNewHidClient_writeFlag_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_setCommand_188=Cell::new(U);
let v_getCommand_189=Cell::new(U);
let v_enabled_190=Cell::new(U);
let v_label_191=Cell::new(U);
store(&v_setCommand_188,arg(args,0));
store(&v_getCommand_189,arg(args,1));
store(&v_enabled_190,arg(args,2));
store(&v_label_191,arg(args,3));
{
let v_confirmed_192=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewFrame")?,U,&[D(2.0),D(1.0),v_setCommand_188.get(),c.list(&[{if c.truth(v_enabled_190.get()){D(1.0)}else{D(0.0)}}])])?])?)?;
store(&v_confirmed_192,c.wait(c.method(this,S("readFlag"),&[v_getCommand_189.get()])?)?);
if c.truth(B(!c.eq(v_confirmed_192.get(),v_enabled_190.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_label_191.get(),S(" "),{if c.truth(v_confirmed_192.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_192.get());
}
Ok(U)
}
// callback @ 392
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_203=Cell::new(U);
store(&v_resolve_203,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_203.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"POLL_DELAY_MS")?])?)
}
// GWolvesXviNewHidClient_transact @ 384
fn v_GWolvesXviNewHidClient_transact_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_194=Cell::new(U);
store(&v_request_194,arg(args,0));
{
let v_echoAt_195=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_echoAt_195,{if c.truth(B(c.eq(c.get(v_request_194.get(),D(1.0))?,D(0.0)))){D(5.0)}else{D(2.0)}});
{let v_send_197=Cell::new(U);store(&v_send_197,D(0.0));'v_loop_196: while c.truth(B(c.cmp(v_send_197.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"SENDS")?)<0.0)){c.step()?;'v_loop_196_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"REPORT_ID")?,v_request_194.get()])?)?;
{let v_poll_199=Cell::new(U);store(&v_poll_199,D(0.0));'v_loop_198: while c.truth(B(c.cmp(v_poll_199.get(),c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"POLLS_PER_SEND")?)<0.0)){c.step()?;'v_loop_198_next: {{
let v_view_200=Cell::new(U);
let v_reply_201=Cell::new(U);
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_202,false,Some(this),&[])])?)?;
store(&v_view_200,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"REPORT_ID")?])?)?);
store(&v_reply_201,c.call(c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"xviNewNormalize")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_200.get(),S("buffer"))?,c.get(v_view_200.get(),S("byteOffset"))?,c.get(v_view_200.get(),S("byteLength"))?])?])?);
if c.truth(B(!c.eq(c.get(v_reply_201.get(),v_echoAt_195.get())?,c.get(v_request_194.get(),v_echoAt_195.get())?))){break 'v_loop_198_next;}
if c.truth(B(c.eq(c.get(v_reply_201.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"STATUS_OK")?))){return Ok(v_reply_201.get());}
if c.truth(B(c.eq(c.get(v_reply_201.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"STATUS_ASLEEP")?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" is asleep or out of range. Move it, then retry.")])])?);}
if c.truth(B(c.cmp({let left=c.get(v_reply_201.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_drivers_gwolves_xvi_new_hid",super::m_drivers_gwolves_xvi_new_hid::init,"STATUS_OK")?)>0.0)){break 'v_loop_198;}
}}let _={let old=v_poll_199.get();let new=c.add(old,D(1.0));store(&v_poll_199,new);new};}}
}}let _={let old=v_send_197.get();let new=c.add(old,D(1.0));store(&v_send_197,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" did not answer command 0x"),c.method(c.get(v_request_194.get(),v_echoAt_195.get())?,S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// GWolvesXviNewHidClient_fields @ 0
fn v_GWolvesXviNewHidClient_fields_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
