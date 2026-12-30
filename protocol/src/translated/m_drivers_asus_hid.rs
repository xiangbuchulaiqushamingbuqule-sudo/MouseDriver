// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/asus/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_asus_hid","copyDataView",c.func(v_copyDataView_1,false,None,&[]));
c.define("m_drivers_asus_hid","hasConfigCollection",c.func(v_hasConfigCollection_3,false,None,&[]));
c.define("m_drivers_asus_hid","omniDevice",c.func(v_omniDevice_13,false,None,&[]));
c.define("m_drivers_asus_hid","wait",c.func(v_wait_17,false,None,&[]));
c.define("m_drivers_asus_hid","hexByte",c.func(v_hexByte_21,false,None,&[]));
c.define("m_drivers_asus_hid","parseHexColor",c.func(v_parseHexColor_23,false,None,&[]));
c.define("m_drivers_asus_hid","RESPONSE_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_asus_hid","UNPAIR_TIMEOUT_MS",D(10000.0));
c.define("m_drivers_asus_hid","SURFACE_CALIBRATION_TIMEOUT_MS",D(30000.0));
c.define("m_drivers_asus_hid","SURFACE_CALIBRATION_DRAIN_MS",D(200.0));
c.define("m_drivers_asus_hid","UNPAIR_POLL_MS",D(500.0));
c.define("m_drivers_asus_hid","OMNI_NAME",S("ROG Omni receiver"));
c.define("m_drivers_asus_hid","COLOR_MODES",c.list(&[S("Static"),S("Breathing single"),S("Reactive"),S("Wave")]));
c.define("m_drivers_asus_hid","BRIGHTNESS_LEVELS",c.list(&[D(0.0),D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_asus_hid","ASUS_WAKE_RETRY_MS",D(40.0));
c.define("m_drivers_asus_hid","AsusSleepError",{let class=c.class("AsusSleepError",c.global("Error"),U,U,&[]);class});
c.define("m_drivers_asus_hid","AsusHidClient",{let class=c.class("AsusHidClient",U,c.func(v_AsusHidClient_fields_266,false,None,&[]),c.func(v_AsusHidClient_constructor_27,false,None,&[]),&[(true,false,"isSupported",c.func(v_AsusHidClient_isSupported_29,false,None,&[])),
(false,true,"model",c.func(v_AsusHidClient_model_31,false,None,&[])),
(false,true,"label",c.func(v_AsusHidClient_label_32,false,None,&[])),
(false,false,"open",c.func(v_AsusHidClient_open_34,true,None,&[])),
(false,false,"close",c.func(v_AsusHidClient_close_35,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_AsusHidClient_getDpiOptions_36,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_AsusHidClient_getSupportedPollingRates_44,false,None,&[])),
(false,false,"run",c.func(v_AsusHidClient_run_47,true,None,&[])),
(false,false,"payload",c.func(v_AsusHidClient_payload_51,false,None,&[])),
(false,false,"exchange",c.func(v_AsusHidClient_exchange_56,true,None,&[])),
(false,false,"exchangeUnqueued",c.func(v_AsusHidClient_exchangeUnqueued_65,true,None,&[])),
(false,false,"exchangeOnce",c.func(v_AsusHidClient_exchangeOnce_74,false,None,&[])),
(false,false,"sendToReceiver",c.func(v_AsusHidClient_sendToReceiver_95,true,None,&[])),
(false,false,"sendToMouseUnqueued",c.func(v_AsusHidClient_sendToMouseUnqueued_98,true,None,&[])),
(false,false,"readOmniReceiver",c.func(v_AsusHidClient_readOmniReceiver_100,true,None,&[])),
(false,false,"setOmniPairingMode",c.func(v_AsusHidClient_setOmniPairingMode_107,true,None,&[])),
(false,false,"unpairOmniDevice",c.func(v_AsusHidClient_unpairOmniDevice_109,true,None,&[])),
(false,false,"rebootOmniReceiver",c.func(v_AsusHidClient_rebootOmniReceiver_117,true,None,&[])),
(false,false,"save",c.func(v_AsusHidClient_save_118,true,None,&[])),
(false,false,"saveUnqueued",c.func(v_AsusHidClient_saveUnqueued_119,true,None,&[])),
(false,false,"readSettings",c.func(v_AsusHidClient_readSettings_120,true,None,&[])),
(false,false,"readDpiColors",c.func(v_AsusHidClient_readDpiColors_122,true,None,&[])),
(false,false,"readProfile",c.func(v_AsusHidClient_readProfile_123,true,None,&[])),
(false,false,"readLiftOffDistance",c.func(v_AsusHidClient_readLiftOffDistance_124,true,None,&[])),
(false,false,"readBattery",c.func(v_AsusHidClient_readBattery_125,true,None,&[])),
(false,false,"readPowerInfoUnqueued",c.func(v_AsusHidClient_readPowerInfoUnqueued_128,true,None,&[])),
(false,false,"readLighting",c.func(v_AsusHidClient_readLighting_129,true,None,&[])),
(false,false,"readLightingUnqueued",c.func(v_AsusHidClient_readLightingUnqueued_131,true,None,&[])),
(false,false,"lightingStatus",c.func(v_AsusHidClient_lightingStatus_140,false,None,&[])),
(false,false,"setDpi",c.func(v_AsusHidClient_setDpi_152,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AsusHidClient_setDpiStageValue_155,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AsusHidClient_setActiveDpiStage_163,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AsusHidClient_setPollingRate_165,true,None,&[])),
(false,false,"setProfile",c.func(v_AsusHidClient_setProfile_168,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_AsusHidClient_setAngleSnapping_170,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_AsusHidClient_setAngleTuning_172,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_AsusHidClient_setDebounceTime_175,true,None,&[])),
(false,false,"drainInputUnqueued",c.func(v_AsusHidClient_drainInputUnqueued_182,true,None,&[])),
(false,false,"calibrateSurface",c.func(v_AsusHidClient_calibrateSurface_195,true,None,&[])),
(false,false,"sampleSurfaceUnqueued",c.func(v_AsusHidClient_sampleSurfaceUnqueued_198,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_AsusHidClient_setLiftOffDistance_202,true,None,&[])),
(false,false,"setLiftOffDistanceUnqueued",c.func(v_AsusHidClient_setLiftOffDistanceUnqueued_207,true,None,&[])),
(false,false,"setPowerConfig",c.func(v_AsusHidClient_setPowerConfig_212,true,None,&[])),
(false,false,"setLightingSync",c.func(v_AsusHidClient_setLightingSync_218,true,None,&[])),
(false,false,"setButtonBinding",c.func(v_AsusHidClient_setButtonBinding_221,true,None,&[])),
(false,false,"resetButtonBindings",c.func(v_AsusHidClient_resetButtonBindings_224,true,None,&[])),
(false,false,"factoryReset",c.func(v_AsusHidClient_factoryReset_228,true,None,&[])),
(false,false,"setLighting",c.func(v_AsusHidClient_setLighting_230,true,None,&[])),
(false,false,"receiverOnlyStatus",c.func(v_AsusHidClient_receiverOnlyStatus_245,false,None,&[])),
(false,false,"readStatus",c.func(v_AsusHidClient_readStatus_247,true,None,&[]))]);class});
Ok(U)
}
// copyDataView @ 15
fn v_copyDataView_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_2=Cell::new(U);
store(&v_view_2,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_2.get(),S("buffer"))?,S("slice"),&[c.get(v_view_2.get(),S("byteOffset"))?,c.add(c.get(v_view_2.get(),S("byteOffset"))?,c.get(v_view_2.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 21
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_6=caps[0];
let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.val(v_reportId_6))))
}
// callback @ 22
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_6=caps[0];
let v_report_12=Cell::new(U);
store(&v_report_12,arg(args,0));
Ok(B(c.eq(c.get(v_report_12.get(),S("reportId"))?,c.val(v_reportId_6))))
}
// callback @ 19
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usagePage_5=caps[0];
let v_reportId_6=caps[1];
let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok({let left={let left={let left={let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,c.val(v_usagePage_5)));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,c.load("m_asus_index",super::m_asus_index::init,"ASUS_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_8.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[v_reportId_6])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_8.get(),S("outputReports"))?,S("some"),&[c.func(v_callback_11,false,Some(this),&[v_reportId_6])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hasConfigCollection")?,U,&[c.get(v_collection_8.get(),S("children"))?,c.val(v_usagePage_5),c.val(v_reportId_6)])?}else{left}})
}
// hasConfigCollection @ 18
fn v_hasConfigCollection_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_4=Cell::new(U);
let v_usagePage_5=c.slot(U);
let v_reportId_6=c.slot(U);
store(&v_collections_4,arg(args,0));
c.assign(v_usagePage_5,arg(args,1));
c.assign(v_reportId_6,arg(args,2));
{

return Ok(c.method(v_collections_4.get(),S("some"),&[c.func(v_callback_7,false,Some(this),&[v_usagePage_5,v_reportId_6])])?);
}
Ok(U)
}
// omniDevice @ 25
fn v_omniDevice_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_14=Cell::new(U);
store(&v_slot_14,arg(args,0));
{
let v_name_15=Cell::new(U);
store(&v_name_15,{let left={let left='v_opt_16: {c.get({let optional=c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("get"),&[c.get(v_slot_14.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_16 U;}optional},S("name"))?};if left.nil(){c.method(c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_KEYBOARDS")?,S("get"),&[c.get(v_slot_14.get(),S("productId"))?])?}else{left}};if left.nil(){c.concat(&[S("ASUS device 0x"),c.method(c.method(c.get(v_slot_14.get(),S("productId"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("")])}else{left}});
return Ok(c.obj(&[(S("productId"),c.get(v_slot_14.get(),S("productId"))?),
(S("kind"),c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniDeviceKind")?,U,&[v_slot_14.get()])?),
(S("name"),v_name_15.get())]));
}
Ok(U)
}
// callback @ 32
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_18=caps[0];
let v_resolve_20=Cell::new(U);
store(&v_resolve_20,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_20.get(),c.val(v_milliseconds_18)])?)
}
// wait @ 31
fn v_wait_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_18=c.slot(U);
c.assign(v_milliseconds_18,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_19,false,Some(this),&[v_milliseconds_18])])?);
}
Ok(U)
}
// hexByte @ 40
fn v_hexByte_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_22=Cell::new(U);
store(&v_value_22,arg(args,0));
{

return Ok(c.method(c.method(v_value_22.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
}
Ok(U)
}
// parseHexColor @ 43
fn v_parseHexColor_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_24=Cell::new(U);
store(&v_color_24,arg(args,0));
{
let v_normalized_25=Cell::new(U);
let v_match_26=Cell::new(U);
store(&v_normalized_25,{let left=v_color_24.get();if left.nil(){S("#ff0000")}else{left}});
store(&v_match_26,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[v_normalized_25.get()])?);
if c.truth(B(!c.truth(v_match_26.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid RGB colour: "),v_normalized_25.get(),S("")])])?);
}}
return Ok(c.list(&[c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_26.get(),D(1.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_26.get(),D(2.0))?,D(16.0)])?,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_26.get(),D(3.0))?,D(16.0)])?]));
}
Ok(U)
}
// AsusHidClient_constructor @ 63
fn v_AsusHidClient_constructor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_28=Cell::new(U);
store(&v_device_28,arg(args,0));
{

let _={let obj=this;let key=S("isOmni");c.set(obj,key,B(c.eq(c.get(v_device_28.get(),S("productId"))?,c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_PRODUCT_ID")?)))?};
let _={let obj=this;let key=S("pairedModel");c.set(obj,key,{let left=c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("get"),&[c.get(v_device_28.get(),S("productId"))?])?;if left.nil(){Null}else{left}})?};
if c.truth({let left=B(!c.truth(c.get(this,S("pairedModel"))?));if c.truth(left){B(!c.truth(c.get(this,S("isOmni"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("ASUS product 0x"),c.method(c.get(v_device_28.get(),S("productId"))?,S("toString"),&[D(16.0)])?,S(" is not supported.")])])?);
}}
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_28.get())?};
}
Ok(U)
}
// AsusHidClient_isSupported @ 71
fn v_AsusHidClient_isSupported_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_30=Cell::new(U);
store(&v_device_30,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_30.get(),S("vendorId"))?,c.load("m_asus_index",super::m_asus_index::init,"ASUS_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(c.eq(c.get(v_device_30.get(),S("productId"))?,c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_PRODUCT_ID")?))){{

return Ok(c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_30.get(),S("collections"))?,c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_USAGE_PAGE")?,c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_ID")?])?);
}}
return Ok({let left=c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("has"),&[c.get(v_device_30.get(),S("productId"))?])?;if c.truth(left){c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_30.get(),S("collections"))?,c.load("m_asus_index",super::m_asus_index::init,"ASUS_USAGE_PAGE")?,c.load("m_asus_index",super::m_asus_index::init,"ASUS_REPORT_ID")?])?}else{left}});
}
Ok(U)
}
// AsusHidClient_model @ 79
fn v_AsusHidClient_model_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("pairedModel"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("No supported mouse is paired to this "),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?,S(".")])])?);
}}
return Ok(c.get(this,S("pairedModel"))?);
}
Ok(U)
}
// AsusHidClient_label @ 85
fn v_AsusHidClient_label_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_33: {c.get({let optional=c.get(this,S("pairedModel"))?;if optional.nil(){break 'v_opt_33 U;}optional},S("name"))?};if left.nil(){c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?}else{left}});
}
Ok(U)
}
// AsusHidClient_open @ 88
fn v_AsusHidClient_open_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}}
}
Ok(U)
}
// AsusHidClient_close @ 93
fn v_AsusHidClient_close_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;
}}
}
Ok(U)
}
// AsusHidClient_getDpiOptions @ 98
fn v_AsusHidClient_getDpiOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_minDpi_37=Cell::new(U);
let v_maxDpi_38=Cell::new(U);
let v_dpiStep_39=Cell::new(U);
let v_values_40=Cell::new(U);
let v_v_41=c.get(this,S("model"))?;store(&v_minDpi_37,c.get(v_v_41,S("minDpi"))?);store(&v_maxDpi_38,c.get(v_v_41,S("maxDpi"))?);store(&v_dpiStep_39,c.get(v_v_41,S("dpiStep"))?);
store(&v_values_40,c.list(&[]));
{let v_dpi_43=Cell::new(U);store(&v_dpi_43,v_minDpi_37.get());'v_loop_42: while c.truth(B(c.cmp(v_dpi_43.get(),v_maxDpi_38.get())<=0.0)){c.step()?;'v_loop_42_next: {{

let _=c.method(v_values_40.get(),S("push"),&[v_dpi_43.get()])?;
}}let _={let old=v_dpi_43.get();let new=c.add(old,v_dpiStep_39.get());store(&v_dpi_43,new);new};}}
return Ok(v_values_40.get());
}
Ok(U)
}
// callback @ 107
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_46=Cell::new(U);
store(&v_rate_46,arg(args,0));
Ok({let left=c.get(this,S("booster"))?;if !c.truth(left){B(c.cmp(v_rate_46.get(),D(1000.0))<=0.0)}else{left}})
}
// AsusHidClient_getSupportedPollingRates @ 106
fn v_AsusHidClient_getSupportedPollingRates_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_POLLING_RATES")?,S("filter"),&[c.func(v_callback_45,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 111
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AsusHidClient_run @ 109
fn v_AsusHidClient_run_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_48=Cell::new(U);
store(&v_task_48,arg(args,0));
{
let v_started_49=Cell::new(U);
store(&v_started_49,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_48.get(),v_task_48.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_49.get(),S("catch"),&[c.func(v_callback_50,false,Some(this),&[])])?)?};
return Ok(v_started_49.get());
}
Ok(U)
}
// AsusHidClient_payload @ 115
fn v_AsusHidClient_payload_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_52=Cell::new(U);
let v_reportId_53=Cell::new(U);
store(&v_request_52,arg(args,0));
store(&v_reportId_53,arg(args,1));
{
let v_size_54=Cell::new(U);
let v_payload_55=Cell::new(U);
store(&v_size_54,{if c.truth(B(c.eq(v_reportId_53.get(),c.load("m_asus_index",super::m_asus_index::init,"ASUS_REPORT_ID")?))){c.load("m_asus_index",super::m_asus_index::init,"ASUS_REPORT_SIZE")?}else{c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_SIZE")?}});
store(&v_payload_55,c.new_(c.global("ArrayBuffer"),&[v_size_54.get()])?);
let _=c.method(c.new_(c.global("Uint8Array"),&[v_payload_55.get()])?,S("set"),&[c.method(v_request_52.get(),S("subarray"),&[D(0.0),v_size_54.get()])?])?;
return Ok(v_payload_55.get());
}
Ok(U)
}
// callback @ 123
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_57=caps[0];
let v_matchLength_58=caps[1];
let v_reportId_59=caps[2];
let v_timeoutMs_60=caps[3];


Ok(c.method(this,S("exchangeUnqueued"),&[c.val(v_request_57),c.val(v_matchLength_58),c.val(v_reportId_59),c.val(v_timeoutMs_60)])?)
}
// AsusHidClient_exchange @ 122
fn v_AsusHidClient_exchange_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_57=c.slot(U);
let v_matchLength_58=c.slot(U);
let v_reportId_59=c.slot(U);
let v_timeoutMs_60=c.slot(U);
c.assign(v_request_57,arg(args,0));
let v_v_61=arg(args,1);c.assign(v_matchLength_58,if v_v_61.undef(){D(3.0)}else{v_v_61});
let v_v_62=arg(args,2);c.assign(v_reportId_59,if v_v_62.undef(){c.get(this,S("mouseReportId"))?}else{v_v_62});
let v_v_63=arg(args,3);c.assign(v_timeoutMs_60,if v_v_63.undef(){c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"RESPONSE_TIMEOUT_MS")?}else{v_v_63});
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_64,false,Some(this),&[v_request_57,v_matchLength_58,v_reportId_59,v_timeoutMs_60])])?);
}
Ok(U)
}
// AsusHidClient_exchangeUnqueued @ 129
fn v_AsusHidClient_exchangeUnqueued_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_66=Cell::new(U);
let v_matchLength_67=Cell::new(U);
let v_reportId_68=Cell::new(U);
let v_timeoutMs_69=Cell::new(U);
store(&v_request_66,arg(args,0));
let v_v_70=arg(args,1);store(&v_matchLength_67,if v_v_70.undef(){D(3.0)}else{v_v_70});
let v_v_71=arg(args,2);store(&v_reportId_68,if v_v_71.undef(){c.get(this,S("mouseReportId"))?}else{v_v_71});
let v_v_72=arg(args,3);store(&v_timeoutMs_69,if v_v_72.undef(){c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"RESPONSE_TIMEOUT_MS")?}else{v_v_72});
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("exchangeOnce"),&[v_request_66.get(),v_matchLength_67.get(),v_reportId_68.get(),v_timeoutMs_69.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_73=Cell::new(U);store(&v_error_73,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_73.get(),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"AsusSleepError")?))))){return Err(v_error_73.get());}
let _=c.wait(c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"wait")?,U,&[c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"ASUS_WAKE_RETRY_MS")?])?)?;
return Ok(Flow::Return(c.method(this,S("exchangeOnce"),&[v_request_66.get(),v_matchLength_67.get(),v_reportId_68.get(),v_timeoutMs_69.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 147
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_85=caps[0];
let v_listener_84=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_85)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
}
Ok(U)
}
// callback @ 151
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_77=caps[0];
let v_payload_79=caps[1];
let v_cleanup_83=caps[2];
let v_reject_82=caps[3];
let v_matchLength_76=caps[4];
let v_request_75=caps[5];
let v_resolve_81=caps[6];
let v_event_88=Cell::new(U);
store(&v_event_88,arg(args,0));
{
let v_data_89=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_88.get(),S("reportId"))?,c.val(v_reportId_77)))){return Ok(U);}
store(&v_data_89,c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"copyDataView")?,U,&[c.get(v_event_88.get(),S("data"))?])?);
if c.truth(B(c.cmp(c.get(v_data_89.get(),S("length"))?,c.get(c.val(v_payload_79),S("byteLength"))?)<0.0)){return Ok(U);}
if c.truth({let left=B(c.eq(c.get(v_data_89.get(),D(0.0))?,D(255.0)));if c.truth(left){B(c.eq(c.get(v_data_89.get(),D(1.0))?,D(170.0)))}else{left}}){{

let _=c.call(c.val(v_cleanup_83),U,&[])?;
let _=c.call(c.val(v_reject_82),U,&[c.new_(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"AsusSleepError")?,&[c.concat(&[S(""),c.get(this,S("label"))?,S(" is asleep or refused the request.")])])?])?;
return Ok(U);
}}
{let v_i_91=Cell::new(U);store(&v_i_91,D(0.0));'v_loop_90: while c.truth(B(c.cmp(v_i_91.get(),c.val(v_matchLength_76))<0.0)){c.step()?;'v_loop_90_next: {{

if c.truth(B(!c.eq(c.get(v_data_89.get(),v_i_91.get())?,c.get(c.val(v_request_75),v_i_91.get())?))){return Ok(U);}
}}let _={let old=v_i_91.get();let new=c.add(old,D(1.0));store(&v_i_91,new);old};}}
let _=c.call(c.val(v_cleanup_83),U,&[])?;
let _=c.call(c.val(v_resolve_81),U,&[c.method(v_data_89.get(),S("subarray"),&[D(0.0),c.get(c.val(v_payload_79),S("byteLength"))?])?])?;
}
Ok(U)
}
// callback @ 169
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_84=caps[0];
let v_reject_82=caps[1];


