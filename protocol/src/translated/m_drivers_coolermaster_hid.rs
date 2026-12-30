// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/coolermaster/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_coolermaster_hid","hasControlCollection",c.func(v_hasControlCollection_1,false,None,&[]));
c.define("m_drivers_coolermaster_hid","matchesReply",c.func(v_matchesReply_5,false,None,&[]));
c.define("m_drivers_coolermaster_hid","MM711_LIGHTING_MODES",c.list(&[S("Static"),S("Breathing single"),S("Breathing random"),S("Cycling"),S("Off")]));
c.define("m_drivers_coolermaster_hid","MM711_COLOR_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_drivers_coolermaster_hid","MM711_SPEED_MODES",c.list(&[S("Breathing single"),S("Breathing random"),S("Cycling")]));
c.define("m_drivers_coolermaster_hid","MM711_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_drivers_coolermaster_hid","MM711_BRIGHTNESS_LEVELS",c.list(&[D(0.0),D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_coolermaster_hid","RESPONSE_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_coolermaster_hid","CoolerMasterHidClient",{let class=c.class("CoolerMasterHidClient",U,c.func(v_CoolerMasterHidClient_fields_148,false,None,&[]),c.func(v_CoolerMasterHidClient_constructor_8,false,None,&[]),&[(true,false,"isSupported",c.func(v_CoolerMasterHidClient_isSupported_10,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_CoolerMasterHidClient_pollIntervalMs_12,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_CoolerMasterHidClient_getDpiOptions_13,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_CoolerMasterHidClient_getSupportedPollingRates_15,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_CoolerMasterHidClient_getDebounceOptions_17,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_CoolerMasterHidClient_getDebounceMaxMs_21,false,None,&[])),
(false,false,"open",c.func(v_CoolerMasterHidClient_open_22,true,None,&[])),
(false,false,"close",c.func(v_CoolerMasterHidClient_close_23,true,None,&[])),
(false,false,"startNotifications",c.func(v_CoolerMasterHidClient_startNotifications_24,true,None,&[])),
(false,false,"readStatus",c.func(v_CoolerMasterHidClient_readStatus_26,true,None,&[])),
(false,false,"setDpi",c.func(v_CoolerMasterHidClient_setDpi_38,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_CoolerMasterHidClient_setActiveDpiStage_47,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_CoolerMasterHidClient_setDpiStageValue_54,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_CoolerMasterHidClient_setDpiStageCount_64,true,None,&[])),
(false,false,"setPollingRate",c.func(v_CoolerMasterHidClient_setPollingRate_72,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_CoolerMasterHidClient_setDebounceTime_77,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_CoolerMasterHidClient_setLiftOffDistance_82,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_CoolerMasterHidClient_setAngleSnapping_89,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_CoolerMasterHidClient_setAngleTuning_96,true,None,&[])),
(false,false,"setLighting",c.func(v_CoolerMasterHidClient_setLighting_103,true,None,&[])),
(false,false,"readLighting",c.func(v_CoolerMasterHidClient_readLighting_116,true,None,&[])),
(false,false,"ensurePerformance",c.func(v_CoolerMasterHidClient_ensurePerformance_126,true,None,&[])),
(false,false,"exchange",c.func(v_CoolerMasterHidClient_exchange_128,true,None,&[])),
(false,false,"serialized",c.func(v_CoolerMasterHidClient_serialized_140,false,None,&[])),
(false,false,"failWaiter",c.func(v_CoolerMasterHidClient_failWaiter_145,false,None,&[]))]);class});
Ok(U)
}
// callback @ 15
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_USAGE")?))}else{left}};if !c.truth(left){{let left=c.get(v_collection_4.get(),S("children"))?;if c.truth(left){c.call(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_4.get(),S("children"))?])?}else{left}}}else{left}})
}
// hasControlCollection @ 14
fn v_hasControlCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// matchesReply @ 18
fn v_matchesReply_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_6=Cell::new(U);
let v_reply_7=Cell::new(U);
store(&v_request_6,arg(args,0));
store(&v_reply_7,arg(args,1));
{

if c.truth({let left=B(c.cmp(c.get(v_reply_7.get(),S("length"))?,D(2.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_request_6.get(),S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(B(false));}
if c.truth({let left=B(c.eq(c.get(v_request_6.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_1")?));if c.truth(left){B(c.eq(c.get(v_request_6.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_2")?))}else{left}}){{

return Ok({let left=B(c.eq(c.get(v_reply_7.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_1")?));if c.truth(left){B(c.eq(c.get(v_reply_7.get(),D(1.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_CMD_HANDSHAKE_2")?))}else{left}});
}}
return Ok(B(c.eq(c.get(v_reply_7.get(),D(1.0))?,c.get(v_request_6.get(),D(1.0))?)));
}
Ok(U)
}
// CoolerMasterHidClient_constructor @ 52
fn v_CoolerMasterHidClient_constructor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_9.get())?};
}
Ok(U)
}
// CoolerMasterHidClient_isSupported @ 55
fn v_CoolerMasterHidClient_isSupported_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_11.get(),S("vendorId"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_11.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"hasControlCollection")?,U,&[c.get(v_device_11.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// CoolerMasterHidClient_pollIntervalMs @ 60
fn v_CoolerMasterHidClient_pollIntervalMs_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// CoolerMasterHidClient_getDpiOptions @ 63
fn v_CoolerMasterHidClient_getDpiOptions_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_OPTIONS")?)?);v_v_14}));
}
Ok(U)
}
// CoolerMasterHidClient_getSupportedPollingRates @ 66
fn v_CoolerMasterHidClient_getSupportedPollingRates_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_RATES")?)?);v_v_16}));
}
Ok(U)
}
// callback @ 70
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___19=Cell::new(U);
let v_i_20=Cell::new(U);
store(&v___19,arg(args,0));
store(&v_i_20,arg(args,1));
Ok(c.add(v_i_20.get(),D(4.0)))
}
// CoolerMasterHidClient_getDebounceOptions @ 69
fn v_CoolerMasterHidClient_getDebounceOptions_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(29.0))]),c.func(v_callback_18,false,Some(this),&[])])?);
}
Ok(U)
}
// CoolerMasterHidClient_getDebounceMaxMs @ 72
fn v_CoolerMasterHidClient_getDebounceMaxMs_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(32.0));
}
Ok(U)
}
// CoolerMasterHidClient_open @ 75
fn v_CoolerMasterHidClient_open_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"CoolerMasterHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("Cooler Master configuration collection is unavailable.")])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// CoolerMasterHidClient_close @ 84
fn v_CoolerMasterHidClient_close_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _=c.method(this,S("failWaiter"),&[c.new_(c.global("Error"),&[S("The Cooler Master device was closed.")])?])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// CoolerMasterHidClient_startNotifications @ 90
fn v_CoolerMasterHidClient_startNotifications_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_25=Cell::new(U);
store(&v__onChange_25,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 97
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 94
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_perfReply_28=Cell::new(U);
let v_perf_29=Cell::new(U);
let v_pollingReply_30=Cell::new(U);
let v_pollingRate_31=Cell::new(U);
let v_debounceMs_32=Cell::new(U);
let v_lighting_33=Cell::new(U);
let v_name_34=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeHandshake")?,U,&[])?])?,S("catch"),&[c.func(v_callback_35,false,Some(this),&[])])?)?;
store(&v_perfReply_28,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetPerformance")?,U,&[])?])?)?);
store(&v_perf_29,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_perfReply_28.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_perf_29.get())?};
store(&v_pollingReply_30,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetPollingRate")?,U,&[])?])?)?);
store(&v_pollingRate_31,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePollingRate")?,U,&[v_pollingReply_30.get()])?);
store(&v_debounceMs_32,Null);
{let result=match (||->Result<Flow,V>{{
let v_debounceReply_36=Cell::new(U);
store(&v_debounceReply_36,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetDebounce")?,U,&[])?])?)?);
let _={store(&v_debounceMs_32,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeDebounce")?,U,&[v_debounceReply_36.get()])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_debounceMs_32,Null)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_lighting_33,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_lighting_33,c.wait(c.method(this,S("readLighting"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_lighting_33,U)};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_name_34,{let left=c.method(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){S("Cooler Master MM711")}else{left}});
return Ok(c.obj(&[(S("brand"),S("Cooler Master")),
(S("name"),v_name_34.get()),
(S("ui"),c.obj(&[(S("family"),S("cooler master")),
(S("defaultDisplayName"),v_name_34.get()),
(S("valuesVerified"),B(true)),
(S("settingsReady"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("singleAxisStages"),B(true)),
(S("hideProcessingCard"),B(false)),
(S("hideRippleControl"),B(true)),
(S("hideMotionSync"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?),
(S("maxDpi"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?),
(S("stepDpi"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STEP")?)]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(v_perf_29.get(),S("currentDpi"))?),
(S("dpiY"),c.get(v_perf_29.get(),S("currentDpiY"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("dpiStages"),c.method(c.get(v_perf_29.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(v_perf_29.get(),S("stageCount"))?])?),
(S("activeDpiStage"),c.get(v_perf_29.get(),S("activeDpiStage"))?),
(S("pollingRateHz"),v_pollingRate_31.get()),
(S("supportedPollingRates"),c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_RATES")?)?);v_v_37})),
(S("debounceMs"),v_debounceMs_32.get()),
(S("liftOffDistance"),c.get(v_perf_29.get(),S("liftOffDistance"))?),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("angleSnapping"),c.get(v_perf_29.get(),S("angleSnapping"))?),
(S("angleTuning"),c.get(v_perf_29.get(),S("angleTuning"))?),
(S("activeProfile"),D(1.0)),
(S("connectionType"),S("Wired")),
(S("firmware"),c.list(&[])),
(S("lighting"),v_lighting_33.get())]));
}
Ok(U)
}
// CoolerMasterHidClient_readStatus @ 93
fn v_CoolerMasterHidClient_readStatus_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_27,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 169
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_39=caps[0];


{
let v_perf_41=Cell::new(U);
let v_updatedStages_42=Cell::new(U);
let v_writePacket_43=Cell::new(U);
let v_echo_44=Cell::new(U);
let v_recheck_45=Cell::new(U);
store(&v_perf_41,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_updatedStages_42,c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.get(v_perf_41.get(),S("dpiStages"))?)?);v_v_46}));
let _={let obj=v_updatedStages_42.get();let key=c.get(v_perf_41.get(),S("activeDpiStage"))?;c.set(obj,key,c.val(v_dpi_39))?};
store(&v_writePacket_43,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("activeDpiStage"),c.get(v_perf_41.get(),S("activeDpiStage"))?),
(S("dpiStages"),v_updatedStages_42.get()),
(S("dpiStagesY"),v_updatedStages_42.get())]),c.get(v_perf_41.get(),S("rawPayload"))?])?);
store(&v_echo_44,c.wait(c.method(this,S("exchange"),&[v_writePacket_43.get()])?)?);
store(&v_recheck_45,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_44.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_45.get())?};
return Ok(c.get(v_recheck_45.get(),S("currentDpi"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setDpi @ 165
fn v_CoolerMasterHidClient_setDpi_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_39=c.slot(U);
c.assign(v_dpi_39,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.val(v_dpi_39)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_39),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_39),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master DPI must be between "),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?,S(" and "),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_40,true,Some(this),&[v_dpi_39])])?)?);
}
Ok(U)
}
// callback @ 188
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_48=caps[0];


{
let v_perf_50=Cell::new(U);
let v_writePacket_51=Cell::new(U);
let v_echo_52=Cell::new(U);
let v_recheck_53=Cell::new(U);
store(&v_perf_50,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_writePacket_51,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("activeDpiStage"),c.val(v_stage_48))]),c.get(v_perf_50.get(),S("rawPayload"))?])?);
store(&v_echo_52,c.wait(c.method(this,S("exchange"),&[v_writePacket_51.get()])?)?);
store(&v_recheck_53,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_52.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_53.get())?};
return Ok(c.get(v_recheck_53.get(),S("activeDpiStage"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setActiveDpiStage @ 184
fn v_CoolerMasterHidClient_setActiveDpiStage_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_48=c.slot(U);
c.assign(v_stage_48,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_48)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_48),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_48),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master active DPI stage must be 0-"),D(c.num(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_49,true,Some(this),&[v_stage_48])])?)?);
}
Ok(U)
}
// callback @ 204
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_56=caps[0];
let v_stage_55=caps[1];


{
let v_perf_58=Cell::new(U);
let v_updatedStages_59=Cell::new(U);
let v_writePacket_60=Cell::new(U);
let v_echo_61=Cell::new(U);
let v_recheck_62=Cell::new(U);
store(&v_perf_58,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_updatedStages_59,c.list(&{let mut v_v_63=Vec::new();v_v_63.extend(c.items(c.get(v_perf_58.get(),S("dpiStages"))?)?);v_v_63}));
let _={let obj=v_updatedStages_59.get();let key=c.val(v_stage_55);c.set(obj,key,c.val(v_dpi_56))?};
store(&v_writePacket_60,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("dpiStages"),v_updatedStages_59.get()),
(S("dpiStagesY"),v_updatedStages_59.get())]),c.get(v_perf_58.get(),S("rawPayload"))?])?);
store(&v_echo_61,c.wait(c.method(this,S("exchange"),&[v_writePacket_60.get()])?)?);
store(&v_recheck_62,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_61.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_62.get())?};
return Ok(c.get(c.get(v_recheck_62.get(),S("dpiStages"))?,c.val(v_stage_55))?);
}
Ok(U)
}
// CoolerMasterHidClient_setDpiStageValue @ 197
fn v_CoolerMasterHidClient_setDpiStageValue_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=c.slot(U);
let v_dpi_56=c.slot(U);
c.assign(v_stage_55,arg(args,0));
c.assign(v_dpi_56,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_55)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_55),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_55),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master DPI stage must be 0-"),D(c.num(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.val(v_dpi_56)])?));if !c.truth(left){B(c.cmp(c.val(v_dpi_56),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_dpi_56),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master DPI must be between "),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MIN")?,S(" and "),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_MAX")?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_57,true,Some(this),&[v_dpi_56,v_stage_55])])?)?);
}
Ok(U)
}
// callback @ 222
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_65=caps[0];


