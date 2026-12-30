// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/amkette/xs-flow-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_amkette_xs_flow_hid","hasVendorCollection",c.func(v_hasVendorCollection_1,false,None,&[]));
c.define("m_drivers_amkette_xs_flow_hid","setLink",c.func(v_setLink_7,false,None,&[]));
c.define("m_drivers_amkette_xs_flow_hid","amketteXsFlowDevicesPresent",c.func(v_amketteXsFlowDevicesPresent_11,false,None,&[]));
c.define("m_drivers_amkette_xs_flow_hid","activeLink",Null);
c.define("m_drivers_amkette_xs_flow_hid","watchers",c.new_(c.global("Set"),&[])?);
c.define("m_drivers_amkette_xs_flow_hid","AmketteXsFlowHidClient",{let class=c.class("AmketteXsFlowHidClient",U,c.func(v_AmketteXsFlowHidClient_fields_38,false,None,&[]),c.func(v_AmketteXsFlowHidClient_constructor_16,false,None,&[]),&[(true,false,"isSupported",c.func(v_AmketteXsFlowHidClient_isSupported_18,false,None,&[])),
(false,true,"link",c.func(v_AmketteXsFlowHidClient_link_20,false,None,&[])),
(false,false,"open",c.func(v_AmketteXsFlowHidClient_open_21,true,None,&[])),
(false,false,"close",c.func(v_AmketteXsFlowHidClient_close_22,true,None,&[])),
(false,false,"startNotifications",c.func(v_AmketteXsFlowHidClient_startNotifications_23,true,None,&[])),
(false,false,"watch",c.func(v_AmketteXsFlowHidClient_watch_25,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AmketteXsFlowHidClient_getDpiOptions_27,false,None,&[])),
(false,false,"getPollingRateOptions",c.func(v_AmketteXsFlowHidClient_getPollingRateOptions_29,false,None,&[])),
(false,false,"readStatus",c.func(v_AmketteXsFlowHidClient_readStatus_30,true,None,&[]))]);class});
Ok(U)
}
// callback @ 5
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_REPORT_ID")?)))
}
// callback @ 3
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"hasVendorCollection")?,U,&[c.get(v_collection_4.get(),S("children"))?])?}else{left}})
}
// hasVendorCollection @ 2
fn v_hasVendorCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// setLink @ 19
fn v_setLink_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_link_8=Cell::new(U);
store(&v_link_8,arg(args,0));
{

if c.truth(B(c.eq(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"activeLink")?,v_link_8.get()))){return Ok(U);}
let _={c.define("m_drivers_amkette_xs_flow_hid","activeLink",v_link_8.get())};
{'v_loop_9: for elem in c.items(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"watchers")?)?{c.step()?;let v_watcher_10=Cell::new(U);store(&v_watcher_10,elem);'v_loop_9_next: {let _=c.call(v_watcher_10.get(),U,&[])?;}}}
}
Ok(U)
}
// callback @ 32
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_d_15=Cell::new(U);
store(&v_d_15,arg(args,0));
Ok({let left=B(c.eq(c.get(v_d_15.get(),S("vendorId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_d_15.get(),S("productId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_BLUETOOTH_PRODUCT_ID")?))}else{left}})
}
// amketteXsFlowDevicesPresent @ 31
fn v_amketteXsFlowDevicesPresent_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_devices_12=Cell::new(U);
store(&v_devices_12,arg(args,0));
{
let v_bluetooth_13=Cell::new(U);
store(&v_bluetooth_13,c.method(v_devices_12.get(),S("some"),&[c.func(v_callback_14,false,Some(this),&[])])?);
if c.truth({let left=B(c.eq(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"activeLink")?,S("bluetooth")));if c.truth(left){B(!c.truth(v_bluetooth_13.get()))}else{left}}){let _=c.call(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"setLink")?,U,&[Null])?;}
}
Ok(U)
}
// AmketteXsFlowHidClient_constructor @ 48
fn v_AmketteXsFlowHidClient_constructor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_17=Cell::new(U);
store(&v_device_17,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_17.get())?};
}
Ok(U)
}
// AmketteXsFlowHidClient_isSupported @ 51
fn v_AmketteXsFlowHidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(c.eq(c.get(v_device_19.get(),S("productId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_BLUETOOTH_PRODUCT_ID")?))){return Ok(B(true));}
return Ok({let left=B(c.eq(c.get(v_device_19.get(),S("productId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_RECEIVER_PRODUCT_ID")?));if c.truth(left){c.call(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"hasVendorCollection")?,U,&[c.get(v_device_19.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// AmketteXsFlowHidClient_link @ 58
fn v_AmketteXsFlowHidClient_link_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_BLUETOOTH_PRODUCT_ID")?))){S("bluetooth")}else{S("receiver")}});
}
Ok(U)
}
// AmketteXsFlowHidClient_open @ 76
fn v_AmketteXsFlowHidClient_open_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"AmketteXsFlowHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("The Amkette XS Flow receiver's vendor collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(c.eq(c.get(this,S("link"))?,S("bluetooth")))){let _=c.call(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"setLink")?,U,&[S("bluetooth")])?;}
if c.truth(B(!c.truth(c.get(this,S("listening"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// AmketteXsFlowHidClient_close @ 90
fn v_AmketteXsFlowHidClient_close_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
}}
let _=c.method(this,S("watch"),&[Null])?;
let _={let obj=this;let key=S("stage");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AmketteXsFlowHidClient_startNotifications @ 102
fn v_AmketteXsFlowHidClient_startNotifications_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_24=Cell::new(U);
store(&v_onChange_24,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("watch"),&[{let left=v_onChange_24.get();if left.nil(){Null}else{left}}])?;
return Ok(B(true));
}
Ok(U)
}
// AmketteXsFlowHidClient_watch @ 107
fn v_AmketteXsFlowHidClient_watch_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_26=Cell::new(U);
store(&v_onChange_26,arg(args,0));
{

if c.truth(c.get(this,S("onChange"))?){let _=c.method(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"watchers")?,S("delete"),&[c.get(this,S("onChange"))?])?;}
let _={let obj=this;let key=S("onChange");c.set(obj,key,v_onChange_26.get())?};
if c.truth(v_onChange_26.get()){let _=c.method(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"watchers")?,S("add"),&[v_onChange_26.get()])?;}
}
Ok(U)
}
// AmketteXsFlowHidClient_getDpiOptions @ 114
fn v_AmketteXsFlowHidClient_getDpiOptions_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_28=Vec::new();v_v_28.extend(c.items(c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_DPI_STAGES")?)?);v_v_28}));
}
Ok(U)
}
// AmketteXsFlowHidClient_getPollingRateOptions @ 117
fn v_AmketteXsFlowHidClient_getPollingRateOptions_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// AmketteXsFlowHidClient_readStatus @ 120
fn v_AmketteXsFlowHidClient_readStatus_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bluetooth_31=Cell::new(U);
let v_idle_32=Cell::new(U);
let v_stage_33=Cell::new(U);
let v_statusNote_34=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_bluetooth_31,B(c.eq(c.get(this,S("link"))?,S("bluetooth"))));
store(&v_idle_32,{let left=B(!c.truth(v_bluetooth_31.get()));if c.truth(left){B(c.eq(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"activeLink")?,S("bluetooth")))}else{left}});
store(&v_stage_33,{if c.truth(B(c.eq(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"activeLink")?,c.get(this,S("link"))?))){c.get(this,S("stage"))?}else{Null}});
store(&v_statusNote_34,{if c.truth(v_idle_32.get()){S("The mouse is paired over Bluetooth right now; this receiver is idle until you switch the mouse back to it.")}else{{if c.truth(v_bluetooth_31.get()){S("Read-only. Over Bluetooth the mouse does not report its DPI stage; settings cannot be changed from here.")}else{{if c.truth(B(c.eq(v_stage_33.get(),Null))){S("Read-only. The mouse reports its DPI stage only when its DPI button is pressed; settings cannot be changed from here.")}else{S("Read-only. DPI follows the mouse's DPI button; settings cannot be changed from here.")}}}}}});
return Ok({let v_obj_35=c.obj(&[]);c.set(v_obj_35,S("brand"),S("Amkette"))?;
c.set(v_obj_35,S("name"),S("XS Flow"))?;
c.set(v_obj_35,S("ui"),{let v_obj_36=c.obj(&[]);c.set(v_obj_36,S("family"),S("amkette-xs-flow"))?;
c.set(v_obj_36,S("settingsReady"),B(true))?;
c.set(v_obj_36,S("valuesVerified"),B(false))?;
c.set(v_obj_36,S("hidePollingCard"),B(true))?;
c.set(v_obj_36,S("hideProcessingCard"),B(true))?;
c.set(v_obj_36,S("hideSignalCard"),B(true))?;
c.set(v_obj_36,S("hideSleepCard"),B(true))?;
c.set(v_obj_36,S("hideSingleDpi"),B(true))?;
c.set(v_obj_36,S("defaultDisplayName"),S("XS Flow"))?;
c.set(v_obj_36,S("statusNote"),v_statusNote_34.get())?;
c.copy(v_obj_36,{if c.truth(v_bluetooth_31.get()){c.obj(&[(S("bluetoothBattery"),B(true)),
(S("supersedesReceiver"),B(true))])}else{c.obj(&[])}})?;v_obj_36})?;
c.set(v_obj_35,S("batteryPercent"),Null)?;
c.set(v_obj_35,S("batteryState"),S("Unknown"))?;
c.set(v_obj_35,S("dpi"),{if c.truth(B(c.eq(v_stage_33.get(),Null))){D(0.0)}else{c.get(c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_DPI_STAGES")?,v_stage_33.get())?}})?;
c.set(v_obj_35,S("dpiStages"),c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_DPI_STAGES")?)?);v_v_37}))?;
c.copy(v_obj_35,{if c.truth(B(c.eq(v_stage_33.get(),Null))){c.obj(&[])}else{c.obj(&[(S("activeDpiStage"),v_stage_33.get())])}})?;
c.set(v_obj_35,S("pollingRateHz"),D(0.0))?;
c.set(v_obj_35,S("activeProfile"),Null)?;
c.set(v_obj_35,S("liftOffDistance"),Null)?;
c.set(v_obj_35,S("connectionType"),S("Wireless"))?;
c.set(v_obj_35,S("connectionDetail"),{if c.truth(v_bluetooth_31.get()){S("Bluetooth")}else{{if c.truth(v_idle_32.get()){S("2.4 GHz receiver (idle)")}else{S("2.4 GHz receiver")}}}})?;
c.set(v_obj_35,S("firmware"),c.list(&[]))?;v_obj_35});
}
Ok(U)
}
// callback @ 61
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_40=Cell::new(U);
store(&v_event_40,arg(args,0));
{
let v_body_41=Cell::new(U);
let v_stage_42=Cell::new(U);
let v_linkChanged_43=Cell::new(U);
let v_stageChanged_44=Cell::new(U);
store(&v_body_41,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_40.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_40.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_40.get(),S("data"))?,S("byteLength"))?])?);
store(&v_stage_42,c.call(c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"amketteXsFlowDpiStage")?,U,&[c.get(v_event_40.get(),S("reportId"))?,v_body_41.get()])?);
store(&v_linkChanged_43,B(!c.eq(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"activeLink")?,c.get(this,S("link"))?)));
if c.truth(v_linkChanged_43.get()){let _={let obj=this;let key=S("stage");c.set(obj,key,Null)?};}
store(&v_stageChanged_44,{let left=B(!c.eq(v_stage_42.get(),Null));if c.truth(left){B(!c.eq(v_stage_42.get(),c.get(this,S("stage"))?))}else{left}});
if c.truth(v_stageChanged_44.get()){let _={let obj=this;let key=S("stage");c.set(obj,key,v_stage_42.get())?};}
if c.truth(v_linkChanged_43.get()){let _=c.call(c.load("m_drivers_amkette_xs_flow_hid",super::m_drivers_amkette_xs_flow_hid::init,"setLink")?,U,&[c.get(this,S("link"))?])?;}else{if c.truth(v_stageChanged_44.get()){let _='v_opt_45: {{let recv=this;let meth={let optional=c.get(recv,S("onChange"))?;if optional.nil(){break 'v_opt_45 U;}optional};c.call(meth,recv,&[])?}};}}
}
Ok(U)
}
// AmketteXsFlowHidClient_fields @ 0
fn v_AmketteXsFlowHidClient_fields_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("stage");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onChange");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_39,false,Some(this),&[]))?};
}
Ok(U)
}