{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
let _=c.call(c.val(v_reject_82),U,&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" did not answer the HID request.")])])?])?;
}
Ok(U)
}
// callback @ 174
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_83=caps[0];
let v_reject_82=caps[1];
let v_error_94=Cell::new(U);
store(&v_error_94,arg(args,0));
{

let _=c.call(c.val(v_cleanup_83),U,&[])?;
let _=c.call(c.val(v_reject_82),U,&[v_error_94.get()])?;
}
Ok(U)
}
// callback @ 146
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_77=caps[0];
let v_payload_79=caps[1];
let v_matchLength_76=caps[2];
let v_request_75=caps[3];
let v_timeoutMs_78=caps[4];
let v_resolve_81=c.slot(U);
let v_reject_82=c.slot(U);
c.assign(v_resolve_81,arg(args,0));
c.assign(v_reject_82,arg(args,1));
{
let v_cleanup_83=c.slot(U);
let v_listener_84=c.slot(U);
let v_timer_85=c.slot(U);
c.assign(v_cleanup_83,c.func(v_callback_86,false,Some(this),&[v_timer_85,v_listener_84]));
c.assign(v_listener_84,c.func(v_callback_87,false,Some(this),&[v_reportId_77,v_payload_79,v_cleanup_83,v_reject_82,v_matchLength_76,v_request_75,v_resolve_81]));
c.assign(v_timer_85,c.call(c.global("setTimeout"),U,&[c.func(v_callback_92,false,Some(this),&[v_listener_84,v_reject_82]),c.val(v_timeoutMs_78)])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.val(v_reportId_77),c.val(v_payload_79)])?,S("catch"),&[c.func(v_callback_93,false,Some(this),&[v_cleanup_83,v_reject_82])])?;
}
Ok(U)
}
// AsusHidClient_exchangeOnce @ 144
fn v_AsusHidClient_exchangeOnce_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_75=c.slot(U);
let v_matchLength_76=c.slot(U);
let v_reportId_77=c.slot(U);
let v_timeoutMs_78=c.slot(U);
c.assign(v_request_75,arg(args,0));
c.assign(v_matchLength_76,arg(args,1));
c.assign(v_reportId_77,arg(args,2));
c.assign(v_timeoutMs_78,arg(args,3));
{
let v_payload_79=c.slot(U);
c.assign(v_payload_79,c.method(this,S("payload"),&[c.val(v_request_75),c.val(v_reportId_77)])?);
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_80,false,Some(this),&[v_reportId_77,v_payload_79,v_matchLength_76,v_request_75,v_timeoutMs_78])])?);
}
Ok(U)
}
// callback @ 185
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_96=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_ID")?,c.method(this,S("payload"),&[c.val(v_request_96),c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_ID")?])?])?)?;
}
Ok(U)
}
// AsusHidClient_sendToReceiver @ 181
fn v_AsusHidClient_sendToReceiver_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_96=c.slot(U);
c.assign(v_request_96,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("isOmni"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(this,S("label"))?,S(" is not a "),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_97,true,Some(this),&[v_request_96])])?)?;
}
Ok(U)
}
// AsusHidClient_sendToMouseUnqueued @ 192
fn v_AsusHidClient_sendToMouseUnqueued_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_99=Cell::new(U);
store(&v_request_99,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(this,S("mouseReportId"))?,c.method(this,S("payload"),&[v_request_99.get(),c.get(this,S("mouseReportId"))?])?])?)?;
}
Ok(U)
}
// callback @ 200
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_105=Cell::new(U);
store(&v_slot_105,arg(args,0));
Ok({let left=B(c.eq(c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniDeviceKind")?,U,&[v_slot_105.get()])?,S("mouse")));if c.truth(left){c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("has"),&[c.get(v_slot_105.get(),S("productId"))?])?}else{left}})
}
// AsusHidClient_readOmniReceiver @ 197
fn v_AsusHidClient_readOmniReceiver_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_101=Cell::new(U);
let v_slots_102=Cell::new(U);
let v_mouse_103=Cell::new(U);
store(&v_firmware_101,c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniDecodeFirmware")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniFirmwareRequest")?,U,&[])?,D(2.0),c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_ID")?])?)?])?);
store(&v_slots_102,c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniDecodePairedDevices")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniPairedDevicesRequest")?,U,&[])?,D(2.0),c.load("m_asus_omni",super::m_asus_omni::init,"ASUS_OMNI_REPORT_ID")?])?)?])?);
store(&v_mouse_103,c.method(v_slots_102.get(),S("find"),&[c.func(v_callback_104,false,Some(this),&[])])?);
if c.truth(B(!c.truth(v_mouse_103.get()))){{

let _={let obj=this;let key=S("pairedModel");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("mouseProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("booster");c.set(obj,key,B(false))?};
}}else{if c.truth({let left=B(!c.eq(c.get(v_mouse_103.get(),S("productId"))?,c.get(this,S("mouseProductId"))?));if !c.truth(left){B(!c.eq(c.get(v_mouse_103.get(),S("reportId"))?,c.get(this,S("mouseReportId"))?))}else{left}}){{

let _={let obj=this;let key=S("booster");c.set(obj,key,B(c.eq(c.get(c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniBoosterRequest")?,U,&[])?,D(3.0),c.get(v_mouse_103.get(),S("reportId"))?])?)?,D(4.0))?,D(1.0))))?};
let _={let obj=this;let key=S("pairedModel");c.set(obj,key,{let v_obj_106=c.obj(&[]);c.copy(v_obj_106,c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("get"),&[c.get(v_mouse_103.get(),S("productId"))?])?)?;
c.set(v_obj_106,S("wireless"),B(true))?;v_obj_106})?};
let _={let obj=this;let key=S("mouseReportId");c.set(obj,key,c.get(v_mouse_103.get(),S("reportId"))?)?};
let _={let obj=this;let key=S("mouseProductId");c.set(obj,key,c.get(v_mouse_103.get(),S("productId"))?)?};
}}}
return Ok(c.obj(&[(S("firmware"),v_firmware_101.get()),
(S("devices"),c.method(v_slots_102.get(),S("map"),&[c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"omniDevice")?])?)]));
}
Ok(U)
}
// AsusHidClient_setOmniPairingMode @ 214
fn v_AsusHidClient_setOmniPairingMode_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_108=Cell::new(U);
store(&v_enabled_108,arg(args,0));
{

let _=c.wait(c.method(this,S("sendToReceiver"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniPairingModeRequest")?,U,&[v_enabled_108.get()])?])?)?;
}
Ok(U)
}
// callback @ 224
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_productId_110=caps[0];
let v_device_116=Cell::new(U);
store(&v_device_116,arg(args,0));
Ok(B(c.eq(c.get(v_device_116.get(),S("productId"))?,c.val(v_productId_110))))
}
// AsusHidClient_unpairOmniDevice @ 218
fn v_AsusHidClient_unpairOmniDevice_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_110=c.slot(U);
c.assign(v_productId_110,arg(args,0));
{
let v_deadline_111=Cell::new(U);
let _=c.wait(c.method(this,S("sendToReceiver"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniUnpairRequest")?,U,&[c.val(v_productId_110)])?])?)?;
store(&v_deadline_111,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"UNPAIR_TIMEOUT_MS")?));
{'v_loop_112: while c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadline_111.get())<0.0)){c.step()?;'v_loop_112_next: {{
let v_devices_113=Cell::new(U);
let _=c.wait(c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"wait")?,U,&[c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"UNPAIR_POLL_MS")?])?)?;
let v_v_114=c.wait(c.method(this,S("readOmniReceiver"),&[])?)?;store(&v_devices_113,c.get(v_v_114,S("devices"))?);
if c.truth(B(!c.truth(c.method(v_devices_113.get(),S("some"),&[c.func(v_callback_115,false,Some(this),&[v_productId_110])])?))){return Ok(U);}
}}}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?,S(" still lists device 0x"),c.method(c.val(v_productId_110),S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// AsusHidClient_rebootOmniReceiver @ 230
fn v_AsusHidClient_rebootOmniReceiver_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("sendToReceiver"),&[c.call(c.load("m_asus_omni",super::m_asus_omni::init,"asusOmniRebootRequest")?,U,&[])?])?)?;
}
Ok(U)
}
// AsusHidClient_save @ 233
fn v_AsusHidClient_save_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSaveRequest")?,U,&[])?,D(2.0)])?)?;
}
Ok(U)
}
// AsusHidClient_saveUnqueued @ 236
fn v_AsusHidClient_saveUnqueued_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSaveRequest")?,U,&[])?,D(2.0)])?)?;
}
Ok(U)
}
// AsusHidClient_readSettings @ 239
fn v_AsusHidClient_readSettings_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_121=Cell::new(U);
store(&v_settings_121,c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeSettings")?,U,&[c.get(this,S("model"))?,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadSettingsRequest")?,U,&[])?])?)?,c.get(this,S("booster"))?])?);
if c.truth(c.get(c.get(this,S("model"))?,S("dpiXY"))?){{

let _={let obj=v_settings_121.get();let key=S("dpiStages");c.set(obj,key,c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeDpiXY")?,U,&[c.get(this,S("model"))?,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadDpiXYRequest")?,U,&[])?])?)?])?)?};
}}
return Ok(v_settings_121.get());
}
Ok(U)
}
// AsusHidClient_readDpiColors @ 246
fn v_AsusHidClient_readDpiColors_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeDpiColors")?,U,&[c.get(this,S("model"))?,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadDpiColorsRequest")?,U,&[])?])?)?])?);
}
Ok(U)
}
// AsusHidClient_readProfile @ 249
fn v_AsusHidClient_readProfile_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeProfile")?,U,&[c.get(this,S("model"))?,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadProfileRequest")?,U,&[])?])?)?])?);
}
Ok(U)
}
// AsusHidClient_readLiftOffDistance @ 252
fn v_AsusHidClient_readLiftOffDistance_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeLiftOffDistance")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadLiftOffRequest")?,U,&[])?,D(2.0)])?)?])?);
}
Ok(U)
}
// AsusHidClient_readBattery @ 255
fn v_AsusHidClient_readBattery_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_126=Cell::new(U);
store(&v_reply_126,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadPowerInfoRequest")?,U,&[])?,D(2.0)])?)?);
return Ok({let v_obj_127=c.obj(&[]);c.copy(v_obj_127,c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeBattery")?,U,&[v_reply_126.get()])?)?;
c.set(v_obj_127,S("power"),{if c.truth(c.get(c.get(this,S("model"))?,S("powerConfig"))?){c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodePowerInfo")?,U,&[v_reply_126.get()])?}else{Null}})?;v_obj_127});
}
Ok(U)
}
// AsusHidClient_readPowerInfoUnqueued @ 263
fn v_AsusHidClient_readPowerInfoUnqueued_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodePowerInfo")?,U,&[c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadPowerInfoRequest")?,U,&[])?,D(2.0)])?)?])?);
}
Ok(U)
}
// callback @ 267
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readLightingUnqueued"),&[])?)
}
// AsusHidClient_readLighting @ 266
fn v_AsusHidClient_readLighting_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_130,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 278
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_model_132=caps[0];
let v_reply_138=Cell::new(U);
let v_zone_139=Cell::new(U);
store(&v_reply_138,arg(args,0));
store(&v_zone_139,arg(args,1));
Ok(c.method(this,S("lightingStatus"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeLighting")?,U,&[c.val(v_model_132),v_reply_138.get(),v_zone_139.get()])?,v_zone_139.get()])?)
}
// AsusHidClient_readLightingUnqueued @ 270
fn v_AsusHidClient_readLightingUnqueued_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_132=c.slot(U);
let v_replies_133=Cell::new(U);
let v_v_134=this;c.assign(v_model_132,c.get(v_v_134,S("model"))?);
store(&v_replies_133,c.list(&[]));
{let v_zone_136=Cell::new(U);store(&v_zone_136,D(0.0));'v_loop_135: while c.truth(B(c.cmp(v_zone_136.get(),c.get(c.get(c.val(v_model_132),S("zones"))?,S("length"))?)<0.0)){c.step()?;'v_loop_135_next: {{

let _=c.method(v_replies_133.get(),S("push"),&[{if c.truth({let left=c.get(c.val(v_model_132),S("lightingAllZones"))?;if c.truth(left){B(c.cmp(v_zone_136.get(),D(0.0))>0.0)}else{left}}){c.get(v_replies_133.get(),D(0.0))?}else{c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadLightingRequest")?,U,&[c.val(v_model_132),v_zone_136.get()])?,D(2.0)])?)?}}])?;
}}let _={let old=v_zone_136.get();let new=c.add(old,D(1.0));store(&v_zone_136,new);old};}}
return Ok(c.method(v_replies_133.get(),S("map"),&[c.func(v_callback_137,false,Some(this),&[v_model_132])])?);
}
Ok(U)
}
// callback @ 286
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lightingModes_143=caps[0];
let v_raw_141=caps[1];
let v_mode_149=Cell::new(U);
store(&v_mode_149,arg(args,0));
Ok(B(c.eq(c.get(c.val(v_lightingModes_143),v_mode_149.get())?,c.get(c.val(v_raw_141),S("mode"))?)))
}
// callback @ 289
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lightingModes_143=caps[0];
let v_mode_151=Cell::new(U);
store(&v_mode_151,arg(args,0));
Ok(B(c.has(v_mode_151.get(),c.val(v_lightingModes_143))))
}
// AsusHidClient_lightingStatus @ 280
fn v_AsusHidClient_lightingStatus_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_141=c.slot(U);
let v_zone_142=Cell::new(U);
c.assign(v_raw_141,arg(args,0));
store(&v_zone_142,arg(args,1));
{
let v_lightingModes_143=c.slot(U);
let v_brightnessMax_144=Cell::new(U);
let v_zones_145=Cell::new(U);
let v_modes_146=Cell::new(U);
let v_v_147=c.get(this,S("model"))?;c.assign(v_lightingModes_143,c.get(v_v_147,S("lightingModes"))?);store(&v_brightnessMax_144,c.get(v_v_147,S("brightnessMax"))?);store(&v_zones_145,c.get(v_v_147,S("zones"))?);
store(&v_modes_146,c.method(c.global("Object"),S("keys"),&[c.val(v_lightingModes_143)])?);
return Ok(c.obj(&[(S("zone"),c.get(v_zones_145.get(),v_zone_142.get())?),
(S("modes"),v_modes_146.get()),
(S("mode"),{let left=c.method(v_modes_146.get(),S("find"),&[c.func(v_callback_148,false,Some(this),&[v_lightingModes_143,v_raw_141])])?;if left.nil(){S("Static")}else{left}}),
(S("color"),c.concat(&[S("#"),c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hexByte")?,U,&[c.get(c.val(v_raw_141),S("red"))?])?,S(""),c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hexByte")?,U,&[c.get(c.val(v_raw_141),S("green"))?])?,S(""),c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"hexByte")?,U,&[c.get(c.val(v_raw_141),S("blue"))?])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.method(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"COLOR_MODES")?,S("filter"),&[c.func(v_callback_150,false,Some(this),&[v_lightingModes_143])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("brightness"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(c.val(v_raw_141),S("brightness"))?)*c.num(D(100.0))))/c.num(v_brightnessMax_144.get()))])?])?])?),
(S("brightnessLevels"),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"BRIGHTNESS_LEVELS")?),
(S("sync"),{if c.truth(c.get(c.get(this,S("model"))?,S("lightingSync"))?){c.get(this,S("lightingSync"))?}else{U}})]));
}
Ok(U)
}
// AsusHidClient_setDpi @ 299
fn v_AsusHidClient_setDpi_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_153=Cell::new(U);
store(&v_dpi_153,arg(args,0));
{
let v_profile_154=Cell::new(U);
store(&v_profile_154,c.wait(c.method(this,S("readProfile"),&[])?)?);
return Ok(c.method(this,S("setDpiStageValue"),&[c.get(v_profile_154.get(),S("activeDpiStage"))?,v_dpi_153.get()])?);
}
Ok(U)
}
// AsusHidClient_setDpiStageValue @ 303
fn v_AsusHidClient_setDpiStageValue_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_156=Cell::new(U);
let v_dpi_157=Cell::new(U);
let v_color_158=Cell::new(U);
store(&v_stage_156,arg(args,0));
store(&v_dpi_157,arg(args,1));
store(&v_color_158,arg(args,2));
{
let v_name_159=Cell::new(U);
let v_rgb_160=Cell::new(U);
let v_stored_161=Cell::new(U);
let v_v_162=c.get(this,S("model"))?;store(&v_name_159,c.get(v_v_162,S("name"))?);
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[v_dpi_157.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_dpi_157.get(),S(" DPI is not supported by the "),v_name_159.get(),S(".")])])?);
}}
store(&v_rgb_160,{let left=v_color_158.get();if left.nil(){{if c.truth(c.get(c.get(this,S("model"))?,S("dpiColors"))?){c.get(c.wait(c.method(this,S("readDpiColors"),&[])?)?,v_stage_156.get())?}else{U}}}else{left}});
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetDpiRequest")?,U,&[c.get(this,S("model"))?,v_stage_156.get(),v_dpi_157.get(),v_rgb_160.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_stored_161,c.get(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("dpiStages"))?,v_stage_156.get())?);
if c.truth(B(!c.eq(v_stored_161.get(),v_dpi_157.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_name_159.get(),S(" kept "),v_stored_161.get(),S(" DPI instead of "),v_dpi_157.get(),S(" DPI.")])])?);
}}
return Ok(v_stored_161.get());
}
Ok(U)
}
// AsusHidClient_setActiveDpiStage @ 317
fn v_AsusHidClient_setActiveDpiStage_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_164=Cell::new(U);
store(&v_stage_164,arg(args,0));
{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetActiveDpiStageRequest")?,U,&[c.get(this,S("model"))?,v_stage_164.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readProfile"),&[])?)?,S("activeDpiStage"))?,v_stage_164.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not switch to DPI stage "),c.add(v_stage_164.get(),D(1.0)),S(".")])])?);
}}
return Ok(v_stage_164.get());
}
Ok(U)
}
// AsusHidClient_setPollingRate @ 325
fn v_AsusHidClient_setPollingRate_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_166=Cell::new(U);
store(&v_rate_166,arg(args,0));
{
let v_confirmed_167=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_rate_166.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_rate_166.get(),S(" Hz is not supported by the "),c.get(c.get(this,S("model"))?,S("name"))?,S(" on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetPollingRateRequest")?,U,&[c.get(this,S("model"))?,v_rate_166.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmed_167,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("pollingRateHz"))?);
if c.truth(B(!c.eq(v_confirmed_167.get(),v_rate_166.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" kept "),v_confirmed_167.get(),S(" Hz instead of "),v_rate_166.get(),S(" Hz.")])])?);
}}
return Ok(v_rate_166.get());
}
Ok(U)
}
// AsusHidClient_setProfile @ 337
fn v_AsusHidClient_setProfile_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_169=Cell::new(U);
store(&v_profile_169,arg(args,0));
{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetProfileRequest")?,U,&[c.get(this,S("model"))?,v_profile_169.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readProfile"),&[])?)?,S("onboardProfile"))?,v_profile_169.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not switch to profile "),v_profile_169.get(),S(".")])])?);
}}
return Ok(v_profile_169.get());
}
Ok(U)
}
// AsusHidClient_setAngleSnapping @ 345
fn v_AsusHidClient_setAngleSnapping_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_171=Cell::new(U);
store(&v_enabled_171,arg(args,0));
{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetAngleSnappingRequest")?,U,&[c.get(this,S("model"))?,v_enabled_171.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("angleSnapping"))?,v_enabled_171.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not retain the angle-snapping setting.")])])?);
}}
return Ok(v_enabled_171.get());
}
Ok(U)
}
// AsusHidClient_setAngleTuning @ 353
fn v_AsusHidClient_setAngleTuning_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_173=Cell::new(U);
store(&v_degrees_173,arg(args,0));
{
let v_confirmed_174=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("angleTuning"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no angle tuning setting.")])])?);
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetAngleTuningRequest")?,U,&[v_degrees_173.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmed_174,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("angleTuning"))?);
if c.truth(B(!c.eq(v_confirmed_174.get(),v_degrees_173.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not retain the angle tuning setting.")])])?);
}}
return Ok(v_confirmed_174.get());
}
Ok(U)
}
// callback @ 369
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_176=caps[0];
let v_best_180=Cell::new(U);
let v_value_181=Cell::new(U);
store(&v_best_180,arg(args,0));
store(&v_value_181,arg(args,1));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_value_181.get())-c.num(c.val(v_milliseconds_176)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_180.get())-c.num(c.val(v_milliseconds_176)))])?)<0.0)){v_value_181.get()}else{v_best_180.get()}})
}
// AsusHidClient_setDebounceTime @ 365
fn v_AsusHidClient_setDebounceTime_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_176=c.slot(U);
c.assign(v_milliseconds_176,arg(args,0));
{
let v_normalized_177=Cell::new(U);
let v_confirmed_178=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("debounce"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no debounce setting.")])])?);
}}
store(&v_normalized_177,c.method(c.load("m_asus_index",super::m_asus_index::init,"ASUS_DEBOUNCE_MS")?,S("reduce"),&[c.func(v_callback_179,false,Some(this),&[v_milliseconds_176]),c.get(c.load("m_asus_index",super::m_asus_index::init,"ASUS_DEBOUNCE_MS")?,D(0.0))?])?);
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetDebounceRequest")?,U,&[c.get(this,S("model"))?,v_normalized_177.get()])?])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmed_178,c.get(c.wait(c.method(this,S("readSettings"),&[])?)?,S("debounceMs"))?);
if c.truth(B(!c.eq(v_confirmed_178.get(),v_normalized_177.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" kept "),v_confirmed_178.get(),S(" ms debounce instead of "),v_normalized_177.get(),S(" ms.")])])?);
}}
return Ok(v_normalized_177.get());
}
Ok(U)
}
// callback @ 383
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_187=caps[0];
let v_listener_190=caps[1];
let v_resolve_186=caps[2];


