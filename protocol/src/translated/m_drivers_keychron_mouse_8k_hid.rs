// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/mouse-8k-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_mouse_8k_hid","decodeFeatures",c.func(v_decodeFeatures_1,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_hid","decodeFirmwareNibbles",c.func(v_decodeFirmwareNibbles_6,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_hid","heTravelLevel",c.func(v_heTravelLevel_8,false,None,&[]));
c.define("m_drivers_keychron_mouse_8k_hid","QUERY_TIMEOUT_MS",D(1200.0));
c.define("m_drivers_keychron_mouse_8k_hid","SETTINGS_PACKET_LENGTH",D(20.0));
c.define("m_drivers_keychron_mouse_8k_hid","ACK",D(228.0));
c.define("m_drivers_keychron_mouse_8k_hid","ANGLE_LIMIT",D(90.0));
c.define("m_drivers_keychron_mouse_8k_hid","PROFILE_MAX",D(5.0));
c.define("m_drivers_keychron_mouse_8k_hid","POLLING_GEARS",D(6.0));
c.define("m_drivers_keychron_mouse_8k_hid","FLAGS_IN_VERSION_REPLY",D(6.0));
c.define("m_drivers_keychron_mouse_8k_hid","CMD",c.obj(&[(S("firmware"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("firmware"))?),
(S("status"),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_COMMAND")?),
(S("writeXy"),D(72.0)),
(S("readXy"),D(73.0)),
(S("writeButton"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("writeButton"))?),
(S("readButton"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("readButton"))?)]));
c.define("m_drivers_keychron_mouse_8k_hid","SET",c.obj(&[(S("version"),D(2.0)),
(S("receiverState"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("receiverState"))?),
(S("sleep"),D(10.0)),
(S("profile"),D(14.0)),
(S("lightingAnswer"),D(33.0)),
(S("readLighting"),D(35.0)),
(S("writeLighting"),D(36.0)),
(S("polling"),c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SET")?,S("polling"))?),
(S("writePollingSets"),D(74.0)),
(S("readPollingSets"),D(75.0))]));
c.define("m_drivers_keychron_mouse_8k_hid","Keychron8kHidClient",{let class=c.class("Keychron8kHidClient",U,c.func(v_Keychron8kHidClient_fields_514,false,None,&[]),c.func(v_Keychron8kHidClient_constructor_10,false,None,&[]),&[(false,false,"receiverControls",c.func(v_Keychron8kHidClient_receiverControls_12,false,None,&[])),
(false,false,"setKeychronReceiverButton",c.func(v_Keychron8kHidClient_setKeychronReceiverButton_13,true,None,&[])),
(false,false,"setKeychronReceiverLighting",c.func(v_Keychron8kHidClient_setKeychronReceiverLighting_15,true,None,&[])),
(true,false,"isSupported",c.func(v_Keychron8kHidClient_isSupported_17,false,None,&[])),
(false,false,"open",c.func(v_Keychron8kHidClient_open_25,true,None,&[])),
(false,false,"close",c.func(v_Keychron8kHidClient_close_26,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_Keychron8kHidClient_getDpiOptions_28,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_Keychron8kHidClient_getSleepOptions_36,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_Keychron8kHidClient_getDebounceOptions_39,false,None,&[])),
(false,false,"readStatus",c.func(v_Keychron8kHidClient_readStatus_43,true,None,&[])),
(false,false,"onButtonDepth",c.func(v_Keychron8kHidClient_onButtonDepth_79,false,None,&[])),
(false,false,"readHeRecords",c.func(v_Keychron8kHidClient_readHeRecords_90,true,None,&[])),
(false,false,"readMagneticStatus",c.func(v_Keychron8kHidClient_readMagneticStatus_100,true,None,&[])),
(false,false,"editHe",c.func(v_Keychron8kHidClient_editHe_105,false,None,&[])),
(false,false,"performHeEdit",c.func(v_Keychron8kHidClient_performHeEdit_110,true,None,&[])),
(false,false,"setMagneticTriggerPoint",c.func(v_Keychron8kHidClient_setMagneticTriggerPoint_130,true,None,&[])),
(false,false,"setMagneticRapidTrigger",c.func(v_Keychron8kHidClient_setMagneticRapidTrigger_138,true,None,&[])),
(false,false,"setMagneticSwitchTypes",c.func(v_Keychron8kHidClient_setMagneticSwitchTypes_145,true,None,&[])),
(false,false,"setScrollDirection",c.func(v_Keychron8kHidClient_setScrollDirection_152,true,None,&[])),
(false,false,"readPairingShortcut",c.func(v_Keychron8kHidClient_readPairingShortcut_156,true,None,&[])),
(false,false,"setKeychronPairingShortcut",c.func(v_Keychron8kHidClient_setKeychronPairingShortcut_158,true,None,&[])),
(false,false,"readDynamicDpi",c.func(v_Keychron8kHidClient_readDynamicDpi_163,true,None,&[])),
(false,false,"setKeychronDynamicDpi",c.func(v_Keychron8kHidClient_setKeychronDynamicDpi_172,true,None,&[])),
(false,false,"resetKeychronMouse",c.func(v_Keychron8kHidClient_resetKeychronMouse_186,true,None,&[])),
(false,false,"setDpi",c.func(v_Keychron8kHidClient_setDpi_190,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_Keychron8kHidClient_setDpiStageValue_193,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_Keychron8kHidClient_setActiveDpiStage_205,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_Keychron8kHidClient_setDpiStageCount_211,true,None,&[])),
(false,false,"setPollingRate",c.func(v_Keychron8kHidClient_setPollingRate_218,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_Keychron8kHidClient_setLiftOffDistance_233,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_Keychron8kHidClient_setLiftOffScale_242,true,None,&[])),
(false,false,"setMotionSync",c.func(v_Keychron8kHidClient_setMotionSync_249,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_Keychron8kHidClient_setAngleSnapping_251,true,None,&[])),
(false,false,"setRippleControl",c.func(v_Keychron8kHidClient_setRippleControl_253,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_Keychron8kHidClient_setPerformanceMode_255,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_Keychron8kHidClient_setAngleTuning_257,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_Keychron8kHidClient_setDebounceTime_260,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_Keychron8kHidClient_setSleepTimeout_263,true,None,&[])),
(false,false,"setProfile",c.func(v_Keychron8kHidClient_setProfile_268,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_Keychron8kHidClient_setButtonMapping_273,true,None,&[])),
(false,false,"setLighting",c.func(v_Keychron8kHidClient_setLighting_290,true,None,&[])),
(false,true,"label",c.func(v_Keychron8kHidClient_label_298,false,None,&[])),
(false,false,"writeSensorFlag",c.func(v_Keychron8kHidClient_writeSensorFlag_300,true,None,&[])),
(false,false,"writeSensor",c.func(v_Keychron8kHidClient_writeSensor_305,true,None,&[])),
(false,false,"writeLiftOff",c.func(v_Keychron8kHidClient_writeLiftOff_309,true,None,&[])),
(false,false,"liftOffChoices",c.func(v_Keychron8kHidClient_liftOffChoices_317,false,None,&[])),
(false,false,"supportedRates",c.func(v_Keychron8kHidClient_supportedRates_327,false,None,&[])),
(false,false,"connectionDetail",c.func(v_Keychron8kHidClient_connectionDetail_343,false,None,&[])),
(false,false,"unreachableStatus",c.func(v_Keychron8kHidClient_unreachableStatus_346,false,None,&[])),
(false,false,"requireDpi",c.func(v_Keychron8kHidClient_requireDpi_349,false,None,&[])),
(false,false,"requireStage",c.func(v_Keychron8kHidClient_requireStage_356,false,None,&[])),
(false,false,"modelDpiLimits",c.func(v_Keychron8kHidClient_modelDpiLimits_359,false,None,&[])),
(false,false,"readSettings",c.func(v_Keychron8kHidClient_readSettings_367,true,None,&[])),
(false,false,"readIdentity",c.func(v_Keychron8kHidClient_readIdentity_370,true,None,&[])),
(false,false,"readModel",c.func(v_Keychron8kHidClient_readModel_381,true,None,&[])),
(false,false,"parseStatus",c.func(v_Keychron8kHidClient_parseStatus_386,false,None,&[])),
(false,false,"readDpi",c.func(v_Keychron8kHidClient_readDpi_392,true,None,&[])),
(false,false,"writeDpi",c.func(v_Keychron8kHidClient_writeDpi_409,true,None,&[])),
(false,false,"readPolling",c.func(v_Keychron8kHidClient_readPolling_428,true,None,&[])),
(false,false,"pollingPacket",c.func(v_Keychron8kHidClient_pollingPacket_437,false,None,&[])),
(false,false,"readButtons",c.func(v_Keychron8kHidClient_readButtons_447,true,None,&[])),
(false,false,"readButton",c.func(v_Keychron8kHidClient_readButton_452,true,None,&[])),
(false,false,"readLight",c.func(v_Keychron8kHidClient_readLight_457,true,None,&[])),
(false,false,"queryStatus",c.func(v_Keychron8kHidClient_queryStatus_461,true,None,&[])),
(false,false,"querySettings",c.func(v_Keychron8kHidClient_querySettings_464,true,None,&[])),
(false,false,"writeSettings",c.func(v_Keychron8kHidClient_writeSettings_470,true,None,&[])),
(false,false,"sendWithoutReply",c.func(v_Keychron8kHidClient_sendWithoutReply_476,true,None,&[])),
(false,false,"query",c.func(v_Keychron8kHidClient_query_483,true,None,&[])),
(false,false,"executeQuery",c.func(v_Keychron8kHidClient_executeQuery_492,true,None,&[]))]);class});
Ok(U)
}
// decodeFeatures @ 965
fn v_decodeFeatures_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_feature1_2=Cell::new(U);
let v_feature2_3=Cell::new(U);
let v_feature3_4=Cell::new(U);
let v_feature4_5=Cell::new(U);
store(&v_feature1_2,arg(args,0));
store(&v_feature2_3,arg(args,1));
store(&v_feature3_4,arg(args,2));
store(&v_feature4_5,arg(args,3));
{

return Ok(c.obj(&[(S("dpiLimits"),B(!c.eq(D((c.int(v_feature1_2.get())&c.int(D(8.0)))as f64),D(0.0)))),
(S("pollingGears"),B(!c.eq(D((c.int(v_feature1_2.get())&c.int(D(16.0)))as f64),D(0.0)))),
(S("fps20k"),B(!c.eq(D((c.int(v_feature1_2.get())&c.int(D(128.0)))as f64),D(0.0)))),
(S("angle"),B(!c.eq(D((c.int(v_feature2_3.get())&c.int(D(4.0)))as f64),D(0.0)))),
(S("triggerSense"),B(!c.eq(D((c.int(v_feature2_3.get())&c.int(D(104.0)))as f64),D(0.0)))),
(S("switchChoice"),B(!c.eq(D((c.int(v_feature2_3.get())&c.int(D(8.0)))as f64),D(0.0)))),
(S("pairing"),B(!c.eq(D((c.int(v_feature2_3.get())&c.int(D(2.0)))as f64),D(0.0)))),
(S("dynamicDpi"),B(!c.eq(D((c.int(v_feature4_5.get())&c.int(D(32.0)))as f64),D(0.0)))),
(S("separateDpi"),B(!c.eq(D((c.int(v_feature3_4.get())&c.int(D(1.0)))as f64),D(0.0)))),
(S("separatePolling"),B(!c.eq(D((c.int(v_feature3_4.get())&c.int(D(2.0)))as f64),D(0.0)))),
(S("lodLevel"),B(!c.eq(D((c.int(v_feature4_5.get())&c.int(D(16.0)))as f64),D(0.0))))]));
}
Ok(U)
}
// decodeFirmwareNibbles @ 981
fn v_decodeFirmwareNibbles_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_7=Cell::new(U);
store(&v_bytes_7,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_bytes_7.get(),S("length"))?,D(9.0))<0.0)){return Ok(Null);}
return Ok(c.concat(&[S("v"),c.get(v_bytes_7.get(),D(8.0))?,S("."),D((c.int({let left=c.get(v_bytes_7.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64),S("."),D((c.int({let left=c.get(v_bytes_7.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64),S("")]));
}
Ok(U)
}
// heTravelLevel @ 986
fn v_heTravelLevel_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_9=Cell::new(U);
store(&v_raw_9,arg(args,0));
{

return Ok({if c.truth({let left={let left=B(c.cmp(v_raw_9.get(),D(10.0))>=0.0);if c.truth(left){B(c.cmp(v_raw_9.get(),D(65.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_raw_9.get())-c.num(D(10.0))))%c.num(D(5.0))),D(0.0)))}else{left}}){c.add(D(1.0),D(c.num(D(c.num(v_raw_9.get())-c.num(D(10.0))))/c.num(D(5.0))))}else{Null}});
}
Ok(U)
}
// Keychron8kHidClient_constructor @ 81
fn v_Keychron8kHidClient_constructor_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_11.get())?};
}
Ok(U)
}
// Keychron8kHidClient_receiverControls @ 84
fn v_Keychron8kHidClient_receiverControls_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.call(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"isKeychronConfigurableReceiver")?,U,&[c.get(this,S("device"))?])?))){return Err(c.new_(c.global("Error"),&[S("No configurable Keychron receiver is connected.")])?);}
return Ok(c.new_(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"KeychronReceiverControls")?,&[c.method(c.get(this,S("query"))?,S("bind"),&[this])?,c.method(c.get(this,S("sendWithoutReply"))?,S("bind"),&[this])?])?);
}
Ok(U)
}
// Keychron8kHidClient_setKeychronReceiverButton @ 89
fn v_Keychron8kHidClient_setKeychronReceiverButton_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_14=Cell::new(U);
store(&v_value_14,arg(args,0));
{

let _=c.wait(c.method(c.method(this,S("receiverControls"),&[])?,S("setButtonMapping"),&[c.get(v_value_14.get(),S("button"))?,c.get(v_value_14.get(),S("action"))?])?)?;
}
Ok(U)
}
// Keychron8kHidClient_setKeychronReceiverLighting @ 92
fn v_Keychron8kHidClient_setKeychronReceiverLighting_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_16=Cell::new(U);
store(&v_value_16,arg(args,0));
{

return Ok(c.wait(c.method(c.method(this,S("receiverControls"),&[])?,S("setLighting"),&[v_value_16.get()])?)?);
}
Ok(U)
}
// callback @ 106
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_22=Cell::new(U);
store(&v_report_22,arg(args,0));
Ok(B(c.eq(c.get(v_report_22.get(),S("reportId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?)))
}
// callback @ 107
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_24=Cell::new(U);
store(&v_report_24,arg(args,0));
Ok(B(c.eq(c.get(v_report_24.get(),S("reportId"))?,c.add(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,D(1.0)))))
}
// callback @ 104
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_20=Cell::new(U);
store(&v_collection_20,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_20.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_20.get(),S("usage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_20.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_21,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_20.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_23,false,Some(this),&[])])?}else{left}})
}
// Keychron8kHidClient_isSupported @ 96
fn v_Keychron8kHidClient_isSupported_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

if c.truth(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_8K_NORDIC_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_18.get(),S("productId"))?])?){return Ok(B(false));}
return Ok({let left=B(c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){c.method(c.get(v_device_18.get(),S("collections"))?,S("some"),&[c.func(v_callback_19,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// Keychron8kHidClient_open @ 109
fn v_Keychron8kHidClient_open_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("openedListener"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// Keychron8kHidClient_close @ 117
fn v_Keychron8kHidClient_close_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("depthTimer"))?){let _=c.call(c.global("clearInterval"),U,&[c.get(this,S("depthTimer"))?])?;}
let _={let obj=this;let key=S("depthTimer");c.set(obj,key,Null)?};
let _=c.method(c.get(this,S("depthListeners"))?,S("clear"),&[])?;
if c.truth(c.get(this,S("openedListener"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(false))?};
}}
let _='v_opt_27: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_27 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" was closed.")])])?])?}};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 133
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_min_29=caps[0];
let v_step_31=caps[1];
let v___34=Cell::new(U);
let v_index_35=Cell::new(U);
store(&v___34,arg(args,0));
store(&v_index_35,arg(args,1));
Ok(c.add(c.val(v_min_29),D(c.num(v_index_35.get())*c.num(c.val(v_step_31)))))
}
// Keychron8kHidClient_getDpiOptions @ 131
fn v_Keychron8kHidClient_getDpiOptions_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_min_29=c.slot(U);
let v_max_30=Cell::new(U);
let v_step_31=c.slot(U);
let v_v_32={let left=c.get(this,S("dpiLimits"))?;if left.nil(){c.method(this,S("modelDpiLimits"),&[Null])?}else{left}};c.assign(v_min_29,c.get(v_v_32,S("min"))?);store(&v_max_30,c.get(v_v_32,S("max"))?);c.assign(v_step_31,c.get(v_v_32,S("step"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_max_30.get())-c.num(c.val(v_min_29))))/c.num(c.val(v_step_31)))])?,D(1.0)))]),c.func(v_callback_33,false,Some(this),&[v_min_29,v_step_31])])?);
}
Ok(U)
}
// callback @ 136
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_38=Cell::new(U);
store(&v_minutes_38,arg(args,0));
Ok(D(c.num(v_minutes_38.get())*c.num(D(60.0))))
}
// Keychron8kHidClient_getSleepOptions @ 135
fn v_Keychron8kHidClient_getSleepOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SLEEP_MINUTES")?,S("map"),&[c.func(v_callback_37,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 139
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___41=Cell::new(U);
let v_ms_42=Cell::new(U);
store(&v___41,arg(args,0));
store(&v_ms_42,arg(args,1));
Ok(v_ms_42.get())
}
// Keychron8kHidClient_getDebounceOptions @ 138
fn v_Keychron8kHidClient_getDebounceOptions_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_40,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 158
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 160
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 161
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 162
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 163
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 164
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 218
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_75=Cell::new(U);
let v_action_76=Cell::new(U);
let v_v_77=arg(args,0);store(&v_button_75,c.get(v_v_77,S("button"))?);store(&v_action_76,c.get(v_v_77,S("action"))?);
Ok(c.list(&[c.get(v_button_75.get(),S("name"))?,v_action_76.get()]))
}
// Keychron8kHidClient_readStatus @ 143
fn v_Keychron8kHidClient_readStatus_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_44=Cell::new(U);
let v_model_45=Cell::new(U);
let v_status_46=Cell::new(U);
let v_dpi_47=Cell::new(U);
let v_polling_48=Cell::new(U);
let v_buttons_49=Cell::new(U);
let v_receiver_50=Cell::new(U);
let v_pairing_51=Cell::new(U);
let v_dynamicDpi_52=Cell::new(U);
let v_magnetic_53=Cell::new(U);
let v_light_54=Cell::new(U);
let v_pollingRateHz_55=Cell::new(U);
let v_liftOff_56=Cell::new(U);
let v_lod_57=Cell::new(U);
let v_min_58=Cell::new(U);
let v_max_59=Cell::new(U);
let v_step_60=Cell::new(U);
let v_sensorOptions_61=Cell::new(U);
let v_name_62=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_identity_44,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_model_45,c.wait(c.method(this,S("readModel"),&[v_identity_44.get()])?)?);
store(&v_status_46,U);
store(&v_dpi_47,U);
store(&v_polling_48,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_status_46,c.wait(c.method(this,S("readSettings"),&[])?)?)};
let _={store(&v_dpi_47,c.wait(c.method(this,S("readDpi"),&[v_status_46.get(),v_identity_44.get()])?)?)};
let _={store(&v_polling_48,c.wait(c.method(this,S("readPolling"),&[v_status_46.get(),v_identity_44.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(c.method(this,S("unreachableStatus"),&[v_identity_44.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_buttons_49,c.wait(c.method(c.method(this,S("readButtons"),&[])?,S("catch"),&[c.func(v_callback_63,false,Some(this),&[])])?)?);
store(&v_receiver_50,{if c.truth(c.call(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"isKeychronConfigurableReceiver")?,U,&[c.get(this,S("device"))?])?){c.wait(c.method(c.method(c.method(this,S("receiverControls"),&[])?,S("readStatus"),&[])?,S("catch"),&[c.func(v_callback_64,false,Some(this),&[])])?)?}else{Null}});
store(&v_pairing_51,{if c.truth(c.get(c.get(v_status_46.get(),S("features"))?,S("pairing"))?){c.wait(c.method(c.method(this,S("readPairingShortcut"),&[])?,S("catch"),&[c.func(v_callback_65,false,Some(this),&[])])?)?}else{Null}});
store(&v_dynamicDpi_52,{if c.truth(c.get(c.get(v_status_46.get(),S("features"))?,S("dynamicDpi"))?){c.wait(c.method(c.method(this,S("readDynamicDpi"),&[c.get(v_status_46.get(),S("profile"))?])?,S("catch"),&[c.func(v_callback_66,false,Some(this),&[])])?)?}else{Null}});
store(&v_magnetic_53,{if c.truth(c.get(c.get(v_status_46.get(),S("features"))?,S("triggerSense"))?){c.wait(c.method(c.method(this,S("readMagneticStatus"),&[c.get(c.get(v_status_46.get(),S("features"))?,S("switchChoice"))?])?,S("catch"),&[c.func(v_callback_67,false,Some(this),&[])])?)?}else{Null}});
store(&v_light_54,{if c.truth('v_opt_68: {c.get({let optional=v_model_45.get();if optional.nil(){break 'v_opt_68 U;}optional},S("light"))?}){c.wait(c.method(c.method(this,S("readLight"),&[])?,S("catch"),&[c.func(v_callback_69,false,Some(this),&[])])?)?}else{Null}});
store(&v_pollingRateHz_55,{let left=c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,{let left=c.get(c.get(v_polling_48.get(),S("table"))?,c.get(v_polling_48.get(),S("level"))?)?;if left.nil(){D(2.0)}else{left}})?;if left.nil(){D(1000.0)}else{left}});
store(&v_liftOff_56,c.method(this,S("liftOffChoices"),&[v_status_46.get()])?);
store(&v_lod_57,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLiftOff")?,U,&[c.get(v_liftOff_56.get(),S("choices"))?,{if c.truth(B(c.eq(c.get(v_liftOff_56.get(),S("kind"))?,S("level")))){c.get(v_status_46.get(),S("lodLevel"))?}else{c.get(v_status_46.get(),S("lod"))?}}])?);
let v_v_70=c.method(this,S("modelDpiLimits"),&[v_status_46.get()])?;store(&v_min_58,c.get(v_v_70,S("min"))?);store(&v_max_59,c.get(v_v_70,S("max"))?);store(&v_step_60,c.get(v_v_70,S("step"))?);
store(&v_sensorOptions_61,B(!c.truth('v_opt_71: {c.get({let optional=v_model_45.get();if optional.nil(){break 'v_opt_71 U;}optional},S("noSensorOptions"))?})));
store(&v_name_62,c.get(this,S("label"))?);
return Ok({let v_obj_72=c.obj(&[]);c.set(v_obj_72,S("brand"),S("Keychron"))?;
c.set(v_obj_72,S("name"),v_name_62.get())?;
c.copy(v_obj_72,{if c.truth(v_receiver_50.get()){c.obj(&[(S("keychronReceiver"),v_receiver_50.get())])}else{c.obj(&[])}})?;
c.set(v_obj_72,S("keychronMouse"),c.obj(&[(S("pairing"),v_pairing_51.get()),
(S("dynamicDpi"),v_dynamicDpi_52.get()),
(S("factoryReset"),B(true))]))?;
c.set(v_obj_72,S("scrollDirection"),{if c.truth(c.get(v_status_46.get(),S("scrollReversed"))?){S("Reverse")}else{S("Forward")}})?;
c.copy(v_obj_72,{if c.truth(v_magnetic_53.get()){c.obj(&[(S("magneticButtons"),v_magnetic_53.get())])}else{c.obj(&[])}})?;
c.set(v_obj_72,S("ui"),{let v_obj_73=c.obj(&[]);c.set(v_obj_73,S("family"),S("keychron-8k"))?;
c.set(v_obj_73,S("receiverControls"),c.call(c.load("m_drivers_keychron_receiver_hid",super::m_drivers_keychron_receiver_hid::init,"isKeychronConfigurableReceiver")?,U,&[c.get(this,S("device"))?])?)?;
c.set(v_obj_73,S("defaultDisplayName"),v_name_62.get())?;
c.set(v_obj_73,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_73,S("forceShowBattery"),B(true))?;
c.copy(v_obj_73,{if c.truth(c.get(v_lod_57.get(),S("note"))?){c.obj(&[(S("statusNote"),c.get(v_lod_57.get(),S("note"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_73,{if c.truth(v_sensorOptions_61.get()){c.obj(&[])}else{c.obj(&[(S("hideProcessingCard"),B(true))])}})?;
c.set(v_obj_73,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),v_min_58.get()),
(S("maxDpi"),v_max_59.get()),
(S("stepDpi"),v_step_60.get())]))?;v_obj_73})?;
c.set(v_obj_72,S("batteryPercent"),{if c.truth(B(c.cmp(c.get(v_status_46.get(),S("batteryPercent"))?,D(100.0))<=0.0)){c.get(v_status_46.get(),S("batteryPercent"))?}else{Null}})?;
c.set(v_obj_72,S("batteryState"),{if c.truth(c.get(v_status_46.get(),S("charging"))?){S("Charging")}else{S("Discharging")}})?;
c.set(v_obj_72,S("dpi"),{let left={let left=c.get(c.get(v_dpi_47.get(),S("stages"))?,c.get(v_dpi_47.get(),S("activeStage"))?)?;if left.nil(){c.get(c.get(v_dpi_47.get(),S("stages"))?,D(0.0))?}else{left}};if left.nil(){D(800.0)}else{left}})?;
c.set(v_obj_72,S("dpiStages"),c.method(c.get(v_dpi_47.get(),S("stages"))?,S("slice"),&[D(0.0),c.get(v_dpi_47.get(),S("stageCount"))?])?)?;
c.set(v_obj_72,S("activeDpiStage"),c.get(v_dpi_47.get(),S("activeStage"))?)?;
c.set(v_obj_72,S("pollingRateHz"),v_pollingRateHz_55.get())?;
c.set(v_obj_72,S("supportedPollingRates"),c.method(this,S("supportedRates"),&[v_status_46.get(),v_polling_48.get()])?)?;
c.set(v_obj_72,S("activeProfile"),{if c.truth(B(c.cmp(c.get(v_status_46.get(),S("profileCount"))?,D(1.0))>0.0)){c.add(c.get(v_status_46.get(),S("profile"))?,D(1.0))}else{Null}})?;
c.set(v_obj_72,S("profileCount"),{if c.truth(B(c.cmp(c.get(v_status_46.get(),S("profileCount"))?,D(1.0))>0.0)){c.get(v_status_46.get(),S("profileCount"))?}else{U}})?;
c.set(v_obj_72,S("connectionType"),{if c.truth(B(c.eq(c.get(v_identity_44.get(),S("workMode"))?,D(0.0)))){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_72,S("connectionDetail"),c.method(this,S("connectionDetail"),&[v_identity_44.get()])?)?;
c.set(v_obj_72,S("liftOffDistance"),c.get(v_lod_57.get(),S("liftOffDistance"))?)?;
c.copy(v_obj_72,{if c.truth(c.get(v_lod_57.get(),S("supportedLiftOffDistances"))?){c.obj(&[(S("supportedLiftOffDistances"),c.get(v_lod_57.get(),S("supportedLiftOffDistances"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_72,{if c.truth(c.get(v_lod_57.get(),S("liftOffScale"))?){c.obj(&[(S("liftOffScale"),c.get(v_lod_57.get(),S("liftOffScale"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_72,{if c.truth(v_sensorOptions_61.get()){c.obj(&[(S("motionSync"),c.get(v_status_46.get(),S("motionSync"))?),
(S("angleSnapping"),c.get(v_status_46.get(),S("angleSnapping"))?),
(S("rippleControl"),c.get(v_status_46.get(),S("rippleControl"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_72,{if c.truth(c.get(c.get(v_status_46.get(),S("features"))?,S("fps20k"))?){c.obj(&[(S("performanceMode"),c.get(v_status_46.get(),S("maxSpeed"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_72,S("angleTuning"),{if c.truth(c.get(c.get(v_status_46.get(),S("features"))?,S("angle"))?){c.get(v_status_46.get(),S("angle"))?}else{U}})?;
c.set(v_obj_72,S("debounceMs"),c.get(v_status_46.get(),S("debounceMs"))?)?;
c.set(v_obj_72,S("sleepTimeout"),{if c.truth({let left=B(c.cmp(c.get(v_status_46.get(),S("sleepMinutes"))?,D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_status_46.get(),S("sleepMinutes"))?,D(255.0))<0.0)}else{left}}){D(c.num(c.get(v_status_46.get(),S("sleepMinutes"))?)*c.num(D(60.0)))}else{Null}})?;
c.copy(v_obj_72,{if c.truth(v_buttons_49.get()){c.obj(&[(S("buttonMappings"),c.method(c.global("Object"),S("fromEntries"),&[c.method(v_buttons_49.get(),S("map"),&[c.func(v_callback_74,false,Some(this),&[])])?])?),
(S("buttonOptions"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtonOptions")?,U,&[S("8k"),c.get(c.get(v_status_46.get(),S("features"))?,S("pollingGears"))?])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_72,{if c.truth({let left=v_light_54.get();if c.truth(left){'v_opt_78: {c.get({let optional=v_model_45.get();if optional.nil(){break 'v_opt_78 U;}optional},S("light"))?}}else{left}}){c.obj(&[(S("lighting"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[v_light_54.get(),c.get(v_model_45.get(),S("light"))?])?)])}else{c.obj(&[])}})?;
c.set(v_obj_72,S("firmware"),c.list(&[{let left=c.get(v_identity_44.get(),S("firmware"))?;if left.nil(){S("Firmware unavailable")}else{left}}]))?;v_obj_72});
}
Ok(U)
}
// callback @ 239
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{'v_loop_83: for elem in c.items(c.get(this,S("depthListeners"))?)?{c.step()?;let v_notify_84=Cell::new(U);store(&v_notify_84,elem);'v_loop_83_next: {let _=c.call(v_notify_84.get(),U,&[D(f64::NAN),D(f64::NAN)])?;}}}
}
Ok(U)
}
// callback @ 236
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_records_86=Cell::new(U);
store(&v_records_86,arg(args,0));
{

{'v_loop_87: for elem in c.items(c.get(this,S("depthListeners"))?)?{c.step()?;let v_notify_88=Cell::new(U);store(&v_notify_88,elem);'v_loop_87_next: {let _=c.call(v_notify_88.get(),U,&[D(c.num(D(c.num(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.get(v_records_86.get(),D(0.0))?,D(10.0)])?)/c.num(D(65.0))))*c.num(D(100.0))),D(c.num(D(c.num(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.get(v_records_86.get(),D(1.0))?,D(10.0)])?)/c.num(D(65.0))))*c.num(D(100.0)))])?;}}}
}
Ok(U)
}
// callback @ 233
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left={let left=c.get(this,S("queryPending"))?;if !c.truth(left){c.get(this,S("magneticWrite"))?}else{left}};if !c.truth(left){{let left=B(!c.eq(S(c.typeof_(c.global("document"))),S("undefined")));if c.truth(left){c.get(c.global("document"),S("hidden"))?}else{left}}}else{left}}){return Ok(U);}
let _={let _=c.method(c.method(c.method(this,S("readHeRecords"),&[])?,S("then"),&[c.func(v_callback_85,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_82,false,Some(this),&[])])?;U};
}
Ok(U)
}
// callback @ 242
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_80=caps[0];


{

let _=c.method(c.get(this,S("depthListeners"))?,S("delete"),&[c.val(v_listener_80)])?;
if c.truth({let left=B(!c.truth(c.get(c.get(this,S("depthListeners"))?,S("size"))?));if c.truth(left){c.get(this,S("depthTimer"))?}else{left}}){{

let _=c.call(c.global("clearInterval"),U,&[c.get(this,S("depthTimer"))?])?;
let _={let obj=this;let key=S("depthTimer");c.set(obj,key,Null)?};
}}
}
Ok(U)
}
// Keychron8kHidClient_onButtonDepth @ 230
fn v_Keychron8kHidClient_onButtonDepth_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_listener_80=c.slot(U);
c.assign(v_listener_80,arg(args,0));
{

let _=c.method(c.get(this,S("depthListeners"))?,S("add"),&[c.val(v_listener_80)])?;
if c.truth(B(!c.truth(c.get(this,S("depthTimer"))?))){let _={let obj=this;let key=S("depthTimer");c.set(obj,key,c.call(c.global("setInterval"),U,&[c.func(v_callback_81,false,Some(this),&[]),D(50.0)])?)?};}
return Ok(c.func(v_callback_89,false,Some(this),&[v_listener_80]));
}
Ok(U)
}
// callback @ 251
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_95=Cell::new(U);
store(&v_bytes_95,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_95.get(),D(0.0))?,D(101.0))))
}
// callback @ 255
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_97=Cell::new(U);
store(&v_r_97,arg(args,0));
Ok(B(c.eq(c.get(v_r_97.get(),D(0.0))?,D(0.0))))
}
// callback @ 255
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_99=Cell::new(U);
store(&v_r_99,arg(args,0));
Ok(B(c.eq(c.get(v_r_99.get(),D(0.0))?,D(2.0))))
}
// Keychron8kHidClient_readHeRecords @ 250
fn v_Keychron8kHidClient_readHeRecords_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_91=Cell::new(U);
let v_records_92=Cell::new(U);
let v_ordered_93=Cell::new(U);
store(&v_reply_91,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[D(101.0)]),c.func(v_callback_94,false,Some(this),&[])])?)?);
if c.truth({let left=B(!c.eq(c.get(v_reply_91.get(),D(1.0))?,D(2.0)));if !c.truth(left){B(c.cmp(c.get(v_reply_91.get(),S("length"))?,D(46.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid magnetic button report.")])?);}
store(&v_records_92,c.list(&[c.method(v_reply_91.get(),S("slice"),&[D(2.0),D(24.0)])?,c.method(v_reply_91.get(),S("slice"),&[D(24.0),D(46.0)])?]));
store(&v_ordered_93,c.list(&[c.method(v_records_92.get(),S("find"),&[c.func(v_callback_96,false,Some(this),&[])])?,c.method(v_records_92.get(),S("find"),&[c.func(v_callback_98,false,Some(this),&[])])?]));
if c.truth({let left=B(!c.truth(c.get(v_ordered_93.get(),D(0.0))?));if !c.truth(left){B(!c.truth(c.get(v_ordered_93.get(),D(1.0))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Missing magnetic button record.")])?);}
return Ok(v_ordered_93.get());
}
Ok(U)
}
// callback @ 263
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_104=Cell::new(U);
store(&v_r_104,arg(args,0));
Ok(c.obj(&[(S("switchType"),{if c.truth(B(c.eq(D((c.int(c.get(v_r_104.get(),D(12.0))?)&c.int(D(15.0)))as f64),D(1.0)))){S("optical")}else{{if c.truth(B(c.eq(D((c.int(c.get(v_r_104.get(),D(12.0))?)&c.int(D(15.0)))as f64),D(2.0)))){S("magnetic")}else{Null}}}}),
(S("triggerPoint"),c.call(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"heTravelLevel")?,U,&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_104.get(),D(5.0)])?])?),
(S("rapidTriggerEnabled"),{if c.truth(B(c.cmp(D((c.int(c.get(v_r_104.get(),D(12.0))?)>>(c.int(D(4.0))&31))as f64),D(1.0))<=0.0)){B(c.eq(D((c.int(c.get(v_r_104.get(),D(12.0))?)>>(c.int(D(4.0))&31))as f64),D(1.0)))}else{Null}}),
(S("rapidTrigger"),{if c.truth({let left={let left=B(c.cmp(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_104.get(),D(13.0)])?,D(5.0))>=0.0);if c.truth(left){B(c.cmp(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_104.get(),D(13.0)])?,D(55.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_104.get(),D(13.0)])?)%c.num(D(5.0))),D(0.0)))}else{left}}){D(c.num(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_104.get(),D(13.0)])?)/c.num(D(5.0)))}else{Null}})]))
}
// Keychron8kHidClient_readMagneticStatus @ 260
fn v_Keychron8kHidClient_readMagneticStatus_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_choice_101=Cell::new(U);
store(&v_choice_101,arg(args,0));
{
let v_records_102=Cell::new(U);
store(&v_records_102,c.wait(c.method(this,S("readHeRecords"),&[])?)?);
return Ok(c.obj(&[(S("buttons"),c.method(v_records_102.get(),S("map"),&[c.func(v_callback_103,false,Some(this),&[])])?),
(S("triggerPointRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),D(12.0))])),
(S("rapidTriggerRange"),c.obj(&[(S("min"),D(1.0)),
(S("max"),D(11.0))])),
(S("rapidTriggerUnit"),S("level")),
(S("rapidTriggerSwitch"),B(true)),
(S("canChooseSwitchType"),v_choice_101.get()),
(S("calibration"),Null),
(S("liveDepth"),B(true))]));
}
Ok(U)
}
// callback @ 275
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_106=caps[0];


Ok(c.method(this,S("performHeEdit"),&[c.val(v_edit_106)])?)
}
// callback @ 276
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{


}
Ok(U)
}
// Keychron8kHidClient_editHe @ 274
fn v_Keychron8kHidClient_editHe_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_106=c.slot(U);
c.assign(v_edit_106,arg(args,0));
{
let v_result_107=Cell::new(U);
store(&v_result_107,c.method(c.get(this,S("heEditTail"))?,S("then"),&[c.func(v_callback_108,false,Some(this),&[v_edit_106])])?);
let _={let obj=this;let key=S("heEditTail");c.set(obj,key,c.method(v_result_107.get(),S("catch"),&[c.func(v_callback_109,false,Some(this),&[])])?)?};
return Ok(v_result_107.get());
}
Ok(U)
}
// callback @ 286
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_113=caps[0];
let v_r_117=Cell::new(U);
let v_i_118=Cell::new(U);
store(&v_r_117,arg(args,0));
store(&v_i_118,arg(args,1));
{

let _=c.method(c.val(v_packet_113),S("set"),&[c.method(v_r_117.get(),S("slice"),&[D(0.0),D(17.0)])?,c.add(D(2.0),D(c.num(D(22.0))*c.num(v_i_118.get())))])?;
}
Ok(U)
}
// callback @ 290
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_120=Cell::new(U);
store(&v_bytes_120,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_120.get(),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ACK")?));if c.truth(left){B(c.eq(c.get(v_bytes_120.get(),D(2.0))?,D(85.0)))}else{left}})
}
// callback @ 294
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_records_112=caps[0];
let v_i_123=caps[1];
let v_v_125=Cell::new(U);
let v_j_126=Cell::new(U);
store(&v_v_125,arg(args,0));
store(&v_j_126,arg(args,1));
Ok(B(!c.eq(v_v_125.get(),c.get(c.get(c.val(v_records_112),c.val(v_i_123))?,v_j_126.get())?)))
}
// callback @ 294
fn v_callback_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_records_112=caps[0];
let v_i_123=caps[1];
let v_v_128=Cell::new(U);
let v_j_129=Cell::new(U);
store(&v_v_128,arg(args,0));
store(&v_j_129,arg(args,1));
Ok(B(!c.eq(v_v_128.get(),c.get(c.get(c.val(v_records_112),c.val(v_i_123))?,c.add(D(12.0),v_j_129.get()))?)))
}
// callback @ 294
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_records_112=caps[0];
let v_r_122=Cell::new(U);
let v_i_123=c.slot(U);
store(&v_r_122,arg(args,0));
c.assign(v_i_123,arg(args,1));
Ok({let left=c.method(c.method(v_r_122.get(),S("slice"),&[D(0.0),D(9.0)])?,S("some"),&[c.func(v_callback_124,false,Some(this),&[v_records_112,v_i_123])])?;if !c.truth(left){c.method(c.method(v_r_122.get(),S("slice"),&[D(12.0),D(17.0)])?,S("some"),&[c.func(v_callback_127,false,Some(this),&[v_records_112,v_i_123])])?}else{left}})
}
// Keychron8kHidClient_performHeEdit @ 279
fn v_Keychron8kHidClient_performHeEdit_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_111=Cell::new(U);
store(&v_edit_111,arg(args,0));
{

let _={let obj=this;let key=S("magneticWrite");c.set(obj,key,B(true))?};
{let result=(||->Result<Flow,V>{{
let v_records_112=c.slot(U);
let v_packet_113=c.slot(U);
let v_reply_114=Cell::new(U);
let v_confirmed_115=Cell::new(U);
c.assign(v_records_112,c.wait(c.method(this,S("readHeRecords"),&[])?)?);
let _=c.call(v_edit_111.get(),U,&[c.val(v_records_112)])?;
c.assign(v_packet_113,c.new_(c.global("Uint8Array"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?])?);
let _=c.method(c.val(v_packet_113),S("set"),&[c.list(&[D(85.0),D(2.0)])])?;
let _=c.method(c.val(v_records_112),S("forEach"),&[c.func(v_callback_116,false,Some(this),&[v_packet_113])])?;
store(&v_reply_114,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.method(c.global("Array"),S("from"),&[c.val(v_packet_113)])?,c.func(v_callback_119,false,Some(this),&[])])?)?);
if c.truth(B(!c.eq(c.get(v_reply_114.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[S("The mouse rejected magnetic button settings.")])?);}
store(&v_confirmed_115,c.wait(c.method(this,S("readHeRecords"),&[])?)?);
if c.truth(c.method(v_confirmed_115.get(),S("some"),&[c.func(v_callback_121,false,Some(this),&[v_records_112])])?){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the magnetic button settings.")])?);
}}
return Ok(Flow::Return(v_confirmed_115.get()));
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("magneticWrite");c.set(obj,key,B(false))?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 306
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_131=caps[0];
let v_point_132=caps[1];
let v_records_134=Cell::new(U);
store(&v_records_134,arg(args,0));
{
let v_r_135=Cell::new(U);
let v_travel_136=Cell::new(U);
let v_rapid_137=Cell::new(U);
store(&v_r_135,c.get(v_records_134.get(),c.val(v_button_131))?);
store(&v_travel_136,c.add(D(10.0),D(c.num(D(c.num(c.val(v_point_132))-c.num(D(1.0))))*c.num(D(5.0)))));
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_135.get(),D(5.0),v_travel_136.get()])?;
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_135.get(),D(7.0),c.method(c.global("Math"),S("max"),&[D(5.0),D(c.num(v_travel_136.get())-c.num(D(10.0)))])?])?;
store(&v_rapid_137,c.method(c.global("Math"),S("min"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_135.get(),D(13.0)])?,D(c.num(D(65.0))-c.num(v_travel_136.get()))])?);
let _={let obj=v_r_135.get();let key=D(12.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_r_135.get(),D(12.0))?)&c.int(D(15.0)))as f64))|c.int({if c.truth({let left=B(c.cmp(v_rapid_137.get(),D(0.0))>0.0);if c.truth(left){B(c.eq(D((c.int(c.get(v_r_135.get(),D(12.0))?)>>(c.int(D(4.0))&31))as f64),D(1.0)))}else{left}}){D(16.0)}else{D(0.0)}}))as f64))?};
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_135.get(),D(13.0),{let left=v_rapid_137.get();if !c.truth(left){D(1.0)}else{left}}])?;
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_135.get(),D(15.0),{let left=v_rapid_137.get();if !c.truth(left){D(1.0)}else{left}}])?;
}
Ok(U)
}
// Keychron8kHidClient_setMagneticTriggerPoint @ 303
fn v_Keychron8kHidClient_setMagneticTriggerPoint_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_131=c.slot(U);
let v_point_132=c.slot(U);
c.assign(v_button_131,arg(args,0));
c.assign(v_point_132,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_point_132)])?));if !c.truth(left){B(c.cmp(c.val(v_point_132),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_point_132),D(12.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Actuation must be level 1 to 12.")])?);}
let _=c.wait(c.method(this,S("editHe"),&[c.func(v_callback_133,false,Some(this),&[v_button_131,v_point_132])])?)?;
return Ok(c.val(v_point_132));
}
Ok(U)
}
// callback @ 321
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_139=caps[0];
let v_enabled_140=caps[1];
let v_level_141=caps[2];
let v_records_143=Cell::new(U);
store(&v_records_143,arg(args,0));
{
let v_r_144=Cell::new(U);
store(&v_r_144,c.get(v_records_143.get(),c.val(v_button_139))?);
if c.truth({let left=c.val(v_enabled_140);if c.truth(left){B(c.cmp(D(c.num(c.val(v_level_141))*c.num(D(5.0))),D(c.num(D(65.0))-c.num(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_r_144.get(),D(5.0)])?)))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Rapid trigger exceeds the remaining button travel.")])?);}
let _={let obj=v_r_144.get();let key=D(12.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_r_144.get(),D(12.0))?)&c.int(D(15.0)))as f64))|c.int({if c.truth(c.val(v_enabled_140)){D(16.0)}else{D(0.0)}}))as f64))?};
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_144.get(),D(13.0),D(c.num(c.val(v_level_141))*c.num(D(5.0)))])?;
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[v_r_144.get(),D(15.0),D(c.num(c.val(v_level_141))*c.num(D(5.0)))])?;
}
Ok(U)
}
// Keychron8kHidClient_setMagneticRapidTrigger @ 318
fn v_Keychron8kHidClient_setMagneticRapidTrigger_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_139=c.slot(U);
let v_enabled_140=c.slot(U);
let v_level_141=c.slot(U);
c.assign(v_button_139,arg(args,0));
c.assign(v_enabled_140,arg(args,1));
c.assign(v_level_141,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_level_141)])?));if !c.truth(left){B(c.cmp(c.val(v_level_141),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_level_141),D(11.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Rapid trigger must be level 1 to 11.")])?);}
let _=c.wait(c.method(this,S("editHe"),&[c.func(v_callback_142,false,Some(this),&[v_button_139,v_enabled_140,v_level_141])])?)?;
return Ok(c.obj(&[(S("enabled"),c.val(v_enabled_140)),
(S("level"),c.val(v_level_141))]));
}
Ok(U)
}
// callback @ 332
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_types_146=caps[0];
let v_r_150=Cell::new(U);
let v_i_151=Cell::new(U);
store(&v_r_150,arg(args,0));
store(&v_i_151,arg(args,1));
{

let _={let obj=v_r_150.get();let key=D(12.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_r_150.get(),D(12.0))?)&c.int(D(240.0)))as f64))|c.int({if c.truth(B(c.eq(c.get(c.val(v_types_146),v_i_151.get())?,S("optical")))){D(1.0)}else{D(2.0)}}))as f64))?};
}
Ok(U)
}
// callback @ 332
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_types_146=caps[0];
let v_records_148=Cell::new(U);
store(&v_records_148,arg(args,0));
Ok(c.method(v_records_148.get(),S("forEach"),&[c.func(v_callback_149,false,Some(this),&[v_types_146])])?)
}
// Keychron8kHidClient_setMagneticSwitchTypes @ 331
fn v_Keychron8kHidClient_setMagneticSwitchTypes_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_types_146=c.slot(U);
c.assign(v_types_146,arg(args,0));
{

let _=c.wait(c.method(this,S("editHe"),&[c.func(v_callback_147,false,Some(this),&[v_types_146])])?)?;
}
Ok(U)
}
// Keychron8kHidClient_setScrollDirection @ 334
fn v_Keychron8kHidClient_setScrollDirection_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_153=Cell::new(U);
store(&v_direction_153,arg(args,0));
{
let v_confirmed_154=Cell::new(U);
if c.truth({let left=B(!c.eq(v_direction_153.get(),S("Forward")));if c.truth(left){B(!c.eq(v_direction_153.get(),S("Reverse")))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid scroll direction.")])?);}
store(&v_confirmed_154,c.wait(c.method(this,S("writeSensor"),&[{let v_obj_155=c.obj(&[]);c.copy(v_obj_155,c.wait(c.method(this,S("readSettings"),&[])?)?)?;
c.set(v_obj_155,S("scrollReversed"),B(c.eq(v_direction_153.get(),S("Reverse"))))?;v_obj_155}])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_154.get(),S("scrollReversed"))?,B(c.eq(v_direction_153.get(),S("Reverse")))))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the scroll direction.")])?);}
return Ok(v_direction_153.get());
}
Ok(U)
}
// Keychron8kHidClient_readPairingShortcut @ 342
fn v_Keychron8kHidClient_readPairingShortcut_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_r_157=Cell::new(U);
store(&v_r_157,c.wait(c.method(this,S("querySettings"),&[D(11.0),c.list(&[D(2.0)])])?)?);
if c.truth({let left=B(c.cmp(c.get(v_r_157.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){D((c.int(c.get(v_r_157.get(),D(2.0))?)&c.int(D(224.0)))as f64)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid pairing shortcut.")])?);}
return Ok(c.obj(&[(S("mask"),{let left=c.get(v_r_157.get(),D(2.0))?;if !c.truth(left){D(9.0)}else{left}}),
(S("holdTime"),c.get(v_r_157.get(),D(3.0))?)]));
}
Ok(U)
}
// Keychron8kHidClient_setKeychronPairingShortcut @ 348
fn v_Keychron8kHidClient_setKeychronPairingShortcut_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_159=Cell::new(U);
store(&v_value_159,arg(args,0));
{
let v_count_160=Cell::new(U);
let v_current_161=Cell::new(U);
let v_p_162=Cell::new(U);
store(&v_count_160,c.get(c.method(c.method(c.get(v_value_159.get(),S("mask"))?,S("toString"),&[D(2.0)])?,S("replaceAll"),&[S("0"),S("")])?,S("length"))?);
if c.truth({let left={let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_value_159.get(),S("mask"))?])?));if !c.truth(left){B(c.cmp(c.get(v_value_159.get(),S("mask"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_value_159.get(),S("mask"))?,D(31.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_160.get(),D(3.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_value_159.get(),S("holdTime"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_value_159.get(),S("holdTime"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_value_159.get(),S("holdTime"))?,D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Choose one to three pairing buttons.")])?);}
store(&v_current_161,c.wait(c.method(this,S("readPairingShortcut"),&[])?)?);
store(&v_p_162,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _=c.method(v_p_162.get(),S("set"),&[c.list(&[D(11.0),D(1.0),c.get(v_value_159.get(),S("mask"))?,c.get(v_current_161.get(),S("holdTime"))?])])?;
let _=c.wait(c.method(this,S("writeSettings"),&[v_p_162.get()])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readPairingShortcut"),&[])?)?,S("mask"))?,c.get(v_value_159.get(),S("mask"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the pairing shortcut.")])?);}
}
Ok(U)
}
// callback @ 361
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_164=caps[0];
let v_b_168=Cell::new(U);
store(&v_b_168,arg(args,0));
Ok({let left=B(c.eq(c.get(v_b_168.get(),D(0.0))?,D(79.0)));if c.truth(left){B(c.eq(c.get(v_b_168.get(),D(1.0))?,c.val(v_profile_164)))}else{left}})
}
// callback @ 365
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_r_165=caps[0];
let v___170=Cell::new(U);
let v_i_171=Cell::new(U);
store(&v___170,arg(args,0));
store(&v_i_171,arg(args,1));
Ok(c.obj(&[(S("speed"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_r_165),c.add(D(6.0),D(c.num(D(4.0))*c.num(v_i_171.get())))])?),
(S("gain"),c.get(c.val(v_r_165),c.add(D(8.0),D(c.num(D(4.0))*c.num(v_i_171.get()))))?)]))
}
// Keychron8kHidClient_readDynamicDpi @ 360
fn v_Keychron8kHidClient_readDynamicDpi_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_164=c.slot(U);
c.assign(v_profile_164,arg(args,0));
{
let v_r_165=c.slot(U);
let v_count_166=Cell::new(U);
c.assign(v_r_165,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[D(79.0),c.val(v_profile_164)]),c.func(v_callback_167,false,Some(this),&[v_profile_164])])?)?);
store(&v_count_166,c.get(c.val(v_r_165),D(5.0))?);
if c.truth({let left={let left={let left=B(!c.truth(v_count_166.get()));if !c.truth(left){B(c.cmp(v_count_166.get(),D(14.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_r_165),S("length"))?,c.add(D(6.0),D(c.num(v_count_166.get())*c.num(D(4.0)))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_r_165),D(3.0))?,D(3.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid dynamic DPI report.")])?);}
return Ok(c.obj(&[(S("profile"),c.val(v_profile_164)),
(S("enabled"),B(!c.truth(B(!c.truth(D((c.int(c.get(c.val(v_r_165),D(2.0))?)&c.int(D(1.0)))as f64)))))),
(S("mode"),c.get(c.val(v_r_165),D(3.0))?),
(S("points"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_166.get())]),c.func(v_callback_169,false,Some(this),&[v_r_165])])?)]));
}
Ok(U)
}
// callback @ 372
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_173=caps[0];
let v_p_178=Cell::new(U);
let v_i_179=Cell::new(U);
store(&v_p_178,arg(args,0));
store(&v_i_179,arg(args,1));
Ok({let left={let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_p_178.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_p_178.get(),S("speed"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_p_178.get(),S("speed"))?,D(200.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_p_178.get(),S("gain"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_p_178.get(),S("gain"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_p_178.get(),S("gain"))?,D(56.0))>0.0)}else{left}};if !c.truth(left){{let left=B(c.cmp(v_i_179.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(v_p_178.get(),S("speed"))?,c.get(c.get(c.get(c.val(v_value_173),S("points"))?,D(c.num(v_i_179.get())-c.num(D(1.0))))?,S("speed"))?)<=0.0)}else{left}}}else{left}})
}
// callback @ 377
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_175=caps[0];
let v_p_181=Cell::new(U);
let v_i_182=Cell::new(U);
store(&v_p_181,arg(args,0));
store(&v_i_182,arg(args,1));
{

let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[c.val(v_packet_175),c.add(D(6.0),D(c.num(D(4.0))*c.num(v_i_182.get()))),c.get(v_p_181.get(),S("speed"))?])?;
let _={let obj=c.val(v_packet_175);let key=c.add(D(8.0),D(c.num(D(4.0))*c.num(v_i_182.get())));c.set(obj,key,c.get(v_p_181.get(),S("gain"))?)?};
}
Ok(U)
}
// callback @ 382
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_173=caps[0];
let v_point_184=Cell::new(U);
let v_i_185=Cell::new(U);
store(&v_point_184,arg(args,0));
store(&v_i_185,arg(args,1));
Ok({let left=B(!c.eq(c.get(v_point_184.get(),S("speed"))?,c.get(c.get(c.get(c.val(v_value_173),S("points"))?,v_i_185.get())?,S("speed"))?));if !c.truth(left){B(!c.eq(c.get(v_point_184.get(),S("gain"))?,c.get(c.get(c.get(c.val(v_value_173),S("points"))?,v_i_185.get())?,S("gain"))?))}else{left}})
}
// Keychron8kHidClient_setKeychronDynamicDpi @ 367
fn v_Keychron8kHidClient_setKeychronDynamicDpi_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_173=c.slot(U);
c.assign(v_value_173,arg(args,0));
{
let v_status_174=Cell::new(U);
let v_packet_175=c.slot(U);
let v_confirmed_176=Cell::new(U);
store(&v_status_174,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth({let left=B(!c.truth(c.get(c.get(v_status_174.get(),S("features"))?,S("dynamicDpi"))?));if !c.truth(left){B(!c.eq(c.get(c.val(v_value_173),S("profile"))?,c.get(v_status_174.get(),S("profile"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The active dynamic DPI profile changed. Refresh first.")])?);}
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_value_173),S("mode"))?])?));if !c.truth(left){B(c.cmp(c.get(c.val(v_value_173),S("mode"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_value_173),S("mode"))?,D(3.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.get(c.get(c.val(v_value_173),S("points"))?,S("length"))?))}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(c.val(v_value_173),S("points"))?,S("length"))?,D(14.0))>0.0)}else{left}};if !c.truth(left){c.method(c.get(c.val(v_value_173),S("points"))?,S("some"),&[c.func(v_callback_177,false,Some(this),&[v_value_173])])?}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid dynamic DPI curve.")])?);}
c.assign(v_packet_175,c.new_(c.global("Uint8Array"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?])?);
let _=c.method(c.val(v_packet_175),S("set"),&[c.list(&[D(78.0),c.get(c.val(v_value_173),S("profile"))?,D(c.num(c.get(c.val(v_value_173),S("enabled"))?)),c.get(c.val(v_value_173),S("mode"))?,D(0.0),c.get(c.get(c.val(v_value_173),S("points"))?,S("length"))?])])?;
let _=c.method(c.get(c.val(v_value_173),S("points"))?,S("forEach"),&[c.func(v_callback_180,false,Some(this),&[v_packet_175])])?;
let _=c.wait(c.method(this,S("sendWithoutReply"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.val(v_packet_175)])?)?;
store(&v_confirmed_176,c.wait(c.method(this,S("readDynamicDpi"),&[c.get(c.val(v_value_173),S("profile"))?])?)?);
if c.truth({let left={let left={let left={let left=B(!c.eq(c.get(v_confirmed_176.get(),S("profile"))?,c.get(c.val(v_value_173),S("profile"))?));if !c.truth(left){B(!c.eq(c.get(v_confirmed_176.get(),S("enabled"))?,c.get(c.val(v_value_173),S("enabled"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_176.get(),S("mode"))?,c.get(c.val(v_value_173),S("mode"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(c.get(v_confirmed_176.get(),S("points"))?,S("length"))?,c.get(c.get(c.val(v_value_173),S("points"))?,S("length"))?))}else{left}};if !c.truth(left){c.method(c.get(v_confirmed_176.get(),S("points"))?,S("some"),&[c.func(v_callback_183,false,Some(this),&[v_value_173])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the dynamic DPI settings.")])?);
}}
}
Ok(U)
}
// callback @ 391
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_189=Cell::new(U);
store(&v_resolve_189,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_189.get(),D(3000.0)])?)
}
// Keychron8kHidClient_resetKeychronMouse @ 386
fn v_Keychron8kHidClient_resetKeychronMouse_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_packet_187=Cell::new(U);
let _=c.wait(c.method(this,S("setDebounceTime"),&[D(8.0)])?)?;
store(&v_packet_187,c.new_(c.global("Uint8Array"),&[D(20.0)])?);
let _=c.method(v_packet_187.get(),S("set"),&[c.list(&[D(15.0),D(255.0)])])?;
let _=c.wait(c.method(this,S("writeSettings"),&[v_packet_187.get()])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_188,false,Some(this),&[])])?)?;
}
Ok(U)
}
// Keychron8kHidClient_setDpi @ 393
fn v_Keychron8kHidClient_setDpi_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_191=Cell::new(U);
store(&v_dpi_191,arg(args,0));
{
let v_current_192=Cell::new(U);
store(&v_current_192,c.wait(c.method(this,S("readDpi"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?);
return Ok(c.wait(c.method(this,S("setDpiStageValue"),&[c.get(v_current_192.get(),S("activeStage"))?,v_dpi_191.get()])?)?);
}
Ok(U)
}
// callback @ 403
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_194=caps[0];
let v_dpi_195=caps[1];
let v_value_202=Cell::new(U);
let v_index_203=Cell::new(U);
store(&v_value_202,arg(args,0));
store(&v_index_203,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_203.get(),c.val(v_stage_194)))){c.val(v_dpi_195)}else{v_value_202.get()}})
}
// Keychron8kHidClient_setDpiStageValue @ 397
fn v_Keychron8kHidClient_setDpiStageValue_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_194=c.slot(U);
let v_dpi_195=c.slot(U);
c.assign(v_stage_194,arg(args,0));
c.assign(v_dpi_195,arg(args,1));
{
let v_status_196=Cell::new(U);
let v_identity_197=Cell::new(U);
let v_current_198=Cell::new(U);
let v_stages_199=Cell::new(U);
let v_confirmed_200=Cell::new(U);
store(&v_status_196,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.method(this,S("requireDpi"),&[c.val(v_dpi_195),v_status_196.get()])?;
store(&v_identity_197,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_current_198,c.wait(c.method(this,S("readDpi"),&[v_status_196.get(),v_identity_197.get()])?)?);
let _=c.method(this,S("requireStage"),&[c.val(v_stage_194),c.get(v_current_198.get(),S("stageCount"))?])?;
store(&v_stages_199,c.method(c.get(v_current_198.get(),S("stages"))?,S("map"),&[c.func(v_callback_201,false,Some(this),&[v_stage_194,v_dpi_195])])?);
store(&v_confirmed_200,c.get(c.get(c.wait(c.method(this,S("writeDpi"),&[v_current_198.get(),{let v_obj_204=c.obj(&[]);c.copy(v_obj_204,v_current_198.get())?;
c.set(v_obj_204,S("stages"),v_stages_199.get())?;v_obj_204},v_identity_197.get()])?)?,S("stages"))?,c.val(v_stage_194))?);
if c.truth(B(!c.eq(v_confirmed_200.get(),c.val(v_dpi_195)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_200.get(),S(" DPI on stage "),c.add(c.val(v_stage_194),D(1.0)),S(" instead of "),c.val(v_dpi_195),S(" DPI.")])])?);
}}
return Ok(v_confirmed_200.get());
}
Ok(U)
}
// Keychron8kHidClient_setActiveDpiStage @ 410
fn v_Keychron8kHidClient_setActiveDpiStage_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_206=Cell::new(U);
store(&v_stage_206,arg(args,0));
{
let v_identity_207=Cell::new(U);
let v_current_208=Cell::new(U);
let v_confirmed_209=Cell::new(U);
store(&v_identity_207,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_current_208,c.wait(c.method(this,S("readDpi"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,v_identity_207.get()])?)?);
let _=c.method(this,S("requireStage"),&[v_stage_206.get(),c.get(v_current_208.get(),S("stageCount"))?])?;
store(&v_confirmed_209,c.get(c.wait(c.method(this,S("writeDpi"),&[v_current_208.get(),{let v_obj_210=c.obj(&[]);c.copy(v_obj_210,v_current_208.get())?;
c.set(v_obj_210,S("activeStage"),v_stage_206.get())?;v_obj_210},v_identity_207.get()])?)?,S("activeStage"))?);
if c.truth(B(!c.eq(v_confirmed_209.get(),v_stage_206.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept DPI stage "),c.add(v_confirmed_209.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_209.get());
}
Ok(U)
}
// Keychron8kHidClient_setDpiStageCount @ 419
fn v_Keychron8kHidClient_setDpiStageCount_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_212=Cell::new(U);
store(&v_count_212,arg(args,0));
{
let v_identity_213=Cell::new(U);
let v_current_214=Cell::new(U);
let v_activeStage_215=Cell::new(U);
let v_confirmed_216=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_212.get()])?));if !c.truth(left){B(c.cmp(v_count_212.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_212.get(),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" holds between 1 and "),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
store(&v_identity_213,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_current_214,c.wait(c.method(this,S("readDpi"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,v_identity_213.get()])?)?);
store(&v_activeStage_215,c.method(c.global("Math"),S("min"),&[c.get(v_current_214.get(),S("activeStage"))?,D(c.num(v_count_212.get())-c.num(D(1.0)))])?);
store(&v_confirmed_216,c.get(c.wait(c.method(this,S("writeDpi"),&[v_current_214.get(),{let v_obj_217=c.obj(&[]);c.copy(v_obj_217,v_current_214.get())?;
c.set(v_obj_217,S("stageCount"),v_count_212.get())?;
c.set(v_obj_217,S("activeStage"),v_activeStage_215.get())?;v_obj_217},v_identity_213.get()])?)?,S("stageCount"))?);
if c.truth(B(!c.eq(v_confirmed_216.get(),v_count_212.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_216.get(),S(" DPI stages instead of "),v_count_212.get(),S(".")])])?);
}}
return Ok(v_confirmed_216.get());
}
Ok(U)
}
// callback @ 450
fn v_callback_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_polling_222=caps[0];
let v_rate_223=caps[1];
let v_value_231=Cell::new(U);
let v_index_232=Cell::new(U);
store(&v_value_231,arg(args,0));
store(&v_index_232,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_232.get(),c.get(c.val(v_polling_222),S("level"))?))){c.val(v_rate_223)}else{v_value_231.get()}})
}
// Keychron8kHidClient_setPollingRate @ 440
fn v_Keychron8kHidClient_setPollingRate_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_219=Cell::new(U);
store(&v_rateHz_219,arg(args,0));
{
let v_identity_220=Cell::new(U);
let v_status_221=Cell::new(U);
let v_polling_222=c.slot(U);
let v_rate_223=c.slot(U);
let v_gear_224=Cell::new(U);
let v_next_225=Cell::new(U);
let v_confirmed_226=Cell::new(U);
let v_actual_227=Cell::new(U);
store(&v_identity_220,c.wait(c.method(this,S("readIdentity"),&[])?)?);
store(&v_status_221,c.wait(c.method(this,S("readSettings"),&[])?)?);
c.assign(v_polling_222,c.wait(c.method(this,S("readPolling"),&[v_status_221.get(),v_identity_220.get()])?)?);
c.assign(v_rate_223,c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,S("indexOf"),&[v_rateHz_219.get()])?);
store(&v_gear_224,c.method(c.method(c.get(c.val(v_polling_222),S("table"))?,S("slice"),&[D(0.0),c.get(c.val(v_polling_222),S("count"))?])?,S("indexOf"),&[c.val(v_rate_223)])?);
store(&v_next_225,U);
if c.truth({let left=B(c.cmp(c.val(v_rate_223),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_gear_224.get(),D(0.0))>=0.0)}else{left}}){let _={store(&v_next_225,{let v_obj_228=c.obj(&[]);c.copy(v_obj_228,c.val(v_polling_222))?;
c.set(v_obj_228,S("level"),v_gear_224.get())?;v_obj_228})};}else{if c.truth({let left={let left=B(c.cmp(c.val(v_rate_223),D(0.0))>=0.0);if c.truth(left){c.get(c.get(v_status_221.get(),S("features"))?,S("pollingGears"))?}else{left}};if c.truth(left){c.method(c.method(this,S("supportedRates"),&[v_status_221.get(),c.val(v_polling_222)])?,S("includes"),&[v_rateHz_219.get()])?}else{left}}){{

let _={store(&v_next_225,{let v_obj_229=c.obj(&[]);c.copy(v_obj_229,c.val(v_polling_222))?;
c.set(v_obj_229,S("table"),c.method(c.get(c.val(v_polling_222),S("table"))?,S("map"),&[c.func(v_callback_230,false,Some(this),&[v_polling_222,v_rate_223])])?)?;v_obj_229})};
}}else{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" does not support "),v_rateHz_219.get(),S(" Hz on this connection.")])])?);
}}}
let _=c.wait(c.method(this,S("writeSettings"),&[c.method(this,S("pollingPacket"),&[c.val(v_polling_222),v_next_225.get()])?])?)?;
store(&v_confirmed_226,c.wait(c.method(this,S("readPolling"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,v_identity_220.get()])?)?);
store(&v_actual_227,{let left=c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,{let left=c.get(c.get(v_confirmed_226.get(),S("table"))?,c.get(v_confirmed_226.get(),S("level"))?)?;if left.nil(){D(2.0)}else{left}})?;if left.nil(){D(1000.0)}else{left}});
if c.truth(B(!c.eq(v_actual_227.get(),v_rateHz_219.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_actual_227.get(),S(" Hz instead of "),v_rateHz_219.get(),S(" Hz.")])])?);}
return Ok(v_actual_227.get());
}
Ok(U)
}
// callback @ 466
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_234=caps[0];
let v_name_240=Cell::new(U);
let v_v_241=arg(args,0);store(&v_name_240,c.get(v_v_241,D(0.0))?);
Ok(B(c.eq(v_name_240.get(),c.val(v_lod_234))))
}
// Keychron8kHidClient_setLiftOffDistance @ 462
fn v_Keychron8kHidClient_setLiftOffDistance_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_234=c.slot(U);
c.assign(v_lod_234,arg(args,0));
{
let v_status_235=Cell::new(U);
let v_liftOff_236=Cell::new(U);
let v_code_237=Cell::new(U);
store(&v_status_235,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_liftOff_236,c.method(this,S("liftOffChoices"),&[v_status_235.get()])?);
store(&v_code_237,{if c.truth(B(c.cmp(c.get(c.get(v_liftOff_236.get(),S("choices"))?,S("length"))?,D(3.0))<=0.0)){'v_opt_238: {c.get({let optional=c.method(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLiftOffStops")?,U,&[c.get(v_liftOff_236.get(),S("choices"))?])?,S("find"),&[c.func(v_callback_239,false,Some(this),&[v_lod_234])])?;if optional.nil(){break 'v_opt_238 U;}optional},D(1.0))?}}else{U}});
if c.truth(B(c.eq(v_code_237.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no "),c.val(v_lod_234),S(" lift-off distance.")])])?);}
let _=c.wait(c.method(this,S("writeLiftOff"),&[v_status_235.get(),c.get(v_liftOff_236.get(),S("kind"))?,v_code_237.get()])?)?;
return Ok(c.val(v_lod_234));
}
Ok(U)
}
// callback @ 477
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_243=caps[0];
let v_value_247=Cell::new(U);
let v_v_248=arg(args,0);store(&v_value_247,c.get(v_v_248,D(0.0))?);
Ok(B(c.eq(v_value_247.get(),c.val(v_code_243))))
}
// Keychron8kHidClient_setLiftOffScale @ 474
fn v_Keychron8kHidClient_setLiftOffScale_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_243=c.slot(U);
c.assign(v_code_243,arg(args,0));
{
let v_status_244=Cell::new(U);
let v_liftOff_245=Cell::new(U);
store(&v_status_244,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_liftOff_245,c.method(this,S("liftOffChoices"),&[v_status_244.get()])?);
if c.truth(B(!c.truth(c.method(c.get(v_liftOff_245.get(),S("choices"))?,S("some"),&[c.func(v_callback_246,false,Some(this),&[v_code_243])])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no lift-off level "),c.val(v_code_243),S(".")])])?);}
let _=c.wait(c.method(this,S("writeLiftOff"),&[v_status_244.get(),c.get(v_liftOff_245.get(),S("kind"))?,c.val(v_code_243)])?)?;
return Ok(c.val(v_code_243));
}
Ok(U)
}
// Keychron8kHidClient_setMotionSync @ 482
fn v_Keychron8kHidClient_setMotionSync_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_250=Cell::new(U);
store(&v_enabled_250,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("motionSync"),v_enabled_250.get()])?);
}
Ok(U)
}
// Keychron8kHidClient_setAngleSnapping @ 485
fn v_Keychron8kHidClient_setAngleSnapping_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_252=Cell::new(U);
store(&v_enabled_252,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("angleSnapping"),v_enabled_252.get()])?);
}
Ok(U)
}
// Keychron8kHidClient_setRippleControl @ 488
fn v_Keychron8kHidClient_setRippleControl_253(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_254=Cell::new(U);
store(&v_enabled_254,arg(args,0));
{

return Ok(c.method(this,S("writeSensorFlag"),&[S("rippleControl"),v_enabled_254.get()])?);
}
Ok(U)
}
// Keychron8kHidClient_setPerformanceMode @ 492
fn v_Keychron8kHidClient_setPerformanceMode_255(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_256=Cell::new(U);
store(&v_enabled_256,arg(args,0));
{

if c.truth(B(!c.truth(c.get(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("features"))?,S("fps20k"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no 20K FPS mode.")])])?);}
return Ok(c.method(this,S("writeSensorFlag"),&[S("maxSpeed"),v_enabled_256.get()])?);
}
Ok(U)
}
// Keychron8kHidClient_setAngleTuning @ 497
fn v_Keychron8kHidClient_setAngleTuning_257(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_258=Cell::new(U);
store(&v_degrees_258,arg(args,0));
{
let v_confirmed_259=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_degrees_258.get()])?));if !c.truth(left){B(c.cmp(c.method(c.global("Math"),S("abs"),&[v_degrees_258.get()])?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ANGLE_LIMIT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" angle must be a whole number between -"),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ANGLE_LIMIT")?,S(" and "),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ANGLE_LIMIT")?,S(" degrees.")])])?);
}}
if c.truth(B(!c.truth(c.get(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("features"))?,S("angle"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This "),c.get(this,S("label"))?,S(" firmware does not support angle tuning.")])])?);
}}
let _=c.wait(c.method(this,S("writeSettings"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeAngle")?,U,&[v_degrees_258.get()])?])?)?;
store(&v_confirmed_259,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("angle"))?);
if c.truth(B(!c.eq(v_confirmed_259.get(),v_degrees_258.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_259.get(),S("° sensor angle instead of "),v_degrees_258.get(),S("°.")])])?);}
return Ok(v_confirmed_259.get());
}
Ok(U)
}
// Keychron8kHidClient_setDebounceTime @ 510
fn v_Keychron8kHidClient_setDebounceTime_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_debounceMs_261=Cell::new(U);
store(&v_debounceMs_261,arg(args,0));
{
let v_confirmed_262=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_debounceMs_261.get()])?));if !c.truth(left){B(c.cmp(v_debounceMs_261.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_debounceMs_261.get(),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" debounce must be between 0 and "),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeSettings"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDebounce")?,U,&[v_debounceMs_261.get()])?])?)?;
store(&v_confirmed_262,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_262.get(),v_debounceMs_261.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_262.get(),S(" ms debounce instead of "),v_debounceMs_261.get(),S(" ms.")])])?);}
return Ok(v_confirmed_262.get());
}
Ok(U)
}
// Keychron8kHidClient_setSleepTimeout @ 521
fn v_Keychron8kHidClient_setSleepTimeout_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_264=Cell::new(U);
store(&v_seconds_264,arg(args,0));
{
let v_minutes_265=Cell::new(U);
let v_packet_266=Cell::new(U);
let v_confirmed_267=Cell::new(U);
store(&v_minutes_265,c.method(c.global("Math"),S("round"),&[D(c.num(v_seconds_264.get())/c.num(D(60.0)))])?);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SLEEP_MINUTES")?,S("includes"),&[v_minutes_265.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" sleep timeout must be one of "),c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_SLEEP_MINUTES")?,S("join"),&[S(", ")])?,S(" minutes.")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_packet_266,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?])?);
let _={let obj=v_packet_266.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("sleep"))?)?};
let _={let obj=v_packet_266.get();let key=D(1.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_packet_266.get();let key=D(2.0);c.set(obj,key,v_minutes_265.get())?};
let _=c.wait(c.method(this,S("writeSettings"),&[v_packet_266.get()])?)?;
store(&v_confirmed_267,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("sleepMinutes"))?);
if c.truth(B(!c.eq(v_confirmed_267.get(),v_minutes_265.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept a "),v_confirmed_267.get(),S(" minute sleep timeout instead of "),v_minutes_265.get(),S(".")])])?);}
return Ok(D(c.num(v_confirmed_267.get())*c.num(D(60.0))));
}
Ok(U)
}
// Keychron8kHidClient_setProfile @ 538
fn v_Keychron8kHidClient_setProfile_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_269=Cell::new(U);
store(&v_profile_269,arg(args,0));
{
let v_status_270=Cell::new(U);
let v_packet_271=Cell::new(U);
let v_confirmed_272=Cell::new(U);
store(&v_status_270,c.wait(c.method(this,S("readSettings"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_269.get()])?));if !c.truth(left){B(c.cmp(v_profile_269.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_269.get(),c.method(c.global("Math"),S("min"),&[c.get(v_status_270.get(),S("profileCount"))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"PROFILE_MAX")?])?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" profile must be between 1 and "),c.get(v_status_270.get(),S("profileCount"))?,S(".")])])?);
}}
store(&v_packet_271,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?])?);
let _={let obj=v_packet_271.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("profile"))?)?};
let _={let obj=v_packet_271.get();let key=D(1.0);c.set(obj,key,D(c.num(v_profile_269.get())-c.num(D(1.0))))?};
let _=c.wait(c.method(this,S("writeSettings"),&[v_packet_271.get()])?)?;
store(&v_confirmed_272,c.add(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("profile"))?,D(1.0)));
if c.truth(B(!c.eq(v_confirmed_272.get(),v_profile_269.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept profile "),v_confirmed_272.get(),S(".")])])?);}
return Ok(v_confirmed_272.get());
}
Ok(U)
}
// callback @ 556
fn v_callback_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_274=caps[0];
let v_entry_285=Cell::new(U);
store(&v_entry_285,arg(args,0));
Ok(B(c.eq(c.get(v_entry_285.get(),S("name"))?,c.val(v_button_274))))
}
// callback @ 563
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_277=caps[0];
let v_expected_279=caps[1];
let v_entry_287=Cell::new(U);
store(&v_entry_287,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(c.get(v_entry_287.get(),S("button"))?,S("index"))?,c.get(c.val(v_slot_277),S("index"))?))){c.val(v_expected_279)}else{c.get(v_entry_287.get(),S("action"))?}})
}
// callback @ 570
fn v_callback_288(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_289=Cell::new(U);
store(&v_bytes_289,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_289.get(),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ACK")?));if c.truth(left){B(c.eq(c.get(v_bytes_289.get(),D(2.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("writeButton"))?))}else{left}})
}
// Keychron8kHidClient_setButtonMapping @ 553
fn v_Keychron8kHidClient_setButtonMapping_273(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_274=c.slot(U);
let v_action_275=Cell::new(U);
c.assign(v_button_274,arg(args,0));
store(&v_action_275,arg(args,1));
{
let v_buttons_276=Cell::new(U);
let v_slot_277=c.slot(U);
let v_code_278=Cell::new(U);
let v_expected_279=c.slot(U);
let v_after_280=Cell::new(U);
let v_packet_281=Cell::new(U);
let v_reply_282=Cell::new(U);
let v_confirmed_283=Cell::new(U);
let _=c.wait(c.method(this,S("readModel"),&[c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?;
store(&v_buttons_276,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtons")?,U,&[{let left=c.get(this,S("model"))?;if left.nil(){U}else{left}}])?);
c.assign(v_slot_277,c.method(v_buttons_276.get(),S("find"),&[c.func(v_callback_284,false,Some(this),&[v_button_274])])?);
if c.truth(B(!c.truth(c.val(v_slot_277)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no \""),c.val(v_button_274),S("\" button.")])])?);}
store(&v_code_278,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeButton")?,U,&[v_action_275.get(),S("8k")])?);
if c.truth(B(!c.truth(v_code_278.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_action_275.get(),S("\".")])])?);}
c.assign(v_expected_279,{if c.truth(B(c.eq(v_action_275.get(),S("Default")))){c.get(c.val(v_slot_277),S("defaultAction"))?}else{v_action_275.get()}});
store(&v_after_280,c.method(c.wait(c.method(this,S("readButtons"),&[])?)?,S("map"),&[c.func(v_callback_286,false,Some(this),&[v_slot_277,v_expected_279])])?);
if c.truth(B(!c.truth(c.method(v_after_280.get(),S("includes"),&[S("Left Click")])?))){return Err(c.new_(c.global("Error"),&[S("Keep at least one button as Left Click.")])?);}
store(&v_packet_281,c.new_(c.global("Uint8Array"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?])?);
let _={let obj=v_packet_281.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("writeButton"))?)?};
let _={let obj=v_packet_281.get();let key=D(1.0);c.set(obj,key,c.get(c.val(v_slot_277),S("index"))?)?};
let _=c.method(v_packet_281.get(),S("set"),&[v_code_278.get(),D(3.0)])?;
store(&v_reply_282,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.method(c.global("Array"),S("from"),&[v_packet_281.get()])?,c.func(v_callback_288,false,Some(this),&[])])?)?);
if c.truth(B(!c.eq(c.get(v_reply_282.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" rejected the "),c.val(v_button_274),S(" button (code "),c.get(v_reply_282.get(),D(1.0))?,S(").")])])?);}
store(&v_confirmed_283,c.wait(c.method(this,S("readButton"),&[c.val(v_slot_277)])?)?);
if c.truth(B(!c.eq(v_confirmed_283.get(),c.val(v_expected_279)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_confirmed_283.get(),S(" on "),c.val(v_button_274),S(" instead of "),v_action_275.get(),S(".")])])?);}
}
Ok(U)
}
// Keychron8kHidClient_setLighting @ 577
fn v_Keychron8kHidClient_setLighting_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_291=Cell::new(U);
store(&v_lighting_291,arg(args,0));
{
let v_offered_292=Cell::new(U);
let v_light_293=Cell::new(U);
let v_packet_294=Cell::new(U);
let v_confirmed_295=Cell::new(U);
let _=c.wait(c.method(this,S("readModel"),&[c.wait(c.method(this,S("readIdentity"),&[])?)?])?)?;
store(&v_offered_292,'v_opt_296: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_296 U;}optional},S("light"))?});
if c.truth(B(!c.truth(v_offered_292.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" has no lighting.")])])?);}
store(&v_light_293,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeLighting")?,U,&[v_lighting_291.get(),v_offered_292.get()])?);
store(&v_packet_294,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?])?);
let _={let obj=v_packet_294.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("writeLighting"))?)?};
let _=c.method(v_packet_294.get(),S("set"),&[c.list(&{let mut v_v_297=Vec::new();v_v_297.push(c.get(v_light_293.get(),S("mode"))?);v_v_297.push(c.get(v_light_293.get(),S("brightness"))?);v_v_297.push(c.get(v_light_293.get(),S("speed"))?);v_v_297.extend(c.items(c.get(v_light_293.get(),S("rgb"))?)?);v_v_297}),D(1.0)])?;
let _=c.wait(c.method(this,S("writeSettings"),&[v_packet_294.get()])?)?;
store(&v_confirmed_295,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLighting")?,U,&[c.wait(c.method(this,S("readLight"),&[])?)?,v_offered_292.get()])?);
if c.truth(B(!c.eq(c.get(v_confirmed_295.get(),S("mode"))?,c.get(v_lighting_291.get(),S("mode"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept its "),{let left=c.get(v_confirmed_295.get(),S("mode"))?;if left.nil(){S("previous")}else{left}},S(" lighting.")])])?);}
return Ok(v_confirmed_295.get());
}
Ok(U)
}
// Keychron8kHidClient_label @ 592
fn v_Keychron8kHidClient_label_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_299: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_299 U;}optional},S("name"))?};if left.nil(){S("Keychron mouse")}else{left}});
}
Ok(U)
}
// Keychron8kHidClient_writeSensorFlag @ 595
fn v_Keychron8kHidClient_writeSensorFlag_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flag_301=Cell::new(U);
let v_enabled_302=Cell::new(U);
store(&v_flag_301,arg(args,0));
store(&v_enabled_302,arg(args,1));
{
let v_confirmed_303=Cell::new(U);
store(&v_confirmed_303,c.wait(c.method(this,S("writeSensor"),&[{let v_obj_304=c.obj(&[]);c.copy(v_obj_304,c.wait(c.method(this,S("readSettings"),&[])?)?)?;
c.set(v_obj_304,v_flag_301.get(),v_enabled_302.get())?;v_obj_304}])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_303.get(),v_flag_301.get())?,v_enabled_302.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept "),v_flag_301.get(),S(" "),{if c.truth(c.get(v_confirmed_303.get(),v_flag_301.get())?){S("on")}else{S("off")}},S(".")])])?);}
return Ok(c.get(v_confirmed_303.get(),v_flag_301.get())?);
}
Ok(U)
}
// Keychron8kHidClient_writeSensor @ 607
fn v_Keychron8kHidClient_writeSensor_305(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_306=Cell::new(U);
store(&v_next_306,arg(args,0));
{
let v_levelMode_307=Cell::new(U);
store(&v_levelMode_307,B(c.eq(c.get(c.method(this,S("liftOffChoices"),&[v_next_306.get()])?,S("kind"))?,S("level"))));
let _=c.wait(c.method(this,S("writeSettings"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeSensor")?,U,&[{let v_obj_308=c.obj(&[]);c.copy(v_obj_308,v_next_306.get())?;
c.set(v_obj_308,S("lod"),{if c.truth(v_levelMode_307.get()){D(0.0)}else{c.get(v_next_306.get(),S("lod"))?}})?;
c.set(v_obj_308,S("lodLevel"),{if c.truth(v_levelMode_307.get()){c.get(v_next_306.get(),S("lodLevel"))?}else{D(0.0)}})?;v_obj_308}])?])?)?;
return Ok(c.wait(c.method(this,S("readSettings"),&[])?)?);
}
Ok(U)
}
// Keychron8kHidClient_writeLiftOff @ 616
fn v_Keychron8kHidClient_writeLiftOff_309(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_310=Cell::new(U);
let v_kind_311=Cell::new(U);
let v_code_312=Cell::new(U);
store(&v_status_310,arg(args,0));
store(&v_kind_311,arg(args,1));
store(&v_code_312,arg(args,2));
{
let v_confirmed_313=Cell::new(U);
let v_actual_314=Cell::new(U);
store(&v_confirmed_313,c.wait(c.method(this,S("writeSensor"),&[{if c.truth(B(c.eq(v_kind_311.get(),S("level")))){{let v_obj_315=c.obj(&[]);c.copy(v_obj_315,v_status_310.get())?;
c.set(v_obj_315,S("lodLevel"),v_code_312.get())?;v_obj_315}}else{{let v_obj_316=c.obj(&[]);c.copy(v_obj_316,v_status_310.get())?;
c.set(v_obj_316,S("lod"),v_code_312.get())?;v_obj_316}}}])?)?);
store(&v_actual_314,{if c.truth(B(c.eq(v_kind_311.get(),S("level")))){c.get(v_confirmed_313.get(),S("lodLevel"))?}else{c.get(v_confirmed_313.get(),S("lod"))?}});
if c.truth(B(!c.eq(v_actual_314.get(),v_code_312.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" kept lift-off "),v_kind_311.get(),S(" "),v_actual_314.get(),S(".")])])?);}
}
Ok(U)
}
// callback @ 632
fn v_callback_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_323=Cell::new(U);
let v_b_324=Cell::new(U);
store(&v_a_323,arg(args,0));
store(&v_b_324,arg(args,1));
Ok(D(c.num(c.get(v_a_323.get(),D(0.0))?)-c.num(c.get(v_b_324.get(),D(0.0))?)))
}
// Keychron8kHidClient_liftOffChoices @ 627
fn v_Keychron8kHidClient_liftOffChoices_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_318=Cell::new(U);
store(&v_status_318,arg(args,0));
{
let v_model_319=Cell::new(U);
let v_codes_320=Cell::new(U);
let v_levels_321=Cell::new(U);
store(&v_model_319,c.get(this,S("model"))?);
store(&v_codes_320,{if c.truth(v_model_319.get()){{let left=c.get(v_model_319.get(),S("lod"))?;if left.nil(){c.list(&[])}else{left}}}else{c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_STANDARD_LOD")?}});
if c.truth(B(!c.truth(c.get(c.get(v_status_318.get(),S("features"))?,S("lodLevel"))?))){return Ok(c.obj(&[(S("kind"),S("code")),
(S("choices"),v_codes_320.get())]));}
store(&v_levels_321,c.method(c.list(&{let mut v_v_325=Vec::new();v_v_325.extend(c.items({if c.truth('v_opt_326: {c.get({let optional=c.get({let optional=v_model_319.get();if optional.nil(){break 'v_opt_326 U;}optional},S("lodLevels"))?;if optional.nil(){break 'v_opt_326 U;}optional},S("length"))?}){c.get(v_model_319.get(),S("lodLevels"))?}else{v_codes_320.get()}})?);v_v_325}),S("sort"),&[c.func(v_callback_322,false,Some(this),&[])])?);
return Ok(c.obj(&[(S("kind"),S("level")),
(S("choices"),{if c.truth(B(c.cmp(c.get(v_status_318.get(),S("lodCount"))?,D(0.0))>0.0)){c.method(v_levels_321.get(),S("slice"),&[D(0.0),c.get(v_status_318.get(),S("lodCount"))?])?}else{v_levels_321.get()}})]));
}
Ok(U)
}
// callback @ 639
fn v_callback_333(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_model_330=caps[0];
let v_rate_334=Cell::new(U);
store(&v_rate_334,arg(args,0));
Ok(B(c.cmp(v_rate_334.get(),c.get(c.val(v_model_330),S("maxPollingHz"))?)<=0.0))
}
// callback @ 640
fn v_callback_335(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_336=Cell::new(U);
store(&v_rate_336,arg(args,0));
Ok(B(!c.eq(v_rate_336.get(),U)))
}
// callback @ 640
fn v_callback_337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_338=Cell::new(U);
store(&v_value_338,arg(args,0));
Ok(c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,v_value_338.get())?)
}
// callback @ 641
fn v_callback_339(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_340=Cell::new(U);
let v_b_341=Cell::new(U);
store(&v_a_340,arg(args,0));
store(&v_b_341,arg(args,1));
Ok(D(c.num(v_a_340.get())-c.num(v_b_341.get())))
}
// Keychron8kHidClient_supportedRates @ 636
fn v_Keychron8kHidClient_supportedRates_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_328=Cell::new(U);
let v_polling_329=Cell::new(U);
store(&v_status_328,arg(args,0));
store(&v_polling_329,arg(args,1));
{
let v_model_330=c.slot(U);
let v_rates_331=Cell::new(U);
let v_unique_332=Cell::new(U);
c.assign(v_model_330,c.get(this,S("model"))?);
store(&v_rates_331,{if c.truth({let left=c.get(c.get(v_status_328.get(),S("features"))?,S("pollingGears"))?;if c.truth(left){c.val(v_model_330)}else{left}}){c.method(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,S("filter"),&[c.func(v_callback_333,false,Some(this),&[v_model_330])])?}else{c.method(c.method(c.method(c.get(v_polling_329.get(),S("table"))?,S("slice"),&[D(0.0),c.get(v_polling_329.get(),S("count"))?])?,S("map"),&[c.func(v_callback_337,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_335,false,Some(this),&[])])?}});
store(&v_unique_332,c.method(c.list(&{let mut v_v_342=Vec::new();v_v_342.extend(c.items(c.new_(c.global("Set"),&[v_rates_331.get()])?)?);v_v_342}),S("sort"),&[c.func(v_callback_339,false,Some(this),&[])])?);
return Ok({if c.truth(c.get(v_unique_332.get(),S("length"))?){v_unique_332.get()}else{c.list(&[{let left=c.get(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_POLLING_RATES")?,{let left=c.get(c.get(v_polling_329.get(),S("table"))?,c.get(v_polling_329.get(),S("level"))?)?;if left.nil(){D(2.0)}else{left}})?;if left.nil(){D(1000.0)}else{left}}])}});
}
Ok(U)
}
// Keychron8kHidClient_connectionDetail @ 644
fn v_Keychron8kHidClient_connectionDetail_343(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_344=Cell::new(U);
store(&v_identity_344,arg(args,0));
{
let v_receiver_345=Cell::new(U);
if c.truth(B(c.eq(c.get(v_identity_344.get(),S("workMode"))?,D(2.0)))){return Ok(S("Bluetooth"));}
if c.truth(B(c.eq(c.get(v_identity_344.get(),S("workMode"))?,D(0.0)))){return Ok(S("Wired USB"));}
store(&v_receiver_345,c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RECEIVERS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok({if c.truth(v_receiver_345.get()){c.concat(&[S("2.4 GHz ("),v_receiver_345.get(),S(")")])}else{S("2.4 GHz receiver")}});
}
Ok(U)
}
// Keychron8kHidClient_unreachableStatus @ 652
fn v_Keychron8kHidClient_unreachableStatus_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_347=Cell::new(U);
store(&v_identity_347,arg(args,0));
{
let v_name_348=Cell::new(U);
store(&v_name_348,c.get(this,S("label"))?);
return Ok(c.obj(&[(S("brand"),S("Keychron")),
(S("name"),v_name_348.get()),
(S("ui"),c.obj(&[(S("family"),S("keychron-8k")),
(S("defaultDisplayName"),v_name_348.get()),
(S("settingsReady"),B(false)),
(S("statusNote"),{if c.truth(B(c.eq(c.get(v_identity_347.get(),S("workMode"))?,D(1.0)))){S("The mouse did not answer through the receiver. Wake it and reconnect.")}else{S("The mouse did not answer its settings reads. Reconnect it and try again.")}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(B(c.eq(c.get(v_identity_347.get(),S("workMode"))?,D(0.0)))){S("Wired")}else{S("Wireless")}}),
(S("liftOffDistance"),Null),
(S("firmware"),{if c.truth(c.get(v_identity_347.get(),S("firmware"))?){c.list(&[c.get(v_identity_347.get(),S("firmware"))?])}else{c.list(&[])}})]));
}
Ok(U)
}
// Keychron8kHidClient_requireDpi @ 675
fn v_Keychron8kHidClient_requireDpi_349(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_350=Cell::new(U);
let v_status_351=Cell::new(U);
store(&v_dpi_350,arg(args,0));
store(&v_status_351,arg(args,1));
{
let v_min_352=Cell::new(U);
let v_max_353=Cell::new(U);
let v_step_354=Cell::new(U);
let v_v_355=c.method(this,S("modelDpiLimits"),&[v_status_351.get()])?;store(&v_min_352,c.get(v_v_355,S("min"))?);store(&v_max_353,c.get(v_v_355,S("max"))?);store(&v_step_354,c.get(v_v_355,S("step"))?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_350.get()])?));if !c.truth(left){B(c.cmp(v_dpi_350.get(),v_min_352.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_350.get(),v_max_353.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_350.get())%c.num(v_step_354.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" DPI must be a multiple of "),v_step_354.get(),S(" between "),v_min_352.get(),S(" and "),v_max_353.get(),S(".")])])?);
}}
}
Ok(U)
}
// Keychron8kHidClient_requireStage @ 681
fn v_Keychron8kHidClient_requireStage_356(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_357=Cell::new(U);
let v_stageCount_358=Cell::new(U);
store(&v_stage_357,arg(args,0));
store(&v_stageCount_358,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_357.get()])?));if !c.truth(left){B(c.cmp(v_stage_357.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_357.get(),v_stageCount_358.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),v_stageCount_358.get(),S(".")])])?);
}}
}
Ok(U)
}
// Keychron8kHidClient_modelDpiLimits @ 687
fn v_Keychron8kHidClient_modelDpiLimits_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_360=Cell::new(U);
store(&v_status_360,arg(args,0));
{
let v_min_361=Cell::new(U);
let v_max_362=Cell::new(U);
let v_v_364={let left='v_opt_363: {c.get({let optional=c.get(this,S("model"))?;if optional.nil(){break 'v_opt_363 U;}optional},S("dpi"))?};if left.nil(){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DEFAULT_DPI")?}else{left}};store(&v_min_361,c.get(v_v_364,D(0.0))?);store(&v_max_362,c.get(v_v_364,D(1.0))?);
return Ok(c.obj(&[(S("min"),v_min_361.get()),
(S("max"),{if c.truth({let left='v_opt_365: {c.get(c.get({let optional=v_status_360.get();if optional.nil(){break 'v_opt_365 U;}optional},S("features"))?,S("dpiLimits"))?};if c.truth(left){B(c.cmp(c.get(v_status_360.get(),S("dpiMax"))?,v_min_361.get())>0.0)}else{left}}){c.get(v_status_360.get(),S("dpiMax"))?}else{v_max_362.get()}}),
(S("step"),{if c.truth({let left='v_opt_366: {c.get(c.get({let optional=v_status_360.get();if optional.nil(){break 'v_opt_366 U;}optional},S("features"))?,S("dpiLimits"))?};if c.truth(left){B(c.cmp(c.get(v_status_360.get(),S("dpiStep"))?,D(0.0))>0.0)}else{left}}){c.get(v_status_360.get(),S("dpiStep"))?}else{c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STEP")?}})]));
}
Ok(U)
}
// Keychron8kHidClient_readSettings @ 695
fn v_Keychron8kHidClient_readSettings_367(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_368=Cell::new(U);
let v_status_369=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_identity_368,c.wait(c.method(this,S("readIdentity"),&[])?)?);
let _=c.wait(c.method(this,S("readModel"),&[v_identity_368.get()])?)?;
store(&v_status_369,c.method(this,S("parseStatus"),&[c.wait(c.method(this,S("queryStatus"),&[])?)?,v_identity_368.get()])?);
let _={let obj=this;let key=S("dpiLimits");c.set(obj,key,c.method(this,S("modelDpiLimits"),&[v_status_369.get()])?)?};
return Ok(v_status_369.get());
}
Ok(U)
}
// callback @ 713
fn v_callback_375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 717
fn v_callback_376(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_version_372=caps[0];


Ok({if c.truth(c.val(v_version_372)){c.call(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"decodeFirmwareNibbles")?,U,&[c.val(v_version_372)])?}else{Null}})
}
// callback @ 716
fn v_callback_377(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_version_372=caps[0];
let v_bytes_378=Cell::new(U);
store(&v_bytes_378,arg(args,0));
Ok({let left=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherFirmware")?,U,&[v_bytes_378.get()])?;if left.nil(){{if c.truth(c.val(v_version_372)){c.call(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"decodeFirmwareNibbles")?,U,&[c.val(v_version_372)])?}else{Null}}}else{left}})
}
// callback @ 715
fn v_callback_379(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_380=Cell::new(U);
store(&v_bytes_380,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_380.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("firmware"))?)))
}
// Keychron8kHidClient_readIdentity @ 708
fn v_Keychron8kHidClient_readIdentity_370(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_fallbackMode_371=Cell::new(U);
let v_version_372=c.slot(U);
let v_workMode_373=Cell::new(U);
let v_firmware_374=Cell::new(U);
if c.truth(c.get(this,S("identity"))?){return Ok(c.get(this,S("identity"))?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_fallbackMode_371,{if c.truth(c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?){D(1.0)}else{D(0.0)}});
c.assign(v_version_372,c.wait(c.method(c.method(this,S("querySettings"),&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("version"))?,c.list(&[v_fallbackMode_371.get()])])?,S("catch"),&[c.func(v_callback_375,false,Some(this),&[])])?)?);
store(&v_workMode_373,{if c.truth(c.val(v_version_372)){D((c.int({let left=c.get(c.val(v_version_372),D(9.0))?;if left.nil(){v_fallbackMode_371.get()}else{left}})&c.int(D(7.0)))as f64)}else{v_fallbackMode_371.get()}});
store(&v_firmware_374,c.wait(c.method(c.method(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("firmware"))?,v_workMode_373.get()]),c.func(v_callback_379,false,Some(this),&[])])?,S("then"),&[c.func(v_callback_377,false,Some(this),&[v_version_372])])?,S("catch"),&[c.func(v_callback_376,false,Some(this),&[v_version_372])])?)?);
let _={let obj=this;let key=S("identity");c.set(obj,key,c.obj(&[(S("firmware"),v_firmware_374.get()),
(S("workMode"),v_workMode_373.get()),
(S("version"),{if c.truth(c.val(v_version_372)){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_version_372),D(1.0)])?}else{D(0.0)}}),
(S("productId"),{if c.truth(c.val(v_version_372)){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_version_372),D(5.0)])?}else{Null}}),
(S("flags"),{if c.truth(c.val(v_version_372)){c.list(&[{let left=c.get(c.val(v_version_372),D(11.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_version_372),D(12.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_version_372),D(13.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_version_372),D(15.0))?;if left.nil(){D(0.0)}else{left}}])}else{c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}})]))?};
return Ok(c.get(this,S("identity"))?);
}
Ok(U)
}
// callback @ 736
fn v_callback_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// Keychron8kHidClient_readModel @ 731
fn v_Keychron8kHidClient_readModel_381(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_identity_382=Cell::new(U);
store(&v_identity_382,arg(args,0));
{
let v_model_383=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("model"))?,U))){return Ok(c.get(this,S("model"))?);}
store(&v_model_383,{let left=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[c.get(v_identity_382.get(),S("productId"))?])?}else{left}});
if c.truth({let left=B(!c.truth(v_model_383.get()));if c.truth(left){B(c.eq(c.get(v_identity_382.get(),S("workMode"))?,D(1.0)))}else{left}}){{
let v_list_384=Cell::new(U);
store(&v_list_384,c.wait(c.method(c.method(this,S("querySettings"),&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("receiverState"))?,c.list(&[])])?,S("catch"),&[c.func(v_callback_385,false,Some(this),&[])])?)?);
let _={store(&v_model_383,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronLauncherMouse")?,U,&[{if c.truth(v_list_384.get()){c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeConnectedMouse")?,U,&[v_list_384.get()])?}else{Null}}])?)};
}}
let _={let obj=this;let key=S("model");c.set(obj,key,{let left=v_model_383.get();if left.nil(){Null}else{left}})?};
return Ok(c.get(this,S("model"))?);
}
Ok(U)
}
// Keychron8kHidClient_parseStatus @ 742
fn v_Keychron8kHidClient_parseStatus_386(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_387=Cell::new(U);
let v_identity_388=Cell::new(U);
store(&v_bytes_387,arg(args,0));
store(&v_identity_388,arg(args,1));
{
let v_flags_389=Cell::new(U);
let v_angle_390=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_bytes_387.get(),S("length"))?,D(51.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_387.get(),D(0.0))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_COMMAND")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" returned an invalid status report.")])])?);
}}
store(&v_flags_389,{if c.truth(B(c.cmp(c.get(v_identity_388.get(),S("version"))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"FLAGS_IN_VERSION_REPLY")?)>=0.0)){c.get(v_identity_388.get(),S("flags"))?}else{c.list(&[{let left=c.get(v_bytes_387.get(),D(26.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_387.get(),D(53.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_387.get(),D(60.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)])}});
store(&v_angle_390,{let left=c.get(v_bytes_387.get(),D(55.0))?;if left.nil(){D(0.0)}else{left}});
return Ok({let v_obj_391=c.obj(&[]);c.copy(v_obj_391,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeSettings")?,U,&[v_bytes_387.get()])?)?;
c.set(v_obj_391,S("profileCount"),c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_387.get(),D(50.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"PROFILE_MAX")?])?)?;
c.set(v_obj_391,S("pollingTable"),c.method(c.global("Array"),S("from"),&[c.method(v_bytes_387.get(),S("slice"),&[D(43.0),c.add(D(43.0),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?)])?])?)?;
c.set(v_obj_391,S("pollingCount"),c.method(c.global("Math"),S("min"),&[{let left=c.get(v_bytes_387.get(),D(49.0))?;if !c.truth(left){c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?}else{left}},c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?])?)?;
c.set(v_obj_391,S("dpiMax"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[v_bytes_387.get(),D(40.0)])?)?;
c.set(v_obj_391,S("dpiStep"),{let left=c.get(v_bytes_387.get(),D(42.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_391,S("maxSpeed"),B(!c.eq(D((c.int({let left=c.get(v_bytes_387.get(),D(52.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(1.0)))as f64),D(0.0))))?;
c.set(v_obj_391,S("angle"),{if c.truth(B(c.cmp(v_angle_390.get(),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ANGLE_LIMIT")?)>0.0)){D(c.num(v_angle_390.get())-c.num(D(256.0)))}else{v_angle_390.get()}})?;
c.set(v_obj_391,S("lodLevel"),D((c.int({let left=c.get(v_bytes_387.get(),D(61.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(15.0)))as f64))?;
c.set(v_obj_391,S("lodCount"),D((c.int({let left=c.get(v_bytes_387.get(),D(61.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(D(4.0))&31))as f64))?;
c.set(v_obj_391,S("sleepMinutes"),{let left=c.get(v_bytes_387.get(),D(18.0))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_391,S("batteryPercent"),D((c.int({let left=c.get(v_bytes_387.get(),D(19.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(127.0)))as f64))?;
c.set(v_obj_391,S("charging"),B(!c.eq(D((c.int({let left=c.get(v_bytes_387.get(),D(19.0))?;if left.nil(){D(0.0)}else{left}})&c.int(D(128.0)))as f64),D(0.0))))?;
c.set(v_obj_391,S("features"),c.call(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"decodeFeatures")?,U,&[{let left=c.get(v_flags_389.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_flags_389.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_flags_389.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_flags_389.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}])?)?;v_obj_391});
}
Ok(U)
}
// callback @ 777
fn v_callback_398(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_399=Cell::new(U);
store(&v_reply_399,arg(args,0));
Ok(B(c.eq(c.get(v_reply_399.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("readXy"))?)))
}
// callback @ 782
fn v_callback_400(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_395=caps[0];
let v___401=Cell::new(U);
let v_stage_402=Cell::new(U);
store(&v___401,arg(args,0));
store(&v_stage_402,arg(args,1));
Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_bytes_395),c.add(D(5.0),D(c.num(v_stage_402.get())*c.num(D(2.0))))])?)
}
// callback @ 785
fn v_callback_403(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_395=caps[0];
let v___404=Cell::new(U);
let v_stage_405=Cell::new(U);
store(&v___404,arg(args,0));
store(&v_stage_405,arg(args,1));
Ok(c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"readU16")?,U,&[c.val(v_bytes_395),c.add(D(21.0),D(c.num(v_stage_405.get())*c.num(D(2.0))))])?)
}
// callback @ 788
fn v_callback_406(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_395=caps[0];
let v___407=Cell::new(U);
let v_bit_408=Cell::new(U);
store(&v___407,arg(args,0));
store(&v_bit_408,arg(args,1));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_bytes_395),D(37.0))?;if left.nil(){D(0.0)}else{left}})>>(c.int(v_bit_408.get())&31))as f64))&c.int(D(1.0)))as f64))
}
// Keychron8kHidClient_readDpi @ 768
fn v_Keychron8kHidClient_readDpi_392(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_393=Cell::new(U);
let v_identity_394=Cell::new(U);
store(&v_status_393,arg(args,0));
store(&v_identity_394,arg(args,1));
{
let v_bytes_395=c.slot(U);
let v_stageCount_396=Cell::new(U);
let v_levels_397=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(v_status_393.get(),S("features"))?,S("separateDpi"))?))){{

return Ok(c.obj(&[(S("activeStage"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveStage")?,U,&[v_status_393.get(),c.get(v_identity_394.get(),S("workMode"))?])?),
(S("stages"),c.get(v_status_393.get(),S("dpiStages"))?),
(S("stageCount"),c.get(v_status_393.get(),S("stageCount"))?),
(S("xy"),Null)]));
}}
c.assign(v_bytes_395,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("readXy"))?]),c.func(v_callback_398,false,Some(this),&[])])?)?);
store(&v_stageCount_396,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_395),D(4.0))?;if !c.truth(left){c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?}else{left}},c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?])?);
store(&v_levels_397,{let left=c.get(c.val(v_bytes_395),c.add(D(1.0),c.method(c.global("Math"),S("min"),&[c.get(v_identity_394.get(),S("workMode"))?,D(2.0)])?))?;if left.nil(){D(0.0)}else{left}});
return Ok(c.obj(&[(S("activeStage"),c.method(c.global("Math"),S("min"),&[D((c.int(v_levels_397.get())&c.int(D(15.0)))as f64),D(c.num(v_stageCount_396.get())-c.num(D(1.0)))])?),
(S("stages"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?)]),c.func(v_callback_400,false,Some(this),&[v_bytes_395])])?),
(S("stageCount"),v_stageCount_396.get()),
(S("xy"),c.obj(&[(S("y"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"KEYCHRON_DPI_STAGE_COUNT")?)]),c.func(v_callback_403,false,Some(this),&[v_bytes_395])])?),
(S("enable"),{if c.truth(B(c.cmp(c.get(v_identity_394.get(),S("version"))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"FLAGS_IN_VERSION_REPLY")?)>=0.0)){c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(8.0))]),c.func(v_callback_406,false,Some(this),&[v_bytes_395])])?}else{c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_395),S("slice"),&[D(37.0),D(45.0)])?])?}})]))]));
}
Ok(U)
}
// callback @ 809
fn v_callback_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_416=caps[0];
let v_current_410=caps[1];
let v_y_413=caps[2];
let v_x_420=Cell::new(U);
let v_stage_421=Cell::new(U);
store(&v_x_420,arg(args,0));
store(&v_stage_421,arg(args,1));
{

let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[c.val(v_packet_416),c.add(D(5.0),D(c.num(v_stage_421.get())*c.num(D(2.0)))),v_x_420.get()])?;
let _=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"writeU16")?,U,&[c.val(v_packet_416),c.add(D(21.0),D(c.num(v_stage_421.get())*c.num(D(2.0)))),{if c.truth(B(c.eq(v_x_420.get(),c.get(c.get(c.val(v_current_410),S("stages"))?,v_stage_421.get())?))){{let left=c.get(c.val(v_y_413),v_stage_421.get())?;if left.nil(){v_x_420.get()}else{left}}}else{v_x_420.get()}}])?;
}
Ok(U)
}
// callback @ 814
fn v_callback_422(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_423=Cell::new(U);
let v_bit_424=Cell::new(U);
let v_index_425=Cell::new(U);
store(&v_mask_423,arg(args,0));
store(&v_bit_424,arg(args,1));
store(&v_index_425,arg(args,2));
Ok(D((c.int(v_mask_423.get())|c.int(D((c.int(D((c.int(v_bit_424.get())&c.int(D(1.0)))as f64))<<(c.int(v_index_425.get())&31))as f64)))as f64))
}
// callback @ 817
fn v_callback_426(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_427=Cell::new(U);
store(&v_bytes_427,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_427.get(),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ACK")?));if c.truth(left){B(c.eq(c.get(v_bytes_427.get(),D(2.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("writeXy"))?))}else{left}})
}
// Keychron8kHidClient_writeDpi @ 797
fn v_Keychron8kHidClient_writeDpi_409(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_410=c.slot(U);
let v_next_411=Cell::new(U);
let v_identity_412=Cell::new(U);
c.assign(v_current_410,arg(args,0));
store(&v_next_411,arg(args,1));
store(&v_identity_412,arg(args,2));
{
let v_y_413=c.slot(U);
let v_enable_414=Cell::new(U);
let v_v6_415=Cell::new(U);
let v_packet_416=c.slot(U);
let v_reply_417=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.val(v_current_410),S("xy"))?))){{

let _=c.wait(c.method(this,S("writeSettings"),&[c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronEncodeDpi")?,U,&[c.get(v_next_411.get(),S("activeStage"))?,c.get(v_next_411.get(),S("stages"))?,c.get(v_next_411.get(),S("stageCount"))?])?])?)?;
return Ok(c.wait(c.method(this,S("readDpi"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,v_identity_412.get()])?)?);
}}
let v_v_418=c.get(c.val(v_current_410),S("xy"))?;c.assign(v_y_413,c.get(v_v_418,S("y"))?);store(&v_enable_414,c.get(v_v_418,S("enable"))?);
store(&v_v6_415,B(c.cmp(c.get(v_identity_412.get(),S("version"))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"FLAGS_IN_VERSION_REPLY")?)>=0.0));
c.assign(v_packet_416,c.new_(c.global("Uint8Array"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?])?);
let _={let obj=c.val(v_packet_416);let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("writeXy"))?)?};
let _=c.method(c.val(v_packet_416),S("fill"),&[{if c.truth(v_v6_415.get()){c.get(v_next_411.get(),S("activeStage"))?}else{D((c.int(D((c.int(c.get(v_next_411.get(),S("activeStage"))?)<<(c.int(D(4.0))&31))as f64))|c.int(c.get(v_next_411.get(),S("activeStage"))?))as f64)}},D(1.0),D(4.0)])?;
let _={let obj=c.val(v_packet_416);let key=D(4.0);c.set(obj,key,c.get(v_next_411.get(),S("stageCount"))?)?};
let _=c.method(c.get(v_next_411.get(),S("stages"))?,S("forEach"),&[c.func(v_callback_419,false,Some(this),&[v_packet_416,v_current_410,v_y_413])])?;
if c.truth(v_v6_415.get()){let _={let obj=c.val(v_packet_416);let key=D(37.0);c.set(obj,key,c.method(v_enable_414.get(),S("reduce"),&[c.func(v_callback_422,false,Some(this),&[]),D(0.0)])?)?};}else{let _=c.method(c.val(v_packet_416),S("set"),&[c.method(v_enable_414.get(),S("slice"),&[D(0.0),D(8.0)])?,D(37.0)])?;}
store(&v_reply_417,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.method(c.global("Array"),S("from"),&[c.val(v_packet_416)])?,c.func(v_callback_426,false,Some(this),&[])])?)?);
if c.truth(B(!c.eq(c.get(v_reply_417.get(),D(1.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" rejected command 0x48 (code "),c.get(v_reply_417.get(),D(1.0))?,S(").")])])?);}
return Ok(c.wait(c.method(this,S("readDpi"),&[c.wait(c.method(this,S("readSettings"),&[])?)?,v_identity_412.get()])?)?);
}
Ok(U)
}
// callback @ 834
fn v_callback_434(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_431=caps[0];
let v_set_435=Cell::new(U);
store(&v_set_435,arg(args,0));
Ok(c.obj(&[(S("level"),{let left=c.get(c.val(v_bytes_431),c.add(D(1.0),v_set_435.get()))?;if left.nil(){D(0.0)}else{left}}),
(S("count"),c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_bytes_431),c.add(D(3.0),v_set_435.get()))?;if !c.truth(left){c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?}else{left}},c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?])?),
(S("table"),c.method(c.global("Array"),S("from"),&[c.method(c.val(v_bytes_431),S("slice"),&[c.add(D(5.0),D(c.num(v_set_435.get())*c.num(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?))),c.add(D(5.0),D(c.num(c.add(v_set_435.get(),D(1.0)))*c.num(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?)))])?])?)]))
}
// Keychron8kHidClient_readPolling @ 823
fn v_Keychron8kHidClient_readPolling_428(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_429=Cell::new(U);
let v_identity_430=Cell::new(U);
store(&v_status_429,arg(args,0));
store(&v_identity_430,arg(args,1));
{
let v_bytes_431=c.slot(U);
let v_sets_432=Cell::new(U);
let v_set_433=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(v_status_429.get(),S("features"))?,S("separatePolling"))?))){{

return Ok(c.obj(&[(S("level"),c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronActiveGear")?,U,&[v_status_429.get(),c.get(v_identity_430.get(),S("workMode"))?])?),
(S("count"),c.get(v_status_429.get(),S("pollingCount"))?),
(S("table"),c.get(v_status_429.get(),S("pollingTable"))?),
(S("sets"),Null),
(S("set"),D(0.0))]));
}}
c.assign(v_bytes_431,c.wait(c.method(this,S("querySettings"),&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("readPollingSets"))?,c.list(&[])])?)?);
store(&v_sets_432,c.method(c.list(&[D(0.0),D(1.0)]),S("map"),&[c.func(v_callback_434,false,Some(this),&[v_bytes_431])])?);
store(&v_set_433,{if c.truth(B(c.eq(c.get(v_identity_430.get(),S("workMode"))?,D(1.0)))){D(1.0)}else{D(0.0)}});
return Ok({let v_obj_436=c.obj(&[]);c.copy(v_obj_436,c.get(v_sets_432.get(),v_set_433.get())?)?;
c.set(v_obj_436,S("sets"),v_sets_432.get())?;
c.set(v_obj_436,S("set"),v_set_433.get())?;v_obj_436});
}
Ok(U)
}
// callback @ 854
fn v_callback_441(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_440=caps[0];
let v_set_442=Cell::new(U);
let v_index_443=Cell::new(U);
store(&v_set_442,arg(args,0));
store(&v_index_443,arg(args,1));
{

let _={let obj=c.val(v_packet_440);let key=c.add(D(1.0),v_index_443.get());c.set(obj,key,c.get(v_set_442.get(),S("level"))?)?};
let _={let obj=c.val(v_packet_440);let key=c.add(D(3.0),v_index_443.get());c.set(obj,key,c.get(v_set_442.get(),S("count"))?)?};
let _=c.method(c.val(v_packet_440),S("set"),&[c.method(c.get(v_set_442.get(),S("table"))?,S("slice"),&[D(0.0),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?])?,c.add(D(5.0),D(c.num(v_index_443.get())*c.num(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"POLLING_GEARS")?)))])?;
}
Ok(U)
}
// callback @ 854
fn v_callback_444(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_polling_438=caps[0];
let v_next_439=caps[1];
let v_set_445=Cell::new(U);
let v_index_446=Cell::new(U);
store(&v_set_445,arg(args,0));
store(&v_index_446,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_446.get(),c.get(c.val(v_polling_438),S("set"))?))){c.val(v_next_439)}else{v_set_445.get()}})
}
// Keychron8kHidClient_pollingPacket @ 843
fn v_Keychron8kHidClient_pollingPacket_437(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_polling_438=c.slot(U);
let v_next_439=c.slot(U);
c.assign(v_polling_438,arg(args,0));
c.assign(v_next_439,arg(args,1));
{
let v_packet_440=c.slot(U);
c.assign(v_packet_440,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?])?);
if c.truth(B(!c.truth(c.get(c.val(v_polling_438),S("sets"))?))){{

let _={let obj=c.val(v_packet_440);let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("polling"))?)?};
let _={let obj=c.val(v_packet_440);let key=D(1.0);c.set(obj,key,c.get(c.val(v_next_439),S("level"))?)?};
let _={let obj=c.val(v_packet_440);let key=D(2.0);c.set(obj,key,c.get(c.val(v_next_439),S("level"))?)?};
let _=c.method(c.val(v_packet_440),S("set"),&[c.method(c.get(c.val(v_next_439),S("table"))?,S("slice"),&[D(0.0),c.get(c.val(v_next_439),S("count"))?])?,D(3.0)])?;
let _={let obj=c.val(v_packet_440);let key=D(9.0);c.set(obj,key,c.get(c.val(v_next_439),S("count"))?)?};
return Ok(c.val(v_packet_440));
}}
let _={let obj=c.val(v_packet_440);let key=D(0.0);c.set(obj,key,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("writePollingSets"))?)?};
let _=c.method(c.method(c.get(c.val(v_polling_438),S("sets"))?,S("map"),&[c.func(v_callback_444,false,Some(this),&[v_polling_438,v_next_439])])?,S("forEach"),&[c.func(v_callback_441,false,Some(this),&[v_packet_440])])?;
return Ok(c.val(v_packet_440));
}
Ok(U)
}
// Keychron8kHidClient_readButtons @ 861
fn v_Keychron8kHidClient_readButtons_447(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buttons_448=Cell::new(U);
let v_result_449=Cell::new(U);
store(&v_buttons_448,c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronButtons")?,U,&[{let left=c.get(this,S("model"))?;if left.nil(){U}else{left}}])?);
if c.truth(B(!c.truth(c.get(v_buttons_448.get(),S("length"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("OpenMouse does not know the "),c.get(this,S("label"))?,S(" buttons.")])])?);}
store(&v_result_449,c.list(&[]));
{'v_loop_450: for elem in c.items(v_buttons_448.get())?{c.step()?;let v_button_451=Cell::new(U);store(&v_button_451,elem);'v_loop_450_next: {let _=c.method(v_result_449.get(),S("push"),&[c.obj(&[(S("button"),v_button_451.get()),
(S("action"),c.wait(c.method(this,S("readButton"),&[v_button_451.get()])?)?)])])?;}}}
return Ok(v_result_449.get());
}
Ok(U)
}
// callback @ 872
fn v_callback_455(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_453=caps[0];
let v_reply_456=Cell::new(U);
store(&v_reply_456,arg(args,0));
Ok({let left=B(c.eq(c.get(v_reply_456.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("readButton"))?));if c.truth(left){B(c.eq(c.get(v_reply_456.get(),D(1.0))?,c.get(c.val(v_button_453),S("index"))?))}else{left}})
}
// Keychron8kHidClient_readButton @ 871
fn v_Keychron8kHidClient_readButton_452(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_453=c.slot(U);
c.assign(v_button_453,arg(args,0));
{
let v_bytes_454=Cell::new(U);
store(&v_bytes_454,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"CMD")?,S("readButton"))?,c.get(c.val(v_button_453),S("index"))?]),c.func(v_callback_455,false,Some(this),&[v_button_453])])?)?);
return Ok({let left=c.call(c.load("m_drivers_keychron_launcher_mouse",super::m_drivers_keychron_launcher_mouse::init,"keychronDecodeButton")?,U,&[v_bytes_454.get(),S("8k")])?;if left.nil(){c.get(c.val(v_button_453),S("defaultAction"))?}else{left}});
}
Ok(U)
}
// callback @ 877
fn v_callback_459(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_460=Cell::new(U);
store(&v_reply_460,arg(args,0));
Ok(B(c.eq(c.get(v_reply_460.get(),D(0.0))?,c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("lightingAnswer"))?)))
}
// Keychron8kHidClient_readLight @ 876
fn v_Keychron8kHidClient_readLight_457(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bytes_458=Cell::new(U);
store(&v_bytes_458,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_SETTINGS_REPORT_ID")?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?,c.list(&[c.get(c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SET")?,S("readLighting"))?]),c.func(v_callback_459,false,Some(this),&[])])?)?);
return Ok(c.obj(&[(S("mode"),{let left=c.get(v_bytes_458.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}),
(S("brightness"),{let left=c.get(v_bytes_458.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}),
(S("speed"),{let left=c.get(v_bytes_458.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}}),
(S("rgb"),c.list(&[{let left=c.get(v_bytes_458.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_458.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_bytes_458.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}]))]));
}
Ok(U)
}
// callback @ 881
fn v_callback_462(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_463=Cell::new(U);
store(&v_bytes_463,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_463.get(),D(0.0))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_COMMAND")?)))
}
// Keychron8kHidClient_queryStatus @ 880
fn v_Keychron8kHidClient_queryStatus_461(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_COMMAND_REPORT_ID")?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_PACKET_LENGTH")?,c.list(&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_STATUS_COMMAND")?]),c.func(v_callback_462,false,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 884
fn v_callback_468(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_465=caps[0];
let v_bytes_469=Cell::new(U);
store(&v_bytes_469,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_469.get(),D(0.0))?,c.val(v_command_465))))
}
// Keychron8kHidClient_querySettings @ 883
fn v_Keychron8kHidClient_querySettings_464(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_465=c.slot(U);
let v_args_466=Cell::new(U);
c.assign(v_command_465,arg(args,0));
store(&v_args_466,arg(args,1));
{

return Ok(c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_SETTINGS_REPORT_ID")?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?,c.list(&{let mut v_v_467=Vec::new();v_v_467.push(c.val(v_command_465));v_v_467.extend(c.items(v_args_466.get())?);v_v_467}),c.func(v_callback_468,false,Some(this),&[v_command_465])])?)?);
}
Ok(U)
}
// callback @ 888
fn v_callback_474(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_472=caps[0];
let v_bytes_475=Cell::new(U);
store(&v_bytes_475,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_475.get(),D(0.0))?,c.val(v_command_472)));if !c.truth(left){{let left=B(c.eq(c.get(v_bytes_475.get(),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ACK")?));if c.truth(left){B(c.eq(c.get(v_bytes_475.get(),D(2.0))?,c.val(v_command_472)))}else{left}}}else{left}})
}
// Keychron8kHidClient_writeSettings @ 886
fn v_Keychron8kHidClient_writeSettings_470(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_471=Cell::new(U);
store(&v_packet_471,arg(args,0));
{
let v_command_472=c.slot(U);
let v_reply_473=Cell::new(U);
c.assign(v_command_472,{let left=c.get(v_packet_471.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_reply_473,c.wait(c.method(this,S("query"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_M6_SETTINGS_REPORT_ID")?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"SETTINGS_PACKET_LENGTH")?,c.method(c.global("Array"),S("from"),&[v_packet_471.get()])?,c.func(v_callback_474,false,Some(this),&[v_command_472])])?)?);
if c.truth({let left=B(c.eq(c.get(v_reply_473.get(),D(0.0))?,c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"ACK")?));if c.truth(left){B(!c.eq(c.get(v_reply_473.get(),D(1.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" rejected command 0x"),c.method(c.val(v_command_472),S("toString"),&[D(16.0)])?,S(" (code "),c.get(v_reply_473.get(),D(1.0))?,S(").")])])?);
}}
}
Ok(U)
}
// callback @ 899
fn v_callback_481(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_release_480=caps[0];
let v_resolve_482=Cell::new(U);
store(&v_resolve_482,arg(args,0));
{

let _={c.assign(v_release_480,v_resolve_482.get())};
}
Ok(U)
}
// Keychron8kHidClient_sendWithoutReply @ 895
fn v_Keychron8kHidClient_sendWithoutReply_476(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_477=Cell::new(U);
let v_packet_478=Cell::new(U);
store(&v_reportId_477,arg(args,0));
store(&v_packet_478,arg(args,1));
{
let v_previous_479=Cell::new(U);
let v_release_480=c.slot(U);
store(&v_previous_479,c.get(this,S("queryTail"))?);
c.assign(v_release_480,U);
let _={let obj=this;let key=S("queryPending");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
let _={let obj=this;let key=S("queryTail");c.set(obj,key,c.new_(c.global("Promise"),&[c.func(v_callback_481,false,Some(this),&[v_release_480])])?)?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(v_previous_479.get())?;
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse was disconnected.")])?);}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[v_reportId_477.get(),c.get(v_packet_478.get(),S("buffer"))?])?)?;
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("queryPending");let old=c.get(obj,key)?;let new=D(c.num(old)-c.num(D(1.0)));c.set(obj,key,new)?;old};
let _=c.call(c.val(v_release_480),U,&[])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 915
fn v_callback_490(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_release_489=caps[0];
let v_resolve_491=Cell::new(U);
store(&v_resolve_491,arg(args,0));
{

let _={c.assign(v_release_489,v_resolve_491.get())};
}
Ok(U)
}
// Keychron8kHidClient_query @ 911
fn v_Keychron8kHidClient_query_483(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_484=Cell::new(U);
let v_length_485=Cell::new(U);
let v_payload_486=Cell::new(U);
let v_match_487=Cell::new(U);
store(&v_reportId_484,arg(args,0));
store(&v_length_485,arg(args,1));
store(&v_payload_486,arg(args,2));
store(&v_match_487,arg(args,3));
{
let v_previous_488=Cell::new(U);
let v_release_489=c.slot(U);
let _={let obj=this;let key=S("queryPending");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;old};
store(&v_previous_488,c.get(this,S("queryTail"))?);
c.assign(v_release_489,U);
let _={let obj=this;let key=S("queryTail");c.set(obj,key,c.new_(c.global("Promise"),&[c.func(v_callback_490,false,Some(this),&[v_release_489])])?)?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(v_previous_488.get())?;
return Ok(Flow::Return(c.wait(c.method(this,S("executeQuery"),&[v_reportId_484.get(),v_length_485.get(),v_payload_486.get(),v_match_487.get()])?)?));
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("queryPending");let old=c.get(obj,key)?;let new=D(c.num(old)-c.num(D(1.0)));c.set(obj,key,new)?;old};
let _=c.call(c.val(v_release_489),U,&[])?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 936
fn v_callback_504(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packet_497=caps[0];
let v_reject_503=caps[1];


{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_503),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" did not answer command 0x"),'v_opt_505: {{let recv=c.get(c.val(v_packet_497),D(0.0))?;if recv.nil(){break 'v_opt_505 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])])?])?;
}
Ok(U)
}
// callback @ 942
fn v_callback_506(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_498=caps[0];
let v_resolve_502=caps[1];
let v_bytes_507=Cell::new(U);
store(&v_bytes_507,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_498)])?;
let _=c.call(c.val(v_resolve_502),U,&[v_bytes_507.get()])?;
}
Ok(U)
}
// callback @ 946
fn v_callback_508(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_498=caps[0];
let v_reject_503=caps[1];
let v_reason_509=Cell::new(U);
store(&v_reason_509,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_498)])?;
let _=c.call(c.val(v_reject_503),U,&[v_reason_509.get()])?;
}
Ok(U)
}
// callback @ 934
fn v_callback_501(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rejectResponse_499=caps[0];
let v_packet_497=caps[1];
let v_timeout_498=caps[2];
let v_match_496=caps[3];
let v_resolve_502=c.slot(U);
let v_reject_503=c.slot(U);
c.assign(v_resolve_502,arg(args,0));
c.assign(v_reject_503,arg(args,1));
{

let _={c.assign(v_rejectResponse_499,c.val(v_reject_503))};
let _={c.assign(v_timeout_498,c.call(c.global("setTimeout"),U,&[c.func(v_callback_504,false,Some(this),&[v_packet_497,v_reject_503]),c.load("m_drivers_keychron_mouse_8k_hid",super::m_drivers_keychron_mouse_8k_hid::init,"QUERY_TIMEOUT_MS")?])?)};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("match"),c.val(v_match_496)),
(S("resolve"),c.func(v_callback_506,false,Some(this),&[v_timeout_498,v_resolve_502])),
(S("reject"),c.func(v_callback_508,false,Some(this),&[v_timeout_498,v_reject_503]))]))?};
}
Ok(U)
}
// callback @ 952
fn v_callback_510(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// Keychron8kHidClient_executeQuery @ 925
fn v_Keychron8kHidClient_executeQuery_492(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_493=Cell::new(U);
let v_length_494=Cell::new(U);
let v_payload_495=Cell::new(U);
let v_match_496=c.slot(U);
store(&v_reportId_493,arg(args,0));
store(&v_length_494,arg(args,1));
store(&v_payload_495,arg(args,2));
c.assign(v_match_496,arg(args,3));
{
let v_packet_497=c.slot(U);
let v_timeout_498=c.slot(U);
let v_rejectResponse_499=c.slot(U);
let v_response_500=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){return Err(c.new_(c.global("Error"),&[S("The mouse was disconnected.")])?);}
if c.truth(c.get(this,S("responseWaiter"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Another "),c.get(this,S("label"))?,S(" request is already in progress.")])])?);}
c.assign(v_packet_497,c.new_(c.global("Uint8Array"),&[v_length_494.get()])?);
let _=c.method(c.val(v_packet_497),S("set"),&[c.method(v_payload_495.get(),S("slice"),&[D(0.0),v_length_494.get()])?])?;
c.assign(v_timeout_498,U);
c.assign(v_rejectResponse_499,Null);
store(&v_response_500,c.new_(c.global("Promise"),&[c.func(v_callback_501,false,Some(this),&[v_rejectResponse_499,v_packet_497,v_timeout_498,v_match_496])])?);
let _={let _=c.method(v_response_500.get(),S("catch"),&[c.func(v_callback_510,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[v_reportId_493.get(),c.get(c.val(v_packet_497),S("buffer"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_511=Cell::new(U);store(&v_error_511,caught);{
let v_detail_512=Cell::new(U);
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_498)])?;
store(&v_detail_512,{if c.truth(B(c.is_a(v_error_511.get(),c.global("Error")))){c.get(v_error_511.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_511.get()])?}});
let _='v_opt_513: {c.call({let optional=c.val(v_rejectResponse_499);if optional.nil(){break 'v_opt_513 U;}optional},U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write the "),c.get(this,S("label"))?,S(" HID report. "),v_detail_512.get(),S("")])])?])?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_500.get())?);
}
Ok(U)
}
// callback @ 71
fn v_callback_515(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_516=Cell::new(U);
store(&v_event_516,arg(args,0));
{
let v_bytes_517=Cell::new(U);
let v_waiter_518=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("responseWaiter"))?))){return Ok(U);}
store(&v_bytes_517,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_516.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_516.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_516.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_516.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(B(!c.truth(c.method(c.get(this,S("responseWaiter"))?,S("match"),&[v_bytes_517.get()])?))){return Ok(U);}
store(&v_waiter_518,c.get(this,S("responseWaiter"))?);
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_518.get(),S("resolve"),&[v_bytes_517.get()])?;
}
Ok(U)
}
// Keychron8kHidClient_fields @ 0
fn v_Keychron8kHidClient_fields_514(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("model");c.set(obj,key,U)?};
let _={let obj=this;let key=S("dpiLimits");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_515,false,Some(this),&[]))?};
let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("depthTimer");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("depthListeners");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("magneticWrite");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("heEditTail");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("queryTail");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("queryPending");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
