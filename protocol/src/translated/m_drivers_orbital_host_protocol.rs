// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/orbital/host-protocol.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_orbital_host_protocol","hasOrbitalConfigCollection",c.func(v_hasOrbitalConfigCollection_1,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","reportRateIndexToHz",c.func(v_reportRateIndexToHz_6,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","reportRateHzToIndex",c.func(v_reportRateHzToIndex_8,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","powerStateLabel",c.func(v_powerStateLabel_15,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","normalizeDpiStages",c.func(v_normalizeDpiStages_17,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","normalizeDpi",c.func(v_normalizeDpi_24,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","encodeReportRate",c.func(v_encodeReportRate_27,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","signedByte",c.func(v_signedByte_29,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","countSetBits",c.func(v_countSetBits_31,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","readU16LE",c.func(v_readU16LE_36,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","writeU16LE",c.func(v_writeU16LE_39,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","clamp",c.func(v_clamp_43,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","delay",c.func(v_delay_47,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","toHex4",c.func(v_toHex4_51,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","errorMessage",c.func(v_errorMessage_53,false,None,&[]));
c.define("m_drivers_orbital_host_protocol","ORBITAL_PROFILE_COUNT",D(5.0));
c.define("m_drivers_orbital_host_protocol","ORBITAL_DPI_LIMITS",c.obj(&[(S("min"),D(50.0)),
(S("max"),D(30000.0)),
(S("step"),D(50.0))]));
c.define("m_drivers_orbital_host_protocol","OrbitalMouseClient",{let class=c.class("OrbitalMouseClient",U,U,c.func(v_OrbitalMouseClient_constructor_55,false,None,&[]),&[(true,false,"requestFromBrowser",c.func(v_OrbitalMouseClient_requestFromBrowser_64,true,None,&[])),
(false,false,"open",c.func(v_OrbitalMouseClient_open_73,true,None,&[])),
(false,false,"close",c.func(v_OrbitalMouseClient_close_79,true,None,&[])),
(false,false,"onLiveUpdate",c.func(v_OrbitalMouseClient_onLiveUpdate_80,false,None,&[])),
(false,false,"readEverything",c.func(v_OrbitalMouseClient_readEverything_83,true,None,&[])),
(false,false,"detectProtocol",c.func(v_OrbitalMouseClient_detectProtocol_87,true,None,&[])),
(false,false,"readPower",c.func(v_OrbitalMouseClient_readPower_95,true,None,&[])),
(false,false,"readSettings",c.func(v_OrbitalMouseClient_readSettings_105,true,None,&[])),
(false,false,"applySettings",c.func(v_OrbitalMouseClient_applySettings_107,true,None,&[])),
(false,false,"readDmsSettings",c.func(v_OrbitalMouseClient_readDmsSettings_111,true,None,&[])),
(false,false,"readDmsV2Settings",c.func(v_OrbitalMouseClient_readDmsV2Settings_125,true,None,&[])),
(false,false,"writeDmsSettings",c.func(v_OrbitalMouseClient_writeDmsSettings_147,true,None,&[])),
(false,false,"writeDmsV2Settings",c.func(v_OrbitalMouseClient_writeDmsV2Settings_167,true,None,&[])),
(false,false,"mergeEditableSettings",c.func(v_OrbitalMouseClient_mergeEditableSettings_186,false,None,&[])),
(false,false,"switchProfile",c.func(v_OrbitalMouseClient_switchProfile_194,true,None,&[])),
(false,false,"factoryReset",c.func(v_OrbitalMouseClient_factoryReset_207,true,None,&[])),
(false,false,"rawCommand",c.func(v_OrbitalMouseClient_rawCommand_209,true,None,&[])),
(false,false,"handleInputReport",c.func(v_OrbitalMouseClient_handleInputReport_219,false,None,&[])),
(false,false,"handleDisconnect",c.func(v_OrbitalMouseClient_handleDisconnect_226,false,None,&[])),
(false,false,"handleLiveStatus",c.func(v_OrbitalMouseClient_handleLiveStatus_227,false,None,&[])),
(false,false,"makePacket",c.func(v_OrbitalMouseClient_makePacket_238,false,None,&[])),
(false,false,"packetWith",c.func(v_OrbitalMouseClient_packetWith_239,false,None,&[])),
(false,false,"finishPacket",c.func(v_OrbitalMouseClient_finishPacket_246,false,None,&[])),
(false,false,"sendPacket",c.func(v_OrbitalMouseClient_sendPacket_250,true,None,&[])),
(false,false,"requestResponse",c.func(v_OrbitalMouseClient_requestResponse_253,true,None,&[])),
(false,false,"waitForReport",c.func(v_OrbitalMouseClient_waitForReport_260,false,None,&[])),
(false,false,"saveSettings",c.func(v_OrbitalMouseClient_saveSettings_268,true,None,&[])),
(false,false,"rejectAllWaiters",c.func(v_OrbitalMouseClient_rejectAllWaiters_274,false,None,&[]))]);class});
c.define("m_drivers_orbital_host_protocol","OrbitalHostProtocol",c.method(c.global("Object"),S("freeze"),&[c.obj(&[(S("ORBITAL_VENDOR_ID"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_VENDOR_ID")?),
(S("ORBITAL_REPORT_ID"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_ID")?),
(S("ORBITAL_PACKET_SIZE"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?),
(S("ORBITAL_PROFILE_COUNT"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_PROFILE_COUNT")?),
(S("ORBITAL_DPI_LIMITS"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_DPI_LIMITS")?),
(S("ORBITAL_REPORT_RATES_HZ"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?),
(S("ORBITAL_DEVICES"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_DEVICES")?),
(S("OrbitalMouseClient"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"OrbitalMouseClient")?),
(S("hasOrbitalConfigCollection"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"hasOrbitalConfigCollection")?),
(S("reportRateIndexToHz"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"reportRateIndexToHz")?),
(S("reportRateHzToIndex"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"reportRateHzToIndex")?),
(S("powerStateLabel"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"powerStateLabel")?),
(S("normalizeDpiStages"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"normalizeDpiStages")?),
(S("normalizeDpi"),c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"normalizeDpi")?)])])?);
if c.truth({let left=B(!c.eq(S(c.typeof_(c.global("module"))),S("undefined")));if c.truth(left){c.get(c.global("module"),S("exports"))?}else{left}}){{

let _={let obj=c.global("module");let key=S("exports");c.set(obj,key,c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"OrbitalHostProtocol")?)?};
}}
if c.truth(B(!c.eq(S(c.typeof_(c.global("globalThis"))),S("undefined")))){{


}}
Ok(U)
}
// callback @ 794
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_5=Cell::new(U);
store(&v_collection_5,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_5.get(),S("usage"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_collection_5.get(),S("usagePage"))?,D(65290.0)))}else{left}})
}
// hasOrbitalConfigCollection @ 793
fn v_hasOrbitalConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok(c.call(c.global("Boolean"),U,&['v_opt_3: {{let recv=c.get(v_device_2.get(),S("collections"))?;if recv.nil(){break 'v_opt_3 U;}c.method(recv,S("some"),&[c.func(v_callback_4,false,Some(this),&[])])?}}])?);
}
Ok(U)
}
// reportRateIndexToHz @ 796
fn v_reportRateIndexToHz_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_7=Cell::new(U);
store(&v_index_7,arg(args,0));
{

return Ok(c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[v_index_7.get(),D(0.0),D(c.num(c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("length"))?)-c.num(D(1.0)))])?)?);
}
Ok(U)
}
// callback @ 804
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_9=caps[0];
let v_best_12=Cell::new(U);
let v_rate_13=Cell::new(U);
let v_index_14=Cell::new(U);
store(&v_best_12,arg(args,0));
store(&v_rate_13,arg(args,1));
store(&v_index_14,arg(args,2));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_rate_13.get())-c.num(c.val(v_hz_9)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,v_best_12.get())?)-c.num(c.val(v_hz_9)))])?)<0.0)){v_index_14.get()}else{v_best_12.get()}})
}
// reportRateHzToIndex @ 799
fn v_reportRateHzToIndex_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_9=c.slot(U);
c.assign(v_hz_9,arg(args,0));
{
let v_exact_10=Cell::new(U);
store(&v_exact_10,c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("indexOf"),&[c.val(v_hz_9)])?);
if c.truth(B(c.cmp(v_exact_10.get(),D(0.0))>=0.0)){return Ok(v_exact_10.get());}
return Ok(c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("reduce"),&[c.func(v_callback_11,false,Some(this),&[v_hz_9]),D(0.0)])?);
}
Ok(U)
}
// powerStateLabel @ 806
fn v_powerStateLabel_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_power_16=Cell::new(U);
store(&v_power_16,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_power_16.get(),S("state"))?,D(2.0)))){return Ok(S("fully charged"));}
if c.truth({let left=B(c.eq(c.get(v_power_16.get(),S("state"))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_power_16.get(),S("state"))?,D(3.0)))}else{left}}){return Ok(S("charging"));}
return Ok(S("on battery"));
}
Ok(U)
}
// callback @ 821
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_input_18=caps[0];
let v_fallback_19=caps[1];
let v___21=Cell::new(U);
let v_index_22=Cell::new(U);
store(&v___21,arg(args,0));
store(&v_index_22,arg(args,1));
{
let v_pair_23=Cell::new(U);
store(&v_pair_23,{let left=c.get(c.val(v_input_18),v_index_22.get())?;if left.nil(){c.get(c.val(v_fallback_19),v_index_22.get())?}else{left}});
return Ok(c.list(&[c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"normalizeDpi")?,U,&[c.get(v_pair_23.get(),D(0.0))?])?,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"normalizeDpi")?,U,&[c.get(v_pair_23.get(),D(1.0))?])?]));
}
Ok(U)
}
// normalizeDpiStages @ 813
fn v_normalizeDpiStages_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_input_18=c.slot(U);
c.assign(v_input_18,arg(args,0));
{
let v_fallback_19=c.slot(U);
c.assign(v_fallback_19,c.list(&[c.list(&[D(400.0),D(400.0)]),c.list(&[D(800.0),D(800.0)]),c.list(&[D(1600.0),D(1600.0)]),c.list(&[D(3200.0),D(3200.0)]),c.list(&[D(4800.0),D(4800.0)])]));
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_20,false,Some(this),&[v_input_18,v_fallback_19])])?);
}
Ok(U)
}
// normalizeDpi @ 826
fn v_normalizeDpi_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_25=Cell::new(U);
store(&v_value_25,arg(args,0));
{
let v_stepped_26=Cell::new(U);
store(&v_stepped_26,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.call(c.global("Number"),U,&[v_value_25.get()])?)/c.num(c.get(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_DPI_LIMITS")?,S("step"))?))])?)*c.num(c.get(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_DPI_LIMITS")?,S("step"))?)));
return Ok(c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[v_stepped_26.get(),c.get(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_DPI_LIMITS")?,S("min"))?,c.get(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_DPI_LIMITS")?,S("max"))?])?);
}
Ok(U)
}
// encodeReportRate @ 830
fn v_encodeReportRate_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_28=Cell::new(U);
store(&v_index_28,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_index_28.get(),D(0.0))>0.0)){c.add(v_index_28.get(),D(1.0))}else{D(0.0)}});
}
Ok(U)
}
// signedByte @ 833
fn v_signedByte_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_30=Cell::new(U);
store(&v_value_30,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_value_30.get(),D(30.0))<=0.0)){v_value_30.get()}else{D(c.num(v_value_30.get())-c.num(D(256.0)))}});
}
Ok(U)
}
// countSetBits @ 836
fn v_countSetBits_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_32=Cell::new(U);
store(&v_value_32,arg(args,0));
{
let v_count_33=Cell::new(U);
store(&v_count_33,D(0.0));
{let v_byte_35=Cell::new(U);store(&v_byte_35,v_value_32.get());'v_loop_34: while c.truth(v_byte_35.get()){c.step()?;'v_loop_34_next: {let _={let old=v_count_33.get();let new=c.add(old,D((c.int(v_byte_35.get())&c.int(D(1.0)))as f64));store(&v_count_33,new);new};}let _={let old=v_byte_35.get();let new=D(((c.int(old)as u32)>>(c.int(D(1.0))&31))as f64);store(&v_byte_35,new);new};}}
return Ok(v_count_33.get());
}
Ok(U)
}
// readU16LE @ 842
fn v_readU16LE_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_37=Cell::new(U);
let v_offset_38=Cell::new(U);
store(&v_bytes_37,arg(args,0));
store(&v_offset_38,arg(args,1));
{

return Ok(D((c.int(c.get(v_bytes_37.get(),v_offset_38.get())?)|c.int(D((c.int(c.get(v_bytes_37.get(),c.add(v_offset_38.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// writeU16LE @ 845
fn v_writeU16LE_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_40=Cell::new(U);
let v_offset_41=Cell::new(U);
let v_value_42=Cell::new(U);
store(&v_bytes_40,arg(args,0));
store(&v_offset_41,arg(args,1));
store(&v_value_42,arg(args,2));
{

let _={let obj=v_bytes_40.get();let key=v_offset_41.get();c.set(obj,key,D((c.int(v_value_42.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_bytes_40.get();let key=c.add(v_offset_41.get(),D(1.0));c.set(obj,key,D((c.int(D(((c.int(v_value_42.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// clamp @ 849
fn v_clamp_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_44=Cell::new(U);
let v_minimum_45=Cell::new(U);
let v_maximum_46=Cell::new(U);
store(&v_value_44,arg(args,0));
store(&v_minimum_45,arg(args,1));
store(&v_maximum_46,arg(args,2));
{

return Ok(c.method(c.global("Math"),S("min"),&[v_maximum_46.get(),c.method(c.global("Math"),S("max"),&[v_minimum_45.get(),c.call(c.global("Number"),U,&[v_value_44.get()])?])?])?);
}
Ok(U)
}
// callback @ 853
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_48=caps[0];
let v_resolve_50=Cell::new(U);
store(&v_resolve_50,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_50.get(),c.val(v_milliseconds_48)])?)
}
// delay @ 852
fn v_delay_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_48=c.slot(U);
c.assign(v_milliseconds_48,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_49,false,Some(this),&[v_milliseconds_48])])?);
}
Ok(U)
}
// toHex4 @ 855
fn v_toHex4_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_52=Cell::new(U);
store(&v_value_52,arg(args,0));
{

return Ok(c.method(c.method(c.method(v_value_52.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?);
}
Ok(U)
}
// errorMessage @ 858
fn v_errorMessage_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_54=Cell::new(U);
store(&v_error_54,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(v_error_54.get(),c.global("Error")))){c.get(v_error_54.get(),S("message"))?}else{c.call(c.global("String"),U,&[{let left=v_error_54.get();if left.nil(){S("")}else{left}}])?}});
}
Ok(U)
}
// callback @ 145
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_61=Cell::new(U);
store(&v_event_61,arg(args,0));
Ok(c.method(this,S("handleInputReport"),&[v_event_61.get()])?)
}
// callback @ 146
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("handleDisconnect"),&[])?)
}
// callback @ 156
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// OrbitalMouseClient_constructor @ 140
fn v_OrbitalMouseClient_constructor_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_56=Cell::new(U);
let v_options_57=Cell::new(U);
store(&v_device_56,arg(args,0));
let v_v_58=arg(args,1);store(&v_options_57,if v_v_58.undef(){c.obj(&[])}else{v_v_58});
{
let v_definition_59=Cell::new(U);
let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("settings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("updateListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("handleInputReportBound");c.set(obj,key,c.func(v_callback_60,false,Some(this),&[]))?};
let _={let obj=this;let key=S("handleDisconnectBound");c.set(obj,key,c.func(v_callback_62,false,Some(this),&[]))?};
store(&v_definition_59,c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_DEVICES")?,S("get"),&[c.get(v_device_56.get(),S("productId"))?])?);
if c.truth({let left=B(!c.eq(c.get(v_device_56.get(),S("vendorId"))?,c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_VENDOR_ID")?));if !c.truth(left){B(!c.truth(v_definition_59.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Orbital device 0x"),c.method(c.get(v_device_56.get(),S("vendorId"))?,S("toString"),&[D(16.0)])?,S(":0x"),c.method(c.get(v_device_56.get(),S("productId"))?,S("toString"),&[D(16.0)])?,S("")])])?);
}}
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_56.get())?};
let _={let obj=this;let key=S("definition");c.set(obj,key,v_definition_59.get())?};
let _={let obj=this;let key=S("protocol");c.set(obj,key,c.get(v_definition_59.get(),S("protocol"))?)?};
let _={let obj=this;let key=S("isReceiver");c.set(obj,key,c.get(v_definition_59.get(),S("receiver"))?)?};
let _={let obj=this;let key=S("timeoutMs");c.set(obj,key,{let left=c.get(v_options_57.get(),S("timeoutMs"))?;if left.nil(){D(1800.0)}else{left}})?};
let _={let obj=this;let key=S("logger");c.set(obj,key,{let left=c.get(v_options_57.get(),S("logger"))?;if left.nil(){c.func(v_callback_63,false,Some(this),&[])}else{left}})?};
}
Ok(U)
}
// callback @ 166
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_72=Cell::new(U);
store(&v_productId_72,arg(args,0));
Ok(c.obj(&[(S("vendorId"),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_VENDOR_ID")?),
(S("productId"),v_productId_72.get()),
(S("usagePage"),D(65290.0)),
(S("usage"),D(1.0))]))
}
// OrbitalMouseClient_requestFromBrowser @ 161
fn v_OrbitalMouseClient_requestFromBrowser_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_65=Cell::new(U);
let v_v_66=arg(args,0);store(&v_options_65,if v_v_66.undef(){c.obj(&[])}else{v_v_66});
{
let v_hid_67=Cell::new(U);
let v_selected_68=Cell::new(U);
let v_device_69=Cell::new(U);
store(&v_hid_67,'v_opt_70: {c.get({let optional=c.get(c.global("globalThis"),S("navigator"))?;if optional.nil(){break 'v_opt_70 U;}optional},S("hid"))?});
if c.truth(B(!c.truth(v_hid_67.get()))){return Err(c.new_(c.global("Error"),&[S("WebHID is not available in this browser.")])?);}
store(&v_selected_68,c.wait(c.method(v_hid_67.get(),S("requestDevice"),&[c.obj(&[(S("filters"),c.method(c.global("Array"),S("from"),&[c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_DEVICES")?,S("keys"),&[])?,c.func(v_callback_71,false,Some(this),&[])])?)])])?)?);
store(&v_device_69,{let left=c.method(v_selected_68.get(),S("find"),&[c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"hasOrbitalConfigCollection")?])?;if left.nil(){c.get(v_selected_68.get(),D(0.0))?}else{left}});
if c.truth(B(!c.truth(v_device_69.get()))){return Err(c.new_(c.global("Error"),&[S("No Orbital device was selected.")])?);}
return Ok(c.new_(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"OrbitalMouseClient")?,&[v_device_69.get(),v_options_65.get()])?);
}
Ok(U)
}
// OrbitalMouseClient_open @ 181
fn v_OrbitalMouseClient_open_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readInitialState_74=Cell::new(U);
let v_v_75=arg(args,0);store(&v_readInitialState_74,if v_v_75.undef(){B(true)}else{v_v_75});
{

if c.truth(B(!c.truth(c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"hasOrbitalConfigCollection")?,U,&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("This HID entry does not expose the Orbital config collection.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("handleInputReportBound"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("disconnect"),c.get(this,S("handleDisconnectBound"))?])?;
{let result=match (||->Result<Flow,V>{{
let v_identity_76=Cell::new(U);
store(&v_identity_76,c.wait(c.method(this,S("detectProtocol"),&[])?)?);
if c.truth(v_readInitialState_74.get()){{

let _={let obj=this;let key=S("settings");c.set(obj,key,c.wait(c.method(this,S("readSettings"),&[])?)?)?};
{let result=match (||->Result<Flow,V>{{

let _={let obj=c.get(this,S("settings"))?;let key=S("power");c.set(obj,key,c.wait(c.method(this,S("readPower"),&[])?)?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_77=Cell::new(U);store(&v_error_77,caught);{

let _=c.method(this,S("logger"),&[c.concat(&[S("Battery read skipped: "),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"errorMessage")?,U,&[v_error_77.get()])?,S("")])])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
}}
return Ok(Flow::Return(v_identity_76.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_78=Cell::new(U);store(&v_error_78,caught);{

let _=c.wait(c.method(this,S("close"),&[])?)?;
return Err(v_error_78.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// OrbitalMouseClient_close @ 207
fn v_OrbitalMouseClient_close_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("rejectAllWaiters"),&[c.new_(c.global("Error"),&[S("Device disconnected.")])?])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("handleInputReportBound"))?])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("disconnect"),c.get(this,S("handleDisconnectBound"))?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
}
Ok(U)
}
// callback @ 222
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_81=caps[0];


Ok(c.method(c.get(this,S("updateListeners"))?,S("delete"),&[c.val(v_listener_81)])?)
}
// OrbitalMouseClient_onLiveUpdate @ 220
fn v_OrbitalMouseClient_onLiveUpdate_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_81=c.slot(U);
c.assign(v_listener_81,arg(args,0));
{

let _=c.method(c.get(this,S("updateListeners"))?,S("add"),&[c.val(v_listener_81)])?;
return Ok(c.func(v_callback_82,false,Some(this),&[v_listener_81]));
}
Ok(U)
}
// OrbitalMouseClient_readEverything @ 230
fn v_OrbitalMouseClient_readEverything_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_84=Cell::new(U);
let v_settings_85=Cell::new(U);
let v_power_86=Cell::new(U);
store(&v_identity_84,{let left=c.get(this,S("identity"))?;if left.nil(){c.wait(c.method(this,S("detectProtocol"),&[])?)?}else{left}});
store(&v_settings_85,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_power_86,c.wait(c.method(this,S("readPower"),&[])?)?);
let _={let obj=v_settings_85.get();let key=S("power");c.set(obj,key,v_power_86.get())?};
let _={let obj=this;let key=S("settings");c.set(obj,key,v_settings_85.get())?};
return Ok(c.obj(&[(S("identity"),v_identity_84.get()),
(S("settings"),v_settings_85.get()),
(S("power"),v_power_86.get())]));
}
Ok(U)
}
// callback @ 256
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_94=Cell::new(U);
store(&v_bytes_94,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_94.get(),D(0.0))?,D(1.0))))
}
// OrbitalMouseClient_detectProtocol @ 248
fn v_OrbitalMouseClient_detectProtocol_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_88=Cell::new(U);
let v_response_89=Cell::new(U);
let v_pairedVendorId_90=Cell::new(U);
let v_pairedProductId_91=Cell::new(U);
let v_identity_92=Cell::new(U);
store(&v_packet_88,c.method(this,S("makePacket"),&[])?);
let _={let obj=v_packet_88.get();let key=D(0.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_packet_88.get();let key=D(2.0);c.set(obj,key,D(129.0))?};
let _={let obj=v_packet_88.get();let key=D(3.0);c.set(obj,key,D(1.0))?};
let _=c.method(this,S("finishPacket"),&[v_packet_88.get(),B(false)])?;
store(&v_response_89,c.wait(c.method(this,S("requestResponse"),&[v_packet_88.get(),c.func(v_callback_93,false,Some(this),&[]),S("protocol handshake"),D(2500.0)])?)?);
store(&v_pairedVendorId_90,U);
store(&v_pairedProductId_91,U);
if c.truth({let left=c.get(this,S("isReceiver"))?;if c.truth(left){B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))}else{left}}){{

let _={store(&v_pairedVendorId_90,D((c.int(c.get(v_response_89.get(),D(6.0))?)|c.int(D((c.int(c.get(v_response_89.get(),D(7.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))};
let _={store(&v_pairedProductId_91,D((c.int(c.get(v_response_89.get(),D(8.0))?)|c.int(D((c.int(c.get(v_response_89.get(),D(9.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))};
if c.truth({let left=B(!c.eq(v_pairedVendorId_90.get(),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_VENDOR_ID")?));if !c.truth(left){B(!c.eq(v_pairedProductId_91.get(),c.get(c.get(this,S("definition"))?,S("pairedProductId"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Receiver is paired to 0x"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"toHex4")?,U,&[v_pairedVendorId_90.get()])?,S(":0x"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"toHex4")?,U,&[v_pairedProductId_91.get()])?,S(", not the expected mouse.")])])?);
}}
}}
store(&v_identity_92,c.obj(&[(S("vendorId"),c.get(c.get(this,S("device"))?,S("vendorId"))?),
(S("productId"),c.get(c.get(this,S("device"))?,S("productId"))?),
(S("productName"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){c.get(c.get(this,S("definition"))?,S("name"))?}else{left}}),
(S("definition"),c.get(this,S("definition"))?),
(S("connection"),{if c.truth(c.get(this,S("isReceiver"))?){S("wireless")}else{S("wired")}}),
(S("pairedVendorId"),v_pairedVendorId_90.get()),
(S("pairedProductId"),v_pairedProductId_91.get()),
(S("rawHandshake"),v_response_89.get())]));
let _={let obj=this;let key=S("identity");c.set(obj,key,v_identity_92.get())?};
return Ok(v_identity_92.get());
}
Ok(U)
}
// callback @ 287
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_104=Cell::new(U);
store(&v_bytes_104,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_104.get(),D(0.0))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_104.get(),D(0.0))?,D(65.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_104.get(),D(3.0))?,D(1.0)))}else{left}})
}
// OrbitalMouseClient_readPower @ 285
fn v_OrbitalMouseClient_readPower_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_96=Cell::new(U);
let v_response_97=Cell::new(U);
let v_stateOffset_98=Cell::new(U);
let v_percentOffset_99=Cell::new(U);
let v_profileOffset_100=Cell::new(U);
let v_rawState_101=Cell::new(U);
let v_power_102=Cell::new(U);
store(&v_packet_96,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(1.0)]),c.list(&[D(2.0),D(129.0)]),c.list(&[D(3.0),D(1.0)])])?);
store(&v_response_97,c.wait(c.method(this,S("requestResponse"),&[v_packet_96.get(),c.func(v_callback_103,false,Some(this),&[]),S("read battery")])?)?);
store(&v_stateOffset_98,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){D(10.0)}else{D(5.0)}});
store(&v_percentOffset_99,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){D(11.0)}else{D(6.0)}});
store(&v_profileOffset_100,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){D(12.0)}else{D(7.0)}});
store(&v_rawState_101,c.get(v_response_97.get(),v_stateOffset_98.get())?);
store(&v_power_102,c.obj(&[(S("state"),{if c.truth({let left=B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")));if c.truth(left){B(c.eq(v_rawState_101.get(),D(3.0)))}else{left}}){D(0.0)}else{v_rawState_101.get()}}),
(S("percent"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[c.get(v_response_97.get(),v_percentOffset_99.get())?,D(0.0),D(100.0)])?),
(S("profile"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[c.get(v_response_97.get(),v_profileOffset_100.get())?,D(0.0),D(c.num(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_PROFILE_COUNT")?)-c.num(D(1.0)))])?)]));
if c.truth(c.get(this,S("settings"))?){let _={let obj=c.get(this,S("settings"))?;let key=S("power");c.set(obj,key,v_power_102.get())?};}
return Ok(v_power_102.get());
}
Ok(U)
}
// OrbitalMouseClient_readSettings @ 305
fn v_OrbitalMouseClient_readSettings_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_106=Cell::new(U);
store(&v_settings_106,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){c.wait(c.method(this,S("readDmsV2Settings"),&[])?)?}else{c.wait(c.method(this,S("readDmsSettings"),&[])?)?}});
let _={let obj=this;let key=S("settings");c.set(obj,key,v_settings_106.get())?};
return Ok(v_settings_106.get());
}
Ok(U)
}
// OrbitalMouseClient_applySettings @ 316
fn v_OrbitalMouseClient_applySettings_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_108=Cell::new(U);
store(&v_changes_108,arg(args,0));
{
let v_current_109=Cell::new(U);
let v_merged_110=Cell::new(U);
store(&v_current_109,{let left=c.get(this,S("settings"))?;if left.nil(){c.wait(c.method(this,S("readSettings"),&[])?)?}else{left}});
store(&v_merged_110,c.method(this,S("mergeEditableSettings"),&[v_current_109.get(),v_changes_108.get()])?);
if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){let _=c.wait(c.method(this,S("writeDmsV2Settings"),&[v_merged_110.get(),v_current_109.get()])?)?;}else{let _=c.wait(c.method(this,S("writeDmsSettings"),&[v_merged_110.get(),v_current_109.get()])?)?;}
return Ok(c.method(this,S("readSettings"),&[])?);
}
Ok(U)
}
// callback @ 333
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_119=Cell::new(U);
store(&v_bytes_119,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_119.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_119.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_119.get(),D(3.0))?,D(1.0)))}else{left}})
}
// callback @ 335
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_response_113=caps[0];
let v___121=Cell::new(U);
let v_stage_122=Cell::new(U);
store(&v___121,arg(args,0));
store(&v_stage_122,arg(args,1));
{
let v_offset_123=Cell::new(U);
store(&v_offset_123,c.add(D(8.0),D(c.num(v_stage_122.get())*c.num(D(4.0)))));
return Ok(c.list(&[c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[c.val(v_response_113),v_offset_123.get()])?,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[c.val(v_response_113),c.add(v_offset_123.get(),D(2.0))])?]));
}
Ok(U)
}
// callback @ 343
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&[D(0.0),D(0.0),D(0.0)]))
}
// OrbitalMouseClient_readDmsSettings @ 331
fn v_OrbitalMouseClient_readDmsSettings_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_112=Cell::new(U);
let v_response_113=c.slot(U);
let v_flags_114=Cell::new(U);
let v_dpiStages_115=Cell::new(U);
let v_reportRateIndex_116=Cell::new(U);
let v_settings_117=Cell::new(U);
store(&v_packet_112,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(129.0)]),c.list(&[D(3.0),D(1.0)])])?);
c.assign(v_response_113,c.wait(c.method(this,S("requestResponse"),&[v_packet_112.get(),c.func(v_callback_118,false,Some(this),&[]),S("read DMS settings")])?)?);
store(&v_flags_114,c.get(c.val(v_response_113),D(4.0))?);
store(&v_dpiStages_115,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_120,false,Some(this),&[v_response_113])])?);
store(&v_reportRateIndex_116,{if c.truth(B(c.cmp(c.get(c.val(v_response_113),D(5.0))?,D(1.0))>0.0)){D(c.num(c.get(c.val(v_response_113),D(5.0))?)-c.num(D(1.0)))}else{D(0.0)}});
store(&v_settings_117,c.obj(&[(S("protocol"),S("dms")),
(S("dpiStages"),v_dpiStages_115.get()),
(S("dpiColors"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_124,false,Some(this),&[])])?),
(S("enabledDpiStages"),{let left=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"countSetBits")?,U,&[c.get(c.val(v_response_113),D(6.0))?])?;if !c.truth(left){D(5.0)}else{left}}),
(S("activeDpiStage"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[c.get(c.val(v_response_113),D(7.0))?,D(0.0),D(4.0)])?),
(S("reportRateIndex"),v_reportRateIndex_116.get()),
(S("reportRateHz"),{let left=c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,v_reportRateIndex_116.get())?;if left.nil(){D(0.0)}else{left}}),
(S("sleepSeconds"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[c.val(v_response_113),D(52.0)])?),
(S("debounceMs"),c.get(c.val(v_response_113),D(54.0))?),
(S("sensor"),c.obj(&[(S("angleSnapping"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(0.0))&31))as f64)))as f64)])?),
(S("maxSpeedMode"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(1.0))&31))as f64)))as f64)])?),
(S("rippleControl"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(4.0))&31))as f64)))as f64)])?),
(S("motionSync"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(5.0))&31))as f64)))as f64)])?),
(S("fullSpeedMode"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(6.0))&31))as f64)))as f64)])?),
(S("wheelReverse"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(7.0))&31))as f64)))as f64)])?),
(S("liftDownEnable"),B(false)),
(S("glassMode"),B(false)),
(S("liftOffDistance"),c.get(c.val(v_response_113),D(43.0))?),
(S("angleTuning"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"signedByte")?,U,&[c.get(c.val(v_response_113),D(44.0))?])?)]))]));
let _={let obj=v_settings_117.get();let key=S("system");c.set(obj,key,c.obj(&[(S("sleepSeconds"),c.get(v_settings_117.get(),S("sleepSeconds"))?),
(S("bleSleepSeconds"),c.get(v_settings_117.get(),S("sleepSeconds"))?),
(S("reportRateIndex"),v_reportRateIndex_116.get()),
(S("debounceMs"),c.get(v_settings_117.get(),S("debounceMs"))?),
(S("quickResponse"),B(false)),
(S("buttonWakeupEnable"),B(false)),
(S("moveWakeupEnable"),B(false)),
(S("wheelWakeupEnable"),B(false)),
(S("wheelReverse"),c.call(c.global("Boolean"),U,&[D((c.int(v_flags_114.get())&c.int(D((c.int(D(1.0))<<(c.int(D(7.0))&31))as f64)))as f64)])?),
(S("irButtonMode"),D(0.0)),
(S("mouseLeftKeyMode"),D(0.0)),
(S("mouseRightKeyMode"),D(0.0)),
(S("rfPowerMode"),D(0.0)),
(S("bleNum"),D(0.0))]))?};
let _=c.delete(c.get(v_settings_117.get(),S("sensor"))?,S("wheelReverse"));
return Ok(v_settings_117.get());
}
Ok(U)
}
// callback @ 396
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_136=Cell::new(U);
store(&v_bytes_136,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_136.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_136.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_136.get(),D(3.0))?,D(1.0)))}else{left}})
}
// callback @ 398
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_138=Cell::new(U);
store(&v_bytes_138,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_138.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_138.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_138.get(),D(3.0))?,D(3.0)))}else{left}})
}
// callback @ 401
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensorData_130=caps[0];
let v___140=Cell::new(U);
let v_stage_141=Cell::new(U);
store(&v___140,arg(args,0));
store(&v_stage_141,arg(args,1));
{
let v_offset_142=Cell::new(U);
store(&v_offset_142,c.add(D(11.0),D(c.num(v_stage_141.get())*c.num(D(4.0)))));
return Ok(c.list(&[c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[c.val(v_sensorData_130),v_offset_142.get()])?,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[c.val(v_sensorData_130),c.add(v_offset_142.get(),D(2.0))])?]));
}
Ok(U)
}
// callback @ 405
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensorData_130=caps[0];
let v___144=Cell::new(U);
let v_stage_145=Cell::new(U);
store(&v___144,arg(args,0));
store(&v_stage_145,arg(args,1));
{
let v_offset_146=Cell::new(U);
store(&v_offset_146,c.add(D(39.0),D(c.num(v_stage_145.get())*c.num(D(3.0)))));
return Ok(c.list(&[c.get(c.val(v_sensorData_130),v_offset_146.get())?,c.get(c.val(v_sensorData_130),c.add(v_offset_146.get(),D(1.0)))?,c.get(c.val(v_sensorData_130),c.add(v_offset_146.get(),D(2.0)))?]));
}
Ok(U)
}
// OrbitalMouseClient_readDmsV2Settings @ 394
fn v_OrbitalMouseClient_readDmsV2Settings_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensorPacket_126=Cell::new(U);
let v_sensorResponse_127=Cell::new(U);
let v_systemPacket_128=Cell::new(U);
let v_systemResponse_129=Cell::new(U);
let v_sensorData_130=c.slot(U);
let v_systemData_131=Cell::new(U);
let v_dpiStages_132=Cell::new(U);
let v_dpiColors_133=Cell::new(U);
let v_system_134=Cell::new(U);
store(&v_sensorPacket_126,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(129.0)]),c.list(&[D(3.0),D(1.0)])])?);
store(&v_sensorResponse_127,c.wait(c.method(this,S("requestResponse"),&[v_sensorPacket_126.get(),c.func(v_callback_135,false,Some(this),&[]),S("read DMS v2 sensor settings")])?)?);
store(&v_systemPacket_128,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(131.0)]),c.list(&[D(3.0),D(3.0)])])?);
store(&v_systemResponse_129,c.wait(c.method(this,S("requestResponse"),&[v_systemPacket_128.get(),c.func(v_callback_137,false,Some(this),&[]),S("read DMS v2 system settings")])?)?);
c.assign(v_sensorData_130,c.method(v_sensorResponse_127.get(),S("slice"),&[D(4.0)])?);
store(&v_systemData_131,c.method(v_systemResponse_129.get(),S("slice"),&[D(4.0)])?);
store(&v_dpiStages_132,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_139,false,Some(this),&[v_sensorData_130])])?);
store(&v_dpiColors_133,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_143,false,Some(this),&[v_sensorData_130])])?);
store(&v_system_134,c.obj(&[(S("sleepSeconds"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[v_systemData_131.get(),D(0.0)])?),
(S("bleSleepSeconds"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"readU16LE")?,U,&[v_systemData_131.get(),D(2.0)])?),
(S("reportRateIndex"),{if c.truth(B(c.cmp(c.get(v_systemData_131.get(),D(4.0))?,D(1.0))>0.0)){D(c.num(c.get(v_systemData_131.get(),D(4.0))?)-c.num(D(1.0)))}else{D(0.0)}}),
(S("debounceMs"),c.get(v_systemData_131.get(),D(5.0))?),
(S("quickResponse"),c.call(c.global("Boolean"),U,&[c.get(v_systemData_131.get(),D(6.0))?])?),
(S("buttonWakeupEnable"),c.call(c.global("Boolean"),U,&[c.get(v_systemData_131.get(),D(7.0))?])?),
(S("moveWakeupEnable"),c.call(c.global("Boolean"),U,&[c.get(v_systemData_131.get(),D(8.0))?])?),
(S("wheelWakeupEnable"),c.call(c.global("Boolean"),U,&[c.get(v_systemData_131.get(),D(9.0))?])?),
(S("wheelReverse"),c.call(c.global("Boolean"),U,&[c.get(v_systemData_131.get(),D(10.0))?])?),
(S("irButtonMode"),c.get(v_systemData_131.get(),D(11.0))?),
(S("mouseLeftKeyMode"),c.get(v_systemData_131.get(),D(12.0))?),
(S("mouseRightKeyMode"),c.get(v_systemData_131.get(),D(13.0))?),
(S("rfPowerMode"),c.get(v_systemData_131.get(),D(14.0))?),
(S("bleNum"),c.get(v_systemData_131.get(),D(15.0))?)]));
return Ok(c.obj(&[(S("protocol"),S("dms_v2")),
(S("dpiStages"),v_dpiStages_132.get()),
(S("dpiColors"),v_dpiColors_133.get()),
(S("enabledDpiStages"),{let left=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"countSetBits")?,U,&[c.get(c.val(v_sensorData_130),D(10.0))?])?;if !c.truth(left){D(5.0)}else{left}}),
(S("activeDpiStage"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[c.get(c.val(v_sensorData_130),D(9.0))?,D(0.0),D(4.0)])?),
(S("reportRateIndex"),c.get(v_system_134.get(),S("reportRateIndex"))?),
(S("reportRateHz"),{let left=c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,c.get(v_system_134.get(),S("reportRateIndex"))?)?;if left.nil(){D(0.0)}else{left}}),
(S("sleepSeconds"),c.get(v_system_134.get(),S("sleepSeconds"))?),
(S("debounceMs"),c.get(v_system_134.get(),S("debounceMs"))?),
(S("sensor"),c.obj(&[(S("angleSnapping"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(0.0))?])?),
(S("rippleControl"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(1.0))?])?),
(S("motionSync"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(2.0))?])?),
(S("fullSpeedMode"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(3.0))?])?),
(S("maxSpeedMode"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(4.0))?])?),
(S("liftDownEnable"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(5.0))?])?),
(S("glassMode"),c.call(c.global("Boolean"),U,&[c.get(c.val(v_sensorData_130),D(6.0))?])?),
(S("liftOffDistance"),c.get(c.val(v_sensorData_130),D(7.0))?),
(S("angleTuning"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"signedByte")?,U,&[c.get(c.val(v_sensorData_130),D(8.0))?])?)])),
(S("system"),v_system_134.get())]));
}
Ok(U)
}
// callback @ 484
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiPacket_151=caps[0];
let v_pair_156=Cell::new(U);
let v_stage_157=Cell::new(U);
store(&v_pair_156,arg(args,0));
store(&v_stage_157,arg(args,1));
{
let v_offset_158=Cell::new(U);
store(&v_offset_158,c.add(D(8.0),D(c.num(v_stage_157.get())*c.num(D(4.0)))));
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_dpiPacket_151),v_offset_158.get(),c.get(v_pair_156.get(),D(0.0))?])?;
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_dpiPacket_151),c.add(v_offset_158.get(),D(2.0)),c.get(v_pair_156.get(),D(1.0))?])?;
}
Ok(U)
}
// callback @ 497
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_160=Cell::new(U);
store(&v_bytes_160,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_160.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_160.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_160.get(),D(3.0))?,D(2.0)))}else{left}})
}
// callback @ 500
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_162=Cell::new(U);
store(&v_bytes_162,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_162.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_162.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_162.get(),D(3.0))?,D(4.0)))}else{left}})
}
// callback @ 503
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_164=Cell::new(U);
store(&v_bytes_164,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_164.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_164.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_164.get(),D(3.0))?,D(10.0)))}else{left}})
}
// callback @ 506
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_166=Cell::new(U);
store(&v_bytes_166,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_166.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_166.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_166.get(),D(3.0))?,D(14.0)))}else{left}})
}
// OrbitalMouseClient_writeDmsSettings @ 461
fn v_OrbitalMouseClient_writeDmsSettings_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_148=Cell::new(U);
let v_previous_149=Cell::new(U);
store(&v_next_148,arg(args,0));
store(&v_previous_149,arg(args,1));
{
let v_flags_150=Cell::new(U);
let v_dpiPacket_151=c.slot(U);
let v_ratePacket_152=Cell::new(U);
let v_sensorPacket_153=Cell::new(U);
let v_systemPacket_154=Cell::new(U);
store(&v_flags_150,D(0.0));
if c.truth(c.get(v_next_148.get(),S("angleSnapping"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(0.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
if c.truth(c.get(v_next_148.get(),S("highPerformance"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(1.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
if c.truth(c.get(v_next_148.get(),S("rippleControl"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(4.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
if c.truth(c.get(v_next_148.get(),S("motionSync"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(5.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
if c.truth(c.get(v_next_148.get(),S("overclockedMode"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(6.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
if c.truth(c.get(v_next_148.get(),S("wheelReverse"))?){let _={let old=v_flags_150.get();let new=D((c.int(old)|c.int(D((c.int(D(1.0))<<(c.int(D(7.0))&31))as f64)))as f64);store(&v_flags_150,new);new};}
c.assign(v_dpiPacket_151,c.method(this,S("makePacket"),&[])?);
let _={let obj=c.val(v_dpiPacket_151);let key=D(0.0);c.set(obj,key,D(4.0))?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(2.0);c.set(obj,key,D(181.0))?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(3.0);c.set(obj,key,D(2.0))?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(4.0);c.set(obj,key,v_flags_150.get())?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(5.0);c.set(obj,key,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"encodeReportRate")?,U,&[c.get(v_next_148.get(),S("reportRateIndex"))?])?)?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(6.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_next_148.get(),S("enabledDpiStages"))?)&31))as f64))-c.num(D(1.0))))?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(7.0);c.set(obj,key,c.get(v_next_148.get(),S("activeDpiStage"))?)?};
let _=c.method(c.get(v_next_148.get(),S("dpiStages"))?,S("forEach"),&[c.func(v_callback_155,false,Some(this),&[v_dpiPacket_151])])?;
let _={let obj=c.val(v_dpiPacket_151);let key=D(43.0);c.set(obj,key,c.get(v_next_148.get(),S("liftOffDistance"))?)?};
let _={let obj=c.val(v_dpiPacket_151);let key=D(44.0);c.set(obj,key,D((c.int(c.get(v_next_148.get(),S("angleTuning"))?)&c.int(D(255.0)))as f64))?};
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_dpiPacket_151),D(50.0),c.get(v_previous_149.get(),S("sleepSeconds"))?])?;
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_dpiPacket_151),D(52.0),c.get(v_previous_149.get(),S("sleepSeconds"))?])?;
let _={let obj=c.val(v_dpiPacket_151);let key=D(54.0);c.set(obj,key,c.get(v_previous_149.get(),S("debounceMs"))?)?};
let _=c.method(this,S("finishPacket"),&[c.val(v_dpiPacket_151)])?;
let _=c.wait(c.method(this,S("requestResponse"),&[c.val(v_dpiPacket_151),c.func(v_callback_159,false,Some(this),&[]),S("write V1 DPI/sensor settings")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
store(&v_ratePacket_152,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(132.0)]),c.list(&[D(3.0),D(4.0)]),c.list(&[D(4.0),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"encodeReportRate")?,U,&[c.get(v_next_148.get(),S("reportRateIndex"))?])?])])?);
let _=c.wait(c.method(this,S("requestResponse"),&[v_ratePacket_152.get(),c.func(v_callback_161,false,Some(this),&[]),S("write V1 report rate")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
store(&v_sensorPacket_153,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(132.0)]),c.list(&[D(3.0),D(10.0)]),c.list(&[D(4.0),v_flags_150.get()]),c.list(&[D(5.0),c.get(v_next_148.get(),S("liftOffDistance"))?]),c.list(&[D(6.0),D((c.int(c.get(v_next_148.get(),S("angleTuning"))?)&c.int(D(255.0)))as f64)])])?);
let _=c.wait(c.method(this,S("requestResponse"),&[v_sensorPacket_153.get(),c.func(v_callback_163,false,Some(this),&[]),S("write V1 LOD/angle settings")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
store(&v_systemPacket_154,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(4.0)]),c.list(&[D(2.0),D(134.0)]),c.list(&[D(3.0),D(14.0)]),c.list(&[D(4.0),D((c.int(c.get(v_next_148.get(),S("sleepSeconds"))?)&c.int(D(255.0)))as f64)]),c.list(&[D(5.0),D((c.int(D(((c.int(c.get(v_next_148.get(),S("sleepSeconds"))?)as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]),c.list(&[D(6.0),D((c.int(c.get(v_next_148.get(),S("sleepSeconds"))?)&c.int(D(255.0)))as f64)]),c.list(&[D(7.0),D((c.int(D(((c.int(c.get(v_next_148.get(),S("sleepSeconds"))?)as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]),c.list(&[D(8.0),c.get(v_next_148.get(),S("debounceMs"))?])])?);
let _=c.wait(c.method(this,S("requestResponse"),&[v_systemPacket_154.get(),c.func(v_callback_165,false,Some(this),&[]),S("write V1 debounce/sleep")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
}
Ok(U)
}
// callback @ 541
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensorPacket_171=caps[0];
let v_pair_175=Cell::new(U);
let v_stage_176=Cell::new(U);
store(&v_pair_175,arg(args,0));
store(&v_stage_176,arg(args,1));
{
let v_offset_177=Cell::new(U);
store(&v_offset_177,c.add(D(15.0),D(c.num(v_stage_176.get())*c.num(D(4.0)))));
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_sensorPacket_171),v_offset_177.get(),c.get(v_pair_175.get(),D(0.0))?])?;
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[c.val(v_sensorPacket_171),c.add(v_offset_177.get(),D(2.0)),c.get(v_pair_175.get(),D(1.0))?])?;
}
Ok(U)
}
// callback @ 546
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensorPacket_171=caps[0];
let v_rgb_179=Cell::new(U);
let v_stage_180=Cell::new(U);
store(&v_rgb_179,arg(args,0));
store(&v_stage_180,arg(args,1));
{
let v_offset_181=Cell::new(U);
store(&v_offset_181,c.add(D(43.0),D(c.num(v_stage_180.get())*c.num(D(3.0)))));
let _={let obj=c.val(v_sensorPacket_171);let key=v_offset_181.get();c.set(obj,key,{let left=c.get(v_rgb_179.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})?};
let _={let obj=c.val(v_sensorPacket_171);let key=c.add(v_offset_181.get(),D(1.0));c.set(obj,key,{let left=c.get(v_rgb_179.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})?};
let _={let obj=c.val(v_sensorPacket_171);let key=c.add(v_offset_181.get(),D(2.0));c.set(obj,key,{let left=c.get(v_rgb_179.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})?};
}
Ok(U)
}
// callback @ 553
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_183=Cell::new(U);
store(&v_bytes_183,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_183.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_183.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_183.get(),D(3.0))?,D(2.0)))}else{left}})
}
// callback @ 577
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_185=Cell::new(U);
store(&v_bytes_185,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_185.get(),D(0.0))?,D(4.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_185.get(),D(0.0))?,D(68.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_185.get(),D(3.0))?,D(4.0)))}else{left}})
}
// OrbitalMouseClient_writeDmsV2Settings @ 524
fn v_OrbitalMouseClient_writeDmsV2Settings_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_168=Cell::new(U);
let v_previous_169=Cell::new(U);
store(&v_next_168,arg(args,0));
store(&v_previous_169,arg(args,1));
{
let v_oldSensor_170=Cell::new(U);
let v_sensorPacket_171=c.slot(U);
let v_oldSystem_172=Cell::new(U);
let v_systemPacket_173=Cell::new(U);
store(&v_oldSensor_170,c.get(v_previous_169.get(),S("sensor"))?);
c.assign(v_sensorPacket_171,c.method(this,S("makePacket"),&[])?);
let _={let obj=c.val(v_sensorPacket_171);let key=D(0.0);c.set(obj,key,D(4.0))?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(2.0);c.set(obj,key,D(188.0))?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(3.0);c.set(obj,key,D(2.0))?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(4.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("angleSnapping"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(5.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("rippleControl"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(6.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("motionSync"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(7.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("overclockedMode"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(8.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("highPerformance"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(9.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_oldSensor_170.get(),S("liftDownEnable"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(10.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_oldSensor_170.get(),S("glassMode"))?])?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(11.0);c.set(obj,key,c.get(v_next_168.get(),S("liftOffDistance"))?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(12.0);c.set(obj,key,D((c.int(c.get(v_next_168.get(),S("angleTuning"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(13.0);c.set(obj,key,c.get(v_next_168.get(),S("activeDpiStage"))?)?};
let _={let obj=c.val(v_sensorPacket_171);let key=D(14.0);c.set(obj,key,D(c.num(D((c.int(D(1.0))<<(c.int(c.get(v_next_168.get(),S("enabledDpiStages"))?)&31))as f64))-c.num(D(1.0))))?};
let _=c.method(c.get(v_next_168.get(),S("dpiStages"))?,S("forEach"),&[c.func(v_callback_174,false,Some(this),&[v_sensorPacket_171])])?;
let _=c.method(c.get(v_previous_169.get(),S("dpiColors"))?,S("forEach"),&[c.func(v_callback_178,false,Some(this),&[v_sensorPacket_171])])?;
let _=c.method(this,S("finishPacket"),&[c.val(v_sensorPacket_171)])?;
let _=c.wait(c.method(this,S("requestResponse"),&[c.val(v_sensorPacket_171),c.func(v_callback_182,false,Some(this),&[]),S("write V2 sensor/DPI settings")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
store(&v_oldSystem_172,c.get(v_previous_169.get(),S("system"))?);
if c.truth(B(!c.truth(v_oldSystem_172.get()))){return Err(c.new_(c.global("Error"),&[S("V2 system settings were not read before writing.")])?);}
store(&v_systemPacket_173,c.method(this,S("makePacket"),&[])?);
let _={let obj=v_systemPacket_173.get();let key=D(0.0);c.set(obj,key,D(4.0))?};
let _={let obj=v_systemPacket_173.get();let key=D(2.0);c.set(obj,key,D(144.0))?};
let _={let obj=v_systemPacket_173.get();let key=D(3.0);c.set(obj,key,D(4.0))?};
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[v_systemPacket_173.get(),D(4.0),c.get(v_next_168.get(),S("sleepSeconds"))?])?;
let _=c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"writeU16LE")?,U,&[v_systemPacket_173.get(),D(6.0),c.get(v_next_168.get(),S("sleepSeconds"))?])?;
let _={let obj=v_systemPacket_173.get();let key=D(8.0);c.set(obj,key,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"encodeReportRate")?,U,&[c.get(v_next_168.get(),S("reportRateIndex"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(9.0);c.set(obj,key,c.get(v_next_168.get(),S("debounceMs"))?)?};
let _={let obj=v_systemPacket_173.get();let key=D(10.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("quickResponse"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(11.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_oldSystem_172.get(),S("buttonWakeupEnable"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(12.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_oldSystem_172.get(),S("moveWakeupEnable"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(13.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_oldSystem_172.get(),S("wheelWakeupEnable"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(14.0);c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_next_168.get(),S("wheelReverse"))?])?)?};
let _={let obj=v_systemPacket_173.get();let key=D(15.0);c.set(obj,key,c.get(v_oldSystem_172.get(),S("irButtonMode"))?)?};
let _={let obj=v_systemPacket_173.get();let key=D(16.0);c.set(obj,key,c.get(v_oldSystem_172.get(),S("mouseLeftKeyMode"))?)?};
let _={let obj=v_systemPacket_173.get();let key=D(17.0);c.set(obj,key,c.get(v_oldSystem_172.get(),S("mouseRightKeyMode"))?)?};
let _={let obj=v_systemPacket_173.get();let key=D(18.0);c.set(obj,key,c.get(v_oldSystem_172.get(),S("rfPowerMode"))?)?};
let _={let obj=v_systemPacket_173.get();let key=D(19.0);c.set(obj,key,c.get(v_oldSystem_172.get(),S("bleNum"))?)?};
let _=c.method(this,S("finishPacket"),&[v_systemPacket_173.get()])?;
let _=c.wait(c.method(this,S("requestResponse"),&[v_systemPacket_173.get(),c.func(v_callback_184,false,Some(this),&[]),S("write V2 system settings")])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
}
Ok(U)
}
// OrbitalMouseClient_mergeEditableSettings @ 580
fn v_OrbitalMouseClient_mergeEditableSettings_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_187=Cell::new(U);
let v_changes_188=Cell::new(U);
store(&v_current_187,arg(args,0));
store(&v_changes_188,arg(args,1));
{
let v_reportRateIndex_189=Cell::new(U);
let v_dpiStages_190=Cell::new(U);
let v_enabledDpiStages_191=Cell::new(U);
store(&v_reportRateIndex_189,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("reportRateIndex"))?;if left.nil(){c.get(v_current_187.get(),S("reportRateIndex"))?}else{left}},D(0.0),c.get(c.get(this,S("definition"))?,S("maxReportRateIndex"))?])?);
store(&v_dpiStages_190,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"normalizeDpiStages")?,U,&[{let left=c.get(v_changes_188.get(),S("dpiStages"))?;if left.nil(){c.get(v_current_187.get(),S("dpiStages"))?}else{left}}])?);
store(&v_enabledDpiStages_191,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("enabledDpiStages"))?;if left.nil(){c.get(v_current_187.get(),S("enabledDpiStages"))?}else{left}},D(1.0),D(5.0)])?);
return Ok(c.obj(&[(S("dpiStages"),v_dpiStages_190.get()),
(S("enabledDpiStages"),v_enabledDpiStages_191.get()),
(S("activeDpiStage"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("activeDpiStage"))?;if left.nil(){c.get(v_current_187.get(),S("activeDpiStage"))?}else{left}},D(0.0),D(c.num(v_enabledDpiStages_191.get())-c.num(D(1.0)))])?),
(S("reportRateIndex"),v_reportRateIndex_189.get()),
(S("sleepSeconds"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("sleepSeconds"))?;if left.nil(){c.get(v_current_187.get(),S("sleepSeconds"))?}else{left}},D(1.0),D(65535.0)])?),
(S("debounceMs"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("debounceMs"))?;if left.nil(){c.get(v_current_187.get(),S("debounceMs"))?}else{left}},D(0.0),D(30.0)])?),
(S("liftOffDistance"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("liftOffDistance"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("liftOffDistance"))?}else{left}},D(0.0),D(2.0)])?),
(S("angleTuning"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[{let left=c.get(v_changes_188.get(),S("angleTuning"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("angleTuning"))?}else{left}},D(-c.num(D(30.0))),D(30.0)])?),
(S("angleSnapping"),{let left=c.get(v_changes_188.get(),S("angleSnapping"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("angleSnapping"))?}else{left}}),
(S("rippleControl"),{let left=c.get(v_changes_188.get(),S("rippleControl"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("rippleControl"))?}else{left}}),
(S("motionSync"),{let left=c.get(v_changes_188.get(),S("motionSync"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("motionSync"))?}else{left}}),
(S("highPerformance"),{let left=c.get(v_changes_188.get(),S("highPerformance"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("maxSpeedMode"))?}else{left}}),
(S("overclockedMode"),{let left=c.get(v_changes_188.get(),S("overclockedMode"))?;if left.nil(){c.get(c.get(v_current_187.get(),S("sensor"))?,S("fullSpeedMode"))?}else{left}}),
(S("quickResponse"),{let left={let left=c.get(v_changes_188.get(),S("quickResponse"))?;if left.nil(){'v_opt_192: {c.get({let optional=c.get(v_current_187.get(),S("system"))?;if optional.nil(){break 'v_opt_192 U;}optional},S("quickResponse"))?}}else{left}};if left.nil(){B(false)}else{left}}),
(S("wheelReverse"),{let left={let left=c.get(v_changes_188.get(),S("wheelReverse"))?;if left.nil(){'v_opt_193: {c.get({let optional=c.get(v_current_187.get(),S("system"))?;if optional.nil(){break 'v_opt_193 U;}optional},S("wheelReverse"))?}}else{left}};if left.nil(){B(false)}else{left}})]));
}
Ok(U)
}
// callback @ 619
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_197=caps[0];
let v_bytes_203=Cell::new(U);
store(&v_bytes_203,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_bytes_203.get(),D(0.0))?,D(2.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_203.get(),D(0.0))?,D(66.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_203.get(),D(3.0))?,c.val(v_command_197)))}else{left}})
}
// OrbitalMouseClient_switchProfile @ 610
fn v_OrbitalMouseClient_switchProfile_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_195=Cell::new(U);
store(&v_profile_195,arg(args,0));
{
let v_target_196=Cell::new(U);
let v_command_197=c.slot(U);
let v_lastError_198=Cell::new(U);
store(&v_target_196,c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[v_profile_195.get(),D(0.0),D(c.num(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_PROFILE_COUNT")?)-c.num(D(1.0)))])?);
c.assign(v_command_197,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){D(2.0)}else{D(1.0)}});
store(&v_lastError_198,U);
{let v_attempt_200=Cell::new(U);store(&v_attempt_200,D(1.0));'v_loop_199: while c.truth(B(c.cmp(v_attempt_200.get(),D(3.0))<=0.0)){c.step()?;'v_loop_199_next: {{

{let result=match (||->Result<Flow,V>{{
let v_packet_201=Cell::new(U);
store(&v_packet_201,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(2.0)]),c.list(&[D(2.0),D(130.0)]),c.list(&[D(3.0),c.val(v_command_197)]),c.list(&[D(4.0),v_target_196.get()])])?);
let _=c.wait(c.method(this,S("requestResponse"),&[v_packet_201.get(),c.func(v_callback_202,false,Some(this),&[v_command_197]),c.concat(&[S("switch profile to "),c.add(v_target_196.get(),D(1.0)),S("")]),D(2800.0)])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[D(2800.0)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_204=Cell::new(U);store(&v_error_204,caught);{

let _={store(&v_lastError_198,v_error_204.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_199;},Flow::Continue=>{break 'v_loop_199_next;}}}
let _=c.wait(c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"delay")?,U,&[c.add(D(140.0),D(c.num(v_attempt_200.get())*c.num(D(80.0))))])?)?;
{let result=match (||->Result<Flow,V>{{
let v_power_205=Cell::new(U);
store(&v_power_205,c.wait(c.method(this,S("readPower"),&[])?)?);
if c.truth(B(c.eq(c.get(v_power_205.get(),S("profile"))?,v_target_196.get()))){return Ok(Flow::Return(v_power_205.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_206=Cell::new(U);store(&v_error_206,caught);{

let _={store(&v_lastError_198,v_error_206.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_199;},Flow::Continue=>{break 'v_loop_199_next;}}}
}}let _={let old=v_attempt_200.get();let new=c.add(old,D(1.0));store(&v_attempt_200,new);new};}}
return Err(c.new_(c.global("Error"),&[c.method(c.concat(&[S("Profile "),c.add(v_target_196.get(),D(1.0)),S(" did not activate. "),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"errorMessage")?,U,&[v_lastError_198.get()])?,S("")]),S("trim"),&[])?])?);
}
Ok(U)
}
// OrbitalMouseClient_factoryReset @ 640
fn v_OrbitalMouseClient_factoryReset_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_208=Cell::new(U);
store(&v_packet_208,{if c.truth(B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")))){c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(9.0)]),c.list(&[D(2.0),D(129.0)]),c.list(&[D(3.0),D(255.0)]),c.list(&[D(4.0),D(0.0)])])?}else{c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(9.0)]),c.list(&[D(2.0),D(130.0)]),c.list(&[D(3.0),D(0.0)]),c.list(&[D(4.0),D(255.0)])])?}});
let _=c.wait(c.method(this,S("sendPacket"),&[v_packet_208.get(),S("factory reset")])?)?;
let _=c.wait(c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"delay")?,U,&[D(250.0)])?)?;
let _=c.wait(c.method(this,S("saveSettings"),&[])?)?;
let _=c.wait(c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"delay")?,U,&[D(250.0)])?)?;
return Ok(c.method(this,S("readSettings"),&[])?);
}
Ok(U)
}
// OrbitalMouseClient_rawCommand @ 656
fn v_OrbitalMouseClient_rawCommand_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_210=Cell::new(U);
let v_predicate_211=Cell::new(U);
let v_label_212=Cell::new(U);
let v_timeoutMs_213=Cell::new(U);
let v_routeToMouse_214=Cell::new(U);
store(&v_packet_210,arg(args,0));
store(&v_predicate_211,arg(args,1));
let v_v_215=arg(args,2);store(&v_label_212,if v_v_215.undef(){S("raw Orbital command")}else{v_v_215});
let v_v_216=arg(args,3);store(&v_timeoutMs_213,if v_v_216.undef(){c.get(this,S("timeoutMs"))?}else{v_v_216});
let v_v_217=arg(args,4);store(&v_routeToMouse_214,if v_v_217.undef(){B(true)}else{v_v_217});
{
let v_copy_218=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_packet_210.get(),S("length"))?,c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Orbital packets must be "),c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?,S(" bytes.")])])?);
}}
store(&v_copy_218,c.method(v_packet_210.get(),S("slice"),&[])?);
let _=c.method(this,S("finishPacket"),&[v_copy_218.get(),v_routeToMouse_214.get()])?;
return Ok(c.method(this,S("requestResponse"),&[v_copy_218.get(),v_predicate_211.get(),v_label_212.get(),v_timeoutMs_213.get()])?);
}
Ok(U)
}
// OrbitalMouseClient_handleInputReport @ 667
fn v_OrbitalMouseClient_handleInputReport_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_220=Cell::new(U);
store(&v_event_220,arg(args,0));
{
let v_view_221=Cell::new(U);
let v_bytes_222=Cell::new(U);
let v_reportId_223=Cell::new(U);
store(&v_view_221,c.get(v_event_220.get(),S("data"))?);
store(&v_bytes_222,c.method(c.new_(c.global("Uint8Array"),&[c.get(v_view_221.get(),S("buffer"))?,c.get(v_view_221.get(),S("byteOffset"))?,c.get(v_view_221.get(),S("byteLength"))?])?,S("slice"),&[])?);
store(&v_reportId_223,c.call(c.global("Number"),U,&[{let left=c.get(v_event_220.get(),S("reportId"))?;if left.nil(){D(0.0)}else{left}}])?);
let _=c.method(this,S("logger"),&[c.concat(&[S("IN report 0x"),c.method(c.method(v_reportId_223.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]),v_bytes_222.get()])?;
let _=c.method(this,S("handleLiveStatus"),&[v_bytes_222.get()])?;
{'v_loop_224: for elem in c.items(c.method(c.global("Array"),S("from"),&[c.get(this,S("waiters"))?])?)?{c.step()?;let v_waiter_225=Cell::new(U);store(&v_waiter_225,elem);'v_loop_224_next: {{

if c.truth(B(!c.truth(c.method(v_waiter_225.get(),S("predicate"),&[v_bytes_222.get(),v_reportId_223.get()])?))){break 'v_loop_224_next;}
let _=c.method(c.get(this,S("waiters"))?,S("delete"),&[v_waiter_225.get()])?;
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_225.get(),S("timer"))?])?;
let _=c.method(v_waiter_225.get(),S("resolve"),&[v_bytes_222.get()])?;
}}}}
}
Ok(U)
}
// OrbitalMouseClient_handleDisconnect @ 681
fn v_OrbitalMouseClient_handleDisconnect_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("rejectAllWaiters"),&[c.new_(c.global("Error"),&[S("Orbital device disconnected.")])?])?;
}
Ok(U)
}
// OrbitalMouseClient_handleLiveStatus @ 684
fn v_OrbitalMouseClient_handleLiveStatus_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_228=Cell::new(U);
store(&v_bytes_228,arg(args,0));
{
let v_rawState_229=Cell::new(U);
let v_percent_230=Cell::new(U);
let v_profile_231=Cell::new(U);
let v_activeDpiStage_232=Cell::new(U);
let v_reportRateIndex_233=Cell::new(U);
let v_power_234=Cell::new(U);
let v_update_235=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_bytes_228.get(),D(3.0))?,D(1.0)))){return Ok(U);}
store(&v_rawState_229,U);
store(&v_percent_230,U);
store(&v_profile_231,U);
store(&v_activeDpiStage_232,U);
store(&v_reportRateIndex_233,U);
if c.truth({let left={let left=B(c.eq(c.get(this,S("protocol"))?,S("dms")));if c.truth(left){{let left=B(c.eq(c.get(v_bytes_228.get(),D(0.0))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_228.get(),D(0.0))?,D(65.0)))}else{left}}}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_228.get(),D(2.0))?,D(142.0)))}else{left}}){{

let _={store(&v_rawState_229,c.get(v_bytes_228.get(),D(5.0))?)};
let _={store(&v_percent_230,c.get(v_bytes_228.get(),D(6.0))?)};
let _={store(&v_profile_231,c.get(v_bytes_228.get(),D(7.0))?)};
let _={store(&v_activeDpiStage_232,c.get(v_bytes_228.get(),D(8.0))?)};
let _={store(&v_reportRateIndex_233,{if c.truth(B(c.cmp(c.get(v_bytes_228.get(),D(9.0))?,D(0.0))>0.0)){D(c.num(c.get(v_bytes_228.get(),D(9.0))?)-c.num(D(1.0)))}else{c.get(v_bytes_228.get(),D(9.0))?}})};
}}else{if c.truth({let left={let left=B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")));if c.truth(left){{let left=B(c.eq(c.get(v_bytes_228.get(),D(0.0))?,D(1.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_228.get(),D(0.0))?,D(65.0)))}else{left}}}else{left}};if c.truth(left){{let left=B(c.eq(c.get(v_bytes_228.get(),D(2.0))?,D(152.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_228.get(),D(2.0))?,D(153.0)))}else{left}}}else{left}}){{

let _={store(&v_rawState_229,c.get(v_bytes_228.get(),D(10.0))?)};
let _={store(&v_percent_230,c.get(v_bytes_228.get(),D(11.0))?)};
let _={store(&v_profile_231,c.get(v_bytes_228.get(),D(12.0))?)};
let _={store(&v_activeDpiStage_232,c.get(v_bytes_228.get(),D(13.0))?)};
let _={store(&v_reportRateIndex_233,{if c.truth(B(c.cmp(c.get(v_bytes_228.get(),D(20.0))?,D(0.0))>0.0)){D(c.num(c.get(v_bytes_228.get(),D(20.0))?)-c.num(D(1.0)))}else{c.get(v_bytes_228.get(),D(20.0))?}})};
}}}
if c.truth({let left={let left=B(c.eq(v_rawState_229.get(),U));if !c.truth(left){B(c.eq(v_percent_230.get(),U))}else{left}};if !c.truth(left){B(c.eq(v_profile_231.get(),U))}else{left}}){return Ok(U);}
store(&v_power_234,c.obj(&[(S("state"),{if c.truth({let left=B(c.eq(c.get(this,S("protocol"))?,S("dms_v2")));if c.truth(left){B(c.eq(v_rawState_229.get(),D(3.0)))}else{left}}){D(0.0)}else{v_rawState_229.get()}}),
(S("percent"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[v_percent_230.get(),D(0.0),D(100.0)])?),
(S("profile"),c.call(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"clamp")?,U,&[v_profile_231.get(),D(0.0),D(c.num(c.load("m_drivers_orbital_host_protocol",super::m_drivers_orbital_host_protocol::init,"ORBITAL_PROFILE_COUNT")?)-c.num(D(1.0)))])?)]));
if c.truth(c.get(this,S("settings"))?){{

let _={let obj=c.get(this,S("settings"))?;let key=S("power");c.set(obj,key,v_power_234.get())?};
if c.truth({let left={let left=B(!c.eq(v_activeDpiStage_232.get(),U));if c.truth(left){B(c.cmp(v_activeDpiStage_232.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_activeDpiStage_232.get(),D(5.0))<0.0)}else{left}}){{

let _={let obj=c.get(this,S("settings"))?;let key=S("activeDpiStage");c.set(obj,key,v_activeDpiStage_232.get())?};
}}
if c.truth({let left={let left=B(!c.eq(v_reportRateIndex_233.get(),U));if c.truth(left){B(c.cmp(v_reportRateIndex_233.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_reportRateIndex_233.get(),c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,S("length"))?)<0.0)}else{left}}){{

let _={let obj=c.get(this,S("settings"))?;let key=S("reportRateIndex");c.set(obj,key,v_reportRateIndex_233.get())?};
let _={let obj=c.get(this,S("settings"))?;let key=S("reportRateHz");c.set(obj,key,c.get(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_RATES_HZ")?,v_reportRateIndex_233.get())?)?};
}}
}}
store(&v_update_235,c.obj(&[(S("power"),v_power_234.get()),
(S("activeDpiStage"),v_activeDpiStage_232.get()),
(S("reportRateIndex"),v_reportRateIndex_233.get())]));
{'v_loop_236: for elem in c.items(c.get(this,S("updateListeners"))?)?{c.step()?;let v_listener_237=Cell::new(U);store(&v_listener_237,elem);'v_loop_236_next: {let _=c.call(v_listener_237.get(),U,&[v_update_235.get()])?;}}}
}
Ok(U)
}
// OrbitalMouseClient_makePacket @ 733
fn v_OrbitalMouseClient_makePacket_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?])?);
}
Ok(U)
}
// OrbitalMouseClient_packetWith @ 736
fn v_OrbitalMouseClient_packetWith_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pairs_240=Cell::new(U);
store(&v_pairs_240,c.list(args.get(0..).unwrap_or_default()));
{
let v_packet_241=Cell::new(U);
store(&v_packet_241,c.method(this,S("makePacket"),&[])?);
{'v_loop_242: for elem in c.items(v_pairs_240.get())?{c.step()?;let v_offset_243=Cell::new(U);
let v_value_244=Cell::new(U);let v_v_245=elem;store(&v_offset_243,c.get(v_v_245,D(0.0))?);store(&v_value_244,c.get(v_v_245,D(1.0))?);'v_loop_242_next: {let _={let obj=v_packet_241.get();let key=v_offset_243.get();c.set(obj,key,v_value_244.get())?};}}}
return Ok(c.method(this,S("finishPacket"),&[v_packet_241.get()])?);
}
Ok(U)
}
// OrbitalMouseClient_finishPacket @ 747
fn v_OrbitalMouseClient_finishPacket_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_247=Cell::new(U);
let v_routeToMouse_248=Cell::new(U);
store(&v_packet_247,arg(args,0));
let v_v_249=arg(args,1);store(&v_routeToMouse_248,if v_v_249.undef(){B(true)}else{v_v_249});
{

let _=c.method(v_packet_247.get(),S("set"),&[c.call(c.load("m_orbital_index",super::m_orbital_index::init,"orbitalFinishPacket")?,U,&[v_packet_247.get(),{let left=c.get(this,S("isReceiver"))?;if c.truth(left){v_routeToMouse_248.get()}else{left}}])?])?;
return Ok(v_packet_247.get());
}
Ok(U)
}
// OrbitalMouseClient_sendPacket @ 751
fn v_OrbitalMouseClient_sendPacket_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_251=Cell::new(U);
let v_label_252=Cell::new(U);
store(&v_packet_251,arg(args,0));
store(&v_label_252,arg(args,1));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){return Err(c.new_(c.global("Error"),&[S("Orbital device is not open.")])?);}
let _=c.method(this,S("logger"),&[c.concat(&[S("OUT report 0x"),c.method(c.method(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_ID")?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(" - "),v_label_252.get(),S("")]),v_packet_251.get()])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_REPORT_ID")?,v_packet_251.get()])?)?;
}
Ok(U)
}
// OrbitalMouseClient_requestResponse @ 757
fn v_OrbitalMouseClient_requestResponse_253(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_254=Cell::new(U);
let v_predicate_255=Cell::new(U);
let v_label_256=Cell::new(U);
let v_timeoutMs_257=Cell::new(U);
store(&v_packet_254,arg(args,0));
store(&v_predicate_255,arg(args,1));
store(&v_label_256,arg(args,2));
let v_v_258=arg(args,3);store(&v_timeoutMs_257,if v_v_258.undef(){c.get(this,S("timeoutMs"))?}else{v_v_258});
{
let v_response_259=Cell::new(U);
store(&v_response_259,c.method(this,S("waitForReport"),&[v_predicate_255.get(),v_timeoutMs_257.get()])?);
let _=c.wait(c.method(this,S("sendPacket"),&[v_packet_254.get(),v_label_256.get()])?)?;
return Ok(v_response_259.get());
}
Ok(U)
}
// callback @ 770
fn v_callback_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_waiter_266=caps[0];
let v_reject_265=caps[1];