{

if c.truth(B(!c.eq(c.val(v_timer_187),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_187)])?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_190)])?;
let _=c.call(c.val(v_resolve_186),U,&[])?;
}
Ok(U)
}
// callback @ 389
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_187=caps[0];
let v_finish_188=caps[1];
let v_quietMs_183=caps[2];


{

if c.truth(B(!c.eq(c.val(v_timer_187),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_187)])?;}
let _={c.assign(v_timer_187,c.call(c.global("setTimeout"),U,&[c.val(v_finish_188),c.val(v_quietMs_183)])?)};
}
Ok(U)
}
// callback @ 394
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_184=caps[0];
let v_arm_189=caps[1];
let v_event_194=Cell::new(U);
store(&v_event_194,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_event_194.get(),S("reportId"))?,c.val(v_reportId_184)))){let _=c.call(c.val(v_arm_189),U,&[])?;}
}
Ok(U)
}
// callback @ 381
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_quietMs_183=caps[0];
let v_reportId_184=caps[1];
let v_resolve_186=c.slot(U);
c.assign(v_resolve_186,arg(args,0));
{
let v_timer_187=c.slot(U);
let v_finish_188=c.slot(U);
let v_arm_189=c.slot(U);
let v_listener_190=c.slot(U);
c.assign(v_timer_187,U);
c.assign(v_finish_188,c.func(v_callback_191,false,Some(this),&[v_timer_187,v_listener_190,v_resolve_186]));
c.assign(v_arm_189,c.func(v_callback_192,false,Some(this),&[v_timer_187,v_finish_188,v_quietMs_183]));
c.assign(v_listener_190,c.func(v_callback_193,false,Some(this),&[v_reportId_184,v_arm_189]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_190)])?;
let _=c.call(c.val(v_arm_189),U,&[])?;
}
Ok(U)
}
// AsusHidClient_drainInputUnqueued @ 379
fn v_AsusHidClient_drainInputUnqueued_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_quietMs_183=c.slot(U);
let v_reportId_184=c.slot(U);
c.assign(v_quietMs_183,arg(args,0));
c.assign(v_reportId_184,arg(args,1));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_185,false,Some(this),&[v_quietMs_183,v_reportId_184])])?)?;
}
Ok(U)
}
// callback @ 420
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_previousLiftOff_197=Cell::new(U);
let _=c.wait(c.method(this,S("drainInputUnqueued"),&[c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"SURFACE_CALIBRATION_DRAIN_MS")?,c.get(this,S("mouseReportId"))?])?)?;
store(&v_previousLiftOff_197,{if c.truth(c.get(c.get(this,S("model"))?,S("liftOff"))?){c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeLiftOffDistance")?,U,&[c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadLiftOffRequest")?,U,&[])?,D(2.0)])?)?])?}else{Null}});
if c.truth(v_previousLiftOff_197.get()){let _=c.wait(c.method(this,S("setLiftOffDistanceUnqueued"),&[S("Low")])?)?;}
{let result=(||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("sampleSurfaceUnqueued"),&[])?)?));
}Ok(Flow::Next)})();{

if c.truth({let left=v_previousLiftOff_197.get();if c.truth(left){B(!c.eq(v_previousLiftOff_197.get(),S("Low")))}else{left}}){let _=c.wait(c.method(this,S("setLiftOffDistanceUnqueued"),&[v_previousLiftOff_197.get()])?)?;}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AsusHidClient_calibrateSurface @ 413
fn v_AsusHidClient_calibrateSurface_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("surfaceCalibration"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no surface calibration.")])])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_196,true,Some(this),&[])])?);
}
Ok(U)
}
// AsusHidClient_sampleSurfaceUnqueued @ 437
fn v_AsusHidClient_sampleSurfaceUnqueued_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_attempt_200=Cell::new(U);store(&v_attempt_200,D(0.0));'v_loop_199: while c.truth(B(c.cmp(v_attempt_200.get(),D(2.0))<0.0)){c.step()?;'v_loop_199_next: {{
let v_response_201=Cell::new(U);
store(&v_response_201,c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusStartSurfaceCalibrationRequest")?,U,&[])?,D(5.0),c.get(this,S("mouseReportId"))?,c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"SURFACE_CALIBRATION_TIMEOUT_MS")?])?)?);
if c.truth(B(c.eq(c.get(v_response_201.get(),D(6.0))?,D(1.0)))){{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" sampled the surface but could not save the calibration.")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_199;},Flow::Continue=>{break 'v_loop_199_next;}}}
return Ok(v_response_201.get());
}}
}}let _={let old=v_attempt_200.get();let new=c.add(old,D(1.0));store(&v_attempt_200,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not complete surface calibration. Keep moving the mouse and try again.")])])?);
}
Ok(U)
}
// AsusHidClient_setLiftOffDistance @ 454
fn v_AsusHidClient_setLiftOffDistance_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_203=Cell::new(U);
store(&v_value_203,arg(args,0));
{
let v_name_204=Cell::new(U);
let v_confirmed_205=Cell::new(U);
let v_v_206=c.get(this,S("model"))?;store(&v_name_204,c.get(v_v_206,S("name"))?);
if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("liftOff"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),v_name_204.get(),S(" has no lift-off setting.")])])?);
}}
if c.truth({let left=B(!c.eq(v_value_203.get(),S("Low")));if c.truth(left){B(!c.eq(v_value_203.get(),S("High")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_name_204.get(),S(" only supports Low or High lift-off distance.")])])?);
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetLiftOffRequest")?,U,&[v_value_203.get()])?,D(2.0)])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
store(&v_confirmed_205,c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_205.get(),v_value_203.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_name_204.get(),S(" kept "),v_confirmed_205.get(),S(" lift-off instead of "),v_value_203.get(),S(".")])])?);
}}
return Ok(v_confirmed_205.get());
}
Ok(U)
}
// AsusHidClient_setLiftOffDistanceUnqueued @ 471
fn v_AsusHidClient_setLiftOffDistanceUnqueued_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_208=Cell::new(U);
store(&v_value_208,arg(args,0));
{
let v_name_209=Cell::new(U);
let v_confirmed_210=Cell::new(U);
let v_v_211=c.get(this,S("model"))?;store(&v_name_209,c.get(v_v_211,S("name"))?);
let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetLiftOffRequest")?,U,&[v_value_208.get()])?,D(2.0)])?)?;
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
store(&v_confirmed_210,c.call(c.load("m_asus_index",super::m_asus_index::init,"asusDecodeLiftOffDistance")?,U,&[c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusReadLiftOffRequest")?,U,&[])?,D(2.0)])?)?])?);
if c.truth(B(!c.eq(v_confirmed_210.get(),v_value_208.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_name_209.get(),S(" kept "),v_confirmed_210.get(),S(" lift-off instead of "),v_value_208.get(),S(".")])])?);
}}
return Ok(v_confirmed_210.get());
}
Ok(U)
}
// callback @ 493
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_213=caps[0];


