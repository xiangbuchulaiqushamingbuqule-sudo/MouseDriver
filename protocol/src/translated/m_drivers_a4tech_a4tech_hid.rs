// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/a4tech/a4tech-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_a4tech_a4tech_hid","hasConfigCollection",c.func(v_hasConfigCollection_1,false,None,&[]));
c.define("m_drivers_a4tech_a4tech_hid","frame",c.func(v_frame_9,false,None,&[]));
c.define("m_drivers_a4tech_a4tech_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_PRODUCT_IDS")?])?);
c.define("m_drivers_a4tech_a4tech_hid","STATUS_WAIT_MS",D(150.0));
c.define("m_drivers_a4tech_a4tech_hid","STATUS_ATTEMPTS",D(4.0));
c.define("m_drivers_a4tech_a4tech_hid","A4techHidClient",{let class=c.class("A4techHidClient",U,c.func(v_A4techHidClient_fields_81,false,None,&[]),c.func(v_A4techHidClient_constructor_12,false,None,&[]),&[(true,false,"isSupported",c.func(v_A4techHidClient_isSupported_14,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_A4techHidClient_pollIntervalMs_16,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_A4techHidClient_getDpiOptions_17,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_A4techHidClient_getSupportedPollingRates_21,false,None,&[])),
(false,false,"open",c.func(v_A4techHidClient_open_22,true,None,&[])),
(false,false,"close",c.func(v_A4techHidClient_close_23,true,None,&[])),
(false,false,"startNotifications",c.func(v_A4techHidClient_startNotifications_25,true,None,&[])),
(false,false,"reportedCpi",c.func(v_A4techHidClient_reportedCpi_26,false,None,&[])),
(false,false,"getRawStatusReport",c.func(v_A4techHidClient_getRawStatusReport_28,false,None,&[])),
(false,false,"readStatus",c.func(v_A4techHidClient_readStatus_30,true,None,&[])),
(false,false,"setDpi",c.func(v_A4techHidClient_setDpi_36,true,None,&[])),
(false,false,"setPollingRate",c.func(v_A4techHidClient_setPollingRate_45,true,None,&[])),
(false,false,"verifiedInfo",c.func(v_A4techHidClient_verifiedInfo_54,true,None,&[])),
(false,false,"serialize",c.func(v_A4techHidClient_serialize_56,false,None,&[])),
(false,false,"run",c.func(v_A4techHidClient_run_61,false,None,&[])),
(false,false,"write",c.func(v_A4techHidClient_write_64,true,None,&[])),
(false,false,"exchange",c.func(v_A4techHidClient_exchange_66,true,None,&[])),
(false,false,"requestStatus",c.func(v_A4techHidClient_requestStatus_71,true,None,&[])),
(false,false,"requestStatusWithRecovery",c.func(v_A4techHidClient_requestStatusWithRecovery_77,true,None,&[]))]);class});
Ok(U)
}
// callback @ 9
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?)))
}
// callback @ 8
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_4.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}})
}
// callback @ 9
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok(c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"hasConfigCollection")?,U,&[c.get(v_collection_8.get(),S("children"))?])?)
}
// hasConfigCollection @ 7
fn v_hasConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok({let left=c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?;if !c.truth(left){c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// frame @ 12
fn v_frame_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_fields_10=Cell::new(U);
store(&v_fields_10,c.list(args.get(0..).unwrap_or_default()));
{
let v_bytes_11=Cell::new(U);
store(&v_bytes_11,c.new_(c.global("Uint8Array"),&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_LENGTH")?])?);
let _=c.method(v_bytes_11.get(),S("set"),&[c.method(v_fields_10.get(),S("slice"),&[D(0.0),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_LENGTH")?])?])?;
return Ok(v_bytes_11.get());
}
Ok(U)
}
// A4techHidClient_constructor @ 37
fn v_A4techHidClient_constructor_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_13=Cell::new(U);
store(&v_device_13,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_13.get())?};
let _=c.method(v_device_13.get(),S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// A4techHidClient_isSupported @ 41
fn v_A4techHidClient_isSupported_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_15.get(),S("vendorId"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_15.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_15.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// A4techHidClient_pollIntervalMs @ 52
fn v_A4techHidClient_pollIntervalMs_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(0.0));
}
Ok(U)
}
// callback @ 56
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___19=Cell::new(U);
let v_index_20=Cell::new(U);
store(&v___19,arg(args,0));
store(&v_index_20,arg(args,1));
Ok(c.add(D(100.0),D(c.num(v_index_20.get())*c.num(D(100.0)))))
}
// A4techHidClient_getDpiOptions @ 55
fn v_A4techHidClient_getDpiOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(60.0))]),c.func(v_callback_18,false,Some(this),&[])])?);
}
Ok(U)
}
// A4techHidClient_getSupportedPollingRates @ 58
fn v_A4techHidClient_getSupportedPollingRates_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(1000.0),D(2000.0)]));
}
Ok(U)
}
// A4techHidClient_open @ 61
fn v_A4techHidClient_open_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"A4techHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("A4Tech configuration collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 70
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// A4techHidClient_close @ 68
fn v_A4techHidClient_close_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("serialize"),&[c.func(v_callback_24,true,Some(this),&[])])?)?;
}
Ok(U)
}
// A4techHidClient_startNotifications @ 75
fn v_A4techHidClient_startNotifications_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// A4techHidClient_reportedCpi @ 79
fn v_A4techHidClient_reportedCpi_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_27=Cell::new(U);
store(&v_status_27,arg(args,0));
{

return Ok(D(c.num(D(c.num(c.add(c.get(v_status_27.get(),S("code"))?,D(1.0)))*c.num(D(44.0))))-c.num(D(22.0))));
}
Ok(U)
}
// A4techHidClient_getRawStatusReport @ 83
fn v_A4techHidClient_getRawStatusReport_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_29: {{let recv=c.get(this,S("latestStatus"))?;if recv.nil(){break 'v_opt_29 U;}c.method(recv,S("slice"),&[])?}};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 87
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_32=Cell::new(U);
let v_status_33=Cell::new(U);
let v_rate_34=Cell::new(U);
let v_cpi_35=Cell::new(U);
store(&v_info_32,c.wait(c.method(this,S("verifiedInfo"),&[])?)?);
store(&v_status_33,c.wait(c.method(this,S("requestStatusWithRecovery"),&[c.get(this,S("lastKnownStatus"))?])?)?);
if c.truth(B(!c.truth(v_status_33.get()))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse did not answer the status request.")])?);}
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,v_status_33.get())?};
store(&v_rate_34,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techR36UltraPollingRate")?,U,&[c.get(v_status_33.get(),S("pollingCode"))?])?);
if c.truth(B(c.eq(v_rate_34.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown A4Tech polling code 0x"),c.method(c.get(v_status_33.get(),S("pollingCode"))?,S("toString"),&[D(16.0)])?,S(".")])])?);}
store(&v_cpi_35,c.method(this,S("reportedCpi"),&[v_status_33.get()])?);
return Ok(c.obj(&[(S("brand"),S("A4Tech")),
(S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("A4Tech Bloody mouse")}else{left}}),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_cpi_35.get()),
(S("pollingRateHz"),v_rate_34.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),c.get(v_status_33.get(),S("level"))?),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("firmware"),c.list(&[c.method(c.method(c.get(v_info_32.get(),S("firmware"))?,S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?])),
(S("liftOffDistance"),Null),
(S("ui"),c.literal("{\"family\":\"a4tech\",\"hideLodLow\":false,\"hideSignalCard\":true,\"hideSleepCard\":true,\"forceShowBattery\":false,\"hideSingleDpi\":false,\"statusNote\":\"Battery and lighting have no confirmed command on this firmware.\",\"pollingNote\":\"1000 Hz or 2000 Hz, set by the receiver.\",\"defaultDisplayName\":\"A4Tech Bloody mouse\"}")?)]));
}
Ok(U)
}
// A4techHidClient_readStatus @ 86
fn v_A4techHidClient_readStatus_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_31,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 135
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_37=caps[0];


{
let v_preset_39=Cell::new(U);
let v_status_40=Cell::new(U);
let v_hz_41=Cell::new(U);
let v_rate_42=Cell::new(U);
let v_confirmed_43=Cell::new(U);
store(&v_preset_39,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techLinkedPreset")?,U,&[c.val(v_dpi_37)])?);
let _=c.wait(c.method(this,S("verifiedInfo"),&[])?)?;
store(&v_status_40,c.wait(c.method(this,S("requestStatusWithRecovery"),&[c.get(this,S("lastKnownStatus"))?])?)?);
if c.truth(B(!c.truth(v_status_40.get()))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse did not answer the status request.")])?);}
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,v_status_40.get())?};
store(&v_hz_41,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techR36UltraPollingRate")?,U,&[c.get(v_status_40.get(),S("pollingCode"))?])?);
store(&v_rate_42,{if c.truth(B(c.eq(v_hz_41.get(),Null))){Null}else{c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techR36UltraPollingCode")?,U,&[v_hz_41.get()])?}});
if c.truth(B(c.eq(v_rate_42.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse reports no known polling rate.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&{let mut v_v_44=Vec::new();v_v_44.push(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?);v_v_44.push(c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("sensitivity"))?);v_v_44.extend(c.items(c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techSensitivityRequest")?,U,&[c.get(v_status_40.get(),S("levelCount"))?,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techRequestLevel")?,U,&[v_status_40.get()])?,v_preset_39.get(),v_rate_42.get()])?)?);v_v_44})?])?)?;
store(&v_confirmed_43,c.wait(c.method(this,S("requestStatus"),&[])?)?);
if c.truth(B(!c.truth(v_confirmed_43.get()))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse did not confirm the DPI change.")])?);}
if c.truth(B(!c.eq(c.get(v_confirmed_43.get(),S("code"))?,c.get(v_preset_39.get(),S("code"))?))){{

return Err(c.new_(c.global("Error"),&[S("A4Tech DPI write did not persist.")])?);
}}
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,v_confirmed_43.get())?};
return Ok(c.method(this,S("reportedCpi"),&[v_confirmed_43.get()])?);
}
Ok(U)
}
// A4techHidClient_setDpi @ 131
fn v_A4techHidClient_setDpi_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_37=c.slot(U);
c.assign(v_dpi_37,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_dpi_37)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_37),D(100.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_37),D(6000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A4Tech DPI must be an integer in 100..6000.")])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_38,true,Some(this),&[v_dpi_37])])?);
}
Ok(U)
}
// callback @ 162
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_47=caps[0];
let v_rate_46=caps[1];


