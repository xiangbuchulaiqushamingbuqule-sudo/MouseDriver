// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/delux/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_delux_hid","declaresFeatureReport",c.func(v_declaresFeatureReport_1,false,None,&[]));
c.define("m_drivers_delux_hid","exposesConfigChannel",c.func(v_exposesConfigChannel_8,false,None,&[]));
c.define("m_drivers_delux_hid","declaresAnyReport",c.func(v_declaresAnyReport_12,false,None,&[]));
c.define("m_drivers_delux_hid","rebuiltConfigChannel",c.func(v_rebuiltConfigChannel_14,false,None,&[]));
c.define("m_drivers_delux_hid","resetDeluxDpiState",c.func(v_resetDeluxDpiState_18,false,None,&[]));
c.define("m_drivers_delux_hid","dpiStateFor",c.func(v_dpiStateFor_20,false,None,&[]));
c.define("m_drivers_delux_hid","resetDeluxRuntimeState",c.func(v_resetDeluxRuntimeState_24,false,None,&[]));
c.define("m_drivers_delux_hid","runtimeFor",c.func(v_runtimeFor_26,false,None,&[]));
c.define("m_drivers_delux_hid","POLLING_REPORT_ID",D(6.0));
c.define("m_drivers_delux_hid","DELUX_POLLING_RATES_1D57",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)])]));
c.define("m_drivers_delux_hid","CMD_DELAY_MS",D(300.0));
c.define("m_drivers_delux_hid","CONFIG_USAGE_PAGE",D(11.0));
c.define("m_drivers_delux_hid","dpiStates",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_delux_hid","CACHED_BATTERY_MAX_AGE_MS",D(c.num(D(10.0))*c.num(D(60000.0))));
c.define("m_drivers_delux_hid","FRESH_BATTERY_MS",D(30000.0));
c.define("m_drivers_delux_hid","BATTERY_WAIT_MS",D(2500.0));
c.define("m_drivers_delux_hid","runtimeStates",c.new_(c.global("Map"),&[])?);
c.define("m_drivers_delux_hid","DeluxHidClient",{let class=c.class("DeluxHidClient",U,c.func(v_DeluxHidClient_fields_117,false,None,&[]),c.func(v_DeluxHidClient_constructor_29,false,None,&[]),&[(true,false,"isSupported",c.func(v_DeluxHidClient_isSupported_31,false,None,&[])),
(false,true,"nativeConfig",c.func(v_DeluxHidClient_nativeConfig_35,false,None,&[])),
(false,true,"settingsReachable",c.func(v_DeluxHidClient_settingsReachable_36,false,None,&[])),
(false,false,"displayName",c.func(v_DeluxHidClient_displayName_37,false,None,&[])),
(false,false,"deviceBrand",c.func(v_DeluxHidClient_deviceBrand_41,false,None,&[])),
(false,false,"isWireless",c.func(v_DeluxHidClient_isWireless_42,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_DeluxHidClient_getSupportedPollingRates_43,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_DeluxHidClient_getDpiOptions_45,false,None,&[])),
(false,false,"open",c.func(v_DeluxHidClient_open_47,true,None,&[])),
(false,false,"close",c.func(v_DeluxHidClient_close_48,true,None,&[])),
(false,false,"startNotifications",c.func(v_DeluxHidClient_startNotifications_49,true,None,&[])),
(false,false,"startListening",c.func(v_DeluxHidClient_startListening_51,false,None,&[])),
(false,false,"stopListening",c.func(v_DeluxHidClient_stopListening_52,false,None,&[])),
(false,false,"run",c.func(v_DeluxHidClient_run_53,false,None,&[])),
(false,false,"delay",c.func(v_DeluxHidClient_delay_57,false,None,&[])),
(false,false,"readStatus",c.func(v_DeluxHidClient_readStatus_61,true,None,&[])),
(false,false,"setPollingRate",c.func(v_DeluxHidClient_setPollingRate_71,true,None,&[])),
(false,false,"setDpi",c.func(v_DeluxHidClient_setDpi_81,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_DeluxHidClient_setActiveDpiStage_86,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_DeluxHidClient_setDpiStageValue_90,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_DeluxHidClient_setAngleSnapping_97,true,None,&[])),
(false,false,"setRippleControl",c.func(v_DeluxHidClient_setRippleControl_101,true,None,&[])),
(false,false,"readDpiState",c.func(v_DeluxHidClient_readDpiState_105,true,None,&[])),
(false,false,"writeDpiTable",c.func(v_DeluxHidClient_writeDpiTable_112,true,None,&[]))]);class});
Ok(U)
}
// callback @ 11
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_report_5=Cell::new(U);
store(&v_report_5,arg(args,0));
Ok(B(c.eq(c.get(v_report_5.get(),S("reportId"))?,c.val(v_reportId_3))))
}
// callback @ 13
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_child_7=Cell::new(U);
store(&v_child_7,arg(args,0));
Ok(c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"declaresFeatureReport")?,U,&[v_child_7.get(),c.val(v_reportId_3)])?)
}
// declaresFeatureReport @ 10
fn v_declaresFeatureReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_2=Cell::new(U);
let v_reportId_3=c.slot(U);
store(&v_collection_2,arg(args,0));
c.assign(v_reportId_3,arg(args,1));
{

if c.truth(c.method(c.get(v_collection_2.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_4,false,Some(this),&[v_reportId_3])])?){return Ok(B(true));}
return Ok(c.method(c.get(v_collection_2.get(),S("children"))?,S("some"),&[c.func(v_callback_6,false,Some(this),&[v_reportId_3])])?);
}
Ok(U)
}
// callback @ 21
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left=c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"declaresFeatureReport")?,U,&[v_collection_11.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?])?;if c.truth(left){c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"declaresFeatureReport")?,U,&[v_collection_11.get(),c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"POLLING_REPORT_ID")?])?}else{left}})
}
// exposesConfigChannel @ 20
fn v_exposesConfigChannel_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