{
let v_current_215=Cell::new(U);
let v_config_216=Cell::new(U);
let v_confirmed_217=Cell::new(U);
store(&v_current_215,c.wait(c.method(this,S("readPowerInfoUnqueued"),&[])?)?);
store(&v_config_216,c.obj(&[(S("sleepMinutes"),{if c.truth(B(c.eq(c.get(c.val(v_change_213),S("sleepMinutes"))?,U))){c.get(v_current_215.get(),S("sleepMinutes"))?}else{c.get(c.val(v_change_213),S("sleepMinutes"))?}}),
(S("lowBatteryWarning"),{let left=c.get(c.val(v_change_213),S("lowBatteryWarning"))?;if left.nil(){c.get(v_current_215.get(),S("lowBatteryWarning"))?}else{left}}),
(S("batteryType"),{let left=c.get(c.val(v_change_213),S("batteryType"))?;if left.nil(){c.get(v_current_215.get(),S("batteryType"))?}else{left}}),
(S("fullChargeEffect"),{let left=c.get(c.val(v_change_213),S("fullChargeEffect"))?;if left.nil(){c.get(v_current_215.get(),S("fullChargeEffect"))?}else{left}})]));
let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetPowerConfigRequest")?,U,&[v_config_216.get()])?])?)?;
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
store(&v_confirmed_217,c.wait(c.method(this,S("readPowerInfoUnqueued"),&[])?)?);
if c.truth({let left={let left=B(!c.eq(c.get(v_confirmed_217.get(),S("sleepMinutes"))?,c.get(v_config_216.get(),S("sleepMinutes"))?));if !c.truth(left){B(!c.eq(c.get(v_confirmed_217.get(),S("lowBatteryWarning"))?,c.get(v_config_216.get(),S("lowBatteryWarning"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_217.get(),S("fullChargeEffect"))?,c.get(v_config_216.get(),S("fullChargeEffect"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" did not retain the power settings.")])])?);
}}
return Ok(v_confirmed_217.get());
}
Ok(U)
}
// AsusHidClient_setPowerConfig @ 489
fn v_AsusHidClient_setPowerConfig_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_213=c.slot(U);
c.assign(v_change_213,arg(args,0));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("powerConfig"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no power settings.")])])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_214,true,Some(this),&[v_change_213])])?);
}
Ok(U)
}
// callback @ 519
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_219=caps[0];