{
let v_status_49=Cell::new(U);
let v_preset_50=Cell::new(U);
let v_confirmed_51=Cell::new(U);
let v_measured_52=Cell::new(U);
let _=c.wait(c.method(this,S("verifiedInfo"),&[])?)?;
store(&v_status_49,c.wait(c.method(this,S("requestStatusWithRecovery"),&[c.get(this,S("lastKnownStatus"))?])?)?);
if c.truth(B(!c.truth(v_status_49.get()))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse did not answer the status request.")])?);}
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,v_status_49.get())?};
store(&v_preset_50,c.obj(&[(S("scaleX"),c.get(v_status_49.get(),S("scaleX"))?),
(S("scaleY"),c.get(v_status_49.get(),S("scaleY"))?),
(S("code"),c.get(v_status_49.get(),S("code"))?)]));
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&{let mut v_v_53=Vec::new();v_v_53.push(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?);v_v_53.push(c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("sensitivity"))?);v_v_53.extend(c.items(c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techSensitivityRequest")?,U,&[c.get(v_status_49.get(),S("levelCount"))?,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techRequestLevel")?,U,&[v_status_49.get()])?,v_preset_50.get(),c.val(v_code_47)])?)?);v_v_53})?])?)?;
store(&v_confirmed_51,c.wait(c.method(this,S("requestStatus"),&[])?)?);
if c.truth(B(!c.truth(v_confirmed_51.get()))){return Err(c.new_(c.global("Error"),&[S("The A4Tech mouse did not confirm the polling change.")])?);}
store(&v_measured_52,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techR36UltraPollingRate")?,U,&[c.get(v_confirmed_51.get(),S("pollingCode"))?])?);
if c.truth(B(!c.eq(v_measured_52.get(),c.val(v_rate_46)))){return Err(c.new_(c.global("Error"),&[S("A4Tech polling-rate write did not persist.")])?);}
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,v_confirmed_51.get())?};
return Ok(v_measured_52.get());
}
Ok(U)
}
// A4techHidClient_setPollingRate @ 158
fn v_A4techHidClient_setPollingRate_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_46=c.slot(U);
c.assign(v_rate_46,arg(args,0));
{
let v_code_47=c.slot(U);
c.assign(v_code_47,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techR36UltraPollingCode")?,U,&[c.val(v_rate_46)])?);
if c.truth(B(c.eq(c.val(v_code_47),Null))){return Err(c.new_(c.global("RangeError"),&[S("This A4Tech connection supports 1000 Hz and 2000 Hz.")])?);}
return Ok(c.method(this,S("run"),&[c.func(v_callback_48,true,Some(this),&[v_code_47,v_rate_46])])?);
}
Ok(U)
}
// A4techHidClient_verifiedInfo @ 203
fn v_A4techHidClient_verifiedInfo_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_55=Cell::new(U);
store(&v_info_55,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techParseInfo")?,U,&[c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("info"))?])?)?])?);
if c.truth(B(!c.eq(c.get(v_info_55.get(),S("family"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_R36_ULTRA_FAMILY")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unverified A4Tech configuration family 0x"),c.method(c.get(v_info_55.get(),S("family"))?,S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_info_55.get());
}
Ok(U)
}
// callback @ 212
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 212
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// A4techHidClient_serialize @ 210
fn v_A4techHidClient_serialize_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_57=Cell::new(U);
store(&v_action_57,arg(args,0));
{
let v_task_58=Cell::new(U);
store(&v_task_58,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_57.get(),v_action_57.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_task_58.get(),S("then"),&[c.func(v_callback_59,false,Some(this),&[]),c.func(v_callback_60,false,Some(this),&[])])?)?};
return Ok(v_task_58.get());
}
Ok(U)
}
// callback @ 216
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_62=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.call(c.val(v_action_62),U,&[])?);
}
Ok(U)
}
// A4techHidClient_run @ 215
fn v_A4techHidClient_run_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_62=c.slot(U);
c.assign(v_action_62,arg(args,0));
{

return Ok(c.method(this,S("serialize"),&[c.func(v_callback_63,true,Some(this),&[v_action_62])])?);
}
Ok(U)
}
// A4techHidClient_write @ 221
fn v_A4techHidClient_write_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_65=Cell::new(U);
store(&v_bytes_65,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?,c.method(v_bytes_65.get(),S("slice"),&[D(1.0),c.add(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_PAYLOAD_LENGTH")?,D(1.0))])?])?)?;
}
Ok(U)
}
// A4techHidClient_exchange @ 231
fn v_A4techHidClient_exchange_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_67=Cell::new(U);
store(&v_opcode_67,arg(args,0));
{
let v_reply_68=Cell::new(U);
let v_payload_69=Cell::new(U);
let v_full_70=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?,v_opcode_67.get()])?])?)?;
store(&v_reply_68,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?])?)?);
store(&v_payload_69,c.new_(c.global("Uint8Array"),&[c.get(v_reply_68.get(),S("buffer"))?,c.get(v_reply_68.get(),S("byteOffset"))?,c.get(v_reply_68.get(),S("byteLength"))?])?);
if c.truth(B(c.eq(c.get(v_payload_69.get(),D(0.0))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))){return Ok(v_payload_69.get());}
store(&v_full_70,c.new_(c.global("Uint8Array"),&[c.add(D(1.0),c.get(v_payload_69.get(),S("length"))?)])?);
let _={let obj=v_full_70.get();let key=D(0.0);c.set(obj,key,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?)?};
let _=c.method(v_full_70.get(),S("set"),&[v_payload_69.get(),D(1.0)])?;
return Ok(v_full_70.get());
}
Ok(U)
}
// callback @ 253
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_76=Cell::new(U);
store(&v_resolve_76,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_76.get(),c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"STATUS_WAIT_MS")?])?)
}
// A4techHidClient_requestStatus @ 247
fn v_A4techHidClient_requestStatus_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("latestStatus");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?,c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("statusReporting"))?,D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(1.0)])?])?)?;
{let result=(||->Result<Flow,V>{{

{let v_attempt_73=Cell::new(U);store(&v_attempt_73,D(0.0));'v_loop_72: while c.truth(B(c.cmp(v_attempt_73.get(),c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"STATUS_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_72_next: {{
let v_parsed_74=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?,c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("status"))?])?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_75,false,Some(this),&[])])?)?;
store(&v_parsed_74,{if c.truth(c.get(this,S("latestStatus"))?){c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techParseStatus")?,U,&[c.get(this,S("latestStatus"))?])?}else{Null}});
if c.truth(v_parsed_74.get()){return Ok(Flow::Return(v_parsed_74.get()));}
}}let _={let old=v_attempt_73.get();let new=c.add(old,D(1.0));store(&v_attempt_73,new);new};}}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&[c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?,c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("statusReporting"))?])?])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// A4techHidClient_requestStatusWithRecovery @ 274
fn v_A4techHidClient_requestStatusWithRecovery_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_known_78=Cell::new(U);
store(&v_known_78,arg(args,0));
{
let v_status_79=Cell::new(U);
store(&v_status_79,c.wait(c.method(this,S("requestStatus"),&[])?)?);
if c.truth(v_status_79.get()){return Ok(v_status_79.get());}
if c.truth(B(!c.truth(v_known_78.get()))){return Ok(Null);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_drivers_a4tech_a4tech_hid",super::m_drivers_a4tech_a4tech_hid::init,"frame")?,U,&{let mut v_v_80=Vec::new();v_v_80.push(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?);v_v_80.push(c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("sensitivity"))?);v_v_80.extend(c.items(c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techSensitivityRequest")?,U,&[c.get(v_known_78.get(),S("levelCount"))?,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techRequestLevel")?,U,&[v_known_78.get()])?,v_known_78.get(),c.get(v_known_78.get(),S("pollingCode"))?])?)?);v_v_80})?])?)?;
return Ok(c.method(this,S("requestStatus"),&[])?);
}
Ok(U)
}
// callback @ 185
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_83=Cell::new(U);
store(&v_event_83,arg(args,0));
{
let v_data_84=Cell::new(U);
let v_full_85=Cell::new(U);
store(&v_data_84,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_83.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_83.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_83.get(),S("data"))?,S("byteLength"))?])?);
store(&v_full_85,U);
if c.truth(B(c.eq(c.get(v_event_83.get(),S("reportId"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))){{

let _={store(&v_full_85,c.new_(c.global("Uint8Array"),&[c.add(D(1.0),c.get(v_data_84.get(),S("length"))?)])?)};
let _={let obj=v_full_85.get();let key=D(0.0);c.set(obj,key,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?)?};
let _=c.method(v_full_85.get(),S("set"),&[v_data_84.get(),D(1.0)])?;
}}else{if c.truth(B(c.eq(c.get(v_data_84.get(),D(0.0))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))){{

let _={store(&v_full_85,c.method(v_data_84.get(),S("slice"),&[])?)};
}}else{{

return Ok(U);
}}}
if c.truth(c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techParseStatus")?,U,&[v_full_85.get()])?){let _={let obj=this;let key=S("latestStatus");c.set(obj,key,v_full_85.get())?};}
}
Ok(U)
}
// A4techHidClient_fields @ 0
fn v_A4techHidClient_fields_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("latestStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastKnownStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_82,false,Some(this),&[]))?};
}
Ok(U)
}