{
let v_perf_67=Cell::new(U);
let v_clampedActive_68=Cell::new(U);
let v_writePacket_69=Cell::new(U);
let v_echo_70=Cell::new(U);
let v_recheck_71=Cell::new(U);
store(&v_perf_67,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_clampedActive_68,c.method(c.global("Math"),S("min"),&[c.get(v_perf_67.get(),S("activeDpiStage"))?,D(c.num(c.val(v_count_65))-c.num(D(1.0)))])?);
store(&v_writePacket_69,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("stageCount"),c.val(v_count_65)),
(S("activeDpiStage"),v_clampedActive_68.get())]),c.get(v_perf_67.get(),S("rawPayload"))?])?);
store(&v_echo_70,c.wait(c.method(this,S("exchange"),&[v_writePacket_69.get()])?)?);
store(&v_recheck_71,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_70.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_71.get())?};
return Ok(c.get(v_recheck_71.get(),S("stageCount"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setDpiStageCount @ 218
fn v_CoolerMasterHidClient_setDpiStageCount_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_65=c.slot(U);
c.assign(v_count_65,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_65)])?));if !c.truth(left){B(c.cmp(c.val(v_count_65),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_65),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master DPI stage count must be between 1 and "),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_DPI_STAGE_COUNT")?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_66,true,Some(this),&[v_count_65])])?)?);
}
Ok(U)
}
// callback @ 236
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_73=caps[0];


