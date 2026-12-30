// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/wooting/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_wooting_hid","wootingHexPreview",c.func(v_wootingHexPreview_1,false,None,&[]));
c.define("m_drivers_wooting_hid","CONFIG_RESPONSE_TIMEOUT_MS",D(400.0));
c.define("m_drivers_wooting_hid","COLLECT_WINDOW_MS",D(130.0));
c.define("m_drivers_wooting_hid","WootingHidClient",{let class=c.class("WootingHidClient",U,c.func(v_WootingHidClient_fields_107,false,None,&[]),c.func(v_WootingHidClient_constructor_8,false,None,&[]),&[(true,false,"isSupported",c.func(v_WootingHidClient_isSupported_10,false,None,&[])),
(true,false,"configCollection",c.func(v_WootingHidClient_configCollection_12,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_WootingHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"open",c.func(v_WootingHidClient_open_18,true,None,&[])),
(false,false,"close",c.func(v_WootingHidClient_close_19,true,None,&[])),
(false,false,"startAnalog",c.func(v_WootingHidClient_startAnalog_20,true,None,&[])),
(false,false,"analogDevice",c.func(v_WootingHidClient_analogDevice_28,true,None,&[])),
(false,false,"readStatus",c.func(v_WootingHidClient_readStatus_36,true,None,&[])),
(false,false,"command",c.func(v_WootingHidClient_command_39,true,None,&[])),
(false,false,"readAnalogProfile",c.func(v_WootingHidClient_readAnalogProfile_43,true,None,&[])),
(false,false,"collectCommand",c.func(v_WootingHidClient_collectCommand_55,true,None,&[])),
(false,false,"sendCommand",c.func(v_WootingHidClient_sendCommand_67,true,None,&[])),
(false,false,"probeCommand",c.func(v_WootingHidClient_probeCommand_75,true,None,&[])),
(false,false,"featureReportId",c.func(v_WootingHidClient_featureReportId_89,false,None,&[])),
(false,false,"nextInputReport",c.func(v_WootingHidClient_nextInputReport_92,false,None,&[])),
(false,false,"clearPendingRead",c.func(v_WootingHidClient_clearPendingRead_98,false,None,&[])),
(false,false,"firmwareLines",c.func(v_WootingHidClient_firmwareLines_99,false,None,&[]))]);class});
Ok(U)
}
// callback @ 317
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_6=Cell::new(U);
store(&v_byte_6,arg(args,0));
Ok(c.method(c.method(v_byte_6.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// wootingHexPreview @ 316
fn v_wootingHexPreview_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
let v_count_3=Cell::new(U);
store(&v_bytes_2,arg(args,0));
store(&v_count_3,arg(args,1));
{
let v_shown_4=Cell::new(U);
store(&v_shown_4,c.method(c.method(c.list(&{let mut v_v_7=Vec::new();v_v_7.extend(c.items(c.method(v_bytes_2.get(),S("subarray"),&[D(0.0),v_count_3.get()])?)?);v_v_7}),S("map"),&[c.func(v_callback_5,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
return Ok({if c.truth(B(c.cmp(c.get(v_bytes_2.get(),S("length"))?,v_count_3.get())>0.0)){c.concat(&[S(""),v_shown_4.get(),S(" …")])}else{v_shown_4.get()}});
}
Ok(U)
}
// WootingHidClient_constructor @ 47
fn v_WootingHidClient_constructor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_9.get())?};
}
Ok(U)
}
// WootingHidClient_isSupported @ 56
fn v_WootingHidClient_isSupported_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_11.get(),S("vendorId"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_PRODUCTS")?,S("has"),&[c.get(v_device_11.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(B(!c.eq(c.method(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"WootingHidClient")?,S("configCollection"),&[c.get(v_device_11.get(),S("collections"))?])?,Null)));
}
Ok(U)
}
// WootingHidClient_configCollection @ 64
fn v_WootingHidClient_configCollection_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_13=Cell::new(U);
store(&v_collections_13,arg(args,0));
{

{'v_loop_14: for elem in c.items(v_collections_13.get())?{c.step()?;let v_collection_15=Cell::new(U);store(&v_collection_15,elem);'v_loop_14_next: {{
let v_nested_16=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(v_collection_15.get(),S("usage"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_CONFIG_USAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_15.get(),S("usagePage"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_CONFIG_USAGE_PAGE")?))}else{left}}){{

return Ok(v_collection_15.get());
}}
store(&v_nested_16,c.method(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"WootingHidClient")?,S("configCollection"),&[c.get(v_collection_15.get(),S("children"))?])?);
if c.truth(v_nested_16.get()){return Ok(v_nested_16.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// WootingHidClient_getDpiOptions @ 80
fn v_WootingHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// WootingHidClient_open @ 83
fn v_WootingHidClient_open_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// WootingHidClient_close @ 91
fn v_WootingHidClient_close_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 113
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_onFrame_21=caps[0];
let v_event_25=Cell::new(U);
store(&v_event_25,arg(args,0));
{
let v_data_26=Cell::new(U);
store(&v_data_26,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_25.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_25.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_25.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_25.get(),S("data"))?,S("byteLength"))?)])?])?);
let _=c.call(c.val(v_onFrame_21),U,&[c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeWootingAnalogReport")?,U,&[v_data_26.get()])?])?;
}
Ok(U)
}
// callback @ 118
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_23=caps[0];
let v_analog_22=caps[1];


Ok(c.method(c.val(v_analog_22),S("removeEventListener"),&[S("inputreport"),c.val(v_listener_23)])?)
}
// WootingHidClient_startAnalog @ 106
fn v_WootingHidClient_startAnalog_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onFrame_21=c.slot(U);
c.assign(v_onFrame_21,arg(args,0));
{
let v_analog_22=c.slot(U);
let v_listener_23=c.slot(U);
c.assign(v_analog_22,c.wait(c.method(this,S("analogDevice"),&[])?)?);
if c.truth(B(!c.truth(c.val(v_analog_22)))){{

return Err(c.new_(c.global("Error"),&[S("This Wooting's analog interface is not available to OpenMouse.")])?);
}}
if c.truth(B(!c.truth(c.get(c.val(v_analog_22),S("opened"))?))){let _=c.wait(c.method(c.val(v_analog_22),S("open"),&[])?)?;}
c.assign(v_listener_23,c.func(v_callback_24,false,Some(this),&[v_onFrame_21]));
let _=c.method(c.val(v_analog_22),S("addEventListener"),&[S("inputreport"),c.val(v_listener_23)])?;
return Ok(c.func(v_callback_27,false,Some(this),&[v_listener_23,v_analog_22]));
}
Ok(U)
}
// callback @ 128
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_35=Cell::new(U);
store(&v_collection_35,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_35.get(),S("usagePage"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_ANALOG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_35.get(),S("usage"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_CONFIG_USAGE")?))}else{left}})
}
// callback @ 126
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_33=Cell::new(U);
store(&v_device_33,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_device_33.get(),S("vendorId"))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_33.get(),S("productId"))?,c.get(c.get(this,S("device"))?,S("productId"))?))}else{left}};if c.truth(left){c.method(c.get(v_device_33.get(),S("collections"))?,S("some"),&[c.func(v_callback_34,false,Some(this),&[])])?}else{left}})
}
// WootingHidClient_analogDevice @ 121
fn v_WootingHidClient_analogDevice_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_hid_29=Cell::new(U);
let v_devices_30=Cell::new(U);
store(&v_hid_29,'v_opt_31: {c.get({let optional=c.get(c.global("globalThis"),S("navigator"))?;if optional.nil(){break 'v_opt_31 U;}optional},S("hid"))?});
if c.truth(B(!c.truth(v_hid_29.get()))){return Ok(Null);}
store(&v_devices_30,c.wait(c.method(v_hid_29.get(),S("getDevices"),&[])?)?);
return Ok({let left=c.method(v_devices_30.get(),S("find"),&[c.func(v_callback_32,false,Some(this),&[])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// WootingHidClient_readStatus @ 130
fn v_WootingHidClient_readStatus_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_version_37=Cell::new(U);
let v_config_38=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_version_37,c.wait(c.method(this,S("command"),&[c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND")?,S("getVersion"))?])?)?);
store(&v_config_38,c.wait(c.method(this,S("command"),&[c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND")?,S("getDeviceConfig"))?])?)?);
return Ok(c.obj(&[(S("brand"),S("Wooting")),
(S("name"),c.call(c.load("m_wooting_index",super::m_wooting_index::init,"wootingProductName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?),
(S("ui"),c.obj(&[(S("family"),S("wooting")),
(S("settingsReady"),B(false)),
(S("defaultDisplayName"),c.call(c.load("m_wooting_index",super::m_wooting_index::init,"wootingProductName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?)])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB")),
(S("liftOffDistance"),Null),
(S("firmware"),c.method(this,S("firmwareLines"),&[v_version_37.get(),v_config_38.get()])?)]));
}
Ok(U)
}
// callback @ 170
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// WootingHidClient_command @ 167
fn v_WootingHidClient_command_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_40=Cell::new(U);
store(&v_commandId_40,arg(args,0));
{
let v_raw_41=Cell::new(U);
if c.truth(c.method(c.get(this,S("replies"))?,S("has"),&[v_commandId_40.get()])?){return Ok({let left=c.method(c.get(this,S("replies"))?,S("get"),&[v_commandId_40.get()])?;if left.nil(){Null}else{left}});}
store(&v_raw_41,c.wait(c.method(c.method(this,S("sendCommand"),&[v_commandId_40.get()])?,S("catch"),&[c.func(v_callback_42,false,Some(this),&[])])?)?);
let _=c.method(c.get(this,S("replies"))?,S("set"),&[v_commandId_40.get(),v_raw_41.get()])?;
return Ok(v_raw_41.get());
}
Ok(U)
}
// callback @ 180
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 195
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.list(&[]))
}
// callback @ 196
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_54=Cell::new(U);
store(&v_byte_54,arg(args,0));
Ok(B(!c.eq(v_byte_54.get(),D(0.0))))
}
// callback @ 196
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_52=Cell::new(U);
store(&v_report_52,arg(args,0));
Ok(c.method(c.method(v_report_52.get(),S("subarray"),&[D(4.0)])?,S("some"),&[c.func(v_callback_53,false,Some(this),&[])])?)
}
// WootingHidClient_readAnalogProfile @ 179
fn v_WootingHidClient_readAnalogProfile_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_indexReply_44=Cell::new(U);
let v_index_45=Cell::new(U);
let v_command_46=Cell::new(U);
let v_reports_47=Cell::new(U);
let v_note_48=Cell::new(U);
store(&v_indexReply_44,c.wait(c.method(c.method(this,S("sendCommand"),&[c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND")?,S("getCurrentKeyboardProfileIndex"))?])?,S("catch"),&[c.func(v_callback_49,false,Some(this),&[])])?)?);
store(&v_index_45,{if c.truth({let left=v_indexReply_44.get();if c.truth(left){B(c.cmp(c.get(v_indexReply_44.get(),S("length"))?,D(4.0))>0.0)}else{left}}){c.get(v_indexReply_44.get(),D(4.0))?}else{Null}});
store(&v_command_46,c.new_(c.global("Uint8Array"),&[c.list(&[c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_MULTI")?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_WORD_1")?,c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND")?,S("getKeyboardProfile"))?,D(255.0),D(255.0),D(0.0),D(0.0)])])?);
store(&v_reports_47,c.wait(c.method(c.method(this,S("collectCommand"),&[v_command_46.get(),B(false)])?,S("catch"),&[c.func(v_callback_50,false,Some(this),&[])])?)?);
store(&v_note_48,{if c.truth(c.method(v_reports_47.get(),S("some"),&[c.func(v_callback_51,false,Some(this),&[])])?){S("get_keyboard_profile")}else{S("no body")}});
return Ok(c.obj(&[(S("index"),v_index_45.get()),
(S("reports"),v_reports_47.get()),
(S("note"),v_note_48.get())]));
}
Ok(U)
}
// callback @ 223
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_64=Cell::new(U);
store(&v_resolve_64,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_64.get(),c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"COLLECT_WINDOW_MS")?])?)
}
// callback @ 207
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_viaOutput_57=caps[0];
let v_command_56=caps[1];


{
let v_reports_60=Cell::new(U);
let _={let obj=this;let key=S("collecting");c.set(obj,key,c.list(&[]))?};
{let result=match (||->Result<Flow,V>{{

if c.truth(c.val(v_viaOutput_57)){{
let v_report_61=Cell::new(U);
store(&v_report_61,c.new_(c.global("Uint8Array"),&[D(62.0)])?);
let _=c.method(v_report_61.get(),S("set"),&[c.method(c.val(v_command_56),S("subarray"),&[D(0.0),D(62.0)])?])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(2.0),v_report_61.get()])?)?;
}}else{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.method(this,S("featureReportId"),&[])?,c.method(c.val(v_command_56),S("slice"),&[])?])?)?;
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_62=Cell::new(U);store(&v_error_62,caught);{

let _={let obj=this;let key=S("collecting");c.set(obj,key,Null)?};
return Err(v_error_62.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_63,false,Some(this),&[])])?)?;
store(&v_reports_60,{let left=c.get(this,S("collecting"))?;if left.nil(){c.list(&[])}else{left}});
let _={let obj=this;let key=S("collecting");c.set(obj,key,Null)?};
return Ok(v_reports_60.get());
}
Ok(U)
}
// callback @ 228
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 228
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WootingHidClient_collectCommand @ 206
fn v_WootingHidClient_collectCommand_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_56=c.slot(U);
let v_viaOutput_57=c.slot(U);
c.assign(v_command_56,arg(args,0));
c.assign(v_viaOutput_57,arg(args,1));
{
let v_run_58=Cell::new(U);
store(&v_run_58,c.method(c.get(this,S("commandLock"))?,S("then"),&[c.func(v_callback_59,true,Some(this),&[v_viaOutput_57,v_command_56])])?);
let _={let obj=this;let key=S("commandLock");c.set(obj,key,c.method(v_run_58.get(),S("then"),&[c.func(v_callback_65,false,Some(this),&[]),c.func(v_callback_66,false,Some(this),&[])])?)?};
return Ok(v_run_58.get());
}
Ok(U)
}
// callback @ 233
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_commandId_68=caps[0];
let v_param0_69=caps[1];


Ok(c.method(this,S("probeCommand"),&[c.val(v_commandId_68),c.val(v_param0_69)])?)
}
// callback @ 234
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 234
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// WootingHidClient_sendCommand @ 232
fn v_WootingHidClient_sendCommand_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_68=c.slot(U);
let v_param0_69=c.slot(U);
c.assign(v_commandId_68,arg(args,0));
let v_v_70=arg(args,1);c.assign(v_param0_69,if v_v_70.undef(){D(0.0)}else{v_v_70});
{
let v_run_71=Cell::new(U);
store(&v_run_71,c.method(c.get(this,S("commandLock"))?,S("then"),&[c.func(v_callback_72,false,Some(this),&[v_commandId_68,v_param0_69])])?);
let _={let obj=this;let key=S("commandLock");c.set(obj,key,c.method(v_run_71.get(),S("then"),&[c.func(v_callback_73,false,Some(this),&[]),c.func(v_callback_74,false,Some(this),&[])])?)?};
return Ok(v_run_71.get());
}
Ok(U)
}
// callback @ 250
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// callback @ 258
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 264
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 263
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_88=Cell::new(U);
store(&v_view_88,arg(args,0));
Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_88.get(),S("buffer"))?,c.get(v_view_88.get(),S("byteOffset"))?,c.get(v_view_88.get(),S("byteLength"))?])?)
}
// WootingHidClient_probeCommand @ 244
fn v_WootingHidClient_probeCommand_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_76=Cell::new(U);
let v_param0_77=Cell::new(U);
store(&v_commandId_76,arg(args,0));
let v_v_78=arg(args,1);store(&v_param0_77,if v_v_78.undef(){D(0.0)}else{v_v_78});
{
let v_reportId_79=Cell::new(U);
let v_payload_80=Cell::new(U);
let v_inputReply_81=Cell::new(U);
let v_viaInput_82=Cell::new(U);
let v_viaFeature_83=Cell::new(U);
store(&v_reportId_79,c.method(this,S("featureReportId"),&[])?);
store(&v_payload_80,c.get(c.call(c.load("m_wooting_index",super::m_wooting_index::init,"wootingFeatureReport")?,U,&[c.call(c.load("m_wooting_index",super::m_wooting_index::init,"encodeWootingCommand")?,U,&[v_commandId_76.get(),v_param0_77.get(),D(0.0),D(0.0),D(0.0),c.obj(&[(S("multiReport"),B(true))])])?])?,S("data"))?);
store(&v_inputReply_81,c.method(this,S("nextInputReport"),&[])?);
let _=c.method(v_inputReply_81.get(),S("catch"),&[c.func(v_callback_84,false,Some(this),&[])])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[v_reportId_79.get(),v_payload_80.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _=c.method(this,S("clearPendingRead"),&[])?;
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_viaInput_82,c.wait(c.method(v_inputReply_81.get(),S("catch"),&[c.func(v_callback_85,false,Some(this),&[])])?)?);
if c.truth({let left=v_viaInput_82.get();if c.truth(left){c.call(c.load("m_wooting_index",super::m_wooting_index::init,"isWootingReply")?,U,&[v_viaInput_82.get()])?}else{left}}){return Ok(v_viaInput_82.get());}
let _=c.method(this,S("clearPendingRead"),&[])?;
store(&v_viaFeature_83,c.wait(c.method(c.method(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_79.get()])?,S("then"),&[c.func(v_callback_87,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_86,false,Some(this),&[])])?)?);
return Ok({if c.truth({let left=v_viaFeature_83.get();if c.truth(left){c.call(c.load("m_wooting_index",super::m_wooting_index::init,"isWootingReply")?,U,&[v_viaFeature_83.get()])?}else{left}}){v_viaFeature_83.get()}else{Null}});
}
Ok(U)
}
// WootingHidClient_featureReportId @ 268
fn v_WootingHidClient_featureReportId_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_collection_90=Cell::new(U);
store(&v_collection_90,c.method(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"WootingHidClient")?,S("configCollection"),&[c.get(c.get(this,S("device"))?,S("collections"))?])?);
return Ok({let left='v_opt_91: {c.get({let optional=c.get({let optional=c.get({let optional=v_collection_90.get();if optional.nil(){break 'v_opt_91 U;}optional},S("featureReports"))?;if optional.nil(){break 'v_opt_91 U;}optional},D(0.0))?;if optional.nil(){break 'v_opt_91 U;}optional},S("reportId"))?};if left.nil(){D(0.0)}else{left}});
}
Ok(U)
}
// callback @ 276
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_waiter_97=Cell::new(U);
store(&v_waiter_97,c.get(this,S("responseWaiter"))?);
if c.truth(B(!c.truth(v_waiter_97.get()))){return Ok(U);}
let _=c.method(this,S("clearPendingRead"),&[])?;
let _=c.method(v_waiter_97.get(),S("reject"),&[c.new_(c.global("Error"),&[S("Wooting keyboard did not answer the config request.")])?])?;
}
Ok(U)
}
// callback @ 274
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_94=Cell::new(U);
let v_reject_95=Cell::new(U);
store(&v_resolve_94,arg(args,0));
store(&v_reject_95,arg(args,1));
{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("resolve"),v_resolve_94.get()),
(S("reject"),v_reject_95.get())]))?};
let _={let obj=this;let key=S("responseTimer");c.set(obj,key,c.call(c.global("setTimeout"),U,&[c.func(v_callback_96,false,Some(this),&[]),c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"CONFIG_RESPONSE_TIMEOUT_MS")?])?)?};
}
Ok(U)
}
// WootingHidClient_nextInputReport @ 273
fn v_WootingHidClient_nextInputReport_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_93,false,Some(this),&[])])?);
}
Ok(U)
}
// WootingHidClient_clearPendingRead @ 285
fn v_WootingHidClient_clearPendingRead_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq(c.get(this,S("responseTimer"))?,Null))){{

let _=c.call(c.global("clearTimeout"),U,&[c.get(this,S("responseTimer"))?])?;
let _={let obj=this;let key=S("responseTimer");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}
Ok(U)
}
// callback @ 307
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_106=Cell::new(U);
store(&v_byte_106,arg(args,0));
Ok(B(!c.eq(v_byte_106.get(),D(0.0))))
}
// WootingHidClient_firmwareLines @ 298
fn v_WootingHidClient_firmwareLines_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_100=Cell::new(U);
let v_config_101=Cell::new(U);
store(&v_version_100,arg(args,0));
store(&v_config_101,arg(args,1));
{
let v_lines_102=Cell::new(U);
store(&v_lines_102,c.list(&[]));
if c.truth(v_version_100.get()){{
let v_decoded_103=Cell::new(U);
store(&v_decoded_103,c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeWootingVersion")?,U,&[v_version_100.get()])?);
let _=c.method(v_lines_102.get(),S("push"),&[{if c.truth(v_decoded_103.get()){c.concat(&[S("Firmware: "),v_decoded_103.get(),S("")])}else{c.concat(&[S("Version reply: "),c.call(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"wootingHexPreview")?,U,&[v_version_100.get(),D(20.0)])?,S("")])}}])?;
}}
if c.truth(v_config_101.get()){{
let v_decoded_104=Cell::new(U);
store(&v_decoded_104,{if c.truth(c.method(c.method(v_config_101.get(),S("subarray"),&[D(4.0)])?,S("some"),&[c.func(v_callback_105,false,Some(this),&[])])?){c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeWootingDeviceConfig")?,U,&[v_config_101.get()])?}else{Null}});
let _=c.method(v_lines_102.get(),S("push"),&[{if c.truth(v_decoded_104.get()){c.concat(&[S("Layout: "),c.get(v_decoded_104.get(),S("layout"))?,S("")])}else{c.concat(&[S("Config reply: "),c.call(c.load("m_drivers_wooting_hid",super::m_drivers_wooting_hid::init,"wootingHexPreview")?,U,&[v_config_101.get(),D(20.0)])?,S("")])}}])?;
}}
return Ok(v_lines_102.get());
}
Ok(U)
}
// callback @ 34
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_109=Cell::new(U);
store(&v_event_109,arg(args,0));
{
let v_bytes_110=Cell::new(U);
let v_waiter_111=Cell::new(U);
store(&v_bytes_110,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_109.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_109.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_109.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_109.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(c.get(this,S("collecting"))?){{

let _=c.method(c.get(this,S("collecting"))?,S("push"),&[v_bytes_110.get()])?;
return Ok(U);
}}
store(&v_waiter_111,c.get(this,S("responseWaiter"))?);
if c.truth(B(!c.truth(v_waiter_111.get()))){return Ok(U);}
let _=c.method(this,S("clearPendingRead"),&[])?;
let _=c.method(v_waiter_111.get(),S("resolve"),&[v_bytes_110.get()])?;
}
Ok(U)
}
// WootingHidClient_fields @ 0
fn v_WootingHidClient_fields_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("responseTimer");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("replies");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("commandLock");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("collecting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_108,false,Some(this),&[]))?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}
Ok(U)
}
