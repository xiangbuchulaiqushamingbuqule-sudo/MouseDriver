// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/xiaomi/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_xiaomi_hid","copyDataView",c.func(v_copyDataView_1,false,None,&[]));
c.define("m_drivers_xiaomi_hid","hasControlCollection",c.func(v_hasControlCollection_3,false,None,&[]));
c.define("m_drivers_xiaomi_hid","sanitizeDpiLevel",c.func(v_sanitizeDpiLevel_7,false,None,&[]));
c.define("m_drivers_xiaomi_hid","RESPONSE_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_xiaomi_hid","EFFECT_MODES",c.obj(&[(S("0"),S("Off")),
(S("1"),S("Static")),
(S("2"),S("Breathing single")),
(S("3"),S("Single Flash")),
(S("5"),S("Cycling")),
(S("6"),S("Spectrum"))]));
c.define("m_drivers_xiaomi_hid","MODE_EFFECTS",c.method(c.global("Object"),S("fromEntries"),&[c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"EFFECT_MODES")?])?,S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?])?);
c.define("m_drivers_xiaomi_hid","DEFAULT_DPI_LEVELS",c.list(&[D(100.0),D(800.0),D(1600.0),D(2400.0),D(4800.0)]));
c.define("m_drivers_xiaomi_hid","CONTROL_CHANNEL",c.obj(&[(S("reportId"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_REPORT_ID")?),
(S("packetSize"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_PACKET_SIZE")?),
(S("dataSize"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_REPORT_DATA_SIZE")?)]));
c.define("m_drivers_xiaomi_hid","MACRO_CHANNEL",c.obj(&[(S("reportId"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_REPORT_ID")?),
(S("packetSize"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_PACKET_SIZE")?),
(S("dataSize"),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_REPORT_DATA_SIZE")?)]));
c.define("m_drivers_xiaomi_hid","XiaomiHidClient",{let class=c.class("XiaomiHidClient",U,c.func(v_XiaomiHidClient_fields_157,false,None,&[]),c.func(v_XiaomiHidClient_constructor_14,false,None,&[]),&[(true,false,"isSupported",c.func(v_XiaomiHidClient_isSupported_16,false,None,&[])),
(false,true,"definition",c.func(v_XiaomiHidClient_definition_18,false,None,&[])),
(false,true,"label",c.func(v_XiaomiHidClient_label_19,false,None,&[])),
(false,false,"open",c.func(v_XiaomiHidClient_open_20,true,None,&[])),
(false,false,"close",c.func(v_XiaomiHidClient_close_21,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_XiaomiHidClient_getDpiOptions_22,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_XiaomiHidClient_getSupportedPollingRates_26,false,None,&[])),
(false,false,"run",c.func(v_XiaomiHidClient_run_31,true,None,&[])),
(false,false,"payload",c.func(v_XiaomiHidClient_payload_35,false,None,&[])),
(false,false,"write",c.func(v_XiaomiHidClient_write_39,true,None,&[])),
(false,false,"exchange",c.func(v_XiaomiHidClient_exchange_43,true,None,&[])),
(false,false,"readLightingZones",c.func(v_XiaomiHidClient_readLightingZones_62,true,None,&[])),
(false,false,"lightingStatus",c.func(v_XiaomiHidClient_lightingStatus_69,false,None,&[])),
(false,false,"readLighting",c.func(v_XiaomiHidClient_readLighting_78,true,None,&[])),
(false,false,"setLighting",c.func(v_XiaomiHidClient_setLighting_79,true,None,&[])),
(false,false,"readStatus",c.func(v_XiaomiHidClient_readStatus_92,true,None,&[])),
(false,false,"setDpi",c.func(v_XiaomiHidClient_setDpi_107,true,None,&[])),
(false,false,"setPollingRate",c.func(v_XiaomiHidClient_setPollingRate_115,true,None,&[])),
(false,false,"readBinding",c.func(v_XiaomiHidClient_readBinding_118,true,None,&[])),
(false,false,"setBinding",c.func(v_XiaomiHidClient_setBinding_121,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_XiaomiHidClient_setButtonMapping_128,true,None,&[])),
(false,false,"readMacro",c.func(v_XiaomiHidClient_readMacro_135,true,None,&[])),
(false,false,"setMacro",c.func(v_XiaomiHidClient_setMacro_146,true,None,&[]))]);class});
Ok(U)
}
// copyDataView @ 28
fn v_copyDataView_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_2=Cell::new(U);
store(&v_view_2,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_2.get(),S("buffer"))?,S("slice"),&[c.get(v_view_2.get(),S("byteOffset"))?,c.add(c.get(v_view_2.get(),S("byteOffset"))?,c.get(v_view_2.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 36
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left={let left=B(c.cmp(c.get(c.get(v_collection_6.get(),S("inputReports"))?,S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(c.get(v_collection_6.get(),S("outputReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.call(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_6.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 35
fn v_hasControlCollection_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_4=Cell::new(U);
store(&v_collections_4,arg(args,0));
{

return Ok(c.method(v_collections_4.get(),S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// sanitizeDpiLevel @ 39
fn v_sanitizeDpiLevel_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_8=Cell::new(U);
let v_index_9=Cell::new(U);
store(&v_level_8,arg(args,0));
store(&v_index_9,arg(args,1));
{

if c.truth({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_level_8.get()])?;if c.truth(left){B(c.cmp(v_level_8.get(),D(50.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_level_8.get(),D(7200.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_level_8.get())%c.num(D(50.0))),D(0.0)))}else{left}}){return Ok(v_level_8.get());}
return Ok(c.get(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"DEFAULT_DPI_LEVELS")?,v_index_9.get())?);
}
Ok(U)
}
// callback @ 13
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_11=Cell::new(U);
let v_mode_12=Cell::new(U);
let v_v_13=arg(args,0);store(&v_effect_11,c.get(v_v_13,D(0.0))?);store(&v_mode_12,c.get(v_v_13,D(1.0))?);
Ok(c.list(&[v_mode_12.get(),c.call(c.global("Number"),U,&[v_effect_11.get()])?]))
}
// XiaomiHidClient_constructor @ 47
fn v_XiaomiHidClient_constructor_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_15.get())?};
}
Ok(U)
}
// XiaomiHidClient_isSupported @ 50
fn v_XiaomiHidClient_isSupported_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_device_17.get(),S("vendorId"))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_PRODUCT_IDS")?,S("has"),&[c.get(v_device_17.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"hasControlCollection")?,U,&[c.get(v_device_17.get(),S("collections"))?])?);
}
Ok(U)
}
// XiaomiHidClient_definition @ 55
fn v_XiaomiHidClient_definition_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_DEVICES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// XiaomiHidClient_label @ 58
fn v_XiaomiHidClient_label_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("definition"))?,S("name"))?);
}
Ok(U)
}
// XiaomiHidClient_open @ 61
fn v_XiaomiHidClient_open_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// XiaomiHidClient_close @ 65
fn v_XiaomiHidClient_close_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// XiaomiHidClient_getDpiOptions @ 69
fn v_XiaomiHidClient_getDpiOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_23=Cell::new(U);
store(&v_values_23,c.list(&[]));
{let v_dpi_25=Cell::new(U);store(&v_dpi_25,D(50.0));'v_loop_24: while c.truth(B(c.cmp(v_dpi_25.get(),D(7200.0))<=0.0)){c.step()?;'v_loop_24_next: {let _=c.method(v_values_23.get(),S("push"),&[v_dpi_25.get()])?;}let _={let old=v_dpi_25.get();let new=c.add(old,D(50.0));store(&v_dpi_25,new);new};}}
return Ok(v_values_23.get());
}
Ok(U)
}
// callback @ 76
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_28=Cell::new(U);
let v_b_29=Cell::new(U);
store(&v_a_28,arg(args,0));
store(&v_b_29,arg(args,1));
Ok(D(c.num(v_a_28.get())-c.num(v_b_29.get())))
}
// XiaomiHidClient_getSupportedPollingRates @ 75
fn v_XiaomiHidClient_getSupportedPollingRates_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_30=Vec::new();v_v_30.extend(c.items(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_POLLING_RATES")?)?);v_v_30}),S("sort"),&[c.func(v_callback_27,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 80
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// XiaomiHidClient_run @ 78
fn v_XiaomiHidClient_run_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_32=Cell::new(U);
store(&v_task_32,arg(args,0));
{
let v_started_33=Cell::new(U);
store(&v_started_33,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_32.get(),v_task_32.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_33.get(),S("catch"),&[c.func(v_callback_34,false,Some(this),&[])])?)?};
return Ok(v_started_33.get());
}
Ok(U)
}
// XiaomiHidClient_payload @ 87
fn v_XiaomiHidClient_payload_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_36=Cell::new(U);
let v_request_37=Cell::new(U);
store(&v_channel_36,arg(args,0));
store(&v_request_37,arg(args,1));
{
let v_buffer_38=Cell::new(U);
store(&v_buffer_38,c.new_(c.global("ArrayBuffer"),&[c.get(v_channel_36.get(),S("dataSize"))?])?);
let _=c.method(c.new_(c.global("Uint8Array"),&[v_buffer_38.get()])?,S("set"),&[c.method(v_request_37.get(),S("subarray"),&[D(1.0),c.get(v_channel_36.get(),S("packetSize"))?])?])?;
return Ok(v_buffer_38.get());
}
Ok(U)
}
// callback @ 97
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_channel_40=caps[0];
let v_request_41=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(c.val(v_channel_40),S("reportId"))?,c.method(this,S("payload"),&[c.val(v_channel_40),c.val(v_request_41)])?])?)?;
}
Ok(U)
}
// XiaomiHidClient_write @ 96
fn v_XiaomiHidClient_write_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_40=c.slot(U);
let v_request_41=c.slot(U);
c.assign(v_channel_40,arg(args,0));
c.assign(v_request_41,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_42,true,Some(this),&[v_channel_40,v_request_41])])?);
}
Ok(U)
}
// callback @ 108
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_53=caps[0];
let v_listener_52=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_53)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_52)])?;
}
Ok(U)
}
// callback @ 112
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_channel_44=caps[0];
let v_request_45=caps[1];
let v_cleanup_51=caps[2];
let v_resolve_49=caps[3];
let v_event_56=Cell::new(U);
store(&v_event_56,arg(args,0));
{
let v_data_57=Cell::new(U);
let v_report_58=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_56.get(),S("reportId"))?,c.get(c.val(v_channel_44),S("reportId"))?))){return Ok(U);}
store(&v_data_57,c.call(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"copyDataView")?,U,&[c.get(v_event_56.get(),S("data"))?])?);
if c.truth(B(c.cmp(c.get(v_data_57.get(),S("length"))?,D(2.0))<0.0)){return Ok(U);}
store(&v_report_58,c.new_(c.global("Uint8Array"),&[c.get(c.val(v_channel_44),S("packetSize"))?])?);
let _={let obj=v_report_58.get();let key=D(0.0);c.set(obj,key,c.get(c.val(v_channel_44),S("reportId"))?)?};
let _=c.method(v_report_58.get(),S("set"),&[c.method(v_data_57.get(),S("subarray"),&[D(0.0),c.get(c.val(v_channel_44),S("dataSize"))?])?,D(1.0)])?;
if c.truth({let left=B(!c.eq(c.get(v_report_58.get(),D(0.0))?,c.get(c.val(v_request_45),D(0.0))?));if !c.truth(left){B(!c.eq(c.get(v_report_58.get(),D(1.0))?,c.get(c.val(v_request_45),D(1.0))?))}else{left}}){return Ok(U);}
let _=c.call(c.val(v_cleanup_51),U,&[])?;
let _=c.call(c.val(v_resolve_49),U,&[v_report_58.get()])?;
}
Ok(U)
}
// callback @ 128
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_52=caps[0];
let v_reject_50=caps[1];