{
let v_writePacket_75=Cell::new(U);
let v_echo_76=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_writePacket_75,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPollingRate")?,U,&[c.val(v_hz_73)])?);
store(&v_echo_76,c.wait(c.method(this,S("exchange"),&[v_writePacket_75.get()])?)?);
return Ok(c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePollingRate")?,U,&[v_echo_76.get()])?);
}
Ok(U)
}
// CoolerMasterHidClient_setPollingRate @ 232
fn v_CoolerMasterHidClient_setPollingRate_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_73=c.slot(U);
c.assign(v_hz_73,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_RATES")?,S("includes"),&[c.val(v_hz_73)])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Cooler Master polling rate must be one of: "),c.method(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz.")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_74,true,Some(this),&[v_hz_73])])?)?);
}
Ok(U)
}
// callback @ 247
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_78=caps[0];


{
let v_writePacket_80=Cell::new(U);
let v_echo_81=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_writePacket_80,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetDebounce")?,U,&[c.val(v_ms_78)])?);
store(&v_echo_81,c.wait(c.method(this,S("exchange"),&[v_writePacket_80.get()])?)?);
return Ok(c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeDebounce")?,U,&[v_echo_81.get()])?);
}
Ok(U)
}
// CoolerMasterHidClient_setDebounceTime @ 243
fn v_CoolerMasterHidClient_setDebounceTime_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_78=c.slot(U);
c.assign(v_ms_78,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_ms_78)])?));if !c.truth(left){B(c.cmp(c.val(v_ms_78),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_ms_78),D(32.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Cooler Master debounce time must be an integer between 1 and 32 ms.")])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_79,true,Some(this),&[v_ms_78])])?)?);
}
Ok(U)
}
// callback @ 258
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_83=caps[0];


{
let v_perf_85=Cell::new(U);
let v_writePacket_86=Cell::new(U);
let v_echo_87=Cell::new(U);
let v_recheck_88=Cell::new(U);
store(&v_perf_85,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_writePacket_86,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("liftOffDistance"),c.val(v_lod_83))]),c.get(v_perf_85.get(),S("rawPayload"))?])?);
store(&v_echo_87,c.wait(c.method(this,S("exchange"),&[v_writePacket_86.get()])?)?);
store(&v_recheck_88,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_87.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_88.get())?};
return Ok(c.get(v_recheck_88.get(),S("liftOffDistance"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setLiftOffDistance @ 254
fn v_CoolerMasterHidClient_setLiftOffDistance_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_83=c.slot(U);
c.assign(v_lod_83,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.val(v_lod_83),S("Low")));if c.truth(left){B(!c.eq(c.val(v_lod_83),S("High")))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Cooler Master lift-off distance must be 'Low' or 'High'.")])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_84,true,Some(this),&[v_lod_83])])?)?);
}
Ok(U)
}
// callback @ 268
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_90=caps[0];


{
let v_perf_92=Cell::new(U);
let v_writePacket_93=Cell::new(U);
let v_echo_94=Cell::new(U);
let v_recheck_95=Cell::new(U);
store(&v_perf_92,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_writePacket_93,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("angleSnapping"),c.val(v_enabled_90))]),c.get(v_perf_92.get(),S("rawPayload"))?])?);
store(&v_echo_94,c.wait(c.method(this,S("exchange"),&[v_writePacket_93.get()])?)?);
store(&v_recheck_95,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_94.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_95.get())?};
return Ok(c.get(v_recheck_95.get(),S("angleSnapping"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setAngleSnapping @ 267
fn v_CoolerMasterHidClient_setAngleSnapping_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_90=c.slot(U);
c.assign(v_enabled_90,arg(args,0));
{

return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_91,true,Some(this),&[v_enabled_90])])?)?);
}
Ok(U)
}
// callback @ 281
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_degrees_97=caps[0];