{

let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetLightingSyncRequest")?,U,&[c.val(v_enabled_219)])?])?)?;
let _={let obj=this;let key=S("lightingSync");c.set(obj,key,c.val(v_enabled_219))?};
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
}
Ok(U)
}
// AsusHidClient_setLightingSync @ 513
fn v_AsusHidClient_setLightingSync_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_219=c.slot(U);
c.assign(v_enabled_219,arg(args,0));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("lightingSync"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no lighting sync control.")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_220,true,Some(this),&[v_enabled_219])])?)?;
return Ok(c.val(v_enabled_219));
}
Ok(U)
}
// AsusHidClient_setButtonBinding @ 531
fn v_AsusHidClient_setButtonBinding_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_222=Cell::new(U);
let v_action_223=Cell::new(U);
store(&v_button_222,arg(args,0));
store(&v_action_223,arg(args,1));
{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("buttonMapping"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no button assignments.")])])?);
}}
if c.truth(B(c.eq(v_button_222.get(),S("left")))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" keeps left click fixed.")])])?);
}}
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetButtonMappingRequest")?,U,&[v_button_222.get(),v_action_223.get()])?,D(6.0)])?)?;
let _=c.wait(c.method(this,S("save"),&[])?)?;
return Ok(v_action_223.get());
}
Ok(U)
}
// callback @ 553
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{'v_loop_226: for elem in c.items(c.load("m_asus_index",super::m_asus_index::init,"ASUS_BUTTON_RESET_ORDER")?)?{c.step()?;let v_button_227=Cell::new(U);store(&v_button_227,elem);'v_loop_226_next: {{

let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetButtonMappingRequest")?,U,&[v_button_227.get(),c.obj(&[(S("type"),S("default"))])])?,D(6.0)])?)?;
}}}}
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
}
Ok(U)
}
// AsusHidClient_resetButtonBindings @ 546
fn v_AsusHidClient_resetButtonBindings_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("buttonMapping"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no button assignments.")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_225,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 569
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("sendToMouseUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusFactoryResetRequest")?,U,&[])?])?)?;
let _=c.wait(c.method(this,S("sendToMouseUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusRestorePresetSurfaceRequest")?,U,&[])?])?)?;
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
let _={let obj=this;let key=S("lightingSync");c.set(obj,key,B(false))?};
}
Ok(U)
}
// AsusHidClient_factoryReset @ 565
fn v_AsusHidClient_factoryReset_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("model"))?,S("factoryReset"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("name"))?,S(" has no factory reset command.")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_229,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 611
fn v_callback_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_model_232=caps[0];
let v_zone_233=caps[1];
let v_rawMode_234=caps[2];
let v_brightness_238=caps[3];
let v_red_235=caps[4];
let v_green_236=caps[5];
let v_blue_237=caps[6];
let v_speed_239=caps[7];


