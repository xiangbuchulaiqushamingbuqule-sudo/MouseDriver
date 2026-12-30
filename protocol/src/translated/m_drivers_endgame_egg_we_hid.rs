// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/endgame/egg-we-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_endgame_egg_we_hid","EGG_VENDOR_ID",D(13159.0));
c.define("m_drivers_endgame_egg_we_hid","OP1WE_CABLE_PIDS",c.new_(c.global("Set"),&[c.list(&[D(6498.0),D(6514.0)])])?);
c.define("m_drivers_endgame_egg_we_hid","OP1WE_RECEIVER_PIDS",c.new_(c.global("Set"),&[c.list(&[D(6497.0),D(6512.0)])])?);
c.define("m_drivers_endgame_egg_we_hid","XM2WE_RECEIVER_PIDS",c.new_(c.global("Set"),&[c.list(&[D(6496.0),D(6504.0),D(6530.0)])])?);
c.define("m_drivers_endgame_egg_we_hid","EGG_8K_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(6500.0),D(6502.0),D(6518.0),D(6520.0),D(6528.0)])])?);
c.define("m_drivers_endgame_egg_we_hid","EGG_OP1_COMMAND_REPORT_ID",D(161.0));
c.define("m_drivers_endgame_egg_we_hid","USAGE_PAGE_CMD",D(65282.0));
c.define("m_drivers_endgame_egg_we_hid","USAGE_PAGE_NOTIFY",D(65281.0));
c.define("m_drivers_endgame_egg_we_hid","REPORT_NOTIFY",D(9.0));
c.define("m_drivers_endgame_egg_we_hid","CMD_TIMEOUT_MS",D(900.0));
c.define("m_drivers_endgame_egg_we_hid","WIRED_POLL_INTERVAL_MS",D(30000.0));
c.define("m_drivers_endgame_egg_we_hid","WIRELESS_POLL_INTERVAL_MS",D(45000.0));
c.define("m_drivers_endgame_egg_we_hid","WIRELESS_EEPROM_GAP_MS",D(35.0));
c.define("m_drivers_endgame_egg_we_hid","PROFILE_END",D(181.0));
c.define("m_drivers_endgame_egg_we_hid","EggWeHidClient",{let class=c.class("EggWeHidClient",U,c.func(v_EggWeHidClient_fields_237,false,None,&[]),c.func(v_EggWeHidClient_constructor_1,false,None,&[]),&[(true,false,"fromAuthorizedDevices",c.func(v_EggWeHidClient_fromAuthorizedDevices_3,false,None,&[])),
(true,false,"isSupported",c.func(v_EggWeHidClient_isSupported_7,false,None,&[])),
(true,false,"hasOp1EightKCommandReport",c.func(v_EggWeHidClient_hasOp1EightKCommandReport_9,false,None,&[])),
(true,false,"isReceiverDevice",c.func(v_EggWeHidClient_isReceiverDevice_13,false,None,&[])),
(true,false,"displayNameForDevice",c.func(v_EggWeHidClient_displayNameForDevice_16,false,None,&[])),
(true,false,"pickDevices",c.func(v_EggWeHidClient_pickDevices_19,false,None,&[])),
(true,false,"supportScore",c.func(v_EggWeHidClient_supportScore_35,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_EggWeHidClient_pollIntervalMs_45,false,None,&[])),
(false,false,"isWirelessPath",c.func(v_EggWeHidClient_isWirelessPath_46,false,None,&[])),
(false,false,"ownsDevice",c.func(v_EggWeHidClient_ownsDevice_47,false,None,&[])),
(false,false,"displayName",c.func(v_EggWeHidClient_displayName_49,false,None,&[])),
(false,false,"bindPeers",c.func(v_EggWeHidClient_bindPeers_55,false,None,&[])),
(false,false,"open",c.func(v_EggWeHidClient_open_68,true,None,&[])),
(false,false,"describeCollections",c.func(v_EggWeHidClient_describeCollections_71,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_EggWeHidClient_getDpiOptions_83,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_EggWeHidClient_supportedPollingRates_87,false,None,&[])),
(false,false,"readStatus",c.func(v_EggWeHidClient_readStatus_89,true,None,&[])),
(false,false,"setDpi",c.func(v_EggWeHidClient_setDpi_100,true,None,&[])),
(false,false,"setPollingRate",c.func(v_EggWeHidClient_setPollingRate_107,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_EggWeHidClient_setLiftOffDistance_114,true,None,&[])),
(false,false,"close",c.func(v_EggWeHidClient_close_121,true,None,&[])),
(false,false,"readProfile",c.func(v_EggWeHidClient_readProfile_128,true,None,&[])),
(false,false,"readProfileMemory",c.func(v_EggWeHidClient_readProfileMemory_129,true,None,&[])),
(false,false,"readEeprom",c.func(v_EggWeHidClient_readEeprom_135,true,None,&[])),
(false,false,"writeEeprom",c.func(v_EggWeHidClient_writeEeprom_142,true,None,&[])),
(false,false,"delay",c.func(v_EggWeHidClient_delay_148,false,None,&[])),
(false,false,"productMeta",c.func(v_EggWeHidClient_productMeta_152,false,None,&[])),
(false,false,"requireChannels",c.func(v_EggWeHidClient_requireChannels_154,false,None,&[])),
(false,false,"resolvedChannels",c.func(v_EggWeHidClient_resolvedChannels_156,false,None,&[])),
(false,false,"readBatteryOnce",c.func(v_EggWeHidClient_readBatteryOnce_158,true,None,&[])),
(false,false,"parseGetPowerResponse",c.func(v_EggWeHidClient_parseGetPowerResponse_163,false,None,&[])),
(false,false,"failWaiter",c.func(v_EggWeHidClient_failWaiter_167,false,None,&[])),
(false,false,"sendReportRecovering",c.func(v_EggWeHidClient_sendReportRecovering_170,true,None,&[])),
(false,false,"transact",c.func(v_EggWeHidClient_transact_179,true,None,&[])),
(false,false,"toHex",c.func(v_EggWeHidClient_toHex_194,false,None,&[])),
(true,false,"hasCmdChannel",c.func(v_EggWeHidClient_hasCmdChannel_199,false,None,&[])),
(true,false,"hasNotifyChannel",c.func(v_EggWeHidClient_hasNotifyChannel_204,false,None,&[])),
(true,false,"usagePages",c.func(v_EggWeHidClient_usagePages_209,false,None,&[])),
(true,false,"listFeatureReports",c.func(v_EggWeHidClient_listFeatureReports_217,false,None,&[])),
(true,false,"listInputReports",c.func(v_EggWeHidClient_listInputReports_219,false,None,&[])),
(true,false,"listReports",c.func(v_EggWeHidClient_listReports_221,false,None,&[])),
(true,false,"reportPayloadLength",c.func(v_EggWeHidClient_reportPayloadLength_232,false,None,&[]))]);c.set(class,S("MAX_POLLING_HZ"),D(1000.0))?;class});
Ok(U)
}
// EggWeHidClient_constructor @ 57
fn v_EggWeHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// EggWeHidClient_fromAuthorizedDevices @ 60
fn v_EggWeHidClient_fromAuthorizedDevices_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_4=Cell::new(U);
store(&v_devices_4,arg(args,0));
{
let v_primary_5=Cell::new(U);
let v_client_6=Cell::new(U);
store(&v_primary_5,c.get(c.method(this,S("pickDevices"),&[v_devices_4.get()])?,D(0.0))?);
if c.truth(B(!c.truth(v_primary_5.get()))){return Ok(Null);}
store(&v_client_6,c.new_(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,&[v_primary_5.get()])?);
let _=c.method(v_client_6.get(),S("bindPeers"),&[v_devices_4.get()])?;
return Ok(v_client_6.get());
}
Ok(U)
}
// EggWeHidClient_isSupported @ 68
fn v_EggWeHidClient_isSupported_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_8.get(),S("vendorId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EGG_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EGG_8K_PRODUCT_IDS")?,S("has"),&[c.get(v_device_8.get(),S("productId"))?])?){return Ok(B(false));}
if c.truth(c.method(this,S("hasOp1EightKCommandReport"),&[v_device_8.get()])?){return Ok(B(false));}
return Ok({let left={let left=c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"OP1WE_CABLE_PIDS")?,S("has"),&[c.get(v_device_8.get(),S("productId"))?])?;if !c.truth(left){c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"OP1WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_8.get(),S("productId"))?])?}else{left}};if !c.truth(left){c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"XM2WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_8.get(),S("productId"))?])?}else{left}});
}
Ok(U)
}
// callback @ 84
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_12=Cell::new(U);
store(&v_report_12,arg(args,0));
Ok(B(c.eq(c.get(v_report_12.get(),S("reportId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EGG_OP1_COMMAND_REPORT_ID")?)))
}
// EggWeHidClient_hasOp1EightKCommandReport @ 83
fn v_EggWeHidClient_hasOp1EightKCommandReport_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