{
let v_perf_99=Cell::new(U);
let v_writePacket_100=Cell::new(U);
let v_echo_101=Cell::new(U);
let v_recheck_102=Cell::new(U);
store(&v_perf_99,c.wait(c.method(this,S("ensurePerformance"),&[])?)?);
store(&v_writePacket_100,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetPerformance")?,U,&[c.obj(&[(S("angleTuning"),c.val(v_degrees_97))]),c.get(v_perf_99.get(),S("rawPayload"))?])?);
store(&v_echo_101,c.wait(c.method(this,S("exchange"),&[v_writePacket_100.get()])?)?);
store(&v_recheck_102,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_echo_101.get()])?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,v_recheck_102.get())?};
return Ok(c.get(v_recheck_102.get(),S("angleTuning"))?);
}
Ok(U)
}
// CoolerMasterHidClient_setAngleTuning @ 277
fn v_CoolerMasterHidClient_setAngleTuning_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_97=c.slot(U);
c.assign(v_degrees_97,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_degrees_97)])?));if !c.truth(left){B(c.cmp(c.val(v_degrees_97),D(-c.num(D(30.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_degrees_97),D(30.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Cooler Master angle tuning must be an integer between -30 and +30 degrees.")])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_98,true,Some(this),&[v_degrees_97])])?)?);
}
Ok(U)
}
// callback @ 300
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_104=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Off")))){{

let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetEffectMode")?,U,&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_OFF")?])?])?)?;
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Cycling")))){{
let v_speedLevel_106=Cell::new(U);
let v_speedCode_107=Cell::new(U);
let v_brightness_108=Cell::new(U);
store(&v_speedLevel_106,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),{let left=c.get(c.val(v_lighting_104),S("speed"))?;if left.nil(){D(3.0)}else{left}}])?])?);
store(&v_speedCode_107,{let left=c.get(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_COLOR_CYCLE_SPEED_MAP")?,v_speedLevel_106.get())?;if left.nil(){D(40.0)}else{left}});
store(&v_brightness_108,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(127.0),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(c.val(v_lighting_104),S("brightness"))?;if left.nil(){D(100.0)}else{left}})*c.num(D(127.0))))/c.num(D(100.0)))])?])?])?);
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetGeneralEffect")?,U,&[c.obj(&[(S("modeId"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE")?),
(S("speedCode"),v_speedCode_107.get()),
(S("brightness"),v_brightness_108.get()),
(S("color"),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(255.0)),
(S("b"),D(255.0))]))])])?])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetEffectMode")?,U,&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE")?])?])?)?;
}}else{if c.truth({let left=B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Breathing single")));if !c.truth(left){B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Breathing random")))}else{left}}){{
let v_isRandom_109=Cell::new(U);
let v_speedLevel_110=Cell::new(U);
let v_speedCode_111=Cell::new(U);
let v_brightness_112=Cell::new(U);
let v_color_113=Cell::new(U);
store(&v_isRandom_109,B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Breathing random"))));
store(&v_speedLevel_110,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),{let left=c.get(c.val(v_lighting_104),S("speed"))?;if left.nil(){D(3.0)}else{left}}])?])?);
store(&v_speedCode_111,{let left=c.get(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_BREATHING_SPEED_MAP")?,v_speedLevel_110.get())?;if left.nil(){D(49.0)}else{left}});
store(&v_brightness_112,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(c.val(v_lighting_104),S("brightness"))?;if left.nil(){D(100.0)}else{left}})*c.num(D(255.0))))/c.num(D(100.0)))])?])?])?);
store(&v_color_113,{if c.truth(v_isRandom_109.get()){c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))])}else{c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterParseHexColor")?,U,&[c.get(c.val(v_lighting_104),S("color"))?])?}});
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetGeneralEffect")?,U,&[c.obj(&[(S("modeId"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_BREATH")?),
(S("speedCode"),v_speedCode_111.get()),
(S("random"),v_isRandom_109.get()),
(S("brightness"),v_brightness_112.get()),
(S("color"),v_color_113.get())])])?])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetEffectMode")?,U,&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_BREATH")?])?])?)?;
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_104),S("mode"))?,S("Static")))){{
let v_newColor_114=Cell::new(U);
let v_brightness_115=Cell::new(U);
store(&v_newColor_114,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterParseHexColor")?,U,&[c.get(c.val(v_lighting_104),S("color"))?])?);
store(&v_brightness_115,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num({let left=c.get(c.val(v_lighting_104),S("brightness"))?;if left.nil(){D(100.0)}else{left}})*c.num(D(255.0))))/c.num(D(100.0)))])?])?])?);
let _={let obj=this;let key=S("lastCustomLighting");c.set(obj,key,c.obj(&[(S("wheel"),v_newColor_114.get()),
(S("logo"),v_newColor_114.get())]))?};
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetGeneralEffect")?,U,&[c.obj(&[(S("modeId"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_STATIC")?),
(S("brightness"),v_brightness_115.get()),
(S("color"),v_newColor_114.get())])])?])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetCustomEffect")?,U,&[v_newColor_114.get(),v_newColor_114.get()])?])?)?;
let _=c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeSetEffectMode")?,U,&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_STATIC")?])?])?)?;
}}}}}
return Ok(c.wait(c.method(this,S("readLighting"),&[])?)?);
}
Ok(U)
}
// CoolerMasterHidClient_setLighting @ 290
fn v_CoolerMasterHidClient_setLighting_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_104=c.slot(U);
c.assign(v_lighting_104,arg(args,0));
{

if c.truth({let left=c.get(c.val(v_lighting_104),S("zone"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_104),S("zone"))?,S("Mouse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Cooler Master lighting zone: "),c.get(c.val(v_lighting_104),S("zone"))?,S("")])])?);
}}
if c.truth(B(!c.truth(c.get(c.val(v_lighting_104),S("mode"))?))){{

return Err(c.new_(c.global("Error"),&[S("Choose an RGB effect first.")])?);
}}
if c.truth(B(!c.truth(c.method(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_LIGHTING_MODES")?,S("includes"),&[c.get(c.val(v_lighting_104),S("mode"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Cooler Master lighting mode: "),c.get(c.val(v_lighting_104),S("mode"))?,S("")])])?);
}}
return Ok(c.wait(c.method(this,S("serialized"),&[c.func(v_callback_105,true,Some(this),&[v_lighting_104])])?)?);
}
Ok(U)
}
// CoolerMasterHidClient_readLighting @ 350
fn v_CoolerMasterHidClient_readLighting_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_modeId_117=Cell::new(U);
let v_general_118=Cell::new(U);
let v_activeMode_119=Cell::new(U);
let v_speed_120=Cell::new(U);
let v_brightness_121=Cell::new(U);
let v_color_122=Cell::new(U);
store(&v_modeId_117,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE")?);
{let result=match (||->Result<Flow,V>{{
let v_modeReply_123=Cell::new(U);
store(&v_modeReply_123,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetEffectMode")?,U,&[])?])?)?);
let _={store(&v_modeId_117,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeEffectMode")?,U,&[v_modeReply_123.get()])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{
let v_customReply_124=Cell::new(U);
store(&v_customReply_124,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetCustomEffect")?,U,&[])?])?)?);
let _={let obj=this;let key=S("lastCustomLighting");c.set(obj,key,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeCustomEffect")?,U,&[v_customReply_124.get()])?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_general_118,c.obj(&[(S("modeId"),v_modeId_117.get()),
(S("speedCode"),D(40.0)),
(S("random"),B(false)),
(S("brightness"),D(255.0)),
(S("color"),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]))]));
if c.truth({let left={let left=B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_STATIC")?));if !c.truth(left){B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_BREATH")?))}else{left}};if !c.truth(left){B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE")?))}else{left}}){{

{let result=match (||->Result<Flow,V>{{
let v_generalReply_125=Cell::new(U);
store(&v_generalReply_125,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetGeneralEffect")?,U,&[v_modeId_117.get()])?])?)?);
let _={store(&v_general_118,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeGeneralEffect")?,U,&[v_generalReply_125.get()])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
store(&v_activeMode_119,S("Cycling"));
store(&v_speed_120,Null);
store(&v_brightness_121,D(100.0));
if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_OFF")?))){{

let _={store(&v_activeMode_119,S("Off"))};
let _={store(&v_brightness_121,D(0.0))};
}}else{if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_COLOR_CYCLE")?))){{

let _={store(&v_activeMode_119,S("Cycling"))};
let _={store(&v_speed_120,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeColorCycleSpeed")?,U,&[c.get(v_general_118.get(),S("speedCode"))?])?)};
let _={store(&v_brightness_121,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_general_118.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(127.0)))])?)};
}}else{if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_BREATH")?))){{

let _={store(&v_activeMode_119,{if c.truth(c.get(v_general_118.get(),S("random"))?){S("Breathing random")}else{S("Breathing single")}})};
let _={store(&v_speed_120,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodeBreathingSpeed")?,U,&[c.get(v_general_118.get(),S("speedCode"))?])?)};
let _={store(&v_brightness_121,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_general_118.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?)};
}}else{if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_CUSTOM")?))){{

let _={store(&v_activeMode_119,S("Static"))};
let _={store(&v_brightness_121,D(100.0))};
}}else{if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_STATIC")?))){{

let _={store(&v_activeMode_119,S("Static"))};
let _={store(&v_brightness_121,c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(c.get(v_general_118.get(),S("brightness"))?)*c.num(D(100.0))))/c.num(D(255.0)))])?)};
}}}}}}
store(&v_color_122,Null);
if c.truth(B(c.eq(v_activeMode_119.get(),S("Static")))){{

let _={store(&v_color_122,{if c.truth(B(c.eq(v_modeId_117.get(),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_LIGHTING_MODE_CUSTOM")?))){c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterToHexColor")?,U,&[c.get(c.get(this,S("lastCustomLighting"))?,S("logo"))?])?}else{c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterToHexColor")?,U,&[c.get(v_general_118.get(),S("color"))?])?}})};
}}else{if c.truth(B(c.eq(v_activeMode_119.get(),S("Breathing single")))){{

let _={store(&v_color_122,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterToHexColor")?,U,&[c.get(v_general_118.get(),S("color"))?])?)};
}}}
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_LIGHTING_MODES")?),
(S("mode"),v_activeMode_119.get()),
(S("color"),v_color_122.get()),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_SPEED_MODES")?),
(S("speeds"),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_SPEEDS")?),
(S("speed"),v_speed_120.get()),
(S("brightness"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),v_brightness_121.get()])?])?),
(S("brightnessLevels"),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"MM711_BRIGHTNESS_LEVELS")?)]));
}
Ok(U)
}
// CoolerMasterHidClient_ensurePerformance @ 433
fn v_CoolerMasterHidClient_ensurePerformance_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_127=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("lastPerformance"))?){return Ok(c.get(this,S("lastPerformance"))?);}
store(&v_reply_127,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterEncodeGetPerformance")?,U,&[])?])?)?);
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,c.call(c.load("m_coolermaster_index",super::m_coolermaster_index::init,"coolermasterDecodePerformance")?,U,&[v_reply_127.get()])?)?};
return Ok(c.get(this,S("lastPerformance"))?);
}
Ok(U)
}
// callback @ 447
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_resolve_132=caps[0];
let v_request_129=caps[1];
let v_reject_133=caps[2];