return Ok(c.method(c.get(v_device_9.get(),S("collections"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?);
}
Ok(U)
}
// declaresAnyReport @ 25
fn v_declaresAnyReport_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
{

return Ok({let left={let left={let left=B(c.cmp(c.get(c.get(v_collection_13.get(),S("inputReports"))?,S("length"))?,D(0.0))>0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_13.get(),S("outputReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_13.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.method(c.get(v_collection_13.get(),S("children"))?,S("some"),&[c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"declaresAnyReport")?])?}else{left}});
}
Ok(U)
}
// callback @ 40
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_17=Cell::new(U);
store(&v_collection_17,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_17.get(),S("usagePage"))?,c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"CONFIG_USAGE_PAGE")?));if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"declaresAnyReport")?,U,&[v_collection_17.get()])?))}else{left}})
}
// rebuiltConfigChannel @ 39
fn v_rebuiltConfigChannel_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok(c.method(c.get(v_device_15.get(),S("collections"))?,S("some"),&[c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// resetDeluxDpiState @ 43
fn v_resetDeluxDpiState_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_19=Cell::new(U);
store(&v_productId_19,arg(args,0));
{

if c.truth(B(!c.eq(v_productId_19.get(),U))){{

let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStates")?,S("delete"),&[v_productId_19.get()])?;
}}else{{

let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStates")?,S("clear"),&[])?;
}}
}
Ok(U)
}
// dpiStateFor @ 51
fn v_dpiStateFor_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_21=Cell::new(U);
store(&v_productId_21,arg(args,0));
{
let v_state_22=Cell::new(U);
store(&v_state_22,c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStates")?,S("get"),&[v_productId_21.get()])?);
if c.truth(B(!c.truth(v_state_22.get()))){{

let _={store(&v_state_22,c.obj(&[(S("stages"),c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_STAGES")?)?);v_v_23})),
(S("activeStage"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_ACTIVE")?),
(S("angleSnap"),B(false)),
(S("rippleControl"),B(true))]))};
let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStates")?,S("set"),&[v_productId_21.get(),v_state_22.get()])?;
}}
return Ok(v_state_22.get());
}
Ok(U)
}
// resetDeluxRuntimeState @ 68
fn v_resetDeluxRuntimeState_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_25=Cell::new(U);
store(&v_productId_25,arg(args,0));
{

if c.truth(B(!c.eq(v_productId_25.get(),U))){{

let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeStates")?,S("delete"),&[v_productId_25.get()])?;
}}else{{

let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeStates")?,S("clear"),&[])?;
}}
}
Ok(U)
}
// runtimeFor @ 76
fn v_runtimeFor_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_27=Cell::new(U);
store(&v_productId_27,arg(args,0));
{
let v_state_28=Cell::new(U);
store(&v_state_28,c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeStates")?,S("get"),&[v_productId_27.get()])?);
if c.truth(B(!c.truth(v_state_28.get()))){{

let _={store(&v_state_28,c.obj(&[(S("pollingRateHz"),D(1000.0)),
(S("batteryPercent"),Null),
(S("batteryAt"),D(0.0))]))};
let _=c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeStates")?,S("set"),&[v_productId_27.get(),v_state_28.get()])?;
}}
return Ok(v_state_28.get());
}
Ok(U)
}
// DeluxHidClient_constructor @ 89
fn v_DeluxHidClient_constructor_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_30=Cell::new(U);
store(&v_device_30,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_30.get())?};
}
Ok(U)
}
// callback @ 107
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_34=Cell::new(U);
store(&v_collection_34,arg(args,0));
Ok(B(c.eq(c.get(v_collection_34.get(),S("usagePage"))?,D(12.0))))
}
// DeluxHidClient_isSupported @ 92
fn v_DeluxHidClient_isSupported_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_32=Cell::new(U);
store(&v_device_32,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_32.get(),S("vendorId"))?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_OEM_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(c.method(c.load("m_delux_index",super::m_delux_index::init,"DELUX_UNBRANDED_PRODUCT_IDS")?,S("has"),&[c.get(v_device_32.get(),S("productId"))?])?){{

return Ok({let left={let left=B(c.eq(c.get(c.get(v_device_32.get(),S("collections"))?,S("length"))?,D(0.0)));if !c.truth(left){c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"exposesConfigChannel")?,U,&[v_device_32.get()])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"rebuiltConfigChannel")?,U,&[v_device_32.get()])?}else{left}});
}}
if c.truth({let left=B(!c.truth(c.method(c.load("m_delux_index",super::m_delux_index::init,"DELUX_PRODUCT_IDS")?,S("has"),&[c.get(v_device_32.get(),S("productId"))?])?));if !c.truth(left){B(!c.truth(c.method(c.pattern("\\bdelux\\b","i"),S("test"),&[{let left=c.get(v_device_32.get(),S("productName"))?;if !c.truth(left){S("")}else{left}}])?))}else{left}}){{

return Ok(B(false));
}}
if c.truth(B(c.eq(c.get(c.get(v_device_32.get(),S("collections"))?,S("length"))?,D(0.0)))){return Ok(B(true));}
return Ok({let left=B(c.eq(c.get(v_device_32.get(),S("productId"))?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRELESS_PID")?));if c.truth(left){c.method(c.get(v_device_32.get(),S("collections"))?,S("some"),&[c.func(v_callback_33,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// DeluxHidClient_nativeConfig @ 109
fn v_DeluxHidClient_nativeConfig_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(c.get(this,S("device"))?,S("collections"))?,S("length"))?,D(0.0))));
}
Ok(U)
}
// DeluxHidClient_settingsReachable @ 119
fn v_DeluxHidClient_settingsReachable_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("nativeConfig"))?;if !c.truth(left){{let left=c.method(c.load("m_delux_index",super::m_delux_index::init,"DELUX_UNBRANDED_PRODUCT_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if c.truth(left){{let left=c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"exposesConfigChannel")?,U,&[c.get(this,S("device"))?])?;if !c.truth(left){c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"rebuiltConfigChannel")?,U,&[c.get(this,S("device"))?])?}else{left}}}else{left}}}else{left}});
}
Ok(U)
}
// DeluxHidClient_displayName @ 124
fn v_DeluxHidClient_displayName_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_fromMap_38=Cell::new(U);
let v_name_39=Cell::new(U);
store(&v_fromMap_38,c.method(c.load("m_delux_index",super::m_delux_index::init,"DELUX_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(v_fromMap_38.get()){return Ok(v_fromMap_38.get());}
store(&v_name_39,'v_opt_40: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_40 U;}c.method(recv,S("trim"),&[])?}});
if c.truth({let left=B(!c.truth(v_name_39.get()));if !c.truth(left){B(c.eq(v_name_39.get(),S("2.4G Wireless Device")))}else{left}}){{

return Ok(S("Delux M800 Mini"));
}}
return Ok({if c.truth(c.method(c.pattern("^delux","i"),S("test"),&[v_name_39.get()])?){v_name_39.get()}else{c.concat(&[S("Delux "),v_name_39.get(),S("")])}});
}
Ok(U)
}
// DeluxHidClient_deviceBrand @ 134
fn v_DeluxHidClient_deviceBrand_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Delux"));
}
Ok(U)
}
// DeluxHidClient_isWireless @ 137
fn v_DeluxHidClient_isWireless_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRELESS_PID")?));if !c.truth(left){c.method(c.pattern("receiver|dongle|wireless|2\\.4g","i"),S("test"),&[{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("")}else{left}}])?}else{left}});
}
Ok(U)
}
// DeluxHidClient_getSupportedPollingRates @ 141
fn v_DeluxHidClient_getSupportedPollingRates_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.load("m_delux_index",super::m_delux_index::init,"DELUX_POLLING_RATES")?)?);v_v_44}));
}
Ok(U)
}
// DeluxHidClient_getDpiOptions @ 144
fn v_DeluxHidClient_getDpiOptions_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_VALUES")?)?);v_v_46}));
}
Ok(U)
}
// DeluxHidClient_open @ 149
fn v_DeluxHidClient_open_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}}
let _=c.method(this,S("startListening"),&[])?;
}
Ok(U)
}
// DeluxHidClient_close @ 155
fn v_DeluxHidClient_close_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("stopListening"),&[])?;
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;
}}
}
Ok(U)
}
// DeluxHidClient_startNotifications @ 162
fn v_DeluxHidClient_startNotifications_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_50=Cell::new(U);
store(&v__onChange_50,arg(args,0));
{

let _=c.method(this,S("startListening"),&[])?;
return Ok(B(false));
}
Ok(U)
}
// DeluxHidClient_startListening @ 185
fn v_DeluxHidClient_startListening_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){return Ok(U);}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// DeluxHidClient_stopListening @ 191
fn v_DeluxHidClient_stopListening_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("listening"))?))){return Ok(U);}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 199
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// DeluxHidClient_run @ 197
fn v_DeluxHidClient_run_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_54=Cell::new(U);
store(&v_action_54,arg(args,0));
{
let v_result_55=Cell::new(U);
store(&v_result_55,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_54.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_55.get(),S("catch"),&[c.func(v_callback_56,false,Some(this),&[])])?)?};
return Ok(v_result_55.get());
}
Ok(U)
}
// callback @ 203
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_58=caps[0];
let v_resolve_60=Cell::new(U);
store(&v_resolve_60,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_60.get(),c.val(v_ms_58)])?)
}
// DeluxHidClient_delay @ 202
fn v_DeluxHidClient_delay_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_58=c.slot(U);
c.assign(v_ms_58,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_59,false,Some(this),&[v_ms_58])])?);
}
Ok(U)
}
// DeluxHidClient_readStatus @ 205
fn v_DeluxHidClient_readStatus_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpiState_62=Cell::new(U);
let v_runtime_63=Cell::new(U);
let v_start_64=Cell::new(U);
let v_battery_65=Cell::new(U);
let v_dpi_66=Cell::new(U);
let v_status_67=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_dpiState_62,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth({let left=c.get(this,S("nativeConfig"))?;if c.truth(left){c.method(this,S("isWireless"),&[])?}else{left}}){{

let _=c.wait(c.method(this,S("readDpiState"),&[])?)?;
}}
store(&v_runtime_63,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_start_64,c.method(c.global("Date"),S("now"),&[])?);
if c.truth({let left={let left={let left=c.method(this,S("isWireless"),&[])?;if c.truth(left){B(c.eq(c.get(this,S("lastStatus"))?,Null))}else{left}};if c.truth(left){B(!c.eq(c.get(v_runtime_63.get(),S("batteryPercent"))?,Null))}else{left}};if c.truth(left){B(c.cmp(D(c.num(v_start_64.get())-c.num(c.get(v_runtime_63.get(),S("batteryAt"))?)),c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"FRESH_BATTERY_MS")?)>=0.0)}else{left}}){{

{let v_waited_69=Cell::new(U);store(&v_waited_69,D(0.0));'v_loop_68: while c.truth({let left=B(c.cmp(v_waited_69.get(),c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"BATTERY_WAIT_MS")?)<0.0);if c.truth(left){B(c.cmp(c.get(v_runtime_63.get(),S("batteryAt"))?,v_start_64.get())<0.0)}else{left}}){c.step()?;'v_loop_68_next: {let _=c.wait(c.method(this,S("delay"),&[D(100.0)])?)?;}let _={let old=v_waited_69.get();let new=c.add(old,D(100.0));store(&v_waited_69,new);new};}}
}}
store(&v_battery_65,{if c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(v_runtime_63.get(),S("batteryAt"))?)),c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"CACHED_BATTERY_MAX_AGE_MS")?)<0.0)){c.get(v_runtime_63.get(),S("batteryPercent"))?}else{Null}});
store(&v_dpi_66,{let left=c.get(c.get(v_dpiState_62.get(),S("stages"))?,D(c.num(c.get(v_dpiState_62.get(),S("activeStage"))?)-c.num(D(1.0))))?;if left.nil(){D(1600.0)}else{left}});
store(&v_status_67,c.obj(&[(S("brand"),S("Delux")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("delux")),
(S("settingsReady"),c.get(this,S("settingsReachable"))?),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("forceShowBattery"),c.method(this,S("isWireless"),&[])?),
(S("statusNote"),{if c.truth(c.get(this,S("settingsReachable"))?){U}else{S("Status only: this mouse's settings channel is not reachable from a browser and needs a native driver.")}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MIN")?),
(S("maxDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MAX")?),
(S("stepDpi"),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STEP")?)]))])),
(S("batteryPercent"),v_battery_65.get()),
(S("batteryState"),{if c.truth(B(!c.eq(v_battery_65.get(),Null))){S("Discharging")}else{S("Unknown")}}),
(S("dpi"),v_dpi_66.get()),
(S("dpiStages"),c.list(&{let mut v_v_70=Vec::new();v_v_70.extend(c.items(c.get(v_dpiState_62.get(),S("stages"))?)?);v_v_70})),
(S("activeDpiStage"),D(c.num(c.get(v_dpiState_62.get(),S("activeStage"))?)-c.num(D(1.0)))),
(S("angleSnapping"),c.get(v_dpiState_62.get(),S("angleSnap"))?),
(S("rippleControl"),c.get(v_dpiState_62.get(),S("rippleControl"))?),
(S("pollingRateHz"),c.get(v_runtime_63.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(c.method(this,S("isWireless"),&[])?){S("Wireless")}else{S("Wired")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_status_67.get())?};
return Ok(v_status_67.get());
}
Ok(U)
}
// callback @ 258
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_72=caps[0];
let v_hz_77=Cell::new(U);
let v_v_78=arg(args,0);store(&v_hz_77,c.get(v_v_78,D(1.0))?);
Ok(B(c.eq(v_hz_77.get(),c.val(v_pollingRateHz_72))))
}
// callback @ 264
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_75=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"POLLING_REPORT_ID")?,c.val(v_data_75)])?)
}
// DeluxHidClient_setPollingRate @ 256
fn v_DeluxHidClient_setPollingRate_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_72=c.slot(U);
c.assign(v_pollingRateHz_72,arg(args,0));
{
let v_entry_73=Cell::new(U);
let v_rateByte_74=Cell::new(U);
let v_data_75=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_entry_73,c.method(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"DELUX_POLLING_RATES_1D57")?,S("find"),&[c.func(v_callback_76,false,Some(this),&[v_pollingRateHz_72])])?);
if c.truth(B(!c.truth(v_entry_73.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_72),S(" Hz.")])])?);
}}
store(&v_rateByte_74,c.get(v_entry_73.get(),D(0.0))?);
c.assign(v_data_75,c.new_(c.global("Uint8Array"),&[c.list(&[D(9.0),D(1.0),v_rateByte_74.get(),D((c.int(D(c.num(D(255.0))-c.num(v_rateByte_74.get())))&c.int(D(255.0)))as f64),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_79,false,Some(this),&[v_data_75])])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"CMD_DELAY_MS")?])?)?;
let _={let obj=c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;let key=S("pollingRateHz");c.set(obj,key,c.val(v_pollingRateHz_72))?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_80=c.obj(&[]);c.copy(v_obj_80,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_80,S("pollingRateHz"),c.val(v_pollingRateHz_72))?;v_obj_80})?};
}}
return Ok(c.val(v_pollingRateHz_72));
}
Ok(U)
}
// DeluxHidClient_setDpi @ 272
fn v_DeluxHidClient_setDpi_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_82=Cell::new(U);
store(&v_dpi_82,arg(args,0));
{
let v_state_83=Cell::new(U);
let v_value_84=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_83,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_value_84,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"nearestX11Dpi")?,U,&[v_dpi_82.get()])?);
let _={let obj=c.get(v_state_83.get(),S("stages"))?;let key=D(c.num(c.get(v_state_83.get(),S("activeStage"))?)-c.num(D(1.0)));c.set(obj,key,v_value_84.get())?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_85=c.obj(&[]);c.copy(v_obj_85,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_85,S("dpi"),v_value_84.get())?;v_obj_85})?};
}}
return Ok(v_value_84.get());
}
Ok(U)
}
// DeluxHidClient_setActiveDpiStage @ 283
fn v_DeluxHidClient_setActiveDpiStage_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_87=Cell::new(U);
store(&v_stage_87,arg(args,0));
{
let v_state_88=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_87.get()])?));if !c.truth(left){B(c.cmp(v_stage_87.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_87.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(v_stage_87.get(),D(1.0)),S(".")])])?);
}}
store(&v_state_88,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_state_88.get();let key=S("activeStage");c.set(obj,key,c.add(v_stage_87.get(),D(1.0)))?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_89=c.obj(&[]);c.copy(v_obj_89,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_89,S("dpi"),{let left=c.get(c.get(v_state_88.get(),S("stages"))?,v_stage_87.get())?;if left.nil(){c.get(c.get(this,S("lastStatus"))?,S("dpi"))?}else{left}})?;
c.set(v_obj_89,S("activeDpiStage"),v_stage_87.get())?;v_obj_89})?};
}}
return Ok(v_stage_87.get());
}
Ok(U)
}
// DeluxHidClient_setDpiStageValue @ 300
fn v_DeluxHidClient_setDpiStageValue_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_91=Cell::new(U);
let v_dpi_92=Cell::new(U);
store(&v_stage_91,arg(args,0));
store(&v_dpi_92,arg(args,1));
{
let v_state_93=Cell::new(U);
let v_value_94=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_91.get()])?));if !c.truth(left){B(c.cmp(v_stage_91.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_91.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(v_stage_91.get(),D(1.0)),S(".")])])?);
}}
store(&v_state_93,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_value_94,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"nearestX11Dpi")?,U,&[v_dpi_92.get()])?);
let _={let obj=c.get(v_state_93.get(),S("stages"))?;let key=v_stage_91.get();c.set(obj,key,v_value_94.get())?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_95=c.obj(&[]);c.copy(v_obj_95,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_95,S("dpiStages"),c.list(&{let mut v_v_96=Vec::new();v_v_96.extend(c.items(c.get(v_state_93.get(),S("stages"))?)?);v_v_96}))?;v_obj_95})?};
}}
return Ok(v_value_94.get());
}
Ok(U)
}
// DeluxHidClient_setAngleSnapping @ 314
fn v_DeluxHidClient_setAngleSnapping_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_98=Cell::new(U);
store(&v_enabled_98,arg(args,0));
{
let v_state_99=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_99,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_state_99.get();let key=S("angleSnap");c.set(obj,key,v_enabled_98.get())?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_100=c.obj(&[]);c.copy(v_obj_100,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_100,S("angleSnapping"),v_enabled_98.get())?;v_obj_100})?};
}}
return Ok(v_enabled_98.get());
}
Ok(U)
}
// DeluxHidClient_setRippleControl @ 324
fn v_DeluxHidClient_setRippleControl_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_102=Cell::new(U);
store(&v_enabled_102,arg(args,0));
{
let v_state_103=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_state_103,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_state_103.get();let key=S("rippleControl");c.set(obj,key,v_enabled_102.get())?};
let _=c.wait(c.method(this,S("writeDpiTable"),&[])?)?;
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_104=c.obj(&[]);c.copy(v_obj_104,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_104,S("rippleControl"),v_enabled_102.get())?;v_obj_104})?};
}}
return Ok(v_enabled_102.get());
}
Ok(U)
}
// callback @ 337
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?])?)
}
// DeluxHidClient_readDpiState @ 334
fn v_DeluxHidClient_readDpiState_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_106=Cell::new(U);
store(&v_state_106,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
{let result=match (||->Result<Flow,V>{{
let v_view_107=Cell::new(U);
let v_bytes_108=Cell::new(U);
let v_decoded_109=Cell::new(U);
store(&v_view_107,c.wait(c.method(this,S("run"),&[c.func(v_callback_110,false,Some(this),&[])])?)?);
store(&v_bytes_108,c.new_(c.global("Uint8Array"),&[c.get(v_view_107.get(),S("buffer"))?,c.get(v_view_107.get(),S("byteOffset"))?,c.get(v_view_107.get(),S("byteLength"))?])?);
store(&v_decoded_109,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"decodeX11DpiReport")?,U,&[v_bytes_108.get()])?);
if c.truth(B(!c.truth(v_decoded_109.get()))){return Ok(Flow::Return(U));}
let _={let obj=v_state_106.get();let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_111=Vec::new();v_v_111.extend(c.items(c.get(v_decoded_109.get(),S("stages"))?)?);v_v_111}))?};
let _={let obj=v_state_106.get();let key=S("activeStage");c.set(obj,key,c.get(v_decoded_109.get(),S("activeStage"))?)?};
let _={let obj=v_state_106.get();let key=S("angleSnap");c.set(obj,key,c.get(v_decoded_109.get(),S("angleSnap"))?)?};
let _={let obj=v_state_106.get();let key=S("rippleControl");c.set(obj,key,c.get(v_decoded_109.get(),S("rippleControl"))?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 362
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_115=caps[0];


Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?,c.val(v_payload_115)])?)
}
// DeluxHidClient_writeDpiTable @ 351
fn v_DeluxHidClient_writeDpiTable_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_state_113=Cell::new(U);
let v_report_114=Cell::new(U);
let v_payload_115=c.slot(U);
store(&v_state_113,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"dpiStateFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_report_114,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"buildX11DpiReport")?,U,&[c.obj(&[(S("stages"),c.get(v_state_113.get(),S("stages"))?),
(S("activeStage"),c.get(v_state_113.get(),S("activeStage"))?),
(S("angleSnap"),c.get(v_state_113.get(),S("angleSnap"))?),
(S("rippleControl"),c.get(v_state_113.get(),S("rippleControl"))?),
(S("wired"),B(!c.truth(c.method(this,S("isWireless"),&[])?)))])])?);
c.assign(v_payload_115,c.new_(c.global("Uint8Array"),&[D(c.num(c.get(v_report_114.get(),S("length"))?)-c.num(D(1.0)))])?);
let _=c.method(c.val(v_payload_115),S("set"),&[c.method(v_report_114.get(),S("subarray"),&[D(1.0)])?])?;
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_116,false,Some(this),&[v_payload_115])])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"CMD_DELAY_MS")?])?)?;
}
Ok(U)
}
// callback @ 166
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_119=Cell::new(U);
store(&v_event_119,arg(args,0));
{
let v_data_120=Cell::new(U);
store(&v_data_120,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_119.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_119.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_119.get(),S("data"))?,S("byteLength"))?])?);
if c.truth({let left={let left={let left={let left=B(c.eq(c.get(v_event_119.get(),S("reportId"))?,D(3.0)));if c.truth(left){B(c.cmp(c.get(v_data_120.get(),S("length"))?,D(4.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(v_data_120.get(),D(0.0))?,D(85.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_120.get(),D(1.0))?,D(64.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_data_120.get(),D(2.0))?,D(1.0)))}else{left}}){{
let v_pct_121=Cell::new(U);
store(&v_pct_121,c.get(v_data_120.get(),D(3.0))?);
if c.truth({let left=B(c.eq(S(c.typeof_(v_pct_121.get())),S("number")));if c.truth(left){B(c.cmp(v_pct_121.get(),D(100.0))<=0.0)}else{left}}){{
let v_runtime_122=Cell::new(U);
store(&v_runtime_122,c.call(c.load("m_drivers_delux_hid",super::m_drivers_delux_hid::init,"runtimeFor")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
let _={let obj=v_runtime_122.get();let key=S("batteryPercent");c.set(obj,key,v_pct_121.get())?};
let _={let obj=v_runtime_122.get();let key=S("batteryAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_123=c.obj(&[]);c.copy(v_obj_123,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_123,S("batteryPercent"),v_pct_121.get())?;
c.set(v_obj_123,S("batteryState"),S("Discharging"))?;v_obj_123})?};
}}
}}
}}
}
Ok(U)
}
// DeluxHidClient_fields @ 0
fn v_DeluxHidClient_fields_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_118,false,Some(this),&[]))?};
}
Ok(U)
}