{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_52)])?;
let _=c.call(c.val(v_reject_50),U,&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" did not answer the HID request.")])])?])?;
}
Ok(U)
}
// callback @ 133
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_51=caps[0];
let v_reject_50=caps[1];
let v_error_61=Cell::new(U);
store(&v_error_61,arg(args,0));
{

let _=c.call(c.val(v_cleanup_51),U,&[])?;
let _=c.call(c.val(v_reject_50),U,&[v_error_61.get()])?;
}
Ok(U)
}
// callback @ 107
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_channel_44=caps[0];
let v_request_45=caps[1];
let v_payload_47=caps[2];
let v_resolve_49=c.slot(U);
let v_reject_50=c.slot(U);
c.assign(v_resolve_49,arg(args,0));
c.assign(v_reject_50,arg(args,1));
{
let v_cleanup_51=c.slot(U);
let v_listener_52=c.slot(U);
let v_timer_53=c.slot(U);
c.assign(v_cleanup_51,c.func(v_callback_54,false,Some(this),&[v_timer_53,v_listener_52]));
c.assign(v_listener_52,c.func(v_callback_55,false,Some(this),&[v_channel_44,v_request_45,v_cleanup_51,v_resolve_49]));
c.assign(v_timer_53,c.call(c.global("setTimeout"),U,&[c.func(v_callback_59,false,Some(this),&[v_listener_52,v_reject_50]),c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_52)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(c.val(v_channel_44),S("reportId"))?,c.val(v_payload_47)])?,S("catch"),&[c.func(v_callback_60,false,Some(this),&[v_cleanup_51,v_reject_50])])?;
}
Ok(U)
}
// callback @ 104
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_channel_44=caps[0];
let v_request_45=caps[1];