return Ok(c.method(c.method(this,S("listFeatureReports"),&[v_device_10.get()])?,S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?);
}
Ok(U)
}
// EggWeHidClient_isReceiverDevice @ 86
fn v_EggWeHidClient_isReceiverDevice_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
store(&v_device_14,arg(args,0));
{
let v_name_15=Cell::new(U);
if c.truth({let left=c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"OP1WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_14.get(),S("productId"))?])?;if !c.truth(left){c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"XM2WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_14.get(),S("productId"))?])?}else{left}}){return Ok(B(true));}
store(&v_name_15,c.method({let left=c.get(v_device_14.get(),S("productName"))?;if !c.truth(left){S("")}else{left}},S("toLowerCase"),&[])?);
return Ok({let left=c.method(v_name_15.get(),S("includes"),&[S("receiver")])?;if !c.truth(left){c.method(v_name_15.get(),S("includes"),&[S("dongle")])?}else{left}});
}
Ok(U)
}
// EggWeHidClient_displayNameForDevice @ 92
fn v_EggWeHidClient_displayNameForDevice_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{
let v_name_18=Cell::new(U);
store(&v_name_18,c.method({let left=c.get(v_device_17.get(),S("productName"))?;if !c.truth(left){S("")}else{left}},S("toLowerCase"),&[])?);
return Ok({if c.truth({let left=c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"XM2WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_17.get(),S("productId"))?])?;if !c.truth(left){c.method(v_name_18.get(),S("includes"),&[S("xm2")])?}else{left}}){S("Endgame Gear XM2we")}else{S("Endgame Gear OP1we")}});
}
Ok(U)
}
// callback @ 106
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_25=Cell::new(U);
store(&v_device_25,arg(args,0));
Ok(c.concat(&[S(""),c.get(v_device_25.get(),S("vendorId"))?,S(":"),c.get(v_device_25.get(),S("productId"))?,S("")]))
}
// callback @ 105
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_27=Cell::new(U);
store(&v_device_27,arg(args,0));
Ok({let left=B(c.eq(c.get(v_device_27.get(),S("vendorId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EGG_VENDOR_ID")?));if c.truth(left){c.method(this,S("hasOp1EightKCommandReport"),&[v_device_27.get()])?}else{left}})
}
// callback @ 107
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_op1Products_21=caps[0];
let v_device_29=Cell::new(U);
store(&v_device_29,arg(args,0));
Ok({let left=c.method(this,S("isSupported"),&[v_device_29.get()])?;if c.truth(left){B(!c.truth(c.method(c.val(v_op1Products_21),S("has"),&[c.concat(&[S(""),c.get(v_device_29.get(),S("vendorId"))?,S(":"),c.get(v_device_29.get(),S("productId"))?,S("")])])?))}else{left}})
}
// callback @ 110
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_31=Cell::new(U);
let v_right_32=Cell::new(U);
store(&v_left_31,arg(args,0));
store(&v_right_32,arg(args,1));
{
let v_receiverDelta_33=Cell::new(U);
store(&v_receiverDelta_33,D(c.num(c.call(c.global("Number"),U,&[c.method(this,S("isReceiverDevice"),&[v_left_31.get()])?])?)-c.num(c.call(c.global("Number"),U,&[c.method(this,S("isReceiverDevice"),&[v_right_32.get()])?])?)));
if c.truth(B(!c.eq(v_receiverDelta_33.get(),D(0.0)))){return Ok(v_receiverDelta_33.get());}
return Ok(D(c.num(c.method(this,S("supportScore"),&[v_right_32.get()])?)-c.num(c.method(this,S("supportScore"),&[v_left_31.get()])?)));
}
Ok(U)
}
// EggWeHidClient_pickDevices @ 98
fn v_EggWeHidClient_pickDevices_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_20=Cell::new(U);
store(&v_devices_20,arg(args,0));
{
let v_op1Products_21=c.slot(U);
let v_we_22=Cell::new(U);
let v_ranked_23=Cell::new(U);
c.assign(v_op1Products_21,c.new_(c.global("Set"),&[c.method(c.method(v_devices_20.get(),S("filter"),&[c.func(v_callback_26,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_24,false,Some(this),&[])])?])?);
store(&v_we_22,c.method(v_devices_20.get(),S("filter"),&[c.func(v_callback_28,false,Some(this),&[v_op1Products_21])])?);
if c.truth(B(c.eq(c.get(v_we_22.get(),S("length"))?,D(0.0)))){return Ok(c.list(&[]));}
store(&v_ranked_23,c.method(c.list(&{let mut v_v_34=Vec::new();v_v_34.extend(c.items(v_we_22.get())?);v_v_34}),S("sort"),&[c.func(v_callback_30,false,Some(this),&[])])?);
return Ok({if c.truth(c.get(v_ranked_23.get(),D(0.0))?){c.list(&[c.get(v_ranked_23.get(),D(0.0))?])}else{c.list(&[])}});
}
Ok(U)
}
// callback @ 137
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_42=Cell::new(U);
store(&v_report_42,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_42.get(),S("reportId"))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?));if c.truth(left){B(c.cmp(c.get(v_report_42.get(),S("payloadLength"))?,D(15.0))>=0.0)}else{left}})
}
// callback @ 139
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_44=Cell::new(U);
store(&v_report_44,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_44.get(),S("reportId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"REPORT_NOTIFY")?));if c.truth(left){B(c.cmp(c.get(v_report_44.get(),S("payloadLength"))?,D(15.0))>=0.0)}else{left}})
}
// EggWeHidClient_supportScore @ 118
fn v_EggWeHidClient_supportScore_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_36=Cell::new(U);
store(&v_device_36,arg(args,0));
{
let v_score_37=Cell::new(U);
let v_pages_38=Cell::new(U);
let v_features_39=Cell::new(U);
let v_inputs_40=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isSupported"),&[v_device_36.get()])?))){return Ok(D(0.0));}
store(&v_score_37,D(1.0));
if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"OP1WE_CABLE_PIDS")?,S("has"),&[c.get(v_device_36.get(),S("productId"))?])?){let _={let old=v_score_37.get();let new=c.add(old,D(8.0));store(&v_score_37,new);new};}
if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"OP1WE_RECEIVER_PIDS")?,S("has"),&[c.get(v_device_36.get(),S("productId"))?])?){let _={let old=v_score_37.get();let new=c.add(old,D(2.0));store(&v_score_37,new);new};}
if c.truth(B(!c.truth(c.method(this,S("isReceiverDevice"),&[v_device_36.get()])?))){let _={let old=v_score_37.get();let new=c.add(old,D(4.0));store(&v_score_37,new);new};}
store(&v_pages_38,c.method(this,S("usagePages"),&[v_device_36.get()])?);
if c.truth(c.method(v_pages_38.get(),S("has"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"USAGE_PAGE_CMD")?])?){let _={let old=v_score_37.get();let new=c.add(old,D(10.0));store(&v_score_37,new);new};}
if c.truth(c.method(v_pages_38.get(),S("has"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"USAGE_PAGE_NOTIFY")?])?){let _={let old=v_score_37.get();let new=c.add(old,D(10.0));store(&v_score_37,new);new};}
if c.truth(c.method(v_pages_38.get(),S("has"),&[D(65284.0)])?){let _={let old=v_score_37.get();let new=c.add(old,D(4.0));store(&v_score_37,new);new};}
store(&v_features_39,c.method(this,S("listFeatureReports"),&[v_device_36.get()])?);
store(&v_inputs_40,c.method(this,S("listInputReports"),&[v_device_36.get()])?);
if c.truth(c.method(v_features_39.get(),S("some"),&[c.func(v_callback_41,false,Some(this),&[])])?){let _={let old=v_score_37.get();let new=c.add(old,D(6.0));store(&v_score_37,new);new};}
if c.truth(c.method(v_inputs_40.get(),S("some"),&[c.func(v_callback_43,false,Some(this),&[])])?){let _={let old=v_score_37.get();let new=c.add(old,D(6.0));store(&v_score_37,new);new};}
if c.truth(B(c.cmp(c.get(v_features_39.get(),S("length"))?,D(0.0))>0.0)){let _={let old=v_score_37.get();let new=c.add(old,D(2.0));store(&v_score_37,new);new};}
return Ok(v_score_37.get());
}
Ok(U)
}
// EggWeHidClient_pollIntervalMs @ 145
fn v_EggWeHidClient_pollIntervalMs_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWirelessPath"),&[])?){c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"WIRELESS_POLL_INTERVAL_MS")?}else{c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"WIRED_POLL_INTERVAL_MS")?}});
}
Ok(U)
}
// EggWeHidClient_isWirelessPath @ 148
fn v_EggWeHidClient_isWirelessPath_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("isReceiverDevice"),&[c.get(this,S("device"))?])?);
}
Ok(U)
}
// EggWeHidClient_ownsDevice @ 151
fn v_EggWeHidClient_ownsDevice_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_48=Cell::new(U);
store(&v_device_48,arg(args,0));
{

return Ok({let left={let left=B(c.eq(v_device_48.get(),c.get(this,S("device"))?));if !c.truth(left){B(c.eq(v_device_48.get(),c.get(this,S("cmdDevice"))?))}else{left}};if !c.truth(left){B(c.eq(v_device_48.get(),c.get(this,S("notifyDevice"))?))}else{left}});
}
Ok(U)
}
// callback @ 157
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_52=Cell::new(U);
store(&v_device_52,arg(args,0));
Ok(B(!c.eq(v_device_52.get(),Null)))
}
// callback @ 158
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_54=Cell::new(U);
store(&v_device_54,arg(args,0));
Ok(c.method(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("displayNameForDevice"),&[v_device_54.get()])?,S("includes"),&[S("XM2we")])?)
}
// EggWeHidClient_displayName @ 156
fn v_EggWeHidClient_displayName_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_devices_50=Cell::new(U);
store(&v_devices_50,c.method(c.list(&[c.get(this,S("device"))?,c.get(this,S("cmdDevice"))?,c.get(this,S("notifyDevice"))?]),S("filter"),&[c.func(v_callback_51,false,Some(this),&[])])?);
return Ok({if c.truth(c.method(v_devices_50.get(),S("some"),&[c.func(v_callback_53,false,Some(this),&[])])?){S("Endgame Gear XM2we")}else{S("Endgame Gear OP1we")}});
}
Ok(U)
}
// callback @ 168
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wireless_57=caps[0];
let v_candidate_63=Cell::new(U);
store(&v_candidate_63,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_candidate_63.get(),S("vendorId"))?,c.get(c.get(this,S("device"))?,S("vendorId"))?));if c.truth(left){B(c.eq(c.get(v_candidate_63.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){B(c.eq(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("isReceiverDevice"),&[v_candidate_63.get()])?,c.val(v_wireless_57)))}else{left}})
}
// callback @ 172
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_d_65=Cell::new(U);
store(&v_d_65,arg(args,0));
Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasCmdChannel"),&[v_d_65.get()])?)
}
// callback @ 173
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_d_67=Cell::new(U);
store(&v_d_67,arg(args,0));
Ok(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasNotifyChannel"),&[v_d_67.get()])?)
}
// EggWeHidClient_bindPeers @ 166
fn v_EggWeHidClient_bindPeers_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_56=Cell::new(U);
store(&v_devices_56,arg(args,0));
{
let v_wireless_57=c.slot(U);
let v_peers_58=Cell::new(U);
let v_pool_59=Cell::new(U);
let v_cmd_60=Cell::new(U);
let v_notify_61=Cell::new(U);
c.assign(v_wireless_57,c.method(this,S("isWirelessPath"),&[])?);
store(&v_peers_58,c.method(v_devices_56.get(),S("filter"),&[c.func(v_callback_62,false,Some(this),&[v_wireless_57])])?);
store(&v_pool_59,{if c.truth(B(c.cmp(c.get(v_peers_58.get(),S("length"))?,D(0.0))>0.0)){v_peers_58.get()}else{c.list(&[c.get(this,S("device"))?])}});
store(&v_cmd_60,{let left=c.method(v_pool_59.get(),S("find"),&[c.func(v_callback_64,false,Some(this),&[])])?;if left.nil(){Null}else{left}});
store(&v_notify_61,{let left=c.method(v_pool_59.get(),S("find"),&[c.func(v_callback_66,false,Some(this),&[])])?;if left.nil(){Null}else{left}});
let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,{let left=v_cmd_60.get();if left.nil(){{if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasCmdChannel"),&[c.get(this,S("device"))?])?){c.get(this,S("device"))?}else{Null}}}else{left}})?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,{let left=v_notify_61.get();if left.nil(){{if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasNotifyChannel"),&[c.get(this,S("device"))?])?){c.get(this,S("device"))?}else{Null}}}else{left}})?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(true))?};
}
Ok(U)
}
// EggWeHidClient_open @ 179
fn v_EggWeHidClient_open_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_channels_69=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("channelsResolved"))?))){{
let v_authorized_70=Cell::new(U);
store(&v_authorized_70,{if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("navigator"))),S("undefined")));if c.truth(left){c.get(c.global("navigator"),S("hid"))?}else{left}}){c.wait(c.method(c.get(c.global("navigator"),S("hid"))?,S("getDevices"),&[])?)?}else{c.list(&[])}});
let _=c.method(this,S("bindPeers"),&[v_authorized_70.get()])?;
}}
store(&v_channels_69,c.method(this,S("resolvedChannels"),&[])?);
if c.truth(B(!c.truth(v_channels_69.get()))){{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
return Ok(U);
}}
if c.truth(B(!c.truth(c.get(c.get(v_channels_69.get(),S("cmd"))?,S("opened"))?))){let _=c.wait(c.method(c.get(v_channels_69.get(),S("cmd"))?,S("open"),&[])?)?;}
if c.truth({let left=B(!c.eq(c.get(v_channels_69.get(),S("notify"))?,c.get(v_channels_69.get(),S("cmd"))?));if c.truth(left){B(!c.truth(c.get(c.get(v_channels_69.get(),S("notify"))?,S("opened"))?))}else{left}}){{

let _=c.wait(c.method(c.get(v_channels_69.get(),S("notify"))?,S("open"),&[])?)?;
}}
let _=c.method(c.get(v_channels_69.get(),S("notify"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(v_channels_69.get(),S("notify"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 205
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_77=Cell::new(U);
store(&v_report_77,arg(args,0));
Ok(c.concat(&[S("feat 0x"),c.method(c.get(v_report_77.get(),S("reportId"))?,S("toString"),&[D(16.0)])?,S("/"),c.get(v_report_77.get(),S("payloadLength"))?,S("B")]))
}
// callback @ 211
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_80=Cell::new(U);
store(&v_report_80,arg(args,0));
Ok(c.concat(&[S("in 0x"),c.method(c.get(v_report_80.get(),S("reportId"))?,S("toString"),&[D(16.0)])?,S("/"),c.get(v_report_80.get(),S("payloadLength"))?,S("B")]))
}
// callback @ 210
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_82=Cell::new(U);
store(&v_report_82,arg(args,0));
Ok(B(c.eq(c.get(v_report_82.get(),S("reportId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"REPORT_NOTIFY")?)))
}
// EggWeHidClient_describeCollections @ 200
fn v_EggWeHidClient_describeCollections_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_parts_72=Cell::new(U);
let v_cmd_73=Cell::new(U);
let v_notify_74=Cell::new(U);
let v_features_75=Cell::new(U);
store(&v_parts_72,c.list(&[]));
store(&v_cmd_73,{let left=c.get(this,S("cmdDevice"))?;if left.nil(){c.get(this,S("device"))?}else{left}});
store(&v_notify_74,c.get(this,S("notifyDevice"))?);
store(&v_features_75,c.method(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("listFeatureReports"),&[v_cmd_73.get()])?,S("map"),&[c.func(v_callback_76,false,Some(this),&[])])?);
if c.truth(c.get(v_features_75.get(),S("length"))?){let _=c.method(v_parts_72.get(),S("push"),&[c.method(v_features_75.get(),S("join"),&[S(" · ")])?])?;}
if c.truth(v_notify_74.get()){{
let v_inputs_78=Cell::new(U);
store(&v_inputs_78,c.method(c.method(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("listInputReports"),&[v_notify_74.get()])?,S("filter"),&[c.func(v_callback_81,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_79,false,Some(this),&[])])?);
if c.truth(c.get(v_inputs_78.get(),S("length"))?){let _=c.method(v_parts_72.get(),S("push"),&[c.method(v_inputs_78.get(),S("join"),&[S(" · ")])?])?;}
}}
return Ok({let left=c.method(v_parts_72.get(),S("join"),&[S(" · ")])?;if !c.truth(left){S("no vendor reports")}else{left}});
}
Ok(U)
}
// EggWeHidClient_getDpiOptions @ 217
fn v_EggWeHidClient_getDpiOptions_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_84=Cell::new(U);
store(&v_values_84,c.list(&[]));
{let v_dpi_86=Cell::new(U);store(&v_dpi_86,D(50.0));'v_loop_85: while c.truth(B(c.cmp(v_dpi_86.get(),D(12800.0))<=0.0)){c.step()?;'v_loop_85_next: {let _=c.method(v_values_84.get(),S("push"),&[v_dpi_86.get()])?;}let _={let old=v_dpi_86.get();let new=c.add(old,D(50.0));store(&v_dpi_86,new);new};}}
return Ok(v_values_84.get());
}
Ok(U)
}
// EggWeHidClient_supportedPollingRates @ 223
fn v_EggWeHidClient_supportedPollingRates_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_88=Vec::new();v_v_88.extend(c.items(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_POLLING_RATES")?)?);v_v_88}));
}
Ok(U)
}
// EggWeHidClient_readStatus @ 227
fn v_EggWeHidClient_readStatus_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_meta_90=Cell::new(U);
let v_wireless_91=Cell::new(U);
let v_batteryPercent_92=Cell::new(U);
let v_batteryState_93=Cell::new(U);
let v_profile_94=Cell::new(U);
store(&v_meta_90,c.method(this,S("productMeta"),&[])?);
store(&v_wireless_91,c.get(v_meta_90.get(),S("viaReceiver"))?);
store(&v_batteryPercent_92,Null);
store(&v_batteryState_93,S("Unknown"));
store(&v_profile_94,Null);
{let result=match (||->Result<Flow,V>{{
let v_battery_95=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_battery_95,c.wait(c.method(this,S("readBatteryOnce"),&[])?)?);
let _={store(&v_batteryPercent_92,c.get(v_battery_95.get(),S("percent"))?)};
let _={store(&v_batteryState_93,c.get(v_battery_95.get(),S("state"))?)};
let _={store(&v_profile_94,c.wait(c.method(this,S("readProfile"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_96=Cell::new(U);store(&v_error_96,caught);{

let _=c.method(c.global("console"),S("info"),&[S("[OpenMouse WE] readStatus failed:"),{if c.truth(B(c.is_a(v_error_96.get(),c.global("Error")))){c.get(v_error_96.get(),S("message"))?}else{v_error_96.get()}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.obj(&[(S("brand"),S("Endgame Gear")),
(S("name"),c.get(v_meta_90.get(),S("name"))?),
(S("batteryPercent"),v_batteryPercent_92.get()),
(S("batteryState"),v_batteryState_93.get()),
(S("dpi"),{let left='v_opt_97: {c.get({let optional=v_profile_94.get();if optional.nil(){break 'v_opt_97 U;}optional},S("dpi"))?};if left.nil(){D(800.0)}else{left}}),
(S("pollingRateHz"),{let left='v_opt_98: {c.get({let optional=v_profile_94.get();if optional.nil(){break 'v_opt_98 U;}optional},S("pollingRateHz"))?};if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_91.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_91.get()){S("2.4 GHz receiver")}else{S("USB")}}),
(S("debounceMs"),Null),
(S("liftOffDistance"),{let left='v_opt_99: {c.get({let optional=v_profile_94.get();if optional.nil(){break 'v_opt_99 U;}optional},S("lod"))?};if left.nil(){Null}else{left}}),
(S("firmware"),c.list(&[])),
(S("ui"),c.obj(&[(S("family"),S("egg-we")),
(S("settingsReady"),B(!c.eq(v_profile_94.get(),Null))),
(S("hideLodLow"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("pollingNote"),c.concat(&[S(""),c.method(c.get(v_meta_90.get(),S("name"))?,S("replace"),&[S("Endgame Gear "),S("")])?,S(" supports up to 1,000 Hz (125 / 250 / 500 / 1000).")])),
(S("defaultDisplayName"),c.get(v_meta_90.get(),S("name"))?)]))]));
}
Ok(U)
}
// EggWeHidClient_setDpi @ 270
fn v_EggWeHidClient_setDpi_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_101=Cell::new(U);
store(&v_dpi_101,arg(args,0));
{
let v_mem_102=Cell::new(U);
let v_profile_103=Cell::new(U);
let v_off_104=Cell::new(U);
let v_confirmed_105=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weIsValidCpi")?,U,&[v_dpi_101.get()])?));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_101.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("OP1we CPI must be between 50 and 12,800 in 50 CPI steps.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_mem_102,c.wait(c.method(this,S("readProfileMemory"),&[])?)?);
store(&v_profile_103,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeProfile")?,U,&[v_mem_102.get()])?);
let _=c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePatchActiveDpi")?,U,&[v_mem_102.get(),v_dpi_101.get(),c.get(v_profile_103.get(),S("activeDpiLevel"))?])?;
store(&v_off_104,c.add(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStages"))?,D(c.num(c.get(v_profile_103.get(),S("activeDpiLevel"))?)*c.num(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?))));
let _=c.wait(c.method(this,S("writeEeprom"),&[v_off_104.get(),c.list(&{let mut v_v_106=Vec::new();v_v_106.extend(c.items(c.method(v_mem_102.get(),S("subarray"),&[v_off_104.get(),c.add(v_off_104.get(),c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?)])?)?);v_v_106})])?)?;
store(&v_confirmed_105,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfileMemory"),&[])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_105.get(),S("dpi"))?,v_dpi_101.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_105.get(),S("dpi"))?,S(" CPI instead of "),v_dpi_101.get(),S(" CPI.")])])?);
}}
return Ok(c.get(v_confirmed_105.get(),S("dpi"))?);
}
Ok(U)
}
// EggWeHidClient_setPollingRate @ 286
fn v_EggWeHidClient_setPollingRate_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_108=Cell::new(U);
store(&v_rate_108,arg(args,0));
{
let v_encoded_109=Cell::new(U);
let v_v_110=Cell::new(U);
let v_c_111=Cell::new(U);
let v_confirmed_112=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weIsValidPollingRate")?,U,&[v_rate_108.get()])?))){{

return Err(c.new_(c.global("Error"),&[S("OP1we supports 125, 250, 500, or 1000 Hz report rate.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_encoded_109,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weEncodeReportRate")?,U,&[v_rate_108.get()])?);
let v_v_113=c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_encoded_109.get()])?;store(&v_v_110,c.get(v_v_113,D(0.0))?);store(&v_c_111,c.get(v_v_113,D(1.0))?);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("reportRate"))?,c.list(&[v_v_110.get(),v_c_111.get()])])?)?;
store(&v_confirmed_112,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfileMemory"),&[])?)?])?);
if c.truth(B(!c.eq(c.get(v_confirmed_112.get(),S("pollingRateHz"))?,v_rate_108.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_112.get(),S("pollingRateHz"))?,S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(v_rate_108.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(c.get(v_confirmed_112.get(),S("pollingRateHz"))?);
}
Ok(U)
}
// EggWeHidClient_setLiftOffDistance @ 300
fn v_EggWeHidClient_setLiftOffDistance_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_115=Cell::new(U);
store(&v_value_115,arg(args,0));
{
let v_raw_116=Cell::new(U);
let v_v_117=Cell::new(U);
let v_c_118=Cell::new(U);
let v_profile_119=Cell::new(U);
if c.truth(B(c.eq(v_value_115.get(),S("Low")))){{

return Err(c.new_(c.global("Error"),&[S("The OP1we supports Medium or High lift-off distance only.")])?);
}}
store(&v_raw_116,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weEncodeLod")?,U,&[v_value_115.get()])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_120=c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_raw_116.get()])?;store(&v_v_117,c.get(v_v_120,D(0.0))?);store(&v_c_118,c.get(v_v_120,D(1.0))?);
let _=c.wait(c.method(this,S("writeEeprom"),&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("lod"))?,c.list(&[v_v_117.get(),v_c_118.get()])])?)?;
store(&v_profile_119,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfileMemory"),&[])?)?])?);
if c.truth(B(!c.eq(c.get(v_profile_119.get(),S("lod"))?,v_value_115.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=c.get(v_profile_119.get(),S("lod"))?;if left.nil(){S("unknown")}else{left}},S(" LOD instead of "),v_value_115.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 330
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EggWeHidClient_close @ 313
fn v_EggWeHidClient_close_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_notify_122=Cell::new(U);
let v_unique_123=Cell::new(U);
let _={let obj=this;let key=S("activeRequest");c.set(obj,key,Null)?};
if c.truth(c.get(this,S("responseWaiter"))?){{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(c.get(this,S("responseWaiter"))?,S("timer"))?])?;
let _=c.method(c.get(this,S("responseWaiter"))?,S("reject"),&[c.new_(c.global("Error"),&[S("The OP1we device was closed.")])?])?;
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}}
store(&v_notify_122,c.get(this,S("notifyDevice"))?);
if c.truth(v_notify_122.get()){let _=c.method(v_notify_122.get(),S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;}
store(&v_unique_123,c.new_(c.global("Set"),&[c.list(&{let mut v_v_124=Vec::new();v_v_124.push(c.get(this,S("device"))?);v_v_124.extend(c.items({if c.truth(c.get(this,S("cmdDevice"))?){c.list(&[c.get(this,S("cmdDevice"))?])}else{c.list(&[])}})?);v_v_124.extend(c.items({if c.truth(c.get(this,S("notifyDevice"))?){c.list(&[c.get(this,S("notifyDevice"))?])}else{c.list(&[])}})?);v_v_124})])?);
{'v_loop_125: for elem in c.items(v_unique_123.get())?{c.step()?;let v_device_126=Cell::new(U);store(&v_device_126,elem);'v_loop_125_next: {{

if c.truth(c.get(v_device_126.get(),S("opened"))?){let _=c.wait(c.method(c.method(v_device_126.get(),S("close"),&[])?,S("catch"),&[c.func(v_callback_127,false,Some(this),&[])])?)?;}
}}}}
}
Ok(U)
}
// EggWeHidClient_readProfile @ 336
fn v_EggWeHidClient_readProfile_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeProfile")?,U,&[c.wait(c.method(this,S("readProfileMemory"),&[])?)?])?);
}
Ok(U)
}
// EggWeHidClient_readProfileMemory @ 339
fn v_EggWeHidClient_readProfileMemory_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mem_130=Cell::new(U);
let v_addr_131=Cell::new(U);
store(&v_mem_130,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"PROFILE_END")?])?);
store(&v_addr_131,D(0.0));
{'v_loop_132: while c.truth(B(c.cmp(v_addr_131.get(),c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"PROFILE_END")?)<0.0)){c.step()?;'v_loop_132_next: {{
let v_len_133=Cell::new(U);
let v_chunk_134=Cell::new(U);
store(&v_len_133,c.method(c.global("Math"),S("min"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_MAX_EEPROM_CHUNK")?,D(c.num(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"PROFILE_END")?)-c.num(v_addr_131.get()))])?);
store(&v_chunk_134,c.wait(c.method(this,S("readEeprom"),&[v_addr_131.get(),v_len_133.get()])?)?);
let _=c.method(v_mem_130.get(),S("set"),&[v_chunk_134.get(),v_addr_131.get()])?;
let _={let old=v_addr_131.get();let new=c.add(old,v_len_133.get());store(&v_addr_131,new);new};
if c.truth({let left=c.method(this,S("isWirelessPath"),&[])?;if c.truth(left){B(c.cmp(v_addr_131.get(),c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"PROFILE_END")?)<0.0)}else{left}}){{

let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"WIRELESS_EEPROM_GAP_MS")?])?)?;
}}
}}}}
return Ok(v_mem_130.get());
}
Ok(U)
}
// EggWeHidClient_readEeprom @ 354
fn v_EggWeHidClient_readEeprom_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_addr_136=Cell::new(U);
let v_length_137=Cell::new(U);
store(&v_addr_136,arg(args,0));
store(&v_length_137,arg(args,1));
{
let v_channels_138=Cell::new(U);
let v_payload_139=Cell::new(U);
let v_response_140=Cell::new(U);
let v_data_141=Cell::new(U);
store(&v_channels_138,c.method(this,S("requireChannels"),&[])?);
store(&v_payload_139,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildReadEepromPayload")?,U,&[v_addr_136.get(),v_length_137.get()])?);
store(&v_response_140,c.wait(c.method(this,S("transact"),&[v_channels_138.get(),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_READ_EEPROM")?,v_payload_139.get()])?)?);
store(&v_data_141,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weParseReadEepromResponse")?,U,&[v_response_140.get(),v_addr_136.get(),v_length_137.get()])?);
if c.truth(B(!c.truth(v_data_141.get()))){{

return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("OP1we ReadEEPROM failed at 0x"),c.method(v_addr_136.get(),S("toString"),&[D(16.0)])?,S(" len="),v_length_137.get(),S(" ")]),c.concat(&[S("raw=["),c.method(this,S("toHex"),&[v_response_140.get()])?,S("]")]))])?);
}}
return Ok(v_data_141.get());
}
Ok(U)
}
// EggWeHidClient_writeEeprom @ 365
fn v_EggWeHidClient_writeEeprom_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_addr_143=Cell::new(U);
let v_data_144=Cell::new(U);
store(&v_addr_143,arg(args,0));
store(&v_data_144,arg(args,1));
{
let v_channels_145=Cell::new(U);
let v_payload_146=Cell::new(U);
let v_response_147=Cell::new(U);
store(&v_channels_145,c.method(this,S("requireChannels"),&[])?);
store(&v_payload_146,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildWriteEepromPayload")?,U,&[v_addr_143.get(),v_data_144.get()])?);
store(&v_response_147,c.wait(c.method(this,S("transact"),&[v_channels_145.get(),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,v_payload_146.get()])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weParseWriteEepromResponse")?,U,&[v_response_147.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("OP1we WriteEEPROM failed at 0x"),c.method(v_addr_143.get(),S("toString"),&[D(16.0)])?,S(" raw=["),c.method(this,S("toHex"),&[v_response_147.get()])?,S("]")])])?);
}}
if c.truth(c.method(this,S("isWirelessPath"),&[])?){let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"WIRELESS_EEPROM_GAP_MS")?])?)?;}
}
Ok(U)
}
// callback @ 376
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_149=caps[0];
let v_resolve_151=Cell::new(U);
store(&v_resolve_151,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_151.get(),c.val(v_milliseconds_149)])?)
}
// EggWeHidClient_delay @ 375
fn v_EggWeHidClient_delay_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_149=c.slot(U);
c.assign(v_milliseconds_149,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_150,false,Some(this),&[v_milliseconds_149])])?);
}
Ok(U)
}
// EggWeHidClient_productMeta @ 381
fn v_EggWeHidClient_productMeta_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_viaReceiver_153=Cell::new(U);
store(&v_viaReceiver_153,c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("isReceiverDevice"),&[c.get(this,S("device"))?])?);
return Ok(c.obj(&[(S("name"),c.method(this,S("displayName"),&[])?),
(S("wired"),B(!c.truth(v_viaReceiver_153.get()))),
(S("viaReceiver"),v_viaReceiver_153.get())]));
}
Ok(U)
}
// EggWeHidClient_requireChannels @ 385
fn v_EggWeHidClient_requireChannels_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_channels_155=Cell::new(U);
store(&v_channels_155,c.method(this,S("resolvedChannels"),&[])?);
if c.truth(B(!c.truth(v_channels_155.get()))){{

return Err(c.new_(c.global("Error"),&[S("OP1we vendor channels missing. Authorize FF02 (command) and FF01 (notify).")])?);
}}
return Ok(v_channels_155.get());
}
Ok(U)
}
// EggWeHidClient_resolvedChannels @ 392
fn v_EggWeHidClient_resolvedChannels_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_notify_157=Cell::new(U);
if c.truth({let left=B(!c.truth(c.get(this,S("cmdDevice"))?));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasCmdChannel"),&[c.get(this,S("cmdDevice"))?])?))}else{left}}){return Ok(Null);}
store(&v_notify_157,{let left=c.get(this,S("notifyDevice"))?;if left.nil(){{if c.truth(c.method(c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"EggWeHidClient")?,S("hasNotifyChannel"),&[c.get(this,S("cmdDevice"))?])?){c.get(this,S("cmdDevice"))?}else{Null}}}else{left}});
if c.truth(B(!c.truth(v_notify_157.get()))){return Ok(Null);}
return Ok(c.obj(&[(S("cmd"),c.get(this,S("cmdDevice"))?),
(S("notify"),v_notify_157.get())]));
}
Ok(U)
}
// EggWeHidClient_readBatteryOnce @ 401
fn v_EggWeHidClient_readBatteryOnce_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_channels_159=Cell::new(U);
let v_payload_160=Cell::new(U);
let v_response_161=Cell::new(U);
let v_parsed_162=Cell::new(U);
store(&v_channels_159,c.method(this,S("requireChannels"),&[])?);
store(&v_payload_160,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_GET_POWER")?])?);
store(&v_response_161,c.wait(c.method(this,S("transact"),&[v_channels_159.get(),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_GET_POWER")?,v_payload_160.get()])?)?);
store(&v_parsed_162,c.method(this,S("parseGetPowerResponse"),&[v_response_161.get()])?);
if c.truth(B(c.eq(c.get(v_parsed_162.get(),S("percent"))?,Null))){return Ok(Flow::Return(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))])));}
if c.truth(c.get(v_parsed_162.get(),S("charging"))?){{

return Ok(Flow::Return(c.obj(&[(S("percent"),c.get(v_parsed_162.get(),S("percent"))?),
(S("state"),{if c.truth(B(c.cmp(c.get(v_parsed_162.get(),S("percent"))?,D(99.0))>=0.0)){S("Full")}else{S("Charging")}})])));
}}
return Ok(Flow::Return(c.obj(&[(S("percent"),c.get(v_parsed_162.get(),S("percent"))?),
(S("state"),{if c.truth(B(c.cmp(c.get(v_parsed_162.get(),S("percent"))?,D(99.0))>=0.0)){S("Full")}else{S("Discharging")}})])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))])));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// EggWeHidClient_parseGetPowerResponse @ 418
fn v_EggWeHidClient_parseGetPowerResponse_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_164=Cell::new(U);
store(&v_response_164,arg(args,0));
{
let v_data_165=Cell::new(U);
let v_power_166=Cell::new(U);
store(&v_data_165,v_response_164.get());
if c.truth({let left=B(c.eq(c.get(v_data_165.get(),D(0.0))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"REPORT_NOTIFY")?));if c.truth(left){B(c.cmp(c.get(v_data_165.get(),S("byteLength"))?,D(c.num(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_PAYLOAD_LEN")?)-c.num(D(1.0))))>0.0)}else{left}}){{

let _={store(&v_data_165,c.method(v_data_165.get(),S("subarray"),&[D(1.0)])?)};
}}
if c.truth(B(c.cmp(c.get(v_data_165.get(),S("byteLength"))?,D(7.0))<0.0)){return Ok(c.obj(&[(S("percent"),Null),
(S("charging"),B(false))]));}
if c.truth({let left=B(!c.eq(c.get(v_data_165.get(),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_GET_POWER")?));if !c.truth(left){B(!c.eq(c.get(v_data_165.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("percent"),Null),
(S("charging"),B(false))]));}
store(&v_power_166,c.get(v_data_165.get(),D(5.0))?);
if c.truth({let left=B(c.eq(v_power_166.get(),U));if !c.truth(left){B(c.cmp(v_power_166.get(),D(100.0))>0.0)}else{left}}){return Ok(c.obj(&[(S("percent"),Null),
(S("charging"),B(false))]));}
return Ok(c.obj(&[(S("percent"),v_power_166.get()),
(S("charging"),B(!c.eq({let left=c.get(v_data_165.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))))]));
}
Ok(U)
}
// EggWeHidClient_failWaiter @ 432
fn v_EggWeHidClient_failWaiter_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_168=Cell::new(U);
store(&v_error_168,arg(args,0));
{
let v_waiter_169=Cell::new(U);
store(&v_waiter_169,c.get(this,S("responseWaiter"))?);
if c.truth(B(!c.truth(v_waiter_169.get()))){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_169.get(),S("timer"))?])?;
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_169.get(),S("reject"),&[v_error_168.get()])?;
}
Ok(U)
}
// callback @ 446
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// callback @ 453
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EggWeHidClient_sendReportRecovering @ 446
fn v_EggWeHidClient_sendReportRecovering_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channels_171=Cell::new(U);
let v_data_172=Cell::new(U);
let v_isCurrent_173=Cell::new(U);
store(&v_channels_171,arg(args,0));
store(&v_data_172,arg(args,1));
let v_v_174=arg(args,2);store(&v_isCurrent_173,if v_v_174.undef(){c.func(v_callback_175,false,Some(this),&[])}else{v_v_174});
{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(v_channels_171.get(),S("cmd"))?,S("sendFeatureReport"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,v_data_172.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_176=Cell::new(U);store(&v_error_176,caught);{
let v_fresh_177=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_endgame_stale_handle",super::m_drivers_endgame_stale_handle::init,"isStaleHandleError")?,U,&[v_error_176.get()])?))){return Err(v_error_176.get());}
let _=c.wait(c.method(c.method(c.get(v_channels_171.get(),S("cmd"))?,S("close"),&[])?,S("catch"),&[c.func(v_callback_178,false,Some(this),&[])])?)?;
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.truth(c.call(v_isCurrent_173.get(),U,&[])?))){{

if c.truth(B(c.eq(c.get(this,S("activeRequest"))?,Null))){let _=c.wait(c.method(this,S("close"),&[])?)?;}
return Err(c.new_(c.global("Error"),&[S("The OP1we request was cancelled before it could be retried.")])?);
}}
store(&v_fresh_177,{let left=c.method(this,S("resolvedChannels"),&[])?;if left.nil(){v_channels_171.get()}else{left}});
let _=c.method(c.get(v_fresh_177.get(),S("notify"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(v_fresh_177.get(),S("notify"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.wait(c.method(c.get(v_fresh_177.get(),S("cmd"))?,S("sendFeatureReport"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,v_data_172.get()])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 483
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_181=caps[0];
let v_resolve_188=Cell::new(U);
let v_reject_189=Cell::new(U);
store(&v_resolve_188,arg(args,0));
store(&v_reject_189,arg(args,1));
{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("command"),c.val(v_command_181)),
(S("resolve"),v_resolve_188.get()),
(S("reject"),v_reject_189.get()),
(S("timer"),D(0.0))]))?};
}
Ok(U)
}
// callback @ 488
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 490
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_token_184=caps[0];


Ok(B(c.eq(c.get(this,S("activeRequest"))?,c.val(v_token_184))))
}
// callback @ 501
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_waiter_186=caps[0];
let v_command_181=caps[1];


{

if c.truth(B(c.eq(c.get(this,S("responseWaiter"))?,c.val(v_waiter_186)))){let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};}
let _=c.method(c.val(v_waiter_186),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("Timed out waiting for OP1we cmd 0x"),c.method(c.val(v_command_181),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// EggWeHidClient_transact @ 469
fn v_EggWeHidClient_transact_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channels_180=Cell::new(U);
let v_command_181=c.slot(U);
let v_payload_182=Cell::new(U);
store(&v_channels_180,arg(args,0));
c.assign(v_command_181,arg(args,1));
store(&v_payload_182,arg(args,2));
{
let v_copy_183=Cell::new(U);
let v_token_184=c.slot(U);
let v_responsePromise_185=Cell::new(U);
let v_waiter_186=c.slot(U);
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("Superseded by another OP1we request.")])?])?;
if c.truth(B(!c.eq(c.get(v_payload_182.get(),S("byteLength"))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_PAYLOAD_LEN")?))){{

return Err(c.new_(c.global("Error"),&[S("WE payload must be 16 bytes.")])?);
}}
let _=c.method(c.get(v_channels_180.get(),S("notify"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(v_channels_180.get(),S("notify"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
store(&v_copy_183,c.new_(c.global("Uint8Array"),&[v_payload_182.get()])?);
c.assign(v_token_184,c.obj(&[]));
let _={let obj=this;let key=S("activeRequest");c.set(obj,key,c.val(v_token_184))?};
store(&v_responsePromise_185,c.new_(c.global("Promise"),&[c.func(v_callback_187,false,Some(this),&[v_command_181])])?);
c.assign(v_waiter_186,c.get(this,S("responseWaiter"))?);
let _=c.method(v_responsePromise_185.get(),S("catch"),&[c.func(v_callback_190,false,Some(this),&[])])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendReportRecovering"),&[v_channels_180.get(),c.get(v_copy_183.get(),S("buffer"))?,c.func(v_callback_191,false,Some(this),&[v_token_184])])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_192=Cell::new(U);store(&v_error_192,caught);{

if c.truth(B(c.eq(c.get(this,S("responseWaiter"))?,c.val(v_waiter_186)))){let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};}
if c.truth(B(c.eq(c.get(this,S("activeRequest"))?,c.val(v_token_184)))){let _={let obj=this;let key=S("activeRequest");c.set(obj,key,Null)?};}
return Err({if c.truth(B(c.is_a(v_error_192.get(),c.global("Error")))){v_error_192.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_192.get()])?])?}});
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(c.eq(c.get(this,S("responseWaiter"))?,c.val(v_waiter_186)))){{

let _={let obj=c.val(v_waiter_186);let key=S("timer");c.set(obj,key,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_193,false,Some(this),&[v_waiter_186,v_command_181]),c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"CMD_TIMEOUT_MS")?])?)?};
}}
return Ok(v_responsePromise_185.get());
}
Ok(U)
}
// callback @ 510
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_197=Cell::new(U);
store(&v_byte_197,arg(args,0));
Ok(c.method(c.method(v_byte_197.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// EggWeHidClient_toHex @ 509
fn v_EggWeHidClient_toHex_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_195=Cell::new(U);
store(&v_bytes_195,arg(args,0));
{

return Ok(c.method(c.method(c.list(&{let mut v_v_198=Vec::new();v_v_198.extend(c.items(v_bytes_195.get())?);v_v_198}),S("map"),&[c.func(v_callback_196,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
}
Ok(U)
}
// callback @ 520
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_203=Cell::new(U);
store(&v_report_203,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_203.get(),S("reportId"))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?));if c.truth(left){B(c.cmp(c.get(v_report_203.get(),S("payloadLength"))?,D(15.0))>=0.0)}else{left}})
}
// EggWeHidClient_hasCmdChannel @ 515
fn v_EggWeHidClient_hasCmdChannel_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_200=Cell::new(U);
store(&v_device_200,arg(args,0));
{
let v_pages_201=Cell::new(U);
store(&v_pages_201,c.method(this,S("usagePages"),&[v_device_200.get()])?);
if c.truth(c.method(v_pages_201.get(),S("has"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"USAGE_PAGE_CMD")?])?){return Ok(B(true));}
return Ok(c.method(c.method(this,S("listFeatureReports"),&[v_device_200.get()])?,S("some"),&[c.func(v_callback_202,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 527
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_208=Cell::new(U);
store(&v_report_208,arg(args,0));
Ok({let left=B(c.eq(c.get(v_report_208.get(),S("reportId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"REPORT_NOTIFY")?));if c.truth(left){B(c.cmp(c.get(v_report_208.get(),S("payloadLength"))?,D(15.0))>=0.0)}else{left}})
}
// EggWeHidClient_hasNotifyChannel @ 522
fn v_EggWeHidClient_hasNotifyChannel_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_205=Cell::new(U);
store(&v_device_205,arg(args,0));
{
let v_pages_206=Cell::new(U);
store(&v_pages_206,c.method(this,S("usagePages"),&[v_device_205.get()])?);
if c.truth(c.method(v_pages_206.get(),S("has"),&[c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"USAGE_PAGE_NOTIFY")?])?){return Ok(B(true));}
return Ok(c.method(c.method(this,S("listInputReports"),&[v_device_205.get()])?,S("some"),&[c.func(v_callback_207,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 531
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pages_211=caps[0];
let v_visit_212=caps[1];
let v_collections_214=Cell::new(U);
store(&v_collections_214,arg(args,0));
{

{'v_loop_215: for elem in c.items({let left=v_collections_214.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_216=Cell::new(U);store(&v_collection_216,elem);'v_loop_215_next: {{

let _=c.method(c.val(v_pages_211),S("add"),&[c.get(v_collection_216.get(),S("usagePage"))?])?;
let _=c.call(c.val(v_visit_212),U,&[{let left=c.get(v_collection_216.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?;
}}}}
}
Ok(U)
}
// EggWeHidClient_usagePages @ 529
fn v_EggWeHidClient_usagePages_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_210=Cell::new(U);
store(&v_device_210,arg(args,0));
{
let v_pages_211=c.slot(U);
let v_visit_212=c.slot(U);
c.assign(v_pages_211,c.new_(c.global("Set"),&[])?);
c.assign(v_visit_212,c.func(v_callback_213,false,Some(this),&[v_pages_211,v_visit_212]));
let _=c.call(c.val(v_visit_212),U,&[{let left=c.get(v_device_210.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}}])?;
return Ok(c.val(v_pages_211));
}
Ok(U)
}
// EggWeHidClient_listFeatureReports @ 540
fn v_EggWeHidClient_listFeatureReports_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_218=Cell::new(U);
store(&v_device_218,arg(args,0));
{

return Ok(c.method(this,S("listReports"),&[v_device_218.get(),S("featureReports")])?);
}
Ok(U)
}
// EggWeHidClient_listInputReports @ 543
fn v_EggWeHidClient_listInputReports_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_220=Cell::new(U);
store(&v_device_220,arg(args,0));
{

return Ok(c.method(this,S("listReports"),&[v_device_220.get(),S("inputReports")])?);
}
Ok(U)
}
// callback @ 548
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_kind_223=caps[0];
let v_found_224=caps[1];
let v_visit_225=caps[2];
let v_collections_227=Cell::new(U);
store(&v_collections_227,arg(args,0));
{

{'v_loop_228: for elem in c.items({let left=v_collections_227.get();if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_collection_229=Cell::new(U);store(&v_collection_229,elem);'v_loop_228_next: {{

{'v_loop_230: for elem in c.items({let left=c.get(v_collection_229.get(),c.val(v_kind_223))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_231=Cell::new(U);store(&v_report_231,elem);'v_loop_230_next: {{

let _=c.method(c.val(v_found_224),S("push"),&[c.obj(&[(S("reportId"),c.get(v_report_231.get(),S("reportId"))?),
(S("payloadLength"),c.method(this,S("reportPayloadLength"),&[v_report_231.get()])?)])])?;
}}}}
let _=c.call(c.val(v_visit_225),U,&[{let left=c.get(v_collection_229.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?;
}}}}
}
Ok(U)
}
// EggWeHidClient_listReports @ 546
fn v_EggWeHidClient_listReports_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_222=Cell::new(U);
let v_kind_223=c.slot(U);
store(&v_device_222,arg(args,0));
c.assign(v_kind_223,arg(args,1));
{
let v_found_224=c.slot(U);
let v_visit_225=c.slot(U);
c.assign(v_found_224,c.list(&[]));
c.assign(v_visit_225,c.func(v_callback_226,false,Some(this),&[v_kind_223,v_found_224,v_visit_225]));
let _=c.call(c.val(v_visit_225),U,&[{let left=c.get(v_device_222.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}}])?;
return Ok(c.val(v_found_224));
}
Ok(U)
}
// EggWeHidClient_reportPayloadLength @ 562
fn v_EggWeHidClient_reportPayloadLength_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_233=Cell::new(U);
store(&v_report_233,arg(args,0));
{
let v_bits_234=Cell::new(U);
store(&v_bits_234,D(0.0));
{'v_loop_235: for elem in c.items({let left=c.get(v_report_233.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_item_236=Cell::new(U);store(&v_item_236,elem);'v_loop_235_next: {{

let _={let old=v_bits_234.get();let new=c.add(old,D(c.num(c.get(v_item_236.get(),S("reportSize"))?)*c.num(c.get(v_item_236.get(),S("reportCount"))?)));store(&v_bits_234,new);new};
}}}}
return Ok({if c.truth(B(c.eq(v_bits_234.get(),D(0.0)))){D(0.0)}else{c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_234.get())/c.num(D(8.0)))])?}});
}
Ok(U)
}
// callback @ 45
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_239=Cell::new(U);
store(&v_event_239,arg(args,0));
{
let v_bytes_240=Cell::new(U);
let v_waiter_241=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_239.get(),S("reportId"))?,c.load("m_drivers_endgame_egg_we_hid",super::m_drivers_endgame_egg_we_hid::init,"REPORT_NOTIFY")?))){return Ok(U);}
store(&v_bytes_240,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_239.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_239.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_239.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_239.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_waiter_241,c.get(this,S("responseWaiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_241.get()));if !c.truth(left){B(!c.eq(c.get(v_bytes_240.get(),D(0.0))?,c.get(v_waiter_241.get(),S("command"))?))}else{left}}){return Ok(U);}
let _=c.method(c.global("window"),S("clearTimeout"),&[c.get(v_waiter_241.get(),S("timer"))?])?;
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_241.get(),S("resolve"),&[v_bytes_240.get()])?;
}
Ok(U)
}
// EggWeHidClient_fields @ 0
fn v_EggWeHidClient_fields_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("cmdDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("notifyDevice");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("channelsResolved");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("activeRequest");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_238,false,Some(this),&[]))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