{

if c.truth(c.get(c.val(v_model_232),S("lightingSync"))?){{

let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetLightingSyncRequest")?,U,&[c.get(this,S("lightingSync"))?])?])?)?;
}}
let _=c.wait(c.method(this,S("exchangeUnqueued"),&[c.call(c.load("m_asus_index",super::m_asus_index::init,"asusSetLightingRequest")?,U,&[c.val(v_model_232),c.val(v_zone_233),c.val(v_rawMode_234),c.val(v_brightness_238),c.val(v_red_235),c.val(v_green_236),c.val(v_blue_237),c.val(v_speed_239)])?])?)?;
let _=c.wait(c.method(this,S("saveUnqueued"),&[])?)?;
return Ok(c.get(c.wait(c.method(this,S("readLightingUnqueued"),&[])?)?,c.val(v_zone_233))?);
}
Ok(U)
}
// AsusHidClient_setLighting @ 582
fn v_AsusHidClient_setLighting_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_231=Cell::new(U);
store(&v_lighting_231,arg(args,0));
{
let v_model_232=c.slot(U);
let v_zone_233=c.slot(U);
let v_rawMode_234=c.slot(U);
let v_red_235=c.slot(U);
let v_green_236=c.slot(U);
let v_blue_237=c.slot(U);
let v_brightness_238=c.slot(U);
let v_speed_239=c.slot(U);
let v_v_240=this;c.assign(v_model_232,c.get(v_v_240,S("model"))?);
c.assign(v_zone_233,c.method(c.get(c.val(v_model_232),S("zones"))?,S("indexOf"),&[c.get(v_lighting_231.get(),S("zone"))?])?);
if c.truth(B(c.cmp(c.val(v_zone_233),D(0.0))<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(c.val(v_model_232),S("name"))?,S(" lighting zone: "),c.get(v_lighting_231.get(),S("zone"))?,S("")])])?);
}}
if c.truth(B(!c.truth(c.get(v_lighting_231.get(),S("mode"))?))){{

return Err(c.new_(c.global("Error"),&[S("Choose an RGB effect first.")])?);
}}
c.assign(v_rawMode_234,c.get(c.get(c.val(v_model_232),S("lightingModes"))?,c.get(v_lighting_231.get(),S("mode"))?)?);
if c.truth(B(c.eq(c.val(v_rawMode_234),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported "),c.get(c.val(v_model_232),S("name"))?,S(" lighting mode: "),c.get(v_lighting_231.get(),S("mode"))?,S("")])])?);
}}
let v_v_241=c.call(c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"parseHexColor")?,U,&[c.get(v_lighting_231.get(),S("color"))?])?;c.assign(v_red_235,c.get(v_v_241,D(0.0))?);c.assign(v_green_236,c.get(v_v_241,D(1.0))?);c.assign(v_blue_237,c.get(v_v_241,D(2.0))?);
c.assign(v_brightness_238,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(c.val(v_model_232),S("brightnessMax"))?,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(v_lighting_231.get(),S("brightness"))?;if left.nil(){D(100.0)}else{left}})*c.num(c.get(c.val(v_model_232),S("brightnessMax"))?)))/c.num(D(100.0)))])?])?])?);
if c.truth(B(c.eq(c.get(v_lighting_231.get(),S("mode"))?,S("Off")))){{

let _={c.assign(v_brightness_238,D(0.0))};
let _={let val=c.list(&[D(0.0),D(0.0),D(0.0)]);let v_v_242=val;c.assign(v_red_235,c.get(v_v_242,D(0.0))?);c.assign(v_green_236,c.get(v_v_242,D(1.0))?);c.assign(v_blue_237,c.get(v_v_242,D(2.0))?);val};
}}
c.assign(v_speed_239,D(0.0));
if c.truth(B(c.eq(c.get(v_lighting_231.get(),S("mode"))?,S("Spectrum")))){{

let _={let val=c.list(&[D(255.0),D(0.0),D(0.0)]);let v_v_243=val;c.assign(v_red_235,c.get(v_v_243,D(0.0))?);c.assign(v_green_236,c.get(v_v_243,D(1.0))?);c.assign(v_blue_237,c.get(v_v_243,D(2.0))?);val};
let _={c.assign(v_speed_239,D(100.0))};
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_244,true,Some(this),&[v_model_232,v_zone_233,v_rawMode_234,v_brightness_238,v_red_235,v_green_236,v_blue_237,v_speed_239])])?);
}
Ok(U)
}
// AsusHidClient_receiverOnlyStatus @ 624
fn v_AsusHidClient_receiverOnlyStatus_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_omni_246=Cell::new(U);
store(&v_omni_246,arg(args,0));
{

return Ok(c.obj(&[(S("brand"),S("ASUS")),
(S("name"),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?),
(S("ui"),c.obj(&[(S("family"),S("asus")),
(S("settingsReady"),B(false)),
(S("statusNote"),c.concat(&[S("No supported mouse is paired to this "),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?,S(". Pair one under Advanced.")])),
(S("defaultDisplayName"),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?)])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.concat(&[S("Receiver "),c.get(v_omni_246.get(),S("firmware"))?,S("")])])),
(S("asusOmni"),v_omni_246.get())]));
}
Ok(U)
}
// callback @ 737
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_265=Cell::new(U);
store(&v_entry_265,arg(args,0));
Ok(B(!c.eq(v_entry_265.get(),Null)))
}
// AsusHidClient_readStatus @ 646
fn v_AsusHidClient_readStatus_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_omni_248=Cell::new(U);
let v_model_249=Cell::new(U);
let v_settings_250=Cell::new(U);
let v_profile_251=Cell::new(U);
let v_liftOffDistance_252=Cell::new(U);
let v_lightingZones_253=Cell::new(U);
let v_battery_254=Cell::new(U);
let v_power_255=Cell::new(U);
let v_batteryPercent_256=Cell::new(U);
let v_sleepTimeout_257=Cell::new(U);
store(&v_omni_248,{if c.truth(c.get(this,S("isOmni"))?){c.wait(c.method(this,S("readOmniReceiver"),&[])?)?}else{U}});
if c.truth({let left=v_omni_248.get();if c.truth(left){B(!c.truth(c.get(this,S("pairedModel"))?))}else{left}}){{

return Ok(c.method(this,S("receiverOnlyStatus"),&[v_omni_248.get()])?);
}}
let v_v_258=this;store(&v_model_249,c.get(v_v_258,S("model"))?);
store(&v_settings_250,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_profile_251,c.wait(c.method(this,S("readProfile"),&[])?)?);
store(&v_liftOffDistance_252,{if c.truth(c.get(v_model_249.get(),S("liftOff"))?){c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?}else{Null}});
store(&v_lightingZones_253,c.wait(c.method(this,S("readLighting"),&[])?)?);
store(&v_battery_254,{if c.truth(c.get(v_model_249.get(),S("battery"))?){c.wait(c.method(this,S("readBattery"),&[])?)?}else{Null}});
store(&v_power_255,{let left='v_opt_259: {c.get({let optional=v_battery_254.get();if optional.nil(){break 'v_opt_259 U;}optional},S("power"))?};if left.nil(){Null}else{left}});
store(&v_batteryPercent_256,{if c.truth({let left=v_battery_254.get();if c.truth(left){B(c.cmp(c.get(v_battery_254.get(),S("percent"))?,D(0.0))>0.0)}else{left}}){c.get(v_battery_254.get(),S("percent"))?}else{Null}});
store(&v_sleepTimeout_257,{if c.truth(v_power_255.get()){{if c.truth(B(c.eq(c.get(v_power_255.get(),S("sleepMinutes"))?,Null))){D(0.0)}else{D(c.num(c.get(v_power_255.get(),S("sleepMinutes"))?)*c.num(D(60.0)))}}}else{Null}});
return Ok(c.obj(&[(S("brand"),S("ASUS")),
(S("name"),c.get(v_model_249.get(),S("name"))?),
(S("ui"),c.obj(&[(S("family"),S("asus")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideMotionSync"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideAdvancedLighting"),B(true)),
(S("surfaceCalibration"),{if c.truth(c.get(v_model_249.get(),S("surfaceCalibration"))?){B(true)}else{U}}),
(S("powerSettings"),{if c.truth(c.get(v_model_249.get(),S("powerConfig"))?){c.obj(&[(S("sleepMinutes"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_SLEEP_MINUTES")?),
(S("lowBatteryWarnings"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_LOW_BATTERY_WARNINGS")?)])}else{U}}),
(S("angleTuningRange"),{if c.truth(c.get(v_model_249.get(),S("angleTuning"))?){c.obj(&[(S("min"),D(-c.num(D(20.0)))),
(S("max"),D(20.0))])}else{U}}),
(S("angleTuningOnPerformance"),{if c.truth(c.get(v_model_249.get(),S("angleTuning"))?){B(true)}else{U}}),
(S("hideAdvancedAngleTuning"),{if c.truth(c.get(v_model_249.get(),S("angleTuning"))?){B(true)}else{U}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(v_model_249.get(),S("dpiStages"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(v_model_249.get(),S("minDpi"))?),
(S("maxDpi"),c.get(v_model_249.get(),S("maxDpi"))?),
(S("stepDpi"),c.get(v_model_249.get(),S("dpiStep"))?)])),
(S("statusNote"),{if c.truth(c.get(v_model_249.get(),S("verified"))?){c.concat(&[S(""),c.get(v_model_249.get(),S("name"))?,S(" hardware controls are enabled.")])}else{c.concat(&[S(""),c.get(v_model_249.get(),S("name"))?,S(" support has not been tested on real hardware yet. Every change is read back from the mouse.")])}}),
(S("defaultDisplayName"),c.get(v_model_249.get(),S("name"))?)])),
(S("batteryPercent"),v_batteryPercent_256.get()),
(S("batteryVoltageMv"),{let left='v_opt_260: {c.get({let optional=v_power_255.get();if optional.nil(){break 'v_opt_260 U;}optional},S("voltageMv"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth('v_opt_261: {c.get({let optional=v_battery_254.get();if optional.nil(){break 'v_opt_261 U;}optional},S("charging"))?}){S("Charging")}else{{if c.truth(B(!c.eq(v_batteryPercent_256.get(),Null))){S("Discharging")}else{S("Unknown")}}}}),
(S("sleepTimeout"),v_sleepTimeout_257.get()),
(S("lowBatteryWarning"),{let left='v_opt_262: {c.get({let optional=v_power_255.get();if optional.nil(){break 'v_opt_262 U;}optional},S("lowBatteryWarning"))?};if left.nil(){Null}else{left}}),
(S("fullChargeEffect"),{let left='v_opt_263: {c.get({let optional=v_power_255.get();if optional.nil(){break 'v_opt_263 U;}optional},S("fullChargeEffect"))?};if left.nil(){Null}else{left}}),
(S("dpi"),c.get(c.get(v_settings_250.get(),S("dpiStages"))?,c.get(v_profile_251.get(),S("activeDpiStage"))?)?),
(S("dpiStages"),c.get(v_settings_250.get(),S("dpiStages"))?),
(S("activeDpiStage"),c.get(v_profile_251.get(),S("activeDpiStage"))?),
(S("pollingRateHz"),c.get(v_settings_250.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),c.get(v_profile_251.get(),S("onboardProfile"))?),
(S("profileCount"),c.get(v_model_249.get(),S("profiles"))?),
(S("connectionType"),{if c.truth(c.get(v_model_249.get(),S("wireless"))?){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_omni_248.get()){c.load("m_drivers_asus_hid",super::m_drivers_asus_hid::init,"OMNI_NAME")?}else{{if c.truth(c.get(v_model_249.get(),S("wireless"))?){S("2.4 GHz receiver")}else{S("Wired USB")}}}}),
(S("debounceMs"),{if c.truth(c.get(v_model_249.get(),S("debounce"))?){c.get(v_settings_250.get(),S("debounceMs"))?}else{Null}}),
(S("angleSnapping"),c.get(v_settings_250.get(),S("angleSnapping"))?),
(S("angleTuning"),{if c.truth(c.get(v_model_249.get(),S("angleTuning"))?){c.get(v_settings_250.get(),S("angleTuning"))?}else{Null}}),
(S("liftOffDistance"),v_liftOffDistance_252.get()),
(S("supportedLiftOffDistances"),{if c.truth(c.get(v_model_249.get(),S("liftOff"))?){c.list(&[S("Low"),S("High")])}else{c.list(&[])}}),
(S("lighting"),c.get(v_lightingZones_253.get(),D(0.0))?),
(S("lightingZones"),v_lightingZones_253.get()),
(S("asusButtons"),{if c.truth(c.get(v_model_249.get(),S("buttonMapping"))?){c.obj(&[(S("buttons"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_BUTTONS")?),
(S("fixedButtons"),c.list(&[S("left")])),
(S("mouseActions"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_MOUSE_ACTIONS")?),
(S("multimediaActions"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_MULTIMEDIA_ACTIONS")?)])}else{Null}}),
(S("asusFactoryReset"),B(c.eq(c.get(v_model_249.get(),S("factoryReset"))?,B(true)))),
(S("firmware"),c.method(c.list(&[{if c.truth(c.get(v_profile_251.get(),S("firmware"))?){c.concat(&[S("Mouse "),c.get(v_profile_251.get(),S("firmware"))?,S("")])}else{Null}},{if c.truth(v_omni_248.get()){c.concat(&[S("Receiver "),c.get(v_omni_248.get(),S("firmware"))?,S("")])}else{Null}}]),S("filter"),&[c.func(v_callback_264,false,Some(this),&[])])?),
(S("asusOmni"),v_omni_248.get())]));
}
Ok(U)
}
// AsusHidClient_fields @ 0
fn v_AsusHidClient_fields_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("isOmni");c.set(obj,key,U)?};
let _={let obj=this;let key=S("pairedModel");c.set(obj,key,U)?};
let _={let obj=this;let key=S("mouseReportId");c.set(obj,key,c.load("m_asus_index",super::m_asus_index::init,"ASUS_REPORT_ID")?)?};
let _={let obj=this;let key=S("mouseProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("booster");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lightingSync");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