{

if c.truth(B(c.eq('v_opt_136: {c.get({let optional=c.get(this,S("waiter"))?;if optional.nil(){break 'v_opt_136 U;}optional},S("resolve"))?},c.val(v_resolve_132)))){let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};}
let _=c.call(c.val(v_reject_133),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Cooler Master mouse did not answer command [0x"),'v_opt_137: {{let recv=c.get(c.val(v_request_129),D(0.0))?;if recv.nil(){break 'v_opt_137 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(", 0x"),'v_opt_138: {{let recv=c.get(c.val(v_request_129),D(1.0))?;if recv.nil(){break 'v_opt_138 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S("].")])])?])?;
}
Ok(U)
}
// callback @ 446
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_129=caps[0];
let v_resolve_132=c.slot(U);
let v_reject_133=c.slot(U);
c.assign(v_resolve_132,arg(args,0));
c.assign(v_reject_133,arg(args,1));
{
let v_timer_134=Cell::new(U);
store(&v_timer_134,c.call(c.global("setTimeout"),U,&[c.func(v_callback_135,false,Some(this),&[v_resolve_132,v_request_129,v_reject_133]),c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _={let obj=this;let key=S("waiter");c.set(obj,key,c.obj(&[(S("request"),c.val(v_request_129)),
(S("resolve"),c.val(v_resolve_132)),
(S("reject"),c.val(v_reject_133)),
(S("timer"),v_timer_134.get())]))?};
}
Ok(U)
}
// CoolerMasterHidClient_exchange @ 441
fn v_CoolerMasterHidClient_exchange_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_129=c.slot(U);
c.assign(v_request_129,arg(args,0));
{
let v_response_130=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(c.get(this,S("waiter"))?){{

return Err(c.new_(c.global("Error"),&[S("Another Cooler Master request is already in progress.")])?);
}}
store(&v_response_130,c.new_(c.global("Promise"),&[c.func(v_callback_131,false,Some(this),&[v_request_129])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_REPORT_ID")?,c.new_(c.global("Uint8Array"),&[c.val(v_request_129)])?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_139=Cell::new(U);store(&v_error_139,caught);{

let _=c.method(this,S("failWaiter"),&[{if c.truth(B(c.is_a(v_error_139.get(),c.global("Error")))){v_error_139.get()}else{c.new_(c.global("Error"),&[c.call(c.global("String"),U,&[v_error_139.get()])?])?}}])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_130.get())?);
}
Ok(U)
}
// callback @ 464
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 464
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CoolerMasterHidClient_serialized @ 462
fn v_CoolerMasterHidClient_serialized_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_141=Cell::new(U);
store(&v_operation_141,arg(args,0));
{
let v_run_142=Cell::new(U);
store(&v_run_142,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_141.get(),v_operation_141.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_142.get(),S("then"),&[c.func(v_callback_143,false,Some(this),&[]),c.func(v_callback_144,false,Some(this),&[])])?)?};
return Ok(v_run_142.get());
}
Ok(U)
}
// CoolerMasterHidClient_failWaiter @ 467
fn v_CoolerMasterHidClient_failWaiter_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_146=Cell::new(U);
store(&v_error_146,arg(args,0));
{
let v_waiter_147=Cell::new(U);
store(&v_waiter_147,c.get(this,S("waiter"))?);
if c.truth(B(!c.truth(v_waiter_147.get()))){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_147.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_147.get(),S("reject"),&[v_error_146.get()])?;
}
Ok(U)
}
// callback @ 38
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_150=Cell::new(U);
store(&v_event_150,arg(args,0));
{
let v_reply_151=Cell::new(U);
let v_waiter_152=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_150.get(),S("reportId"))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_REPORT_ID")?))){return Ok(U);}
store(&v_reply_151,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_150.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_150.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_150.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_150.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth({let left=B(c.eq(c.get(v_reply_151.get(),S("length"))?,D(65.0)));if c.truth(left){B(c.eq(c.get(v_reply_151.get(),D(0.0))?,c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_REPORT_ID")?))}else{left}}){{

let _={store(&v_reply_151,c.method(v_reply_151.get(),S("subarray"),&[D(1.0)])?)};
}}
store(&v_waiter_152,c.get(this,S("waiter"))?);
if c.truth({let left=B(!c.truth(v_waiter_152.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_coolermaster_hid",super::m_drivers_coolermaster_hid::init,"matchesReply")?,U,&[c.get(v_waiter_152.get(),S("request"))?,v_reply_151.get()])?))}else{left}}){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.get(v_waiter_152.get(),S("timer"))?])?;
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_152.get(),S("resolve"),&[v_reply_151.get()])?;
}
Ok(U)
}
// CoolerMasterHidClient_fields @ 0
fn v_CoolerMasterHidClient_fields_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("waiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastPerformance");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastCustomLighting");c.set(obj,key,c.obj(&[(S("wheel"),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))])),
(S("logo"),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))]))]))?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_149,false,Some(this),&[]))?};
}
Ok(U)
}
