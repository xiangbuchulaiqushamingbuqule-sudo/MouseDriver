// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gwolves/xvi-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gwolves_xvi_hid","gwolvesXviFrame",c.func(v_gwolvesXviFrame_1,false,None,&[]));
c.define("m_drivers_gwolves_xvi_hid","gwolvesXviLegacy",c.func(v_gwolvesXviLegacy_9,false,None,&[]));
c.define("m_drivers_gwolves_xvi_hid","gwolvesXviNormalize",c.func(v_gwolvesXviNormalize_17,false,None,&[]));
c.define("m_drivers_gwolves_xvi_hid","REPORT_ID",D(0.0));
c.define("m_drivers_gwolves_xvi_hid","PACKET_LENGTH",D(64.0));
c.define("m_drivers_gwolves_xvi_hid","STATUS_OK",D(161.0));
c.define("m_drivers_gwolves_xvi_hid","STATUS_ASLEEP",D(2.0));
c.define("m_drivers_gwolves_xvi_hid","STATUS_RECEIVER_ONLY",D(160.0));
c.define("m_drivers_gwolves_xvi_hid","MOUSE",D(2.0));
c.define("m_drivers_gwolves_xvi_hid","PROFILE",D(1.0));
c.define("m_drivers_gwolves_xvi_hid","MAX_STAGES",D(7.0));
c.define("m_drivers_gwolves_xvi_hid","POLL_DELAY_MS",D(20.0));
c.define("m_drivers_gwolves_xvi_hid","POLLS_PER_SEND",D(30.0));
c.define("m_drivers_gwolves_xvi_hid","SENDS",D(5.0));
c.define("m_drivers_gwolves_xvi_hid","POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(32.0)]),c.list(&[D(4000.0),D(64.0)]),c.list(&[D(8000.0),D(128.0)])])])?);
c.define("m_drivers_gwolves_xvi_hid","DPI_STEP",D(50.0));
c.define("m_drivers_gwolves_xvi_hid","DPI_MAX",D(26000.0));
c.define("m_drivers_gwolves_xvi_hid","SLEEP_MIN_S",D(30.0));
c.define("m_drivers_gwolves_xvi_hid","SLEEP_MAX_S",D(600.0));
c.define("m_drivers_gwolves_xvi_hid","SLEEP_OFF",c.new_(c.global("Set"),&[c.list(&[D(0.0),D(65280.0),D(65535.0)])])?);
c.define("m_drivers_gwolves_xvi_hid","DEBOUNCE_MAX_MS",D(80.0));
c.define("m_drivers_gwolves_xvi_hid","BUTTON_RECORD",D(6.0));
c.define("m_drivers_gwolves_xvi_hid","BUTTON_TABLE",D(36.0));
c.define("m_drivers_gwolves_xvi_hid","BUTTONS",c.list(&[S("Left"),S("Right"),S("Middle"),S("Back"),S("Forward")]));
c.define("m_drivers_gwolves_xvi_hid","BUTTON_ACTIONS",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Left Click"),D(1.0)]),c.list(&[S("Right Click"),D(2.0)]),c.list(&[S("Middle Click"),D(3.0)]),c.list(&[S("Backward"),D(4.0)]),c.list(&[S("Forward"),D(5.0)]),c.list(&[S("DPI Loop"),D(11.0)]),c.list(&[S("DPI+"),D(9.0)]),c.list(&[S("DPI-"),D(10.0)]),c.list(&[S("Disable"),D(8.0)])])])?);
c.define("m_drivers_gwolves_xvi_hid","LEFT_CLICK",D(1.0));
c.define("m_drivers_gwolves_xvi_hid","GWolvesXviHidClient",{let class=c.class("GWolvesXviHidClient",U,c.func(v_GWolvesXviHidClient_fields_186,false,None,&[]),c.func(v_GWolvesXviHidClient_constructor_19,false,None,&[]),&[(true,false,"isSupported",c.func(v_GWolvesXviHidClient_isSupported_21,false,None,&[])),
(false,true,"product",c.func(v_GWolvesXviHidClient_product_31,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_GWolvesXviHidClient_isWirelessPath_33,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_GWolvesXviHidClient_pollIntervalMs_34,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GWolvesXviHidClient_getDpiOptions_35,false,None,&[])),
(false,true,"liftOffCodes",c.func(v_GWolvesXviHidClient_liftOffCodes_39,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_GWolvesXviHidClient_supportedPollingRates_40,false,None,&[])),
(false,false,"open",c.func(v_GWolvesXviHidClient_open_46,true,None,&[])),
(false,false,"close",c.func(v_GWolvesXviHidClient_close_47,true,None,&[])),
(false,false,"readStatus",c.func(v_GWolvesXviHidClient_readStatus_48,true,None,&[])),
(false,false,"setDpi",c.func(v_GWolvesXviHidClient_setDpi_76,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GWolvesXviHidClient_setPollingRate_89,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GWolvesXviHidClient_setLiftOffDistance_93,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_GWolvesXviHidClient_getSleepOptions_97,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GWolvesXviHidClient_setSleepTimeout_98,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GWolvesXviHidClient_setDebounceTime_101,true,None,&[])),
(false,false,"setMotionSync",c.func(v_GWolvesXviHidClient_setMotionSync_105,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_GWolvesXviHidClient_setAngleSnapping_107,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_GWolvesXviHidClient_setButtonMapping_109,true,None,&[])),
(false,false,"decodeButtons",c.func(v_GWolvesXviHidClient_decodeButtons_120,false,None,&[])),
(false,false,"readButtons",c.func(v_GWolvesXviHidClient_readButtons_131,true,None,&[])),
(false,false,"readSleep",c.func(v_GWolvesXviHidClient_readSleep_135,true,None,&[])),
(false,false,"readDebounce",c.func(v_GWolvesXviHidClient_readDebounce_138,true,None,&[])),
(false,false,"readFlag",c.func(v_GWolvesXviHidClient_readFlag_140,true,None,&[])),
(false,false,"writeFlag",c.func(v_GWolvesXviHidClient_writeFlag_142,true,None,&[])),
(false,false,"optional",c.func(v_GWolvesXviHidClient_optional_147,true,None,&[])),
(false,false,"readPollingRate",c.func(v_GWolvesXviHidClient_readPollingRate_149,true,None,&[])),
(false,false,"readLiftOffDistance",c.func(v_GWolvesXviHidClient_readLiftOffDistance_156,true,None,&[])),
(false,false,"readDpiStages",c.func(v_GWolvesXviHidClient_readDpiStages_163,true,None,&[])),
(false,false,"transact",c.func(v_GWolvesXviHidClient_transact_174,true,None,&[]))]);class});
Ok(U)
}
// gwolvesXviFrame @ 73
fn v_gwolvesXviFrame_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_2=Cell::new(U);
let v_commandClass_3=Cell::new(U);
let v_command_4=Cell::new(U);
let v_data_5=Cell::new(U);
store(&v_length_2,arg(args,0));
store(&v_commandClass_3,arg(args,1));
store(&v_command_4,arg(args,2));
let v_v_6=arg(args,3);store(&v_data_5,if v_v_6.undef(){c.list(&[])}else{v_v_6});
{
let v_packet_7=Cell::new(U);
store(&v_packet_7,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PACKET_LENGTH")?])?);
let _=c.method(v_packet_7.get(),S("set"),&[c.list(&{let mut v_v_8=Vec::new();v_v_8.push(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"MOUSE")?);v_v_8.push(v_length_2.get());v_v_8.push(v_commandClass_3.get());v_v_8.push(v_command_4.get());v_v_8.extend(c.items(v_data_5.get())?);v_v_8}),D(2.0)])?;
return Ok(v_packet_7.get());
}
Ok(U)
}
// gwolvesXviLegacy @ 78
fn v_gwolvesXviLegacy_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_10=Cell::new(U);
let v_command_11=Cell::new(U);
let v_wireless_12=Cell::new(U);
let v_data_13=Cell::new(U);
store(&v_length_10,arg(args,0));
store(&v_command_11,arg(args,1));
store(&v_wireless_12,arg(args,2));
let v_v_14=arg(args,3);store(&v_data_13,if v_v_14.undef(){c.list(&[])}else{v_v_14});
{
let v_packet_15=Cell::new(U);
store(&v_packet_15,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PACKET_LENGTH")?])?);
let _=c.method(v_packet_15.get(),S("set"),&[c.list(&{let mut v_v_16=Vec::new();v_v_16.push(v_length_10.get());v_v_16.push(v_command_11.get());v_v_16.push({if c.truth(v_wireless_12.get()){D(1.0)}else{D(0.0)}});v_v_16.extend(c.items(v_data_13.get())?);v_v_16}),D(1.0)])?;
return Ok(v_packet_15.get());
}
Ok(U)
}
// gwolvesXviNormalize @ 84
fn v_gwolvesXviNormalize_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_18=Cell::new(U);
store(&v_reply_18,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(c.get(v_reply_18.get(),S("length"))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PACKET_LENGTH")?)>0.0);if !c.truth(left){B(c.eq(c.get(v_reply_18.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"REPORT_ID")?))}else{left}}){c.method(v_reply_18.get(),S("subarray"),&[D(1.0)])?}else{v_reply_18.get()}});
}
Ok(U)
}
// GWolvesXviHidClient_constructor @ 89
fn v_GWolvesXviHidClient_constructor_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_20.get())?};
}
Ok(U)
}
// callback @ 98
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_29=Cell::new(U);
let v_item_30=Cell::new(U);
store(&v_bits_29,arg(args,0));
store(&v_item_30,arg(args,1));
Ok(c.add(v_bits_29.get(),D(c.num(c.get(v_item_30.get(),S("reportSize"))?)*c.num(c.get(v_item_30.get(),S("reportCount"))?))))
}
// callback @ 97
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_27=Cell::new(U);
store(&v_report_27,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_27.get(),S("reportId"))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"REPORT_ID")?));if c.truth(left){B(c.eq(c.method(c.get(v_report_27.get(),S("items"))?,S("reduce"),&[c.func(v_callback_28,false,Some(this),&[]),D(0.0)])?,D(c.num(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PACKET_LENGTH")?)*c.num(D(8.0)))))}else{left}})
}
// callback @ 97
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_25=Cell::new(U);
store(&v_collection_25,arg(args,0));
Ok(c.method(c.get(v_collection_25.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_26,false,Some(this),&[])])?)
}
// GWolvesXviHidClient_isSupported @ 92
fn v_GWolvesXviHidClient_isSupported_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_22=Cell::new(U);
store(&v_device_22,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.eq('v_opt_23: {c.get({let optional=c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(v_device_22.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_23 U;}optional},S("protocol"))?},S("xvi")))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_22.get(),S("collections"))?,S("some"),&[c.func(v_callback_24,false,Some(this),&[])])?);
}
Ok(U)
}
// GWolvesXviHidClient_product @ 100
fn v_GWolvesXviHidClient_product_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_32=Cell::new(U);
store(&v_product_32,c.method(c.load("m_drivers_gwolves_products",super::m_drivers_gwolves_products::init,"GWOLVES_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.truth(v_product_32.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unrecognized G-Wolves product id 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_product_32.get());
}
Ok(U)
}
// GWolvesXviHidClient_isWirelessPath @ 106
fn v_GWolvesXviHidClient_isWirelessPath_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("product"))?,S("wireless"))?);
}
Ok(U)
}
// GWolvesXviHidClient_pollIntervalMs @ 109
fn v_GWolvesXviHidClient_pollIntervalMs_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){D(10000.0)}else{D(30000.0)}});
}
Ok(U)
}
// GWolvesXviHidClient_getDpiOptions @ 112
fn v_GWolvesXviHidClient_getDpiOptions_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_36=Cell::new(U);
store(&v_values_36,c.list(&[]));
{let v_dpi_38=Cell::new(U);store(&v_dpi_38,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"DPI_STEP")?);'v_loop_37: while c.truth(B(c.cmp(v_dpi_38.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"DPI_MAX")?)<=0.0)){c.step()?;'v_loop_37_next: {let _=c.method(v_values_36.get(),S("push"),&[v_dpi_38.get()])?;}let _={let old=v_dpi_38.get();let new=c.add(old,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"DPI_STEP")?);store(&v_dpi_38,new);new};}}
return Ok(v_values_36.get());
}
Ok(U)
}
// GWolvesXviHidClient_liftOffCodes @ 118
fn v_GWolvesXviHidClient_liftOffCodes_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(c.get(this,S("product"))?,S("shortLiftOff"))?){c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Low"),D(7.0)]),c.list(&[S("Medium"),D(1.0)]),c.list(&[S("High"),D(2.0)])])])?}else{c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Low"),D(1.0)]),c.list(&[S("High"),D(2.0)])])])?}});
}
Ok(U)
}
// callback @ 130
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_max_42=caps[0];
let v_rate_44=Cell::new(U);
store(&v_rate_44,arg(args,0));
Ok(B(c.cmp(v_rate_44.get(),c.val(v_max_42))<=0.0))
}
// GWolvesXviHidClient_supportedPollingRates @ 123
fn v_GWolvesXviHidClient_supportedPollingRates_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_lowByte_41=Cell::new(U);
let v_max_42=c.slot(U);
store(&v_lowByte_41,D((c.int(c.get(c.get(this,S("device"))?,S("productId"))?)&c.int(D(255.0)))as f64));
c.assign(v_max_42,{if c.truth(c.method(this,S("isWirelessPath"),&[])?){{if c.truth({let left=B(c.eq(v_lowByte_41.get(),D(3.0)));if !c.truth(left){B(c.eq(v_lowByte_41.get(),D(170.0)))}else{left}}){D(1000.0)}else{{if c.truth(B(c.eq(v_lowByte_41.get(),D(7.0)))){D(4000.0)}else{D(8000.0)}}}}}else{D(1000.0)}});
return Ok(c.method(c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"POLLING_CODES")?,S("keys"),&[])?)?);v_v_45}),S("filter"),&[c.func(v_callback_43,false,Some(this),&[v_max_42])])?);
}
Ok(U)
}
// GWolvesXviHidClient_open @ 132
fn v_GWolvesXviHidClient_open_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GWolvesXviHidClient_close @ 136
fn v_GWolvesXviHidClient_close_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 149
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readSleep"),&[])?)
}
// callback @ 150
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDebounce"),&[])?)
}
// callback @ 151
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[D(145.0)])?)
}
// callback @ 152
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[D(135.0)])?)
}
// callback @ 153
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readButtons"),&[])?)
}
// GWolvesXviHidClient_readStatus @ 140
fn v_GWolvesXviHidClient_readStatus_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_49=Cell::new(U);
let v_wireless_50=Cell::new(U);
let v_firmware_51=Cell::new(U);
let v_battery_52=Cell::new(U);
let v_pollingRateHz_53=Cell::new(U);
let v_stages_54=Cell::new(U);
let v_active_55=Cell::new(U);
let v_liftOffDistance_56=Cell::new(U);
let v_sleep_57=Cell::new(U);
let v_debounce_58=Cell::new(U);
let v_motionSync_59=Cell::new(U);
let v_angleSnapping_60=Cell::new(U);
let v_buttons_61=Cell::new(U);
let v_charging_62=Cell::new(U);
let v_percent_63=Cell::new(U);
let v_v_64=c.get(this,S("product"))?;store(&v_model_49,c.get(v_v_64,S("model"))?);store(&v_wireless_50,c.get(v_v_64,S("wireless"))?);
store(&v_firmware_51,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(16.0),D(0.0),D(129.0)])?])?)?);
store(&v_battery_52,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(2.0),D(143.0),v_wireless_50.get()])?])?)?);
store(&v_pollingRateHz_53,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
let v_v_65=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_54,c.get(v_v_65,S("stages"))?);store(&v_active_55,c.get(v_v_65,S("active"))?);
store(&v_liftOffDistance_56,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
store(&v_sleep_57,c.wait(c.method(this,S("optional"),&[c.func(v_callback_66,false,Some(this),&[])])?)?);
store(&v_debounce_58,c.wait(c.method(this,S("optional"),&[c.func(v_callback_67,false,Some(this),&[])])?)?);
store(&v_motionSync_59,c.wait(c.method(this,S("optional"),&[c.func(v_callback_68,false,Some(this),&[])])?)?);
store(&v_angleSnapping_60,c.wait(c.method(this,S("optional"),&[c.func(v_callback_69,false,Some(this),&[])])?)?);
store(&v_buttons_61,c.wait(c.method(this,S("optional"),&[c.func(v_callback_70,false,Some(this),&[])])?)?);
store(&v_charging_62,B(c.eq(c.get(v_battery_52.get(),D(4.0))?,D(1.0))));
store(&v_percent_63,{let left=c.get(v_battery_52.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}});
return Ok({let v_obj_71=c.obj(&[]);c.set(v_obj_71,S("brand"),S("G-Wolves"))?;
c.set(v_obj_71,S("name"),c.concat(&[S("G-Wolves "),v_model_49.get(),S("")]))?;
c.set(v_obj_71,S("batteryPercent"),{if c.truth(B(c.cmp(v_percent_63.get(),D(100.0))<=0.0)){v_percent_63.get()}else{Null}})?;
c.set(v_obj_71,S("batteryState"),{if c.truth(v_charging_62.get()){{if c.truth(B(c.cmp(v_percent_63.get(),D(100.0))>=0.0)){S("Full")}else{S("Charging")}}}else{S("Discharging")}})?;
c.set(v_obj_71,S("dpi"),{let left='v_opt_72: {c.get({let optional=c.get(v_stages_54.get(),D(c.num(v_active_55.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_72 U;}optional},D(0.0))?};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_71,S("pollingRateHz"),v_pollingRateHz_53.get())?;
c.set(v_obj_71,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_71,S("activeProfile"),Null)?;
c.set(v_obj_71,S("connectionType"),{if c.truth(v_wireless_50.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_71,S("connectionDetail"),{if c.truth(v_wireless_50.get()){S("2.4 GHz receiver · XVI protocol")}else{S("USB · XVI protocol")}})?;
c.set(v_obj_71,S("motionSync"),v_motionSync_59.get())?;
c.set(v_obj_71,S("debounceMs"),{let left='v_opt_73: {c.get({let optional=v_debounce_58.get();if optional.nil(){break 'v_opt_73 U;}optional},D(0.0))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_71,S("sleepTimeout"),v_sleep_57.get())?;
c.set(v_obj_71,S("angleSnapping"),v_angleSnapping_60.get())?;
c.set(v_obj_71,S("rippleControl"),Null)?;
c.set(v_obj_71,S("performanceMode"),Null)?;
c.set(v_obj_71,S("liftOffDistance"),v_liftOffDistance_56.get())?;
c.set(v_obj_71,S("supportedLiftOffDistances"),c.list(&{let mut v_v_74=Vec::new();v_v_74.extend(c.items(c.method(c.get(this,S("liftOffCodes"))?,S("keys"),&[])?)?);v_v_74}))?;
c.set(v_obj_71,S("firmware"),c.list(&[c.concat(&[S("Mouse "),c.method(c.method(v_firmware_51.get(),S("slice"),&[D(6.0),D(10.0)])?,S("join"),&[S(".")])?,S("")])]))?;
c.copy(v_obj_71,{if c.truth(v_buttons_61.get()){c.obj(&[(S("buttonMappings"),c.method(this,S("decodeButtons"),&[v_buttons_61.get()])?),
(S("buttonOptions"),c.list(&{let mut v_v_75=Vec::new();v_v_75.extend(c.items(c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_ACTIONS")?,S("keys"),&[])?)?);v_v_75}))])}else{c.obj(&[])}})?;
c.set(v_obj_71,S("ui"),c.obj(&[(S("family"),S("gwolves-xvi")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideRippleControl"),B(true)),
(S("forceShowBattery"),B(false)),
(S("defaultDisplayName"),c.concat(&[S("G-Wolves "),v_model_49.get(),S("")]))]))?;v_obj_71});
}
Ok(U)
}
// callback @ 194
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_84=Cell::new(U);
let v_y_85=Cell::new(U);
let v_v_86=arg(args,0);store(&v_x_84,c.get(v_v_86,D(0.0))?);store(&v_y_85,c.get(v_v_86,D(1.0))?);
Ok(c.list(&[D((c.int(v_x_84.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_x_84.get())&c.int(D(255.0)))as f64),D((c.int(v_y_85.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_y_85.get())&c.int(D(255.0)))as f64)]))
}
// GWolvesXviHidClient_setDpi @ 187
fn v_GWolvesXviHidClient_setDpi_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_77=Cell::new(U);
store(&v_dpi_77,arg(args,0));
{
let v_stages_78=Cell::new(U);
let v_active_79=Cell::new(U);
let v_bytes_80=Cell::new(U);
let v_confirmed_81=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_77.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 50-26,000 DPI in steps of 50.")])])?);}
let v_v_82=c.wait(c.method(this,S("readDpiStages"),&[])?)?;store(&v_stages_78,c.get(v_v_82,S("stages"))?);store(&v_active_79,c.get(v_v_82,S("active"))?);
if c.truth(B(c.eq(c.get(v_stages_78.get(),S("length"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" reported no DPI stages.")])])?);}
let _={let obj=v_stages_78.get();let key=D(c.num(v_active_79.get())-c.num(D(1.0)));c.set(obj,key,c.list(&[v_dpi_77.get(),v_dpi_77.get()]))?};
store(&v_bytes_80,c.method(v_stages_78.get(),S("flatMap"),&[c.func(v_callback_83,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(30.0),D(1.0),D(1.0),c.list(&{let mut v_v_87=Vec::new();v_v_87.push(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PROFILE")?);v_v_87.push(c.get(v_stages_78.get(),S("length"))?);v_v_87.extend(c.items(v_bytes_80.get())?);v_v_87})])?])?)?;
store(&v_confirmed_81,'v_opt_88: {c.get({let optional=c.get(c.get(c.wait(c.method(this,S("readDpiStages"),&[])?)?,S("stages"))?,D(c.num(v_active_79.get())-c.num(D(1.0))))?;if optional.nil(){break 'v_opt_88 U;}optional},D(0.0))?});
if c.truth(B(!c.eq(v_confirmed_81.get(),v_dpi_77.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_81.get();if left.nil(){S("an unknown")}else{left}},S(" DPI instead of "),v_dpi_77.get(),S(" DPI.")])])?);}
return Ok(v_confirmed_81.get());
}
Ok(U)
}
// GWolvesXviHidClient_setPollingRate @ 201
fn v_GWolvesXviHidClient_setPollingRate_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_90=Cell::new(U);
store(&v_rate_90,arg(args,0));
{
let v_code_91=Cell::new(U);
let v_confirmed_92=Cell::new(U);
store(&v_code_91,c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"POLLING_CODES")?,S("get"),&[v_rate_90.get()])?);
if c.truth({let left=B(c.eq(v_code_91.get(),U));if !c.truth(left){B(!c.truth(c.method(c.get(this,S("supportedPollingRates"))?,S("includes"),&[v_rate_90.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" does not support "),v_rate_90.get(),S(" Hz on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(2.0),D(2.0),c.method(this,S("isWirelessPath"),&[])?,c.list(&[v_code_91.get()])])?])?)?;
store(&v_confirmed_92,c.wait(c.method(this,S("readPollingRate"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_92.get(),v_rate_90.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_92.get(),S(" Hz instead of "),v_rate_90.get(),S(" Hz.")])])?);}
return Ok(v_confirmed_92.get());
}
Ok(U)
}
// GWolvesXviHidClient_setLiftOffDistance @ 212
fn v_GWolvesXviHidClient_setLiftOffDistance_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_94=Cell::new(U);
store(&v_value_94,arg(args,0));
{
let v_code_95=Cell::new(U);
let v_confirmed_96=Cell::new(U);
store(&v_code_95,c.method(c.get(this,S("liftOffCodes"))?,S("get"),&[v_value_94.get()])?);
if c.truth(B(c.eq(v_code_95.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" offers only the 1 mm and 2 mm lift-off distances.")])])?);}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(1.0),D(6.0),c.method(this,S("isWirelessPath"),&[])?,c.list(&[v_code_95.get()])])?])?)?;
store(&v_confirmed_96,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_96.get(),v_value_94.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_96.get();if left.nil(){S("an unknown")}else{left}},S(" LOD instead of "),v_value_94.get(),S(".")])])?);}
return Ok(v_confirmed_96.get());
}
Ok(U)
}
// GWolvesXviHidClient_getSleepOptions @ 222
fn v_GWolvesXviHidClient_getSleepOptions_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(30.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0)]));
}
Ok(U)
}
// GWolvesXviHidClient_setSleepTimeout @ 225
fn v_GWolvesXviHidClient_setSleepTimeout_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_99=Cell::new(U);
store(&v_seconds_99,arg(args,0));
{
let v_confirmed_100=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_99.get()])?));if !c.truth(left){B(c.cmp(v_seconds_99.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SLEEP_MIN_S")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_seconds_99.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SLEEP_MAX_S")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" sleeps after "),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SLEEP_MIN_S")?,S("-"),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SLEEP_MAX_S")?,S(" seconds.")])])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(3.0),D(0.0),D(7.0),c.list(&[D((c.int(v_seconds_99.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_seconds_99.get())&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_100,c.wait(c.method(this,S("readSleep"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_100.get(),v_seconds_99.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),{let left=v_confirmed_100.get();if left.nil(){S("no")}else{left}},S(" sleep timeout instead of "),v_seconds_99.get(),S(" s.")])])?);}
return Ok(v_confirmed_100.get());
}
Ok(U)
}
// GWolvesXviHidClient_setDebounceTime @ 235
fn v_GWolvesXviHidClient_setDebounceTime_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_102=Cell::new(U);
store(&v_milliseconds_102,arg(args,0));
{
let v_timings_103=Cell::new(U);
let v_confirmed_104=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_102.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_102.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_102.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" takes 0-"),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"DEBOUNCE_MAX_MS")?,S(" ms of debounce.")])])?);
}}
store(&v_timings_103,c.wait(c.method(this,S("readDebounce"),&[])?)?);
let _={let obj=v_timings_103.get();let key=D(0.0);c.set(obj,key,v_milliseconds_102.get())?};
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(5.0),D(5.0),c.method(this,S("isWirelessPath"),&[])?,v_timings_103.get()])?])?)?;
store(&v_confirmed_104,c.get(c.wait(c.method(this,S("readDebounce"),&[])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_104.get(),v_milliseconds_102.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_104.get(),S(" ms debounce instead of "),v_milliseconds_102.get(),S(" ms.")])])?);}
return Ok(v_confirmed_104.get());
}
Ok(U)
}
// GWolvesXviHidClient_setMotionSync @ 247
fn v_GWolvesXviHidClient_setMotionSync_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_106=Cell::new(U);
store(&v_enabled_106,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[D(17.0),v_enabled_106.get(),S("Motion Sync")])?);
}
Ok(U)
}
// GWolvesXviHidClient_setAngleSnapping @ 250
fn v_GWolvesXviHidClient_setAngleSnapping_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_108=Cell::new(U);
store(&v_enabled_108,arg(args,0));
{

return Ok(c.method(this,S("writeFlag"),&[D(7.0),v_enabled_108.get(),S("angle snapping")])?);
}
Ok(U)
}
// callback @ 265
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_114=caps[0];
let v___117=Cell::new(U);
let v_slot_118=Cell::new(U);
store(&v___117,arg(args,0));
store(&v_slot_118,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_table_114),D(c.num(v_slot_118.get())*c.num(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_RECORD")?)))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"LEFT_CLICK")?)))
}
// GWolvesXviHidClient_setButtonMapping @ 254
fn v_GWolvesXviHidClient_setButtonMapping_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_110=Cell::new(U);
let v_action_111=Cell::new(U);
store(&v_button_110,arg(args,0));
store(&v_action_111,arg(args,1));
{
let v_index_112=Cell::new(U);
let v_code_113=Cell::new(U);
let v_table_114=c.slot(U);
let v_confirmed_115=Cell::new(U);
store(&v_index_112,c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTONS")?,S("indexOf"),&[v_button_110.get()])?);
if c.truth(B(c.cmp(v_index_112.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" has no \""),v_button_110.get(),S("\" button.")])])?);}
store(&v_code_113,c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_ACTIONS")?,S("get"),&[v_action_111.get()])?);
if c.truth(B(c.eq(v_code_113.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_111.get(),S("\".")])])?);}
c.assign(v_table_114,c.wait(c.method(this,S("readButtons"),&[])?)?);
if c.truth(B(c.eq(c.get(c.val(v_table_114),D(c.num(v_index_112.get())*c.num(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_RECORD")?)))?,v_code_113.get()))){return Ok(U);}
let _=c.method(c.val(v_table_114),S("set"),&[c.list(&[v_code_113.get(),D(1.0)]),D(c.num(v_index_112.get())*c.num(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_RECORD")?))])?;
if c.truth(B(!c.truth(c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTONS")?,S("some"),&[c.func(v_callback_116,false,Some(this),&[v_table_114])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);
}}
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_TABLE")?,D(4.0),c.method(this,S("isWirelessPath"),&[])?,c.list(&{let mut v_v_119=Vec::new();v_v_119.extend(c.items(c.val(v_table_114))?);v_v_119})])?])?)?;
store(&v_confirmed_115,c.get(c.method(this,S("decodeButtons"),&[c.wait(c.method(this,S("readButtons"),&[])?)?])?,v_button_110.get())?);
if c.truth(B(!c.eq(v_confirmed_115.get(),v_action_111.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_confirmed_115.get(),S(" on "),v_button_110.get(),S(" instead of "),v_action_111.get(),S(".")])])?);}
}
Ok(U)
}
// callback @ 274
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_124=Cell::new(U);
let v_code_125=Cell::new(U);
let v_v_126=arg(args,0);store(&v_label_124,c.get(v_v_126,D(0.0))?);store(&v_code_125,c.get(v_v_126,D(1.0))?);
Ok(c.list(&[v_code_125.get(),v_label_124.get()]))
}
// callback @ 275
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_121=caps[0];
let v_labels_122=caps[1];
let v_name_129=Cell::new(U);
let v_slot_130=Cell::new(U);
store(&v_name_129,arg(args,0));
store(&v_slot_130,arg(args,1));
Ok(c.list(&[v_name_129.get(),{let left=c.method(c.val(v_labels_122),S("get"),&[c.get(c.val(v_table_121),D(c.num(v_slot_130.get())*c.num(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_RECORD")?)))?])?;if left.nil(){S("Custom")}else{left}}]))
}
// GWolvesXviHidClient_decodeButtons @ 273
fn v_GWolvesXviHidClient_decodeButtons_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_121=c.slot(U);
c.assign(v_table_121,arg(args,0));
{
let v_labels_122=c.slot(U);
c.assign(v_labels_122,c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_127=Vec::new();v_v_127.extend(c.items(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_ACTIONS")?)?);v_v_127}),S("map"),&[c.func(v_callback_123,false,Some(this),&[])])?])?);
return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTONS")?,S("map"),&[c.func(v_callback_128,false,Some(this),&[v_table_121,v_labels_122])])?])?);
}
Ok(U)
}
// GWolvesXviHidClient_readButtons @ 277
fn v_GWolvesXviHidClient_readButtons_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_132=Cell::new(U);
store(&v_table_132,c.method(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_TABLE")?,D(132.0),c.method(this,S("isWirelessPath"),&[])?])?])?)?,S("slice"),&[D(4.0),c.add(D(4.0),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_TABLE")?)])?);
{let v_at_134=Cell::new(U);store(&v_at_134,D(1.0));'v_loop_133: while c.truth(B(c.cmp(v_at_134.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_TABLE")?)<0.0)){c.step()?;'v_loop_133_next: {if c.truth(B(c.eq(c.get(v_table_132.get(),v_at_134.get())?,D(0.0)))){let _={let obj=v_table_132.get();let key=v_at_134.get();c.set(obj,key,D(1.0))?};}}let _={let old=v_at_134.get();let new=c.add(old,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"BUTTON_RECORD")?);store(&v_at_134,new);new};}}
return Ok(v_table_132.get());
}
Ok(U)
}
// GWolvesXviHidClient_readSleep @ 285
fn v_GWolvesXviHidClient_readSleep_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_136=Cell::new(U);
let v_seconds_137=Cell::new(U);
store(&v_reply_136,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(3.0),D(0.0),D(135.0),c.list(&[D(0.0)])])?])?)?);
store(&v_seconds_137,D((c.int(D((c.int({let left=c.get(v_reply_136.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_136.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok({if c.truth(c.method(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SLEEP_OFF")?,S("has"),&[v_seconds_137.get()])?){Null}else{v_seconds_137.get()}});
}
Ok(U)
}
// GWolvesXviHidClient_readDebounce @ 290
fn v_GWolvesXviHidClient_readDebounce_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_139=Vec::new();v_v_139.extend(c.items(c.method(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(5.0),D(133.0),c.method(this,S("isWirelessPath"),&[])?])?])?)?,S("slice"),&[D(4.0),D(8.0)])?)?);v_v_139}));
}
Ok(U)
}
// GWolvesXviHidClient_readFlag @ 293
fn v_GWolvesXviHidClient_readFlag_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_141=Cell::new(U);
store(&v_command_141,arg(args,0));
{

return Ok(B(c.eq(c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(1.0),v_command_141.get(),c.method(this,S("isWirelessPath"),&[])?])?])?)?,D(4.0))?,D(1.0))));
}
Ok(U)
}
// GWolvesXviHidClient_writeFlag @ 296
fn v_GWolvesXviHidClient_writeFlag_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_143=Cell::new(U);
let v_enabled_144=Cell::new(U);
let v_label_145=Cell::new(U);
store(&v_command_143,arg(args,0));
store(&v_enabled_144,arg(args,1));
store(&v_label_145,arg(args,2));
{
let v_confirmed_146=Cell::new(U);
let _=c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(1.0),v_command_143.get(),c.method(this,S("isWirelessPath"),&[])?,c.list(&[{if c.truth(v_enabled_144.get()){D(1.0)}else{D(0.0)}}])])?])?)?;
store(&v_confirmed_146,c.wait(c.method(this,S("readFlag"),&[D((c.int(v_command_143.get())|c.int(D(128.0)))as f64)])?)?);
if c.truth(B(!c.eq(v_confirmed_146.get(),v_enabled_144.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" kept "),v_label_145.get(),S(" "),{if c.truth(v_confirmed_146.get()){S("on")}else{S("off")}},S(".")])])?);}
return Ok(v_confirmed_146.get());
}
Ok(U)
}
// GWolvesXviHidClient_optional @ 303
fn v_GWolvesXviHidClient_optional_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_148=Cell::new(U);
store(&v_read_148,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_148.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 316
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_150=caps[0];
let v_value_153=Cell::new(U);
let v_v_154=arg(args,0);store(&v_value_153,c.get(v_v_154,D(1.0))?);
Ok(B(c.eq(v_value_153.get(),c.val(v_code_150))))
}
// GWolvesXviHidClient_readPollingRate @ 311
fn v_GWolvesXviHidClient_readPollingRate_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_code_150=c.slot(U);
c.assign(v_code_150,c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(2.0),D(130.0),c.method(this,S("isWirelessPath"),&[])?])?])?)?,D(4.0))?);
if c.truth({let left=B(!c.truth(c.method(this,S("isWirelessPath"),&[])?));if c.truth(left){B(c.eq(c.val(v_code_150),D(64.0)))}else{left}}){let _={c.assign(v_code_150,D(1.0))};}
return Ok({let left='v_opt_151: {c.get({let optional=c.method(c.list(&{let mut v_v_155=Vec::new();v_v_155.extend(c.items(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"POLLING_CODES")?)?);v_v_155}),S("find"),&[c.func(v_callback_152,false,Some(this),&[v_code_150])])?;if optional.nil(){break 'v_opt_151 U;}optional},D(0.0))?};if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// callback @ 320
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_157=caps[0];
let v_code_160=Cell::new(U);
let v_v_161=arg(args,0);store(&v_code_160,c.get(v_v_161,D(1.0))?);
Ok(B(c.eq(v_code_160.get(),c.val(v_raw_157))))
}
// GWolvesXviHidClient_readLiftOffDistance @ 318
fn v_GWolvesXviHidClient_readLiftOffDistance_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_raw_157=c.slot(U);
c.assign(v_raw_157,c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviLegacy")?,U,&[D(1.0),D(134.0),c.method(this,S("isWirelessPath"),&[])?])?])?)?,D(4.0))?);
return Ok({let left='v_opt_158: {c.get({let optional=c.method(c.list(&{let mut v_v_162=Vec::new();v_v_162.extend(c.items(c.get(this,S("liftOffCodes"))?)?);v_v_162}),S("find"),&[c.func(v_callback_159,false,Some(this),&[v_raw_157])])?;if optional.nil(){break 'v_opt_158 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 325
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_164=caps[0];
let v_index_170=Cell::new(U);
store(&v_index_170,arg(args,0));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_table_164),v_index_170.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_table_164),c.add(v_index_170.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))
}
// callback @ 326
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_word_166=caps[0];
let v___172=Cell::new(U);
let v_stage_173=Cell::new(U);
store(&v___172,arg(args,0));
store(&v_stage_173,arg(args,1));
Ok(c.list(&[c.call(c.val(v_word_166),U,&[c.add(D(8.0),D(c.num(v_stage_173.get())*c.num(D(4.0))))])?,c.call(c.val(v_word_166),U,&[c.add(D(10.0),D(c.num(v_stage_173.get())*c.num(D(4.0))))])?]))
}
// GWolvesXviHidClient_readDpiStages @ 322
fn v_GWolvesXviHidClient_readDpiStages_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_164=c.slot(U);
let v_count_165=Cell::new(U);
let v_word_166=c.slot(U);
let v_stages_167=Cell::new(U);
let v_active_168=Cell::new(U);
c.assign(v_table_164,c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(10.0),D(1.0),D(129.0),c.list(&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PROFILE")?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"MAX_STAGES")?])])?])?)?);
store(&v_count_165,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_table_164),D(7.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"MAX_STAGES")?])?);
c.assign(v_word_166,c.func(v_callback_169,false,Some(this),&[v_table_164]));
store(&v_stages_167,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_165.get())]),c.func(v_callback_171,false,Some(this),&[v_word_166])])?);
store(&v_active_168,{let left=c.get(c.wait(c.method(this,S("transact"),&[c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviFrame")?,U,&[D(2.0),D(1.0),D(130.0),c.list(&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"PROFILE")?])])?])?)?,D(7.0))?;if left.nil(){D(1.0)}else{left}});
return Ok(c.obj(&[(S("stages"),v_stages_167.get()),
(S("active"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_active_168.get(),D(1.0)])?,c.method(c.global("Math"),S("max"),&[v_count_165.get(),D(1.0)])?])?)]));
}
Ok(U)
}
// callback @ 341
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_185=Cell::new(U);
store(&v_resolve_185,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_185.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"POLL_DELAY_MS")?])?)
}
// GWolvesXviHidClient_transact @ 330
fn v_GWolvesXviHidClient_transact_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_175=Cell::new(U);
store(&v_request_175,arg(args,0));
{
let v_echoAt_176=Cell::new(U);
let v_receiverOnly_177=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_echoAt_176,{if c.truth(B(c.eq(c.get(v_request_175.get(),D(1.0))?,D(0.0)))){D(5.0)}else{D(2.0)}});
store(&v_receiverOnly_177,B(false));
{let v_send_179=Cell::new(U);store(&v_send_179,D(0.0));'v_loop_178: while c.truth(B(c.cmp(v_send_179.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"SENDS")?)<0.0)){c.step()?;'v_loop_178_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"REPORT_ID")?,v_request_175.get()])?)?;
{let v_poll_181=Cell::new(U);store(&v_poll_181,D(0.0));'v_loop_180: while c.truth(B(c.cmp(v_poll_181.get(),c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"POLLS_PER_SEND")?)<0.0)){c.step()?;'v_loop_180_next: {{
let v_view_182=Cell::new(U);
let v_reply_183=Cell::new(U);
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_184,false,Some(this),&[])])?)?;
store(&v_view_182,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"REPORT_ID")?])?)?);
store(&v_reply_183,c.call(c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"gwolvesXviNormalize")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_182.get(),S("buffer"))?,c.get(v_view_182.get(),S("byteOffset"))?,c.get(v_view_182.get(),S("byteLength"))?])?])?);
if c.truth(B(!c.eq(c.get(v_reply_183.get(),v_echoAt_176.get())?,c.get(v_request_175.get(),v_echoAt_176.get())?))){break 'v_loop_180_next;}
let _={store(&v_receiverOnly_177,B(c.eq(c.get(v_reply_183.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"STATUS_RECEIVER_ONLY")?)))};
if c.truth(B(c.eq(c.get(v_reply_183.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"STATUS_OK")?))){return Ok(v_reply_183.get());}
if c.truth(B(c.eq(c.get(v_reply_183.get(),D(0.0))?,c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"STATUS_ASLEEP")?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" is asleep or out of range. Move it, then retry.")])])?);}
if c.truth(B(c.cmp({let left=c.get(v_reply_183.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_drivers_gwolves_xvi_hid",super::m_drivers_gwolves_xvi_hid::init,"STATUS_OK")?)>0.0)){break 'v_loop_180;}
}}let _={let old=v_poll_181.get();let new=c.add(old,D(1.0));store(&v_poll_181,new);new};}}
}}let _={let old=v_send_179.get();let new=c.add(old,D(1.0));store(&v_send_179,new);new};}}
if c.truth(v_receiverOnly_177.get()){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" is asleep or out of range. Move it, then retry.")])])?);}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("product"))?,S("model"))?,S(" did not answer command 0x"),c.method(c.get(v_request_175.get(),v_echoAt_176.get())?,S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// GWolvesXviHidClient_fields @ 0
fn v_GWolvesXviHidClient_fields_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