{
let v_payload_47=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_payload_47,c.method(this,S("payload"),&[c.val(v_channel_44),c.val(v_request_45)])?);
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_48,false,Some(this),&[v_channel_44,v_request_45,v_payload_47])])?);
}
Ok(U)
}
// XiaomiHidClient_exchange @ 103
fn v_XiaomiHidClient_exchange_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_channel_44=c.slot(U);
let v_request_45=c.slot(U);
c.assign(v_channel_44,arg(args,0));
c.assign(v_request_45,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[v_channel_44,v_request_45])])?);
}
Ok(U)
}
// XiaomiHidClient_readLightingZones @ 140
fn v_XiaomiHidClient_readLightingZones_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_zones_63=Cell::new(U);
store(&v_zones_63,c.list(&[]));
{'v_loop_64: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_LIGHTING_DEVICES")?])?)?{c.step()?;let v_zone_65=Cell::new(U);
let v_zoneId_66=Cell::new(U);let v_v_67=elem;store(&v_zone_65,c.get(v_v_67,D(0.0))?);store(&v_zoneId_66,c.get(v_v_67,D(1.0))?);'v_loop_64_next: {{
let v_raw_68=Cell::new(U);
store(&v_raw_68,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeLighting")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadLightingRequest")?,U,&[v_zoneId_66.get()])?])?)?])?);
let _=c.method(v_zones_63.get(),S("push"),&[c.method(this,S("lightingStatus"),&[v_zone_65.get(),v_raw_68.get()])?])?;
}}}}
return Ok(v_zones_63.get());
}
Ok(U)
}
// callback @ 149
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_74=Cell::new(U);
store(&v_effect_74,arg(args,0));
Ok(c.get(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"EFFECT_MODES")?,v_effect_74.get())?)
}
// callback @ 156
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_76=Cell::new(U);
store(&v_mode_76,arg(args,0));
Ok(B(!c.eq(v_mode_76.get(),S("Off"))))
}
// XiaomiHidClient_lightingStatus @ 148
fn v_XiaomiHidClient_lightingStatus_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_70=Cell::new(U);
let v_raw_71=Cell::new(U);
store(&v_zone_70,arg(args,0));
store(&v_raw_71,arg(args,1));
{
let v_modes_72=Cell::new(U);
store(&v_modes_72,c.method(c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_EFFECTS_BY_DEVICE")?,v_zone_70.get())?,S("map"),&[c.func(v_callback_73,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("zone"),v_zone_70.get()),
(S("modes"),v_modes_72.get()),
(S("mode"),{let left=c.get(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"EFFECT_MODES")?,c.get(v_raw_71.get(),S("effect"))?)?;if left.nil(){S("Static")}else{left}}),
(S("color"),c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiRgbToHexColor")?,U,&[c.get(v_raw_71.get(),S("color"))?])?),
(S("color2"),Null),
(S("colorModes"),c.method(v_modes_72.get(),S("filter"),&[c.func(v_callback_75,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_SPEEDS")?)?);v_v_77})),
(S("speed"),c.get(v_raw_71.get(),S("speed"))?)]));
}
Ok(U)
}
// XiaomiHidClient_readLighting @ 163
fn v_XiaomiHidClient_readLighting_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("readLightingZones"),&[])?);
}
Ok(U)
}
// callback @ 168
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_80=caps[0];
let v_name_89=Cell::new(U);
let v_v_90=arg(args,0);store(&v_name_89,c.get(v_v_90,D(0.0))?);
Ok(B(c.eq(v_name_89.get(),c.get(c.val(v_lighting_80),S("zone"))?)))
}
// XiaomiHidClient_setLighting @ 166
fn v_XiaomiHidClient_setLighting_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_80=c.slot(U);
c.assign(v_lighting_80,arg(args,0));
{
let v_zoneId_81=Cell::new(U);
let v_effect_82=Cell::new(U);
let v_red_83=Cell::new(U);
let v_green_84=Cell::new(U);
let v_blue_85=Cell::new(U);
let v_speed_86=Cell::new(U);
store(&v_zoneId_81,'v_opt_87: {c.get({let optional=c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_LIGHTING_DEVICES")?])?,S("find"),&[c.func(v_callback_88,false,Some(this),&[v_lighting_80])])?;if optional.nil(){break 'v_opt_87 U;}optional},D(1.0))?});
if c.truth(B(c.eq(v_zoneId_81.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" lighting zone: "),c.get(c.val(v_lighting_80),S("zone"))?,S("")])])?);}
if c.truth(B(!c.truth(c.get(c.val(v_lighting_80),S("mode"))?))){return Err(c.new_(c.global("Error"),&[S("Choose an RGB effect first.")])?);}
store(&v_effect_82,c.get(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"MODE_EFFECTS")?,c.get(c.val(v_lighting_80),S("mode"))?)?);
if c.truth(B(c.eq(v_effect_82.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported "),c.get(this,S("label"))?,S(" lighting mode: "),c.get(c.val(v_lighting_80),S("mode"))?,S("")])])?);}
let v_v_91=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiHexColorToRgb")?,U,&[{let left=c.get(c.val(v_lighting_80),S("color"))?;if left.nil(){S("#00ff00")}else{left}}])?;store(&v_red_83,c.get(v_v_91,D(0.0))?);store(&v_green_84,c.get(v_v_91,D(1.0))?);store(&v_blue_85,c.get(v_v_91,D(2.0))?);
store(&v_speed_86,{let left=c.get(c.val(v_lighting_80),S("speed"))?;if left.nil(){D(4.0)}else{left}});
let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWriteLightingRequest")?,U,&[v_zoneId_81.get(),v_effect_82.get(),v_speed_86.get(),c.list(&[v_red_83.get(),v_green_84.get(),v_blue_85.get()])])?])?)?;
return Ok(c.get(c.wait(c.method(this,S("readLightingZones"),&[])?)?,v_zoneId_81.get())?);
}
Ok(U)
}
// callback @ 222
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_106=Cell::new(U);
store(&v_action_106,arg(args,0));
Ok(c.get(v_action_106.get(),S("label"))?)
}
// XiaomiHidClient_readStatus @ 181
fn v_XiaomiHidClient_readStatus_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_definition_93=Cell::new(U);
let v_battery_94=Cell::new(U);
let v_dpi_95=Cell::new(U);
let v_pollingRateHz_96=Cell::new(U);
let v_lightingZones_97=Cell::new(U);
let v_wireless_98=Cell::new(U);
let v_buttonMappings_99=Cell::new(U);
store(&v_definition_93,c.get(this,S("definition"))?);
store(&v_battery_94,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeBattery")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadBatteryRequest")?,U,&[])?])?)?])?);
store(&v_dpi_95,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeDpi")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadDpiRequest")?,U,&[])?])?)?])?);
store(&v_pollingRateHz_96,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodePolling")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadPollingRequest")?,U,&[])?])?)?])?);
store(&v_lightingZones_97,c.wait(c.method(this,S("readLightingZones"),&[])?)?);
store(&v_wireless_98,c.get(v_definition_93.get(),S("wireless"))?);
store(&v_buttonMappings_99,c.obj(&[]));
{'v_loop_100: for elem in c.items(c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_BUTTON_NAMES")?,S("entries"),&[])?)?{c.step()?;let v_button_101=Cell::new(U);
let v_name_102=Cell::new(U);let v_v_103=elem;store(&v_button_101,c.get(v_v_103,D(0.0))?);store(&v_name_102,c.get(v_v_103,D(1.0))?);'v_loop_100_next: {{
let v_binding_104=Cell::new(U);
store(&v_binding_104,c.wait(c.method(this,S("readBinding"),&[v_button_101.get()])?)?);
let _={let obj=v_buttonMappings_99.get();let key=v_name_102.get();c.set(obj,key,{let left=c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiBindingLabel")?,U,&[v_binding_104.get()])?;if left.nil(){S("Unknown")}else{left}})?};
}}}}
return Ok(c.obj(&[(S("brand"),S("Xiaomi")),
(S("name"),c.get(v_definition_93.get(),S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("xiaomi")),
(S("settingsReady"),c.get(v_definition_93.get(),S("verified"))?),
(S("valuesVerified"),c.get(v_definition_93.get(),S("verified"))?),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(true)),
(S("defaultDisplayName"),c.get(v_definition_93.get(),S("name"))?),
(S("statusNote"),{if c.truth(c.get(v_definition_93.get(),S("verified"))?){c.concat(&[S(""),c.get(v_definition_93.get(),S("name"))?,S(" hardware controls are enabled.")])}else{c.concat(&[S(""),c.get(v_definition_93.get(),S("name"))?,S(" wireless support has not been tested on real hardware yet. Every change is read back from the mouse.")])}})])),
(S("batteryPercent"),v_battery_94.get()),
(S("batteryState"),{if c.truth(v_wireless_98.get()){S("Discharging")}else{S("Charging")}}),
(S("dpi"),c.get(c.get(v_dpi_95.get(),S("levels"))?,c.get(v_dpi_95.get(),S("active"))?)?),
(S("dpiStages"),c.get(v_dpi_95.get(),S("levels"))?),
(S("activeDpiStage"),c.get(v_dpi_95.get(),S("active"))?),
(S("pollingRateHz"),v_pollingRateHz_96.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_98.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_98.get()){S("2.4 GHz receiver")}else{S("Wired USB")}}),
(S("liftOffDistance"),Null),
(S("lighting"),c.get(v_lightingZones_97.get(),D(0.0))?),
(S("lightingZones"),v_lightingZones_97.get()),
(S("firmware"),c.list(&[])),
(S("buttonMappings"),v_buttonMappings_99.get()),
(S("buttonOptions"),c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_105,false,Some(this),&[])])?)]));
}
Ok(U)
}
// callback @ 227
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_113=Cell::new(U);
let v_index_114=Cell::new(U);
store(&v_level_113,arg(args,0));
store(&v_index_114,arg(args,1));
Ok(c.call(c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"sanitizeDpiLevel")?,U,&[v_level_113.get(),v_index_114.get()])?)
}
// XiaomiHidClient_setDpi @ 225
fn v_XiaomiHidClient_setDpi_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_108=Cell::new(U);
store(&v_dpi_108,arg(args,0));
{
let v_current_109=Cell::new(U);
let v_levels_110=Cell::new(U);
let v_confirmed_111=Cell::new(U);
store(&v_current_109,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeDpi")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadDpiRequest")?,U,&[])?])?)?])?);
store(&v_levels_110,c.method(c.get(v_current_109.get(),S("levels"))?,S("map"),&[c.func(v_callback_112,false,Some(this),&[])])?);
let _={let obj=v_levels_110.get();let key=c.get(v_current_109.get(),S("active"))?;c.set(obj,key,v_dpi_108.get())?};
let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWriteDpiRequest")?,U,&[v_levels_110.get(),c.get(v_current_109.get(),S("active"))?])?])?)?;
store(&v_confirmed_111,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeDpi")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadDpiRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.eq(c.get(c.get(v_confirmed_111.get(),S("levels"))?,c.get(v_confirmed_111.get(),S("active"))?)?,v_dpi_108.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept "),c.get(c.get(v_confirmed_111.get(),S("levels"))?,c.get(v_confirmed_111.get(),S("active"))?)?,S(" DPI instead of "),v_dpi_108.get(),S(" DPI.")])])?);
}}
return Ok(c.get(c.get(v_confirmed_111.get(),S("levels"))?,c.get(v_confirmed_111.get(),S("active"))?)?);
}
Ok(U)
}
// XiaomiHidClient_setPollingRate @ 236
fn v_XiaomiHidClient_setPollingRate_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_116=Cell::new(U);
store(&v_rate_116,arg(args,0));
{
let v_confirmed_117=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_rate_116.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_rate_116.get(),S(" Hz is not supported by the "),c.get(this,S("label"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWritePollingRequest")?,U,&[v_rate_116.get()])?])?)?;
store(&v_confirmed_117,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodePolling")?,U,&[c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadPollingRequest")?,U,&[])?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_117.get(),v_rate_116.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept "),v_confirmed_117.get(),S(" Hz instead of "),v_rate_116.get(),S(" Hz.")])])?);
}}
return Ok(v_confirmed_117.get());
}
Ok(U)
}
// XiaomiHidClient_readBinding @ 248
fn v_XiaomiHidClient_readBinding_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_119=Cell::new(U);
store(&v_button_119,arg(args,0));
{
let v_report_120=Cell::new(U);
store(&v_report_120,c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadBindingRequest")?,U,&[v_button_119.get()])?])?)?);
return Ok(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeBinding")?,U,&[v_report_120.get()])?);
}
Ok(U)
}
// XiaomiHidClient_setBinding @ 257
fn v_XiaomiHidClient_setBinding_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_122=Cell::new(U);
let v_combo_123=Cell::new(U);
let v_modifiers_124=Cell::new(U);
let v_key_125=Cell::new(U);
store(&v_button_122,arg(args,0));
store(&v_combo_123,arg(args,1));
let v_v_126=arg(args,2);store(&v_modifiers_124,if v_v_126.undef(){D(0.0)}else{v_v_126});
let v_v_127=arg(args,3);store(&v_key_125,if v_v_127.undef(){D(0.0)}else{v_v_127});
{

let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWriteBindingRequest")?,U,&[v_button_122.get(),v_combo_123.get(),v_modifiers_124.get(),v_key_125.get()])?])?)?;
}
Ok(U)
}
// callback @ 269
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_actionLabel_130=caps[0];
let v_candidate_134=Cell::new(U);
store(&v_candidate_134,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_134.get(),S("label"))?,c.val(v_actionLabel_130))))
}
// XiaomiHidClient_setButtonMapping @ 265
fn v_XiaomiHidClient_setButtonMapping_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_129=Cell::new(U);
let v_actionLabel_130=c.slot(U);
store(&v_button_129,arg(args,0));
c.assign(v_actionLabel_130,arg(args,1));
{
let v_buttonIndex_131=Cell::new(U);
let v_action_132=Cell::new(U);
store(&v_buttonIndex_131,c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_BUTTON_NAMES")?,S("indexOf"),&[v_button_129.get()])?);
if c.truth(B(c.eq(v_buttonIndex_131.get(),D(-c.num(D(1.0)))))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" button: "),v_button_129.get(),S("")])])?);}
store(&v_action_132,c.method(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_133,false,Some(this),&[v_actionLabel_130])])?);
if c.truth(B(!c.truth(v_action_132.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" button action: "),c.val(v_actionLabel_130),S("")])])?);}
let _=c.wait(c.method(this,S("setBinding"),&[v_buttonIndex_131.get(),c.get(v_action_132.get(),S("combo"))?])?)?;
}
Ok(U)
}
// XiaomiHidClient_readMacro @ 279
fn v_XiaomiHidClient_readMacro_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_136=Cell::new(U);
store(&v_button_136,arg(args,0));
{
let v_binding_137=Cell::new(U);
let v_events_138=Cell::new(U);
let v_offset_139=Cell::new(U);
store(&v_binding_137,c.wait(c.method(this,S("readBinding"),&[v_button_136.get()])?)?);
if c.truth({let left=B(!c.eq(c.get(v_binding_137.get(),S("mode"))?,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_NO_DELAY"))?));if c.truth(left){B(!c.eq(c.get(v_binding_137.get(),S("mode"))?,c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_WITH_DELAY"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button "),v_button_136.get(),S(" is not bound to a macro (mode 0x"),c.method(c.get(v_binding_137.get(),S("mode"))?,S("toString"),&[D(16.0)])?,S(").")])])?);
}}
store(&v_events_138,c.list(&[]));
store(&v_offset_139,D(0.0));
{'v_loop_140: while true{c.step()?;'v_loop_140_next: {{
let v_remaining_141=Cell::new(U);
let v_chunkSize_142=Cell::new(U);
let v_report_143=Cell::new(U);
let v_chunk_144=Cell::new(U);
store(&v_remaining_141,D(c.num({let left=c.get(v_binding_137.get(),S("macroSize"))?;if left.nil(){D(0.0)}else{left}})-c.num(D(c.num(c.get(v_events_138.get(),S("length"))?)*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)))));
if c.truth(B(c.cmp(v_remaining_141.get(),D(0.0))<=0.0)){break 'v_loop_140;}
store(&v_chunkSize_142,c.method(c.global("Math"),S("min"),&[v_remaining_141.get(),c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_MAX_EVENT_BYTES")?])?);
store(&v_report_143,c.wait(c.method(this,S("exchange"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"MACRO_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiReadMacroRequest")?,U,&[v_offset_139.get(),v_chunkSize_142.get()])?])?)?);
store(&v_chunk_144,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiDecodeMacroChunk")?,U,&[v_report_143.get()])?);
let _=c.method(v_events_138.get(),S("push"),&{let mut v_v_145=Vec::new();v_v_145.extend(c.items(c.get(v_chunk_144.get(),S("events"))?)?);v_v_145})?;
if c.truth(B(c.cmp(c.get(v_chunk_144.get(),S("packetSize"))?,c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)<0.0)){break 'v_loop_140;}
let _={let old=v_offset_139.get();let new=c.add(old,v_chunkSize_142.get());store(&v_offset_139,new);new};
}}}}
return Ok(v_events_138.get());
}
Ok(U)
}
// XiaomiHidClient_setMacro @ 305
fn v_XiaomiHidClient_setMacro_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_147=Cell::new(U);
let v_mode_148=Cell::new(U);
let v_events_149=Cell::new(U);
store(&v_button_147,arg(args,0));
store(&v_mode_148,arg(args,1));
store(&v_events_149,arg(args,2));
{
let v_size_150=Cell::new(U);
let v_packets_151=Cell::new(U);
let v_offset_152=Cell::new(U);
if c.truth({let left=B(!c.eq(v_mode_148.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_NO_DELAY"))?));if c.truth(left){B(!c.eq(v_mode_148.get(),c.get(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_KEY_COMBOS")?,S("MACROS_WITH_DELAY"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported macro mode 0x"),c.method(v_mode_148.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
store(&v_size_150,D(c.num(c.get(v_events_149.get(),S("length"))?)*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)));
if c.truth(B(c.cmp(v_size_150.get(),D(32767.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Xiaomi macro is too large: "),c.get(v_events_149.get(),S("length"))?,S(" events exceed the 8191-event device limit")])])?);
}}
store(&v_packets_151,c.list(&[]));
store(&v_offset_152,D(0.0));
{'v_loop_153: for elem in c.items(c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiMacroPackets")?,U,&[v_events_149.get()])?)?{c.step()?;let v_chunk_154=Cell::new(U);store(&v_chunk_154,elem);'v_loop_153_next: {{

let _=c.method(v_packets_151.get(),S("push"),&[c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWriteMacroRequest")?,U,&[v_offset_152.get(),v_chunk_154.get()])?])?;
let _={let old=v_offset_152.get();let new=c.add(old,D(c.num(c.get(v_chunk_154.get(),S("length"))?)*c.num(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"XIAOMI_MACRO_EVENT_SIZE")?)));store(&v_offset_152,new);new};
}}}}
let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"CONTROL_CHANNEL")?,c.call(c.load("m_xiaomi_index",super::m_xiaomi_index::init,"xiaomiWriteBindingRequest")?,U,&[v_button_147.get(),v_mode_148.get(),D((c.int(D((c.int(v_size_150.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_size_150.get())&c.int(D(255.0)))as f64)])?])?)?;
{'v_loop_155: for elem in c.items(v_packets_151.get())?{c.step()?;let v_packet_156=Cell::new(U);store(&v_packet_156,elem);'v_loop_155_next: {{

let _=c.wait(c.method(this,S("write"),&[c.load("m_drivers_xiaomi_hid",super::m_drivers_xiaomi_hid::init,"MACRO_CHANNEL")?,v_packet_156.get()])?)?;
}}}}
}
Ok(U)
}
// XiaomiHidClient_fields @ 0
fn v_XiaomiHidClient_fields_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
