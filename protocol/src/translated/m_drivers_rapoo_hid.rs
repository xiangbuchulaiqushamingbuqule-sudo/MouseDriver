// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/rapoo/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_rapoo_hid","delay",c.func(v_delay_1,false,None,&[]));
c.define("m_drivers_rapoo_hid","asBytes",c.func(v_asBytes_5,false,None,&[]));
c.define("m_drivers_rapoo_hid","EXCHANGE_ATTEMPTS",D(4.0));
c.define("m_drivers_rapoo_hid","EXCHANGE_RETRY_MS",D(50.0));
c.define("m_drivers_rapoo_hid","EXCHANGE_ACCEPT_MS",D(120.0));
c.define("m_drivers_rapoo_hid","EXCHANGE_POLL_MS",D(2.0));
c.define("m_drivers_rapoo_hid","BLOCK_ROUNDS",D(4.0));
c.define("m_drivers_rapoo_hid","BLOCK_GAP_MS",D(120.0));
c.define("m_drivers_rapoo_hid","BLOCK_FAILURES_BEFORE_SLEEPING",D(2.0));
c.define("m_drivers_rapoo_hid","BATTERY_ROUNDS",D(4.0));
c.define("m_drivers_rapoo_hid","BATTERY_POLLS",D(60.0));
c.define("m_drivers_rapoo_hid","BATTERY_POLL_MS",D(4.0));
c.define("m_drivers_rapoo_hid","SWEEP_RETRY_MS",D(30000.0));
c.define("m_drivers_rapoo_hid","RapooHidClient",{let class=c.class("RapooHidClient",U,c.func(v_RapooHidClient_fields_109,false,None,&[]),c.func(v_RapooHidClient_constructor_7,false,None,&[]),&[(true,false,"isSupported",c.func(v_RapooHidClient_isSupported_9,false,None,&[])),
(false,false,"nativeTransport",c.func(v_RapooHidClient_nativeTransport_14,false,None,&[])),
(false,false,"open",c.func(v_RapooHidClient_open_16,true,None,&[])),
(false,false,"close",c.func(v_RapooHidClient_close_17,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_RapooHidClient_getDpiOptions_18,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_RapooHidClient_getPollingRateOptions_19,false,None,&[])),
(false,false,"readStatus",c.func(v_RapooHidClient_readStatus_20,true,None,&[])),
(false,false,"readStatusNow",c.func(v_RapooHidClient_readStatusNow_25,true,None,&[])),
(false,false,"statusNote",c.func(v_RapooHidClient_statusNote_51,false,None,&[])),
(false,false,"readActiveStage",c.func(v_RapooHidClient_readActiveStage_54,true,None,&[])),
(false,false,"readRegisters",c.func(v_RapooHidClient_readRegisters_57,true,None,&[])),
(false,false,"readBlock",c.func(v_RapooHidClient_readBlock_76,true,None,&[])),
(false,false,"exchange",c.func(v_RapooHidClient_exchange_85,true,None,&[])),
(false,false,"readBattery",c.func(v_RapooHidClient_readBattery_95,true,None,&[])),
(false,false,"getInputReport",c.func(v_RapooHidClient_getInputReport_105,true,None,&[])),
(false,false,"readFeatureBattery",c.func(v_RapooHidClient_readFeatureBattery_107,true,None,&[]))]);class});
Ok(U)
}
// callback @ 47
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?;
}
Ok(U)
}
// delay @ 46
fn v_delay_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// asBytes @ 49
fn v_asBytes_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_6=Cell::new(U);
store(&v_view_6,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_6.get(),S("buffer"))?,c.get(v_view_6.get(),S("byteOffset"))?,c.get(v_view_6.get(),S("byteLength"))?])?);
}
Ok(U)
}
// RapooHidClient_constructor @ 79
fn v_RapooHidClient_constructor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_8=Cell::new(U);
store(&v_device_8,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_8.get())?};
}
Ok(U)
}
// callback @ 83
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_11=caps[0];
let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_13.get(),S("usagePage"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_13.get(),S("usage"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_13.get(),S("children"))?,S("some"),&[c.val(v_search_11)])?}else{left}})
}
// RapooHidClient_isSupported @ 82
fn v_RapooHidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{
let v_search_11=c.slot(U);
c.assign(v_search_11,c.func(v_callback_12,false,Some(this),&[v_search_11]));
return Ok({let left={let left=B(c.eq(c.get(v_device_10.get(),S("vendorId"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_PRODUCT_IDS")?,S("has"),&[c.get(v_device_10.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_10.get(),S("collections"))?,S("some"),&[c.val(v_search_11)])?}else{left}});
}
Ok(U)
}
// RapooHidClient_nativeTransport @ 90
fn v_RapooHidClient_nativeTransport_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_candidate_15=Cell::new(U);
store(&v_candidate_15,c.get(this,S("device"))?);
return Ok({if c.truth(B(c.eq(S(c.typeof_(c.get(v_candidate_15.get(),S("receiveInputReport"))?)),S("function")))){v_candidate_15.get()}else{Null}});
}
Ok(U)
}
// RapooHidClient_open @ 103
fn v_RapooHidClient_open_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"RapooHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The Rapoo configuration collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// RapooHidClient_close @ 114
fn v_RapooHidClient_close_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RapooHidClient_getDpiOptions @ 123
fn v_RapooHidClient_getDpiOptions_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// RapooHidClient_getPollingRateOptions @ 126
fn v_RapooHidClient_getPollingRateOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// callback @ 130
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// callback @ 130
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// callback @ 131
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RapooHidClient_readStatus @ 129
fn v_RapooHidClient_readStatus_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_next_21=Cell::new(U);
store(&v_next_21,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_22,false,Some(this),&[]),c.func(v_callback_23,false,Some(this),&[])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_21.get(),S("catch"),&[c.func(v_callback_24,false,Some(this),&[])])?)?};
return Ok(v_next_21.get());
}
Ok(U)
}
// RapooHidClient_readStatusNow @ 134
fn v_RapooHidClient_readStatusNow_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_native_26=Cell::new(U);
let v_wireless_27=Cell::new(U);
let v_featureBattery_28=Cell::new(U);
let v_registers_29=Cell::new(U);
let v_liveStage_30=Cell::new(U);
let v_table_31=Cell::new(U);
let v_stageIndex_32=Cell::new(U);
let v_dpi_33=Cell::new(U);
let v_performance_34=Cell::new(U);
let v_pollingRateHz_35=Cell::new(U);
let v_percent_36=Cell::new(U);
let v_batteryState_37=Cell::new(U);
let v_linked_38=Cell::new(U);
let v_connectionType_39=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_native_26,c.method(this,S("nativeTransport"),&[])?);
store(&v_wireless_27,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_WIRELESS_PRODUCT_ID")?)));
store(&v_featureBattery_28,c.wait(c.method(this,S("readFeatureBattery"),&[])?)?);
if c.truth(v_native_26.get()){{

if c.truth({let left=B(!c.truth(c.get(this,S("registers"))?));if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(this,S("lastSweepAt"))?)),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"SWEEP_RETRY_MS")?)>=0.0)}else{left}}){{

let _={let obj=this;let key=S("lastSweepAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _={let obj=this;let key=S("registers");c.set(obj,key,c.wait(c.method(this,S("readRegisters"),&[v_native_26.get()])?)?)?};
}}
if c.truth(c.get(this,S("registers"))?){let _={let obj=this;let key=S("battery");c.set(obj,key,{let left=c.wait(c.method(this,S("readBattery"),&[v_native_26.get()])?)?;if left.nil(){c.get(this,S("battery"))?}else{left}})?};}
}}else{{

let _={let obj=this;let key=S("registers");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("battery");c.set(obj,key,Null)?};
}}
store(&v_registers_29,c.get(this,S("registers"))?);
store(&v_liveStage_30,{if c.truth({let left=v_native_26.get();if c.truth(left){v_registers_29.get()}else{left}}){c.wait(c.method(this,S("readActiveStage"),&[v_native_26.get()])?)?}else{Null}});
store(&v_table_31,{let left='v_opt_40: {c.get({let optional=v_registers_29.get();if optional.nil(){break 'v_opt_40 U;}optional},S("dpi"))?};if left.nil(){Null}else{left}});
store(&v_stageIndex_32,{let left={let left=v_liveStage_30.get();if left.nil(){'v_opt_41: {c.get({let optional=v_registers_29.get();if optional.nil(){break 'v_opt_41 U;}optional},S("activeStage"))?}}else{left}};if left.nil(){Null}else{left}});
store(&v_dpi_33,{if c.truth({let left=v_table_31.get();if c.truth(left){B(!c.eq(v_stageIndex_32.get(),Null))}else{left}}){{let left=c.get(c.get(v_table_31.get(),S("stages"))?,v_stageIndex_32.get())?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}});
store(&v_performance_34,{let left='v_opt_42: {c.get({let optional=v_registers_29.get();if optional.nil(){break 'v_opt_42 U;}optional},S("performance"))?};if left.nil(){Null}else{left}});
store(&v_pollingRateHz_35,{let left={if c.truth(v_wireless_27.get()){'v_opt_43: {c.get({let optional=v_performance_34.get();if optional.nil(){break 'v_opt_43 U;}optional},S("receiverHz"))?}}else{'v_opt_44: {c.get({let optional=v_performance_34.get();if optional.nil(){break 'v_opt_44 U;}optional},S("wiredHz"))?}}};if left.nil(){D(0.0)}else{left}});
store(&v_percent_36,{let left={let left={let left='v_opt_45: {c.get({let optional=c.get(this,S("battery"))?;if optional.nil(){break 'v_opt_45 U;}optional},S("percent"))?};if left.nil(){v_featureBattery_28.get()}else{left}};if left.nil(){'v_opt_46: {c.get({let optional=c.get(this,S("notification"))?;if optional.nil(){break 'v_opt_46 U;}optional},S("batteryPercent"))?}}else{left}};if left.nil(){Null}else{left}});
store(&v_batteryState_37,{if c.truth(c.get(this,S("battery"))?){{if c.truth(c.get(c.get(this,S("battery"))?,S("charging"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}});
store(&v_linked_38,{if c.truth(c.get(this,S("notification"))?){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooLinkConnection")?,U,&[c.get(c.get(this,S("notification"))?,S("linkCode"))?])?}else{Null}});
store(&v_connectionType_39,{let left=v_linked_38.get();if left.nil(){{if c.truth(v_wireless_27.get()){S("Wireless")}else{S("Wired")}}}else{left}});
return Ok({let v_obj_47=c.obj(&[]);c.set(v_obj_47,S("brand"),S("Rapoo"))?;
c.set(v_obj_47,S("name"),{let left='v_opt_48: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_48 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Rapoo Mouse")}else{left}})?;
c.set(v_obj_47,S("ui"),c.obj(&[(S("family"),S("rapoo")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(!c.eq(v_registers_29.get(),Null))),
(S("pollingReadOnly"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("defaultDisplayName"),S("Rapoo Mouse")),
(S("statusNote"),c.method(this,S("statusNote"),&[B(!c.eq(v_registers_29.get(),Null)),B(!c.eq(v_native_26.get(),Null))])?)]))?;
c.set(v_obj_47,S("batteryPercent"),v_percent_36.get())?;
c.set(v_obj_47,S("batteryState"),v_batteryState_37.get())?;
c.set(v_obj_47,S("dpi"),v_dpi_33.get())?;
c.copy(v_obj_47,{if c.truth(v_table_31.get()){c.obj(&[(S("dpiStages"),c.method(c.get(v_table_31.get(),S("stages"))?,S("slice"),&[D(0.0),c.get(v_table_31.get(),S("enabledStages"))?])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_47,{if c.truth({let left=v_table_31.get();if c.truth(left){B(!c.eq(v_stageIndex_32.get(),Null))}else{left}}){c.obj(&[(S("activeDpiStage"),v_stageIndex_32.get())])}else{c.obj(&[])}})?;
c.set(v_obj_47,S("pollingRateHz"),v_pollingRateHz_35.get())?;
c.set(v_obj_47,S("activeProfile"),Null)?;
c.set(v_obj_47,S("liftOffDistance"),Null)?;
c.copy(v_obj_47,{if c.truth('v_opt_49: {c.get({let optional=v_registers_29.get();if optional.nil(){break 'v_opt_49 U;}optional},S("sensor"))?}){c.obj(&[(S("motionSync"),c.get(c.get(v_registers_29.get(),S("sensor"))?,S("motionSync"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_47,{if c.truth('v_opt_50: {c.get({let optional=v_registers_29.get();if optional.nil(){break 'v_opt_50 U;}optional},S("timing"))?}){c.obj(&[(S("debounceMs"),c.get(c.get(v_registers_29.get(),S("timing"))?,S("pressDebounceMs"))?),
(S("sleepTimeout"),D(c.num(c.get(c.get(v_registers_29.get(),S("timing"))?,S("sleepMinutes"))?)*c.num(D(60.0)))),
(S("angleSnapping"),B(!c.truth(c.get(c.get(v_registers_29.get(),S("timing"))?,S("angleSnapOff"))?))),
(S("rippleControl"),B(!c.truth(c.get(c.get(v_registers_29.get(),S("timing"))?,S("rippleOff"))?)))])}else{c.obj(&[])}})?;
c.set(v_obj_47,S("connectionType"),v_connectionType_39.get())?;
c.set(v_obj_47,S("connectionDetail"),{if c.truth(B(c.eq(v_connectionType_39.get(),S("Wireless")))){S("2.4 GHz receiver")}else{S("USB")}})?;
c.set(v_obj_47,S("firmware"),c.list(&[]))?;v_obj_47});
}
Ok(U)
}
// RapooHidClient_statusNote @ 214
fn v_RapooHidClient_statusNote_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readable_52=Cell::new(U);
let v_native_53=Cell::new(U);
store(&v_readable_52,arg(args,0));
store(&v_native_53,arg(args,1));
{

if c.truth(v_readable_52.get()){{

return Ok(S("Settings are read through OpenMouse Bridge. This driver does not write to the mouse yet."));
}}
if c.truth(v_native_53.get()){{

return Ok(S("The mouse did not answer its register channel. Move it to wake it up and reconnect."));
}}
return Ok(S("Read-only in the browser: reading Rapoo's registers needs GET_REPORT(Input), which WebHID does not have, so only the battery is available. OpenMouse Bridge adds it and unlocks DPI, polling rate and the sensor settings."));
}
Ok(U)
}
// RapooHidClient_readActiveStage @ 224
fn v_RapooHidClient_readActiveStage_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_55=Cell::new(U);
store(&v_native_55,arg(args,0));
{
let v_block_56=Cell::new(U);
store(&v_block_56,c.wait(c.method(this,S("readBlock"),&[v_native_55.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?,D(4.0)])?)?);
return Ok({if c.truth(v_block_56.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooActiveStage")?,U,&[v_block_56.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 232
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_native_58=caps[0];
let v_answered_59=caps[1];
let v_silent_60=caps[2];
let v_blocks_61=caps[3];
let v_address_70=Cell::new(U);
store(&v_address_70,arg(args,0));
{
let v_block_71=Cell::new(U);
store(&v_block_71,c.wait(c.method(this,S("readBlock"),&[c.val(v_native_58),v_address_70.get(),c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_BLOCK_LENGTH")?,v_address_70.get())?])?)?);
if c.truth(v_block_71.get()){{

let _={let old=c.val(v_answered_59);let new=c.add(old,D(1.0));c.assign(v_answered_59,new);new};
let _={c.assign(v_silent_60,D(0.0))};
}}else{{

let _={let old=c.val(v_silent_60);let new=c.add(old,D(1.0));c.assign(v_silent_60,new);new};
}}
if c.truth(v_block_71.get()){let _=c.method(c.val(v_blocks_61),S("set"),&[v_address_70.get(),v_block_71.get()])?;}
return Ok(v_block_71.get());
}
Ok(U)
}
// RapooHidClient_readRegisters @ 228
fn v_RapooHidClient_readRegisters_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_58=c.slot(U);
c.assign(v_native_58,arg(args,0));
{
let v_answered_59=c.slot(U);
let v_silent_60=c.slot(U);
let v_blocks_61=c.slot(U);
let v_read_62=Cell::new(U);
let v_addresses_63=Cell::new(U);
let v_performance_64=Cell::new(U);
let v_sensor_65=Cell::new(U);
let v_dpi_66=Cell::new(U);
let v_activeStage_67=Cell::new(U);
let v_timing_68=Cell::new(U);
c.assign(v_answered_59,D(0.0));
c.assign(v_silent_60,D(0.0));
c.assign(v_blocks_61,c.new_(c.global("Map"),&[])?);
store(&v_read_62,c.func(v_callback_69,true,Some(this),&[v_native_58,v_answered_59,v_silent_60,v_blocks_61]));
store(&v_addresses_63,c.list(&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("performance"))?,c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("sensor"))?,c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?,c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?,c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?]));
let _=c.wait(c.call(v_read_62.get(),U,&[c.get(v_addresses_63.get(),D(0.0))?])?)?;
{'v_loop_72: for elem in c.items(c.method(v_addresses_63.get(),S("slice"),&[D(1.0)])?)?{c.step()?;let v_address_73=Cell::new(U);store(&v_address_73,elem);'v_loop_72_next: {{

if c.truth(B(c.cmp(c.val(v_silent_60),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BLOCK_FAILURES_BEFORE_SLEEPING")?)<0.0)){let _=c.wait(c.call(v_read_62.get(),U,&[v_address_73.get()])?)?;}
}}}}
if c.truth(B(c.eq(c.val(v_answered_59),D(0.0)))){return Ok(Null);}
{'v_loop_74: for elem in c.items(v_addresses_63.get())?{c.step()?;let v_address_75=Cell::new(U);store(&v_address_75,elem);'v_loop_74_next: {{

if c.truth(B(!c.truth(c.method(c.val(v_blocks_61),S("has"),&[v_address_75.get()])?))){let _=c.wait(c.call(v_read_62.get(),U,&[v_address_75.get()])?)?;}
}}}}
store(&v_performance_64,{let left=c.method(c.val(v_blocks_61),S("get"),&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("performance"))?])?;if left.nil(){Null}else{left}});
store(&v_sensor_65,{let left=c.method(c.val(v_blocks_61),S("get"),&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("sensor"))?])?;if left.nil(){Null}else{left}});
store(&v_dpi_66,{let left=c.method(c.val(v_blocks_61),S("get"),&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?])?;if left.nil(){Null}else{left}});
store(&v_activeStage_67,{let left=c.method(c.val(v_blocks_61),S("get"),&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?])?;if left.nil(){Null}else{left}});
store(&v_timing_68,{let left=c.method(c.val(v_blocks_61),S("get"),&[c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?])?;if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("performance"),{if c.truth(v_performance_64.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooPerformance")?,U,&[v_performance_64.get()])?}else{Null}}),
(S("sensor"),{if c.truth(v_sensor_65.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooSensor")?,U,&[v_sensor_65.get()])?}else{Null}}),
(S("dpi"),{if c.truth(v_dpi_66.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooDpiTable")?,U,&[v_dpi_66.get()])?}else{Null}}),
(S("activeStage"),{if c.truth(v_activeStage_67.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooActiveStage")?,U,&[v_activeStage_67.get()])?}else{Null}}),
(S("timing"),{if c.truth(v_timing_68.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooTiming")?,U,&[v_timing_68.get()])?}else{Null}})]));
}
Ok(U)
}
// RapooHidClient_readBlock @ 291
fn v_RapooHidClient_readBlock_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_77=Cell::new(U);
let v_address_78=Cell::new(U);
let v_length_79=Cell::new(U);
store(&v_native_77,arg(args,0));
store(&v_address_78,arg(args,1));
store(&v_length_79,arg(args,2));
{
let v_frame_80=Cell::new(U);
store(&v_frame_80,c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooRead")?,U,&[v_address_78.get(),v_length_79.get()])?);
{let v_round_82=Cell::new(U);store(&v_round_82,D(0.0));'v_loop_81: while c.truth(B(c.cmp(v_round_82.get(),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BLOCK_ROUNDS")?)<0.0)){c.step()?;'v_loop_81_next: {{
let v_answer_83=Cell::new(U);
let v_block_84=Cell::new(U);
if c.truth(B(c.cmp(v_round_82.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"delay")?,U,&[c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BLOCK_GAP_MS")?])?)?;}
store(&v_answer_83,c.wait(c.method(this,S("exchange"),&[v_native_77.get(),v_frame_80.get()])?)?);
store(&v_block_84,{if c.truth(v_answer_83.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooAnswerBlock")?,U,&[v_answer_83.get(),v_length_79.get()])?}else{Null}});
if c.truth(v_block_84.get()){return Ok(v_block_84.get());}
}}let _={let old=v_round_82.get();let new=c.add(old,D(1.0));store(&v_round_82,new);new};}}
return Ok(Null);
}
Ok(U)
}
// RapooHidClient_exchange @ 312
fn v_RapooHidClient_exchange_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_86=Cell::new(U);
let v_frame_87=Cell::new(U);
store(&v_native_86,arg(args,0));
store(&v_frame_87,arg(args,1));
{

{let v_attempt_89=Cell::new(U);store(&v_attempt_89,D(0.0));'v_loop_88: while c.truth(B(c.cmp(v_attempt_89.get(),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"EXCHANGE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_88_next: {{
let v_sent_90=Cell::new(U);
let v_busy_91=Cell::new(U);
if c.truth(B(c.cmp(v_attempt_89.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"delay")?,U,&[c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"EXCHANGE_RETRY_MS")?])?)?;}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_REPORT_ID")?,c.get(v_frame_87.get(),S("buffer"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Continue);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_88;},Flow::Continue=>{break 'v_loop_88_next;}}}
store(&v_sent_90,c.method(c.global("Date"),S("now"),&[])?);
store(&v_busy_91,B(false));
{'v_loop_92: while c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(v_sent_90.get())),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"EXCHANGE_ACCEPT_MS")?)<0.0)){c.step()?;'v_loop_92_next: {{
let v_raw_93=Cell::new(U);
let v_answer_94=Cell::new(U);
store(&v_raw_93,c.wait(c.method(this,S("getInputReport"),&[v_native_86.get()])?)?);
store(&v_answer_94,{if c.truth(v_raw_93.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooAnswer")?,U,&[v_raw_93.get()])?}else{Null}});
if c.truth(v_answer_94.get()){{

if c.truth(B(!c.truth(c.get(v_answer_94.get(),S("ok"))?))){{

let _={store(&v_busy_91,B(true))};
}}else{if c.truth(v_busy_91.get()){{

return Ok(v_answer_94.get());
}}}
}}
let _=c.wait(c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"delay")?,U,&[c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"EXCHANGE_POLL_MS")?])?)?;
}}}}
}}let _={let old=v_attempt_89.get();let new=c.add(old,D(1.0));store(&v_attempt_89,new);new};}}
return Ok(Null);
}
Ok(U)
}
// RapooHidClient_readBattery @ 348
fn v_RapooHidClient_readBattery_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_96=Cell::new(U);
store(&v_native_96,arg(args,0));
{
let v_frame_97=Cell::new(U);
store(&v_frame_97,c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooBatteryQuery")?,U,&[])?);
{let v_round_99=Cell::new(U);store(&v_round_99,D(0.0));'v_loop_98: while c.truth(B(c.cmp(v_round_99.get(),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BATTERY_ROUNDS")?)<0.0)){c.step()?;'v_loop_98_next: {{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_REPORT_ID")?,c.get(v_frame_97.get(),S("buffer"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_98;},Flow::Continue=>{break 'v_loop_98_next;}}}
{let v_poll_101=Cell::new(U);store(&v_poll_101,D(0.0));'v_loop_100: while c.truth(B(c.cmp(v_poll_101.get(),c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BATTERY_POLLS")?)<0.0)){c.step()?;'v_loop_100_next: {{
let v_raw_102=Cell::new(U);
let v_answer_103=Cell::new(U);
let v_battery_104=Cell::new(U);
store(&v_raw_102,c.wait(c.method(this,S("getInputReport"),&[v_native_96.get()])?)?);
store(&v_answer_103,{if c.truth(v_raw_102.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooAnswer")?,U,&[v_raw_102.get()])?}else{Null}});
store(&v_battery_104,{if c.truth(v_answer_103.get()){c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooBatteryAnswer")?,U,&[v_answer_103.get()])?}else{Null}});
if c.truth(v_battery_104.get()){return Ok(v_battery_104.get());}
let _=c.wait(c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"delay")?,U,&[c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"BATTERY_POLL_MS")?])?)?;
}}let _={let old=v_poll_101.get();let new=c.add(old,D(1.0));store(&v_poll_101,new);new};}}
}}let _={let old=v_round_99.get();let new=c.add(old,D(1.0));store(&v_round_99,new);new};}}
return Ok(Null);
}
Ok(U)
}
// RapooHidClient_getInputReport @ 368
fn v_RapooHidClient_getInputReport_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_native_106=Cell::new(U);
store(&v_native_106,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"asBytes")?,U,&[c.wait(c.method(v_native_106.get(),S("receiveInputReport"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_REPORT_ID")?])?)?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// RapooHidClient_readFeatureBattery @ 379
fn v_RapooHidClient_readFeatureBattery_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_view_108=Cell::new(U);
store(&v_view_108,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_STATUS_REPORT_ID")?])?)?);
return Ok(Flow::Return(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooStatusBatteryPercent")?,U,&[c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"asBytes")?,U,&[v_view_108.get()])?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 96
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_111=Cell::new(U);
store(&v_event_111,arg(args,0));
{
let v_notification_112=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_111.get(),S("reportId"))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_NOTIFY_REPORT_ID")?))){return Ok(U);}
store(&v_notification_112,c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"decodeRapooNotification")?,U,&[c.call(c.load("m_drivers_rapoo_hid",super::m_drivers_rapoo_hid::init,"asBytes")?,U,&[c.get(v_event_111.get(),S("data"))?])?])?);
if c.truth(v_notification_112.get()){let _={let obj=this;let key=S("notification");c.set(obj,key,v_notification_112.get())?};}
}
Ok(U)
}
// RapooHidClient_fields @ 0
fn v_RapooHidClient_fields_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("notification");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("battery");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("registers");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastSweepAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_110,false,Some(this),&[]))?};
}
Ok(U)
}