{

let _=c.method(c.get(this,S("waiters"))?,S("delete"),&[c.val(v_waiter_266)])?;
let _=c.call(c.val(v_reject_265),U,&[c.new_(c.global("Error"),&[S("Timed out waiting for the Orbital response.")])?])?;
}
Ok(U)
}
// callback @ 765
fn v_callback_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_predicate_261=caps[0];
let v_timeoutMs_262=caps[1];
let v_resolve_264=Cell::new(U);
let v_reject_265=c.slot(U);
store(&v_resolve_264,arg(args,0));
c.assign(v_reject_265,arg(args,1));
{
let v_waiter_266=c.slot(U);
c.assign(v_waiter_266,c.obj(&[(S("predicate"),c.val(v_predicate_261)),
(S("resolve"),v_resolve_264.get()),
(S("reject"),c.val(v_reject_265)),
(S("timer"),c.call(c.global("setTimeout"),U,&[c.func(v_callback_267,false,Some(this),&[v_waiter_266,v_reject_265]),c.val(v_timeoutMs_262)])?)]));
let _=c.method(c.get(this,S("waiters"))?,S("add"),&[c.val(v_waiter_266)])?;
}
Ok(U)
}
// OrbitalMouseClient_waitForReport @ 764
fn v_OrbitalMouseClient_waitForReport_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_predicate_261=c.slot(U);
let v_timeoutMs_262=c.slot(U);
c.assign(v_predicate_261,arg(args,0));
c.assign(v_timeoutMs_262,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_263,false,Some(this),&[v_predicate_261,v_timeoutMs_262])])?);
}
Ok(U)
}
// callback @ 780
fn v_callback_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_273=Cell::new(U);
store(&v_bytes_273,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_273.get(),D(0.0))?,D(10.0)));if !c.truth(left){B(c.eq(c.get(v_bytes_273.get(),D(0.0))?,D(74.0)))}else{left}})
}
// OrbitalMouseClient_saveSettings @ 778
fn v_OrbitalMouseClient_saveSettings_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timeoutMs_269=Cell::new(U);
let v_v_270=arg(args,0);store(&v_timeoutMs_269,if v_v_270.undef(){c.get(this,S("timeoutMs"))?}else{v_v_270});
{
let v_packet_271=Cell::new(U);
store(&v_packet_271,c.method(this,S("packetWith"),&[c.list(&[D(0.0),D(10.0)]),c.list(&[D(2.0),D(129.0)]),c.list(&[D(3.0),D(1.0)])])?);
let _=c.wait(c.method(this,S("requestResponse"),&[v_packet_271.get(),c.func(v_callback_272,false,Some(this),&[]),S("save settings"),v_timeoutMs_269.get()])?)?;
}
Ok(U)
}
// OrbitalMouseClient_rejectAllWaiters @ 782
fn v_OrbitalMouseClient_rejectAllWaiters_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_275=Cell::new(U);
store(&v_error_275,arg(args,0));
{

{'v_loop_276: for elem in c.items(c.get(this,S("waiters"))?)?{c.step()?;let v_waiter_277=Cell::new(U);store(&v_waiter_277,elem);'v_loop_276_next: {{

let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_277.get(),S("timer"))?])?;
let _=c.method(v_waiter_277.get(),S("reject"),&[v_error_275.get()])?;
}}}}
let _=c.method(c.get(this,S("waiters"))?,S("clear"),&[])?;
}
Ok(U)
}
