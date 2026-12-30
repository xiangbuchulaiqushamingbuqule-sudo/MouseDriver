// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/vortexseries/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_vortexseries_hid","declaresFeatureReport",c.func(v_declaresFeatureReport_1,false,None,&[]));
c.define("m_drivers_vortexseries_hid","exposesConfigChannel",c.func(v_exposesConfigChannel_8,false,None,&[]));
c.define("m_drivers_vortexseries_hid","declaresAnyReport",c.func(v_declaresAnyReport_12,false,None,&[]));
c.define("m_drivers_vortexseries_hid","rebuiltConfigChannel",c.func(v_rebuiltConfigChannel_14,false,None,&[]));
c.define("m_drivers_vortexseries_hid","getPaw3395ConfigEpoch",c.func(v_getPaw3395ConfigEpoch_18,false,None,&[]));
c.define("m_drivers_vortexseries_hid","bumpPaw3395ConfigEpoch",c.func(v_bumpPaw3395ConfigEpoch_19,false,None,&[]));
c.define("m_drivers_vortexseries_hid","createDpiState",c.func(v_createDpiState_20,false,None,&[]));
c.define("m_drivers_vortexseries_hid","createRuntimeState",c.func(v_createRuntimeState_23,false,None,&[]));
c.define("m_drivers_vortexseries_hid","enabledStageIndices",c.func(v_enabledStageIndices_24,false,None,&[]));
c.define("m_drivers_vortexseries_hid","CONFIG_USAGE_PAGE",D(11.0));
c.define("m_drivers_vortexseries_hid","BATTERY_REPORT_ID",D(3.0));
c.define("m_drivers_vortexseries_hid","BATTERY_PACKET_BYTES",D(5.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_QUERY_WAIT_MS",D(35.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_POLL_WAIT_MS",D(20.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_FETCH_WAIT_MS",D(0.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_STALL_RETRY_DELAY_MS",D(45.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_WRITE_SETTLE_MS",D(80.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_EDIT_CACHE_TTL_MS",D(2000.0));
c.define("m_drivers_vortexseries_hid","DEFAULT_MAX_STALL_RETRIES",D(6.0));
c.define("m_drivers_vortexseries_hid","READY_POLL_ATTEMPTS",D(12.0));
c.define("m_drivers_vortexseries_hid","QUERY_VALIDATE_ATTEMPTS",D(2.0));
c.define("m_drivers_vortexseries_hid","paw3395ConfigEpoch",D(0.0));
c.define("m_drivers_vortexseries_hid","VortexSeriesHidClient",{let class=c.class("VortexSeriesHidClient",U,c.func(v_VortexSeriesHidClient_fields_290,false,None,&[]),c.func(v_VortexSeriesHidClient_constructor_32,false,None,&[]),&[(true,false,"isSupported",c.func(v_VortexSeriesHidClient_isSupported_36,false,None,&[])),
(false,false,"displayName",c.func(v_VortexSeriesHidClient_displayName_38,false,None,&[])),
(false,false,"deviceBrand",c.func(v_VortexSeriesHidClient_deviceBrand_39,false,None,&[])),
(false,false,"isWireless",c.func(v_VortexSeriesHidClient_isWireless_40,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_VortexSeriesHidClient_getSupportedPollingRates_41,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_VortexSeriesHidClient_getDpiOptions_43,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_VortexSeriesHidClient_getSleepOptions_45,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_VortexSeriesHidClient_getDebounceOptions_47,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_VortexSeriesHidClient_getDebounceMaxMs_49,false,None,&[])),
(false,false,"getDeepSleepTimeout",c.func(v_VortexSeriesHidClient_getDeepSleepTimeout_50,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_VortexSeriesHidClient_getButtonOptions_52,false,None,&[])),
(false,false,"open",c.func(v_VortexSeriesHidClient_open_53,true,None,&[])),
(false,false,"close",c.func(v_VortexSeriesHidClient_close_54,true,None,&[])),
(false,false,"startNotifications",c.func(v_VortexSeriesHidClient_startNotifications_55,true,None,&[])),
(false,false,"startListening",c.func(v_VortexSeriesHidClient_startListening_57,false,None,&[])),
(false,false,"stopListening",c.func(v_VortexSeriesHidClient_stopListening_58,false,None,&[])),
(false,false,"run",c.func(v_VortexSeriesHidClient_run_59,false,None,&[])),
(false,false,"exclusive",c.func(v_VortexSeriesHidClient_exclusive_63,false,None,&[])),
(false,false,"delay",c.func(v_VortexSeriesHidClient_delay_67,false,None,&[])),
(false,false,"copyView",c.func(v_VortexSeriesHidClient_copyView_71,false,None,&[])),
(false,false,"assertSession",c.func(v_VortexSeriesHidClient_assertSession_73,false,None,&[])),
(false,false,"sendFeatureWithRetry",c.func(v_VortexSeriesHidClient_sendFeatureWithRetry_75,true,None,&[])),
(false,false,"queryReport",c.func(v_VortexSeriesHidClient_queryReport_84,true,None,&[])),
(false,false,"applyDpiReadBack",c.func(v_VortexSeriesHidClient_applyDpiReadBack_101,false,None,&[])),
(false,false,"invalidateBlocks",c.func(v_VortexSeriesHidClient_invalidateBlocks_106,false,None,&[])),
(false,false,"syncConfigEpoch",c.func(v_VortexSeriesHidClient_syncConfigEpoch_108,false,None,&[])),
(false,false,"commitWriteEpoch",c.func(v_VortexSeriesHidClient_commitWriteEpoch_110,false,None,&[])),
(false,false,"refreshLiveState",c.func(v_VortexSeriesHidClient_refreshLiveState_112,true,None,&[])),
(false,false,"buildStatus",c.func(v_VortexSeriesHidClient_buildStatus_123,false,None,&[])),
(false,false,"readStatus",c.func(v_VortexSeriesHidClient_readStatus_151,true,None,&[])),
(false,false,"isBlockFresh",c.func(v_VortexSeriesHidClient_isBlockFresh_154,false,None,&[])),
(false,false,"setPollingRate",c.func(v_VortexSeriesHidClient_setPollingRate_156,true,None,&[])),
(false,false,"ensureDpiStateForEdit",c.func(v_VortexSeriesHidClient_ensureDpiStateForEdit_165,true,None,&[])),
(false,false,"writeDpiState",c.func(v_VortexSeriesHidClient_writeDpiState_170,true,None,&[])),
(false,false,"editDpi",c.func(v_VortexSeriesHidClient_editDpi_176,true,None,&[])),
(false,false,"hardwareStageIndex",c.func(v_VortexSeriesHidClient_hardwareStageIndex_188,false,None,&[])),
(false,false,"setDpi",c.func(v_VortexSeriesHidClient_setDpi_192,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_VortexSeriesHidClient_setDpiStageValue_197,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_VortexSeriesHidClient_setActiveDpiStage_204,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_VortexSeriesHidClient_setDpiStageCount_209,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_VortexSeriesHidClient_setDpiStageColor_228,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_VortexSeriesHidClient_setLiftOffDistance_235,true,None,&[])),
(false,false,"setMotionSync",c.func(v_VortexSeriesHidClient_setMotionSync_239,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_VortexSeriesHidClient_setAngleSnapping_243,true,None,&[])),
(false,false,"setRippleControl",c.func(v_VortexSeriesHidClient_setRippleControl_247,true,None,&[])),
(false,false,"editPower",c.func(v_VortexSeriesHidClient_editPower_251,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_VortexSeriesHidClient_setSleepTimeout_259,true,None,&[])),
(false,false,"setDeepSleepTimeout",c.func(v_VortexSeriesHidClient_setDeepSleepTimeout_261,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_VortexSeriesHidClient_setDebounceTime_263,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_VortexSeriesHidClient_setButtonMapping_265,true,None,&[])),
(false,false,"resetButtonMappings",c.func(v_VortexSeriesHidClient_resetButtonMappings_281,true,None,&[]))]);class});
Ok(U)
}
// callback @ 19
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_report_5=Cell::new(U);
store(&v_report_5,arg(args,0));
Ok(B(c.eq(c.get(v_report_5.get(),S("reportId"))?,c.val(v_reportId_3))))
}
// callback @ 21
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_3=caps[0];
let v_child_7=Cell::new(U);
store(&v_child_7,arg(args,0));
Ok(c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"declaresFeatureReport")?,U,&[v_child_7.get(),c.val(v_reportId_3)])?)
}
// declaresFeatureReport @ 18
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
// callback @ 24
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_11=Cell::new(U);
store(&v_collection_11,arg(args,0));
Ok({let left=c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"declaresFeatureReport")?,U,&[v_collection_11.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?])?;if c.truth(left){c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"declaresFeatureReport")?,U,&[v_collection_11.get(),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?])?}else{left}})
}
// exposesConfigChannel @ 23
fn v_exposesConfigChannel_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

return Ok(c.method(c.get(v_device_9.get(),S("collections"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?);
}
Ok(U)
}
// declaresAnyReport @ 27
fn v_declaresAnyReport_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
{

return Ok({let left={let left={let left=B(c.cmp(c.get(c.get(v_collection_13.get(),S("inputReports"))?,S("length"))?,D(0.0))>0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_13.get(),S("outputReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.get(v_collection_13.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.method(c.get(v_collection_13.get(),S("children"))?,S("some"),&[c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"declaresAnyReport")?])?}else{left}});
}
Ok(U)
}
// callback @ 39
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_17=Cell::new(U);
store(&v_collection_17,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_17.get(),S("usagePage"))?,c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"CONFIG_USAGE_PAGE")?));if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"declaresAnyReport")?,U,&[v_collection_17.get()])?))}else{left}})
}
// rebuiltConfigChannel @ 38
fn v_rebuiltConfigChannel_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok(c.method(c.get(v_device_15.get(),S("collections"))?,S("some"),&[c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// getPaw3395ConfigEpoch @ 46
fn v_getPaw3395ConfigEpoch_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"paw3395ConfigEpoch")?);
}
Ok(U)
}
// bumpPaw3395ConfigEpoch @ 50
fn v_bumpPaw3395ConfigEpoch_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let old=c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"paw3395ConfigEpoch")?;let new=c.add(old,D(1.0));c.define("m_drivers_vortexseries_hid","paw3395ConfigEpoch",new);new};
return Ok(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"paw3395ConfigEpoch")?);
}
Ok(U)
}
// createDpiState @ 54
fn v_createDpiState_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("stages"),c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?)?);v_v_21})),
(S("stageColors"),c.list(&{let mut v_v_22=Vec::new();v_v_22.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_COLORS")?)?);v_v_22})),
(S("activeStage"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_ACTIVE")?),
(S("lod"),S("Low")),
(S("rippleControl"),B(false)),
(S("angleSnap"),B(false)),
(S("motionSync"),B(false)),
(S("enabledMask"),D(63.0))]));
}
Ok(U)
}
// createRuntimeState @ 66
fn v_createRuntimeState_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.literal("{\"pollingRateHz\":1000,\"pollingRawByte\":68,\"pollingKnown\":false,\"batteryPercent\":null,\"batteryState\":\"Unknown\",\"firmwareVersion\":null,\"power\":null,\"buttons\":null,\"dpiRefreshedAt\":0,\"pollingRefreshedAt\":0,\"powerRefreshedAt\":0,\"buttonsRefreshedAt\":0}")?);
}
Ok(U)
}
// callback @ 88
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___30=Cell::new(U);
let v_i_31=Cell::new(U);
store(&v___30,arg(args,0));
store(&v_i_31,arg(args,1));
Ok(v_i_31.get())
}
// enabledStageIndices @ 82
fn v_enabledStageIndices_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_25=Cell::new(U);
store(&v_state_25,arg(args,0));
{
let v_enabled_26=Cell::new(U);
store(&v_enabled_26,c.list(&[]));
{let v_i_28=Cell::new(U);store(&v_i_28,D(0.0));'v_loop_27: while c.truth(B(c.cmp(v_i_28.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_27_next: {{

if c.truth(D((c.int(D((c.int(c.get(v_state_25.get(),S("enabledMask"))?)>>(c.int(v_i_28.get())&31))as f64))&c.int(D(1.0)))as f64)){let _=c.method(v_enabled_26.get(),S("push"),&[v_i_28.get()])?;}
}}let _={let old=v_i_28.get();let new=c.add(old,D(1.0));store(&v_i_28,new);old};}}
return Ok({if c.truth(B(c.cmp(c.get(v_enabled_26.get(),S("length"))?,D(0.0))>0.0)){v_enabled_26.get()}else{c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)]),c.func(v_callback_29,false,Some(this),&[])])?}});
}
Ok(U)
}
// VortexSeriesHidClient_constructor @ 108
fn v_VortexSeriesHidClient_constructor_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_33=Cell::new(U);
let v_options_34=Cell::new(U);
store(&v_device_33,arg(args,0));
let v_v_35=arg(args,1);store(&v_options_34,if v_v_35.undef(){c.obj(&[])}else{v_v_35});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_33.get())?};
let _={let obj=this;let key=S("queryWaitMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("queryWaitMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_QUERY_WAIT_MS")?}else{left}})?};
let _={let obj=this;let key=S("pollWaitMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("pollWaitMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_POLL_WAIT_MS")?}else{left}})?};
let _={let obj=this;let key=S("fetchWaitMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("fetchWaitMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_FETCH_WAIT_MS")?}else{left}})?};
let _={let obj=this;let key=S("stallRetryDelayMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("stallRetryDelayMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_STALL_RETRY_DELAY_MS")?}else{left}})?};
let _={let obj=this;let key=S("writeSettleMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("writeSettleMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_WRITE_SETTLE_MS")?}else{left}})?};
let _={let obj=this;let key=S("editCacheTtlMs");c.set(obj,key,{let left=c.get(v_options_34.get(),S("editCacheTtlMs"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_EDIT_CACHE_TTL_MS")?}else{left}})?};
let _={let obj=this;let key=S("maxStallRetries");c.set(obj,key,{let left=c.get(v_options_34.get(),S("maxStallRetries"))?;if left.nil(){c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"DEFAULT_MAX_STALL_RETRIES")?}else{left}})?};
}
Ok(U)
}
// VortexSeriesHidClient_isSupported @ 118
fn v_VortexSeriesHidClient_isSupported_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_37=Cell::new(U);
store(&v_device_37,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_37.get(),S("vendorId"))?,c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_OEM_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_UNBRANDED_PRODUCT_IDS")?,S("has"),&[c.get(v_device_37.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok({let left={let left=B(c.eq(c.get(c.get(v_device_37.get(),S("collections"))?,S("length"))?,D(0.0)));if !c.truth(left){c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"exposesConfigChannel")?,U,&[v_device_37.get()])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"rebuiltConfigChannel")?,U,&[v_device_37.get()])?}else{left}});
}
Ok(U)
}
// VortexSeriesHidClient_displayName @ 127
fn v_VortexSeriesHidClient_displayName_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){S("VortexSeries Mouse")}else{left}});
}
Ok(U)
}
// VortexSeriesHidClient_deviceBrand @ 130
fn v_VortexSeriesHidClient_deviceBrand_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("VortexSeries"));
}
Ok(U)
}
// VortexSeriesHidClient_isWireless @ 133
fn v_VortexSeriesHidClient_isWireless_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// VortexSeriesHidClient_getSupportedPollingRates @ 136
fn v_VortexSeriesHidClient_getSupportedPollingRates_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_WIRED")?)?);v_v_42}));
}
Ok(U)
}
// VortexSeriesHidClient_getDpiOptions @ 139
fn v_VortexSeriesHidClient_getDpiOptions_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_VALUES")?)?);v_v_44}));
}
Ok(U)
}
// VortexSeriesHidClient_getSleepOptions @ 142
fn v_VortexSeriesHidClient_getSleepOptions_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_SLEEP_OPTIONS")?)?);v_v_46}));
}
Ok(U)
}
// VortexSeriesHidClient_getDebounceOptions @ 145
fn v_VortexSeriesHidClient_getDebounceOptions_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_48=Vec::new();v_v_48.extend(c.items(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_DEBOUNCE_OPTIONS")?)?);v_v_48}));
}
Ok(U)
}
// VortexSeriesHidClient_getDebounceMaxMs @ 148
fn v_VortexSeriesHidClient_getDebounceMaxMs_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(50.0));
}
Ok(U)
}
// VortexSeriesHidClient_getDeepSleepTimeout @ 151
fn v_VortexSeriesHidClient_getDeepSleepTimeout_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_51: {c.get({let optional=c.get(c.get(this,S("runtime"))?,S("power"))?;if optional.nil(){break 'v_opt_51 U;}optional},S("deepSleepMinutes"))?};if left.nil(){D(10.0)}else{left}});
}
Ok(U)
}
// VortexSeriesHidClient_getButtonOptions @ 154
fn v_VortexSeriesHidClient_getButtonOptions_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Object"),S("keys"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?])?);
}
Ok(U)
}
// VortexSeriesHidClient_open @ 157
fn v_VortexSeriesHidClient_open_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}}
let _=c.method(this,S("startListening"),&[])?;
}
Ok(U)
}
// VortexSeriesHidClient_close @ 163
fn v_VortexSeriesHidClient_close_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("stopListening"),&[])?;
let _={let obj=this;let key=S("sessionId");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiState");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"createDpiState")?,U,&[])?)?};
let _={let obj=this;let key=S("runtime");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"createRuntimeState")?,U,&[])?)?};
let _={let obj=this;let key=S("configEpoch");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;
}}
}
Ok(U)
}
// VortexSeriesHidClient_startNotifications @ 174
fn v_VortexSeriesHidClient_startNotifications_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_onChange_56=Cell::new(U);
store(&v_onChange_56,arg(args,0));
{

let _={let obj=this;let key=S("onChangeCallback");c.set(obj,key,{let left=v_onChange_56.get();if left.nil(){Null}else{left}})?};
let _=c.method(this,S("startListening"),&[])?;
return Ok(B(true));
}
Ok(U)
}
// VortexSeriesHidClient_startListening @ 231
fn v_VortexSeriesHidClient_startListening_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listening"))?){return Ok(U);}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(true))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// VortexSeriesHidClient_stopListening @ 237
fn v_VortexSeriesHidClient_stopListening_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("listening"))?))){return Ok(U);}
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
}
Ok(U)
}
// callback @ 245
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// VortexSeriesHidClient_run @ 243
fn v_VortexSeriesHidClient_run_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_60=Cell::new(U);
store(&v_action_60,arg(args,0));
{
let v_next_61=Cell::new(U);
store(&v_next_61,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_60.get(),v_action_60.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_61.get(),S("catch"),&[c.func(v_callback_62,false,Some(this),&[])])?)?};
return Ok(v_next_61.get());
}
Ok(U)
}
// callback @ 250
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// VortexSeriesHidClient_exclusive @ 248
fn v_VortexSeriesHidClient_exclusive_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_64=Cell::new(U);
store(&v_action_64,arg(args,0));
{
let v_next_65=Cell::new(U);
store(&v_next_65,c.method(c.get(this,S("exclusiveQueue"))?,S("then"),&[v_action_64.get(),v_action_64.get()])?);
let _={let obj=this;let key=S("exclusiveQueue");c.set(obj,key,c.method(v_next_65.get(),S("catch"),&[c.func(v_callback_66,false,Some(this),&[])])?)?};
return Ok(v_next_65.get());
}
Ok(U)
}
// callback @ 256
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_68=caps[0];
let v_resolve_70=Cell::new(U);
store(&v_resolve_70,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_70.get(),c.val(v_ms_68)])?)
}
// VortexSeriesHidClient_delay @ 253
fn v_VortexSeriesHidClient_delay_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_68=c.slot(U);
c.assign(v_ms_68,arg(args,0));
{

if c.truth(B(c.cmp(c.val(v_ms_68),D(0.0))<=0.0)){return Ok(c.method(c.global("Promise"),S("resolve"),&[])?);}
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_69,false,Some(this),&[v_ms_68])])?);
}
Ok(U)
}
// VortexSeriesHidClient_copyView @ 258
fn v_VortexSeriesHidClient_copyView_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_72=Cell::new(U);
store(&v_view_72,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_72.get(),S("buffer"))?,S("slice"),&[c.get(v_view_72.get(),S("byteOffset"))?,c.add(c.get(v_view_72.get(),S("byteOffset"))?,c.get(v_view_72.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// VortexSeriesHidClient_assertSession @ 261
fn v_VortexSeriesHidClient_assertSession_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_74=Cell::new(U);
store(&v_session_74,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("sessionId"))?,v_session_74.get()))){{

return Err(c.new_(c.global("Error"),&[S("Device closed.")])?);
}}
}
Ok(U)
}
// callback @ 276
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_78=caps[0];
let v_reportId_76=caps[1];
let v_payload_77=caps[2];


{

let _=c.method(this,S("assertSession"),&[c.val(v_session_78)])?;
return Ok(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.val(v_reportId_76),c.val(v_payload_77)])?);
}
Ok(U)
}
// VortexSeriesHidClient_sendFeatureWithRetry @ 271
fn v_VortexSeriesHidClient_sendFeatureWithRetry_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_76=c.slot(U);
let v_payload_77=c.slot(U);
let v_session_78=c.slot(U);
c.assign(v_reportId_76,arg(args,0));
c.assign(v_payload_77,arg(args,1));
c.assign(v_session_78,arg(args,2));
{
let v_lastError_79=Cell::new(U);
store(&v_lastError_79,U);
{let v_attempt_81=Cell::new(U);store(&v_attempt_81,D(0.0));'v_loop_80: while c.truth(B(c.cmp(v_attempt_81.get(),c.get(this,S("maxStallRetries"))?)<0.0)){c.step()?;'v_loop_80_next: {{

let _=c.method(this,S("assertSession"),&[c.val(v_session_78)])?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_82,false,Some(this),&[v_session_78,v_reportId_76,v_payload_77])])?)?;
return Ok(Flow::Return(U));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_83=Cell::new(U);store(&v_error_83,caught);{

if c.truth(B(!c.eq(c.get(this,S("sessionId"))?,c.val(v_session_78)))){return Err(v_error_83.get());}
let _={store(&v_lastError_79,v_error_83.get())};
if c.truth(B(c.cmp(c.add(v_attempt_81.get(),D(1.0)),c.get(this,S("maxStallRetries"))?)<0.0)){{

let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("stallRetryDelayMs"))?])?)?;
}}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_80;},Flow::Continue=>{break 'v_loop_80_next;}}}
}}let _={let old=v_attempt_81.get();let new=c.add(old,D(1.0));store(&v_attempt_81,new);old};}}
return Err(v_lastError_79.get());
}
Ok(U)
}
// callback @ 308
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_88=caps[0];


{

let _=c.method(this,S("assertSession"),&[c.val(v_session_88)])?;
return Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?])?);
}
Ok(U)
}
// callback @ 322
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_88=caps[0];
let v_reportId_85=caps[1];


{

let _=c.method(this,S("assertSession"),&[c.val(v_session_88)])?;
return Ok(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.val(v_reportId_85)])?);
}
Ok(U)
}
// VortexSeriesHidClient_queryReport @ 298
fn v_VortexSeriesHidClient_queryReport_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_85=c.slot(U);
let v_flag_86=Cell::new(U);
let v_decode_87=Cell::new(U);
let v_session_88=c.slot(U);
c.assign(v_reportId_85,arg(args,0));
store(&v_flag_86,arg(args,1));
store(&v_decode_87,arg(args,2));
c.assign(v_session_88,arg(args,3));
{
let v_req_89=Cell::new(U);
store(&v_req_89,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395QueryRequest")?,U,&[c.val(v_reportId_85),v_flag_86.get()])?);
{let v_attempt_91=Cell::new(U);store(&v_attempt_91,D(0.0));'v_loop_90: while c.truth(B(c.cmp(v_attempt_91.get(),c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"QUERY_VALIDATE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_90_next: {{

let _=c.method(this,S("assertSession"),&[c.val(v_session_88)])?;
{let result=match (||->Result<Flow,V>{{
let v_ready_92=Cell::new(U);
let v_dataView_93=Cell::new(U);
let v_decoded_94=Cell::new(U);
let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?,v_req_89.get(),c.val(v_session_88)])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("queryWaitMs"))?])?)?;
store(&v_ready_92,B(false));
{let v_poll_96=Cell::new(U);store(&v_poll_96,D(0.0));'v_loop_95: while c.truth(B(c.cmp(v_poll_96.get(),c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"READY_POLL_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_95_next: {{
let v_statusView_97=Cell::new(U);
let _=c.method(this,S("assertSession"),&[c.val(v_session_88)])?;
store(&v_statusView_97,c.wait(c.method(this,S("run"),&[c.func(v_callback_98,false,Some(this),&[v_session_88])])?)?);
if c.truth(c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"x11QueryReady")?,U,&[c.method(this,S("copyView"),&[v_statusView_97.get()])?])?){{

let _={store(&v_ready_92,B(true))};
break 'v_loop_95;
}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("pollWaitMs"))?])?)?;
}}let _={let old=v_poll_96.get();let new=c.add(old,D(1.0));store(&v_poll_96,new);old};}}
if c.truth(B(!c.truth(v_ready_92.get()))){return Ok(Flow::Continue);}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("fetchWaitMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_88)])?;
store(&v_dataView_93,c.wait(c.method(this,S("run"),&[c.func(v_callback_99,false,Some(this),&[v_session_88,v_reportId_85])])?)?);
store(&v_decoded_94,c.call(v_decode_87.get(),U,&[c.method(this,S("copyView"),&[v_dataView_93.get()])?])?);
if c.truth(B(!c.eq(v_decoded_94.get(),Null))){return Ok(Flow::Return(v_decoded_94.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_100=Cell::new(U);store(&v_error_100,caught);{

if c.truth(B(!c.eq(c.get(this,S("sessionId"))?,c.val(v_session_88)))){return Err(v_error_100.get());}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_90;},Flow::Continue=>{break 'v_loop_90_next;}}}
}}let _={let old=v_attempt_91.get();let new=c.add(old,D(1.0));store(&v_attempt_91,new);old};}}
return Ok(Null);
}
Ok(U)
}
// VortexSeriesHidClient_applyDpiReadBack @ 338
fn v_VortexSeriesHidClient_applyDpiReadBack_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpiState_102=Cell::new(U);
let v_dpi_103=Cell::new(U);
store(&v_dpiState_102,arg(args,0));
store(&v_dpi_103,arg(args,1));
{

let _={let obj=v_dpiState_102.get();let key=S("stages");c.set(obj,key,c.list(&{let mut v_v_104=Vec::new();v_v_104.extend(c.items(c.get(v_dpi_103.get(),S("stages"))?)?);v_v_104}))?};
let _={let obj=v_dpiState_102.get();let key=S("stageColors");c.set(obj,key,c.list(&{let mut v_v_105=Vec::new();v_v_105.extend(c.items(c.get(v_dpi_103.get(),S("stageColors"))?)?);v_v_105}))?};
let _={let obj=v_dpiState_102.get();let key=S("activeStage");c.set(obj,key,c.get(v_dpi_103.get(),S("activeStage"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("lod");c.set(obj,key,c.get(v_dpi_103.get(),S("lod"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("rippleControl");c.set(obj,key,c.get(v_dpi_103.get(),S("rippleControl"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("angleSnap");c.set(obj,key,c.get(v_dpi_103.get(),S("angleSnap"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("motionSync");c.set(obj,key,c.get(v_dpi_103.get(),S("motionSync"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("enabledMask");c.set(obj,key,c.get(v_dpi_103.get(),S("enabledMask"))?)?};
let _={let obj=v_dpiState_102.get();let key=S("base");c.set(obj,key,c.get(v_dpi_103.get(),S("base"))?)?};
}
Ok(U)
}
// VortexSeriesHidClient_invalidateBlocks @ 349
fn v_VortexSeriesHidClient_invalidateBlocks_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keep_107=Cell::new(U);
store(&v_keep_107,arg(args,0));
{

if c.truth(B(!c.eq(v_keep_107.get(),S("dpi")))){{

let _={let obj=c.get(this,S("dpiState"))?;let key=S("base");c.set(obj,key,U)?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("dpiRefreshedAt");c.set(obj,key,D(0.0))?};
}}
if c.truth(B(!c.eq(v_keep_107.get(),S("polling")))){{

let _={let obj=c.get(this,S("runtime"))?;let key=S("pollingKnown");c.set(obj,key,B(false))?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("pollingRefreshedAt");c.set(obj,key,D(0.0))?};
}}
if c.truth(B(!c.eq(v_keep_107.get(),S("power")))){{

let _={let obj=c.get(this,S("runtime"))?;let key=S("power");c.set(obj,key,Null)?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("powerRefreshedAt");c.set(obj,key,D(0.0))?};
}}
if c.truth(B(!c.eq(v_keep_107.get(),S("buttons")))){{

let _={let obj=c.get(this,S("runtime"))?;let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("buttonsRefreshedAt");c.set(obj,key,D(0.0))?};
}}
}
Ok(U)
}
// VortexSeriesHidClient_syncConfigEpoch @ 367
fn v_VortexSeriesHidClient_syncConfigEpoch_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_epoch_109=Cell::new(U);
store(&v_epoch_109,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?);
if c.truth(B(!c.eq(c.get(this,S("configEpoch"))?,v_epoch_109.get()))){{

let _=c.method(this,S("invalidateBlocks"),&[])?;
let _={let obj=this;let key=S("configEpoch");c.set(obj,key,v_epoch_109.get())?};
}}
}
Ok(U)
}
// VortexSeriesHidClient_commitWriteEpoch @ 374
fn v_VortexSeriesHidClient_commitWriteEpoch_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keep_111=Cell::new(U);
store(&v_keep_111,arg(args,0));
{

if c.truth(B(!c.eq(c.get(this,S("configEpoch"))?,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?))){{

let _=c.method(this,S("invalidateBlocks"),&[v_keep_111.get()])?;
}}
let _={let obj=this;let key=S("configEpoch");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"bumpPaw3395ConfigEpoch")?,U,&[])?)?};
}
Ok(U)
}
// VortexSeriesHidClient_refreshLiveState @ 380
fn v_VortexSeriesHidClient_refreshLiveState_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_113=Cell::new(U);
store(&v_session_113,arg(args,0));
{
let v_dpiState_114=Cell::new(U);
let v_runtime_115=Cell::new(U);
let v_profile_116=Cell::new(U);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_dpiState_114,c.get(this,S("dpiState"))?);
store(&v_runtime_115,c.get(this,S("runtime"))?);
store(&v_profile_116,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_PROFILE_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ProfileReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_profile_116.get()){{
let v_now_117=Cell::new(U);
let _=c.method(this,S("applyDpiReadBack"),&[v_dpiState_114.get(),c.get(v_profile_116.get(),S("dpi"))?])?;
let _={let obj=v_runtime_115.get();let key=S("pollingRateHz");c.set(obj,key,c.get(c.get(v_profile_116.get(),S("polling"))?,S("wiredHz"))?)?};
let _={let obj=v_runtime_115.get();let key=S("pollingRawByte");c.set(obj,key,c.get(c.get(v_profile_116.get(),S("polling"))?,S("rawByte"))?)?};
let _={let obj=v_runtime_115.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
let _={let obj=v_runtime_115.get();let key=S("power");c.set(obj,key,c.get(v_profile_116.get(),S("power"))?)?};
let _={let obj=v_runtime_115.get();let key=S("buttons");c.set(obj,key,c.get(v_profile_116.get(),S("buttons"))?)?};
store(&v_now_117,c.method(c.global("Date"),S("now"),&[])?);
let _={let obj=v_runtime_115.get();let key=S("dpiRefreshedAt");c.set(obj,key,v_now_117.get())?};
let _={let obj=v_runtime_115.get();let key=S("pollingRefreshedAt");c.set(obj,key,v_now_117.get())?};
let _={let obj=v_runtime_115.get();let key=S("powerRefreshedAt");c.set(obj,key,v_now_117.get())?};
let _={let obj=v_runtime_115.get();let key=S("buttonsRefreshedAt");c.set(obj,key,v_now_117.get())?};
}}else{{
let v_dpi_118=Cell::new(U);
let v_polling_119=Cell::new(U);
let v_power_120=Cell::new(U);
let v_buttons_121=Cell::new(U);
store(&v_dpi_118,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_dpi_118.get()){{

let _=c.method(this,S("applyDpiReadBack"),&[v_dpiState_114.get(),v_dpi_118.get()])?;
let _={let obj=v_runtime_115.get();let key=S("dpiRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
store(&v_polling_119,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_polling_119.get()){{

let _={let obj=v_runtime_115.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_polling_119.get(),S("wiredHz"))?)?};
let _={let obj=v_runtime_115.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_polling_119.get(),S("rawByte"))?)?};
let _={let obj=v_runtime_115.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
let _={let obj=v_runtime_115.get();let key=S("pollingRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
store(&v_power_120,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(1.0),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_power_120.get()){{

let _={let obj=v_runtime_115.get();let key=S("power");c.set(obj,key,v_power_120.get())?};
let _={let obj=v_runtime_115.get();let key=S("powerRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
store(&v_buttons_121,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ButtonReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_buttons_121.get()){{

let _={let obj=v_runtime_115.get();let key=S("buttons");c.set(obj,key,v_buttons_121.get())?};
let _={let obj=v_runtime_115.get();let key=S("buttonsRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
}}
if c.truth(B(c.eq(c.get(v_runtime_115.get(),S("firmwareVersion"))?,Null))){{
let v_version_122=Cell::new(U);
store(&v_version_122,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,D(0.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395VersionReport")?,v_session_113.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_113.get()])?;
if c.truth(v_version_122.get()){{

let _={let obj=v_runtime_115.get();let key=S("firmwareVersion");c.set(obj,key,c.concat(&[S("Firmware 0x"),c.get(v_version_122.get(),S("versionHex"))?,S("")]))?};
}}
}}
}
Ok(U)
}
// callback @ 444
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiState_124=caps[0];
let v_index_137=Cell::new(U);
store(&v_index_137,arg(args,0));
Ok({let left={let left=c.get(c.get(c.val(v_dpiState_124),S("stages"))?,v_index_137.get())?;if left.nil(){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?,v_index_137.get())?}else{left}};if left.nil(){D(1600.0)}else{left}})
}
// callback @ 445
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiState_124=caps[0];
let v_index_139=Cell::new(U);
store(&v_index_139,arg(args,0));
Ok({let left={let left=c.get(c.get(c.val(v_dpiState_124),S("stageColors"))?,v_index_139.get())?;if left.nil(){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_COLORS")?,v_index_139.get())?}else{left}};if left.nil(){S("#ff0000")}else{left}})
}
// VortexSeriesHidClient_buildStatus @ 438
fn v_VortexSeriesHidClient_buildStatus_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpiState_124=c.slot(U);
let v_runtime_125=Cell::new(U);
let v_enabled_126=Cell::new(U);
let v_activeHwIndex_127=Cell::new(U);
let v_activeUiIndex_128=Cell::new(U);
let v_dpiStages_129=Cell::new(U);
let v_dpiStageColors_130=Cell::new(U);
let v_dpi_131=Cell::new(U);
let v_valuesVerified_132=Cell::new(U);
let v_buttonMappings_133=Cell::new(U);
let v_fixedButtons_134=Cell::new(U);
let v_status_135=Cell::new(U);
c.assign(v_dpiState_124,c.get(this,S("dpiState"))?);
store(&v_runtime_125,c.get(this,S("runtime"))?);
store(&v_enabled_126,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"enabledStageIndices")?,U,&[c.val(v_dpiState_124)])?);
store(&v_activeHwIndex_127,D(c.num(c.get(c.val(v_dpiState_124),S("activeStage"))?)-c.num(D(1.0))));
store(&v_activeUiIndex_128,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(v_enabled_126.get(),S("indexOf"),&[v_activeHwIndex_127.get()])?])?);
store(&v_dpiStages_129,c.method(v_enabled_126.get(),S("map"),&[c.func(v_callback_136,false,Some(this),&[v_dpiState_124])])?);
store(&v_dpiStageColors_130,c.method(v_enabled_126.get(),S("map"),&[c.func(v_callback_138,false,Some(this),&[v_dpiState_124])])?);
store(&v_dpi_131,{let left={let left=c.get(v_dpiStages_129.get(),v_activeUiIndex_128.get())?;if left.nil(){c.get(v_dpiStages_129.get(),D(0.0))?}else{left}};if left.nil(){D(1600.0)}else{left}});
store(&v_valuesVerified_132,c.call(c.global("Boolean"),U,&[{let left=c.get(c.val(v_dpiState_124),S("base"))?;if c.truth(left){c.get(v_runtime_125.get(),S("pollingKnown"))?}else{left}}])?);
store(&v_buttonMappings_133,U);
store(&v_fixedButtons_134,U);
if c.truth(c.get(v_runtime_125.get(),S("buttons"))?){{

let _={store(&v_buttonMappings_133,c.obj(&[]))};
let _={store(&v_fixedButtons_134,c.list(&[]))};
{'v_loop_140: for elem in c.items(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?])?)?{c.step()?;let v_name_141=Cell::new(U);
let v_slot_142=Cell::new(U);let v_v_143=elem;store(&v_name_141,c.get(v_v_143,D(0.0))?);store(&v_slot_142,c.get(v_v_143,D(1.0))?);'v_loop_140_next: {{
let v_label_144=Cell::new(U);
store(&v_label_144,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"paw3395ActionLabel")?,U,&[c.get(c.get(v_runtime_125.get(),S("buttons"))?,v_slot_142.get())?])?);
let _={let obj=v_buttonMappings_133.get();let key=v_name_141.get();c.set(obj,key,v_label_144.get())?};
if c.truth(B(c.eq(v_label_144.get(),S("Custom")))){let _=c.method(v_fixedButtons_134.get(),S("push"),&[v_name_141.get()])?;}
}}}}
}}
store(&v_status_135,c.obj(&[(S("brand"),S("VortexSeries")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("vortexseries")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),v_valuesVerified_132.get()),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(false)),
(S("showAdvancedSection"),B(true)),
(S("forceShowBattery"),B(!c.eq(c.get(v_runtime_125.get(),S("batteryPercent"))?,Null))),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MIN")?),
(S("maxDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_MAX")?),
(S("stepDpi"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STEP")?),
(S("dpiValues"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_VALUES")?)]))])),
(S("batteryPercent"),c.get(v_runtime_125.get(),S("batteryPercent"))?),
(S("batteryState"),c.get(v_runtime_125.get(),S("batteryState"))?),
(S("dpi"),v_dpi_131.get()),
(S("dpiStages"),v_dpiStages_129.get()),
(S("dpiStoredStages"),c.list(&{let mut v_v_145=Vec::new();v_v_145.extend(c.items(c.get(c.val(v_dpiState_124),S("stages"))?)?);v_v_145})),
(S("dpiStageColors"),v_dpiStageColors_130.get()),
(S("activeDpiStage"),v_activeUiIndex_128.get()),
(S("pollingRateHz"),c.get(v_runtime_125.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("liftOffDistance"),c.get(c.val(v_dpiState_124),S("lod"))?),
(S("supportedLiftOffDistances"),c.list(&{let mut v_v_146=Vec::new();v_v_146.extend(c.items(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_LOD_LEVELS")?)?);v_v_146})),
(S("motionSync"),c.get(c.val(v_dpiState_124),S("motionSync"))?),
(S("angleSnapping"),c.get(c.val(v_dpiState_124),S("angleSnap"))?),
(S("rippleControl"),c.get(c.val(v_dpiState_124),S("rippleControl"))?),
(S("sleepTimeout"),{let left='v_opt_147: {c.get({let optional=c.get(v_runtime_125.get(),S("power"))?;if optional.nil(){break 'v_opt_147 U;}optional},S("sleepSeconds"))?};if left.nil(){Null}else{left}}),
(S("deepSleepMinutes"),'v_opt_148: {c.get({let optional=c.get(v_runtime_125.get(),S("power"))?;if optional.nil(){break 'v_opt_148 U;}optional},S("deepSleepMinutes"))?}),
(S("debounceMs"),{let left='v_opt_149: {c.get({let optional=c.get(v_runtime_125.get(),S("power"))?;if optional.nil(){break 'v_opt_149 U;}optional},S("debounceMs"))?};if left.nil(){Null}else{left}}),
(S("buttonMappings"),v_buttonMappings_133.get()),
(S("buttonOptions"),{if c.truth(v_buttonMappings_133.get()){c.method(this,S("getButtonOptions"),&[])?}else{U}}),
(S("defaultButtonMappings"),{if c.truth(v_buttonMappings_133.get()){{let v_obj_150=c.obj(&[]);c.copy(v_obj_150,c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DEFAULT_BUTTON_LABELS")?)?;v_obj_150}}else{U}}),
(S("fixedButtons"),{if c.truth({let left=v_fixedButtons_134.get();if c.truth(left){B(c.cmp(c.get(v_fixedButtons_134.get(),S("length"))?,D(0.0))>0.0)}else{left}}){v_fixedButtons_134.get()}else{U}}),
(S("activeProfile"),D(1.0)),
(S("connectionType"),S("Wired")),
(S("firmware"),{if c.truth(c.get(v_runtime_125.get(),S("firmwareVersion"))?){c.list(&[c.get(v_runtime_125.get(),S("firmwareVersion"))?])}else{c.list(&[])}})]));
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_status_135.get())?};
return Ok(v_status_135.get());
}
Ok(U)
}
// callback @ 512
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_152=caps[0];


{

let _=c.wait(c.method(this,S("refreshLiveState"),&[c.val(v_session_152)])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_152)])?;
return Ok(c.method(this,S("buildStatus"),&[])?);
}
Ok(U)
}
// VortexSeriesHidClient_readStatus @ 508
fn v_VortexSeriesHidClient_readStatus_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_session_152=c.slot(U);
c.assign(v_session_152,c.get(this,S("sessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_152)])?;
return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_153,true,Some(this),&[v_session_152])])?);
}
Ok(U)
}
// VortexSeriesHidClient_isBlockFresh @ 518
fn v_VortexSeriesHidClient_isBlockFresh_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_refreshedAt_155=Cell::new(U);
store(&v_refreshedAt_155,arg(args,0));
{

return Ok({let left={let left=B(c.cmp(v_refreshedAt_155.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(c.get(this,S("editCacheTtlMs"))?,D(0.0))>0.0)}else{left}};if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(v_refreshedAt_155.get())),c.get(this,S("editCacheTtlMs"))?)<0.0)}else{left}});
}
Ok(U)
}
// callback @ 530
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_158=caps[0];
let v_pollingRateHz_157=caps[1];


{
let v_runtime_160=Cell::new(U);
let v_report_161=Cell::new(U);
let v_confirmed_162=Cell::new(U);
let _=c.method(this,S("assertSession"),&[c.val(v_session_158)])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_runtime_160,c.get(this,S("runtime"))?);
if c.truth({let left=B(!c.truth(c.get(v_runtime_160.get(),S("pollingKnown"))?));if !c.truth(left){B(!c.truth(c.method(this,S("isBlockFresh"),&[c.get(v_runtime_160.get(),S("pollingRefreshedAt"))?])?))}else{left}}){{
let v_live_163=Cell::new(U);
store(&v_live_163,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,c.val(v_session_158)])?)?);
let _=c.method(this,S("assertSession"),&[c.val(v_session_158)])?;
if c.truth(B(!c.truth(v_live_163.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not return its polling rate.")])?);
}}
let _={let obj=v_runtime_160.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_live_163.get(),S("wiredHz"))?)?};
let _={let obj=v_runtime_160.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_live_163.get(),S("rawByte"))?)?};
let _={let obj=v_runtime_160.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
let _={let obj=v_runtime_160.get();let key=S("pollingRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
store(&v_report_161,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395PollingReport")?,U,&[c.obj(&[(S("wiredHz"),c.val(v_pollingRateHz_157)),
(S("baseRawByte"),c.get(v_runtime_160.get(),S("pollingRawByte"))?)])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,c.method(v_report_161.get(),S("subarray"),&[D(1.0)])?,c.val(v_session_158)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_164=Cell::new(U);store(&v_error_164,caught);{

if c.truth(B(c.eq(c.get(this,S("sessionId"))?,c.val(v_session_158)))){{

let _={let obj=v_runtime_160.get();let key=S("pollingKnown");c.set(obj,key,B(false))?};
let _={let obj=v_runtime_160.get();let key=S("pollingRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
}}
return Err(v_error_164.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("writeSettleMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_158)])?;
store(&v_confirmed_162,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395PollingReport")?,c.val(v_session_158)])?)?);
let _=c.method(this,S("assertSession"),&[c.val(v_session_158)])?;
if c.truth(B(!c.truth(v_confirmed_162.get()))){{

let _={let obj=v_runtime_160.get();let key=S("pollingKnown");c.set(obj,key,B(false))?};
let _={let obj=v_runtime_160.get();let key=S("pollingRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm its new polling rate.")])?);
}}
let _={let obj=v_runtime_160.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_confirmed_162.get(),S("wiredHz"))?)?};
let _={let obj=v_runtime_160.get();let key=S("pollingRawByte");c.set(obj,key,c.get(v_confirmed_162.get(),S("rawByte"))?)?};
let _={let obj=v_runtime_160.get();let key=S("pollingKnown");c.set(obj,key,B(true))?};
let _={let obj=v_runtime_160.get();let key=S("pollingRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _=c.method(this,S("commitWriteEpoch"),&[S("polling")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
if c.truth(B(!c.eq(c.get(v_confirmed_162.get(),S("wiredHz"))?,c.val(v_pollingRateHz_157)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_162.get(),S("wiredHz"))?,S(" Hz instead of "),c.val(v_pollingRateHz_157),S(" Hz.")])])?);
}}
return Ok(c.get(v_confirmed_162.get(),S("wiredHz"))?);
}
Ok(U)
}
// VortexSeriesHidClient_setPollingRate @ 523
fn v_VortexSeriesHidClient_setPollingRate_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_157=c.slot(U);
c.assign(v_pollingRateHz_157,arg(args,0));
{
let v_session_158=c.slot(U);
c.assign(v_session_158,c.get(this,S("sessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_158)])?;
if c.truth(B(!c.truth(c.method(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_POLLING_RATES_WIRED")?,S("includes"),&[c.val(v_pollingRateHz_157)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.val(v_pollingRateHz_157),S(" Hz over USB.")])])?);
}}
return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_159,true,Some(this),&[v_session_158,v_pollingRateHz_157])])?);
}
Ok(U)
}
// VortexSeriesHidClient_ensureDpiStateForEdit @ 585
fn v_VortexSeriesHidClient_ensureDpiStateForEdit_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_session_166=Cell::new(U);
store(&v_session_166,arg(args,0));
{
let v_state_167=Cell::new(U);
let v_runtime_168=Cell::new(U);
let v_live_169=Cell::new(U);
let _=c.method(this,S("assertSession"),&[v_session_166.get()])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_state_167,c.get(this,S("dpiState"))?);
store(&v_runtime_168,c.get(this,S("runtime"))?);
if c.truth({let left=c.get(v_state_167.get(),S("base"))?;if c.truth(left){c.method(this,S("isBlockFresh"),&[c.get(v_runtime_168.get(),S("dpiRefreshedAt"))?])?}else{left}}){{

return Ok(v_state_167.get());
}}
store(&v_live_169,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395DpiReport")?,v_session_166.get()])?)?);
let _=c.method(this,S("assertSession"),&[v_session_166.get()])?;
if c.truth(B(!c.truth(v_live_169.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not return its DPI settings.")])?);
}}
let _=c.method(this,S("applyDpiReadBack"),&[v_state_167.get(),v_live_169.get()])?;
let _={let obj=v_runtime_168.get();let key=S("dpiRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
return Ok(v_state_167.get());
}
Ok(U)
}
// VortexSeriesHidClient_writeDpiState @ 602
fn v_VortexSeriesHidClient_writeDpiState_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_draft_171=Cell::new(U);
let v_session_172=Cell::new(U);
store(&v_draft_171,arg(args,0));
store(&v_session_172,arg(args,1));
{
let v_report_173=Cell::new(U);
let v_nextBase_174=Cell::new(U);
store(&v_report_173,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"buildPaw3395DpiReport")?,U,&[c.obj(&[(S("stages"),c.get(v_draft_171.get(),S("stages"))?),
(S("stageColors"),c.get(v_draft_171.get(),S("stageColors"))?),
(S("activeStage"),c.get(v_draft_171.get(),S("activeStage"))?),
(S("lod"),c.get(v_draft_171.get(),S("lod"))?),
(S("rippleControl"),c.get(v_draft_171.get(),S("rippleControl"))?),
(S("angleSnap"),c.get(v_draft_171.get(),S("angleSnap"))?),
(S("motionSync"),c.get(v_draft_171.get(),S("motionSync"))?),
(S("enabledMask"),c.get(v_draft_171.get(),S("enabledMask"))?),
(S("wired"),B(true)),
(S("base"),c.get(v_draft_171.get(),S("base"))?)])])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_REPORT_ID")?,c.method(v_report_173.get(),S("subarray"),&[D(1.0)])?,v_session_172.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_175=Cell::new(U);store(&v_error_175,caught);{

if c.truth(B(c.eq(c.get(this,S("sessionId"))?,v_session_172.get()))){{

let _={let obj=c.get(this,S("dpiState"))?;let key=S("base");c.set(obj,key,U)?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("dpiRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
}}
return Err(v_error_175.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("writeSettleMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[v_session_172.get()])?;
store(&v_nextBase_174,c.new_(c.global("Uint8Array"),&[D(56.0)])?);
let _=c.method(v_nextBase_174.get(),S("set"),&[v_report_173.get()])?;
return Ok(v_nextBase_174.get());
}
Ok(U)
}
// callback @ 636
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_178=caps[0];
let v_mutate_177=caps[1];


{
let v_live_180=Cell::new(U);
let v_draft_181=Cell::new(U);
let v_result_182=Cell::new(U);
let v_nextBase_183=Cell::new(U);
store(&v_live_180,c.wait(c.method(this,S("ensureDpiStateForEdit"),&[c.val(v_session_178)])?)?);
store(&v_draft_181,{let v_obj_184=c.obj(&[]);c.copy(v_obj_184,v_live_180.get())?;
c.set(v_obj_184,S("stages"),c.list(&{let mut v_v_185=Vec::new();v_v_185.extend(c.items(c.get(v_live_180.get(),S("stages"))?)?);v_v_185}))?;
c.set(v_obj_184,S("stageColors"),c.list(&{let mut v_v_186=Vec::new();v_v_186.extend(c.items(c.get(v_live_180.get(),S("stageColors"))?)?);v_v_186}))?;
c.set(v_obj_184,S("base"),'v_opt_187: {{let recv=c.get(v_live_180.get(),S("base"))?;if recv.nil(){break 'v_opt_187 U;}c.method(recv,S("slice"),&[])?}})?;v_obj_184});
store(&v_result_182,c.call(c.val(v_mutate_177),U,&[v_draft_181.get()])?);
store(&v_nextBase_183,c.wait(c.method(this,S("writeDpiState"),&[v_draft_181.get(),c.val(v_session_178)])?)?);
let _={let obj=c.get(this,S("dpiState"))?;let key=S("stages");c.set(obj,key,c.get(v_draft_181.get(),S("stages"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("stageColors");c.set(obj,key,c.get(v_draft_181.get(),S("stageColors"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("activeStage");c.set(obj,key,c.get(v_draft_181.get(),S("activeStage"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("lod");c.set(obj,key,c.get(v_draft_181.get(),S("lod"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("rippleControl");c.set(obj,key,c.get(v_draft_181.get(),S("rippleControl"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("angleSnap");c.set(obj,key,c.get(v_draft_181.get(),S("angleSnap"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("motionSync");c.set(obj,key,c.get(v_draft_181.get(),S("motionSync"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("enabledMask");c.set(obj,key,c.get(v_draft_181.get(),S("enabledMask"))?)?};
let _={let obj=c.get(this,S("dpiState"))?;let key=S("base");c.set(obj,key,v_nextBase_183.get())?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("dpiRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _=c.method(this,S("commitWriteEpoch"),&[S("dpi")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
return Ok(v_result_182.get());
}
Ok(U)
}
// VortexSeriesHidClient_editDpi @ 632
fn v_VortexSeriesHidClient_editDpi_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mutate_177=c.slot(U);
c.assign(v_mutate_177,arg(args,0));
{
let v_session_178=c.slot(U);
c.assign(v_session_178,c.get(this,S("sessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_178)])?;
return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_179,true,Some(this),&[v_session_178,v_mutate_177])])?);
}
Ok(U)
}
// VortexSeriesHidClient_hardwareStageIndex @ 662
fn v_VortexSeriesHidClient_hardwareStageIndex_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_189=Cell::new(U);
let v_uiStage_190=Cell::new(U);
store(&v_state_189,arg(args,0));
store(&v_uiStage_190,arg(args,1));
{
let v_enabled_191=Cell::new(U);
store(&v_enabled_191,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"enabledStageIndices")?,U,&[v_state_189.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_uiStage_190.get()])?));if !c.truth(left){B(c.cmp(v_uiStage_190.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_uiStage_190.get(),c.get(v_enabled_191.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(v_uiStage_190.get(),D(1.0)),S(".")])])?);
}}
return Ok(c.get(v_enabled_191.get(),v_uiStage_190.get())?);
}
Ok(U)
}
// callback @ 671
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_194=caps[0];
let v_draft_196=Cell::new(U);
store(&v_draft_196,arg(args,0));
{

let _={let obj=c.get(v_draft_196.get(),S("stages"))?;let key=D(c.num(c.get(v_draft_196.get(),S("activeStage"))?)-c.num(D(1.0)));c.set(obj,key,c.val(v_value_194))?};
return Ok(c.val(v_value_194));
}
Ok(U)
}
// VortexSeriesHidClient_setDpi @ 669
fn v_VortexSeriesHidClient_setDpi_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_193=Cell::new(U);
store(&v_dpi_193,arg(args,0));
{
let v_value_194=c.slot(U);
c.assign(v_value_194,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"nearestPaw3395Dpi")?,U,&[v_dpi_193.get()])?);
return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_195,false,Some(this),&[v_value_194])])?);
}
Ok(U)
}
// callback @ 678
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_198=caps[0];
let v_value_200=caps[1];
let v_draft_202=Cell::new(U);
store(&v_draft_202,arg(args,0));
{
let v_hw_203=Cell::new(U);
store(&v_hw_203,c.method(this,S("hardwareStageIndex"),&[v_draft_202.get(),c.val(v_stage_198)])?);
let _={let obj=c.get(v_draft_202.get(),S("stages"))?;let key=v_hw_203.get();c.set(obj,key,c.val(v_value_200))?};
return Ok(c.val(v_value_200));
}
Ok(U)
}
// VortexSeriesHidClient_setDpiStageValue @ 676
fn v_VortexSeriesHidClient_setDpiStageValue_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_198=c.slot(U);
let v_dpi_199=Cell::new(U);
c.assign(v_stage_198,arg(args,0));
store(&v_dpi_199,arg(args,1));
{
let v_value_200=c.slot(U);
c.assign(v_value_200,c.call(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"nearestPaw3395Dpi")?,U,&[v_dpi_199.get()])?);
return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_201,false,Some(this),&[v_stage_198,v_value_200])])?);
}
Ok(U)
}
// callback @ 685
fn v_callback_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_205=caps[0];
let v_draft_207=Cell::new(U);
store(&v_draft_207,arg(args,0));
{
let v_hw_208=Cell::new(U);
store(&v_hw_208,c.method(this,S("hardwareStageIndex"),&[v_draft_207.get(),c.val(v_stage_205)])?);
let _={let obj=v_draft_207.get();let key=S("activeStage");c.set(obj,key,c.add(v_hw_208.get(),D(1.0)))?};
return Ok(c.val(v_stage_205));
}
Ok(U)
}
// VortexSeriesHidClient_setActiveDpiStage @ 684
fn v_VortexSeriesHidClient_setActiveDpiStage_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_205=c.slot(U);
c.assign(v_stage_205,arg(args,0));
{

return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_206,false,Some(this),&[v_stage_205])])?);
}
Ok(U)
}
// callback @ 698
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_213=caps[0];
let v_index_218=Cell::new(U);
store(&v_index_218,arg(args,0));
Ok(B(!c.truth(c.method(c.val(v_enabled_213),S("includes"),&[v_index_218.get()])?)))
}
// callback @ 697
fn v_callback_219(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___220=Cell::new(U);
let v_i_221=Cell::new(U);
store(&v___220,arg(args,0));
store(&v_i_221,arg(args,1));
Ok(v_i_221.get())
}
// callback @ 706
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_226=Cell::new(U);
let v_index_227=Cell::new(U);
store(&v_mask_226,arg(args,0));
store(&v_index_227,arg(args,1));
Ok(D((c.int(v_mask_226.get())|c.int(D((c.int(D(1.0))<<(c.int(v_index_227.get())&31))as f64)))as f64))
}
// callback @ 695
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_210=caps[0];
let v_draft_212=Cell::new(U);
store(&v_draft_212,arg(args,0));
{
let v_enabled_213=c.slot(U);
let v_disabled_214=Cell::new(U);
let v_next_215=Cell::new(U);
let v_stageBits_216=Cell::new(U);
c.assign(v_enabled_213,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"enabledStageIndices")?,U,&[v_draft_212.get()])?);
store(&v_disabled_214,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)]),c.func(v_callback_219,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_217,false,Some(this),&[v_enabled_213])])?);
store(&v_next_215,c.method(c.list(&{let mut v_v_222=Vec::new();v_v_222.extend(c.items(c.val(v_enabled_213))?);v_v_222.extend(c.items(v_disabled_214.get())?);v_v_222}),S("slice"),&[D(0.0),c.val(v_count_210)])?);
{'v_loop_223: for elem in c.items(v_next_215.get())?{c.step()?;let v_index_224=Cell::new(U);store(&v_index_224,elem);'v_loop_223_next: {{

if c.truth(B(!c.truth(c.get(c.get(v_draft_212.get(),S("stages"))?,v_index_224.get())?))){{

let _={let obj=c.get(v_draft_212.get(),S("stages"))?;let key=v_index_224.get();c.set(obj,key,{let left=c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_DEFAULT_STAGES")?,v_index_224.get())?;if left.nil(){D(1600.0)}else{left}})?};
}}
}}}}
store(&v_stageBits_216,D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))));
let _={let obj=v_draft_212.get();let key=S("enabledMask");c.set(obj,key,c.method(v_next_215.get(),S("reduce"),&[c.func(v_callback_225,false,Some(this),&[]),D((c.int(c.get(v_draft_212.get(),S("enabledMask"))?)&c.int(D((!c.int(v_stageBits_216.get()))as f64)))as f64)])?)?};
if c.truth(B(!c.truth(c.method(v_next_215.get(),S("includes"),&[D(c.num(c.get(v_draft_212.get(),S("activeStage"))?)-c.num(D(1.0)))])?))){{

let _={let obj=v_draft_212.get();let key=S("activeStage");c.set(obj,key,c.add(c.get(v_next_215.get(),D(c.num(c.get(v_next_215.get(),S("length"))?)-c.num(D(1.0))))?,D(1.0)))?};
}}
return Ok(c.val(v_count_210));
}
Ok(U)
}
// VortexSeriesHidClient_setDpiStageCount @ 691
fn v_VortexSeriesHidClient_setDpiStageCount_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_210=c.slot(U);
c.assign(v_count_210,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_210)])?));if !c.truth(left){B(c.cmp(c.val(v_count_210),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_210),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse supports 1 to "),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?,S(" DPI stages.")])])?);
}}
return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_211,false,Some(this),&[v_count_210])])?);
}
Ok(U)
}
// callback @ 718
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_229=caps[0];
let v_normalized_231=caps[1];
let v_draft_233=Cell::new(U);
store(&v_draft_233,arg(args,0));
{
let v_hw_234=Cell::new(U);
store(&v_hw_234,c.method(this,S("hardwareStageIndex"),&[v_draft_233.get(),c.val(v_stage_229)])?);
let _={let obj=c.get(v_draft_233.get(),S("stageColors"))?;let key=v_hw_234.get();c.set(obj,key,c.val(v_normalized_231))?};
return Ok(c.val(v_normalized_231));
}
Ok(U)
}
// VortexSeriesHidClient_setDpiStageColor @ 713
fn v_VortexSeriesHidClient_setDpiStageColor_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_229=c.slot(U);
let v_color_230=Cell::new(U);
c.assign(v_stage_229,arg(args,0));
store(&v_color_230,arg(args,1));
{
let v_normalized_231=c.slot(U);
if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[v_color_230.get()])?))){{

return Err(c.new_(c.global("TypeError"),&[S("DPI stage colour must be #rrggbb.")])?);
}}
c.assign(v_normalized_231,c.method(v_color_230.get(),S("toLowerCase"),&[])?);
return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_232,false,Some(this),&[v_stage_229,v_normalized_231])])?);
}
Ok(U)
}
// callback @ 728
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lod_236=caps[0];
let v_draft_238=Cell::new(U);
store(&v_draft_238,arg(args,0));
{

let _={let obj=v_draft_238.get();let key=S("lod");c.set(obj,key,c.val(v_lod_236))?};
return Ok(c.val(v_lod_236));
}
Ok(U)
}
// VortexSeriesHidClient_setLiftOffDistance @ 724
fn v_VortexSeriesHidClient_setLiftOffDistance_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_236=c.slot(U);
c.assign(v_lod_236,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.val(v_lod_236),S("Low")));if c.truth(left){B(!c.eq(c.val(v_lod_236),S("High")))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Lift-off distance must be Low (1 mm) or High (2 mm).")])?);
}}
return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_237,false,Some(this),&[v_lod_236])])?);
}
Ok(U)
}
// callback @ 734
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_240=caps[0];
let v_draft_242=Cell::new(U);
store(&v_draft_242,arg(args,0));
{

let _={let obj=v_draft_242.get();let key=S("motionSync");c.set(obj,key,c.val(v_enabled_240))?};
return Ok(c.val(v_enabled_240));
}
Ok(U)
}
// VortexSeriesHidClient_setMotionSync @ 733
fn v_VortexSeriesHidClient_setMotionSync_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_240=c.slot(U);
c.assign(v_enabled_240,arg(args,0));
{

return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_241,false,Some(this),&[v_enabled_240])])?);
}
Ok(U)
}
// callback @ 740
fn v_callback_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_244=caps[0];
let v_draft_246=Cell::new(U);
store(&v_draft_246,arg(args,0));
{

let _={let obj=v_draft_246.get();let key=S("angleSnap");c.set(obj,key,c.val(v_enabled_244))?};
return Ok(c.val(v_enabled_244));
}
Ok(U)
}
// VortexSeriesHidClient_setAngleSnapping @ 739
fn v_VortexSeriesHidClient_setAngleSnapping_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_244=c.slot(U);
c.assign(v_enabled_244,arg(args,0));
{

return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_245,false,Some(this),&[v_enabled_244])])?);
}
Ok(U)
}
// callback @ 746
fn v_callback_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_248=caps[0];
let v_draft_250=Cell::new(U);
store(&v_draft_250,arg(args,0));
{

let _={let obj=v_draft_250.get();let key=S("rippleControl");c.set(obj,key,c.val(v_enabled_248))?};
return Ok(c.val(v_enabled_248));
}
Ok(U)
}
// VortexSeriesHidClient_setRippleControl @ 745
fn v_VortexSeriesHidClient_setRippleControl_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_248=c.slot(U);
c.assign(v_enabled_248,arg(args,0));
{

return Ok(c.method(this,S("editDpi"),&[c.func(v_callback_249,false,Some(this),&[v_enabled_248])])?);
}
Ok(U)
}
// callback @ 755
fn v_callback_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_253=caps[0];
let v_changes_252=caps[1];


{
let v_runtime_255=Cell::new(U);
let v_current_256=Cell::new(U);
let v_report_257=Cell::new(U);
let _=c.method(this,S("assertSession"),&[c.val(v_session_253)])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_runtime_255,c.get(this,S("runtime"))?);
store(&v_current_256,{if c.truth({let left=c.get(v_runtime_255.get(),S("power"))?;if c.truth(left){c.method(this,S("isBlockFresh"),&[c.get(v_runtime_255.get(),S("powerRefreshedAt"))?])?}else{left}}){c.get(v_runtime_255.get(),S("power"))?}else{Null}});
if c.truth(B(!c.truth(v_current_256.get()))){{

let _={store(&v_current_256,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(1.0),c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,c.val(v_session_253)])?)?)};
let _=c.method(this,S("assertSession"),&[c.val(v_session_253)])?;
if c.truth(B(!c.truth(v_current_256.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not return its power settings.")])?);
}}
let _={let obj=v_runtime_255.get();let key=S("power");c.set(obj,key,v_current_256.get())?};
let _={let obj=v_runtime_255.get();let key=S("powerRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
store(&v_report_257,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11PowerReport")?,U,&[c.get(v_current_256.get(),S("base"))?,c.val(v_changes_252),B(true)])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,c.method(v_report_257.get(),S("subarray"),&[D(1.0)])?,c.val(v_session_253)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_258=Cell::new(U);store(&v_error_258,caught);{

if c.truth(B(c.eq(c.get(this,S("sessionId"))?,c.val(v_session_253)))){{

let _={let obj=v_runtime_255.get();let key=S("power");c.set(obj,key,Null)?};
let _={let obj=v_runtime_255.get();let key=S("powerRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
}}
return Err(v_error_258.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("writeSettleMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_253)])?;
let _={let obj=v_runtime_255.get();let key=S("power");c.set(obj,key,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_report_257.get()])?)?};
let _={let obj=v_runtime_255.get();let key=S("powerRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _=c.method(this,S("commitWriteEpoch"),&[S("power")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
}
Ok(U)
}
// VortexSeriesHidClient_editPower @ 751
fn v_VortexSeriesHidClient_editPower_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_252=c.slot(U);
c.assign(v_changes_252,arg(args,0));
{
let v_session_253=c.slot(U);
c.assign(v_session_253,c.get(this,S("sessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_253)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_254,true,Some(this),&[v_session_253,v_changes_252])])?)?;
}
Ok(U)
}
// VortexSeriesHidClient_setSleepTimeout @ 792
fn v_VortexSeriesHidClient_setSleepTimeout_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_260=Cell::new(U);
store(&v_seconds_260,arg(args,0));
{

let _=c.wait(c.method(this,S("editPower"),&[c.obj(&[(S("sleepSeconds"),v_seconds_260.get())])])?)?;
return Ok(v_seconds_260.get());
}
Ok(U)
}
// VortexSeriesHidClient_setDeepSleepTimeout @ 796
fn v_VortexSeriesHidClient_setDeepSleepTimeout_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_262=Cell::new(U);
store(&v_minutes_262,arg(args,0));
{

let _=c.wait(c.method(this,S("editPower"),&[c.obj(&[(S("deepSleepMinutes"),v_minutes_262.get())])])?)?;
return Ok(v_minutes_262.get());
}
Ok(U)
}
// VortexSeriesHidClient_setDebounceTime @ 800
fn v_VortexSeriesHidClient_setDebounceTime_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_264=Cell::new(U);
store(&v_ms_264,arg(args,0));
{

let _=c.wait(c.method(this,S("editPower"),&[c.obj(&[(S("debounceMs"),v_ms_264.get())])])?)?;
return Ok(v_ms_264.get());
}
Ok(U)
}
// callback @ 829
fn v_callback_276(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_277=Cell::new(U);
store(&v_entry_277,arg(args,0));
Ok(c.list(&[c.get(v_entry_277.get(),D(0.0))?,c.get(v_entry_277.get(),D(1.0))?,c.get(v_entry_277.get(),D(2.0))?]))
}
// callback @ 831
fn v_callback_278(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_274=caps[0];
let v_idx_279=Cell::new(U);
store(&v_idx_279,arg(args,0));
Ok(B(c.eq(c.get(c.get(c.val(v_next_274),v_idx_279.get())?,D(0.0))?,D(2.0))))
}
// callback @ 813
fn v_callback_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_268=caps[0];
let v_mapping_270=caps[1];
let v_slot_269=caps[2];


{
let v_runtime_272=Cell::new(U);
let v_current_273=Cell::new(U);
let v_next_274=c.slot(U);
let v_report_275=Cell::new(U);
let _=c.method(this,S("assertSession"),&[c.val(v_session_268)])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_runtime_272,c.get(this,S("runtime"))?);
store(&v_current_273,{if c.truth({let left=c.get(v_runtime_272.get(),S("buttons"))?;if c.truth(left){c.method(this,S("isBlockFresh"),&[c.get(v_runtime_272.get(),S("buttonsRefreshedAt"))?])?}else{left}}){c.get(v_runtime_272.get(),S("buttons"))?}else{Null}});
if c.truth(B(!c.truth(v_current_273.get()))){{

let _={store(&v_current_273,c.wait(c.method(this,S("queryReport"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(1.0),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"decodePaw3395ButtonReport")?,c.val(v_session_268)])?)?)};
let _=c.method(this,S("assertSession"),&[c.val(v_session_268)])?;
if c.truth(B(!c.truth(v_current_273.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not return its button map.")])?);
}}
let _={let obj=v_runtime_272.get();let key=S("buttons");c.set(obj,key,v_current_273.get())?};
let _={let obj=v_runtime_272.get();let key=S("buttonsRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
}}
c.assign(v_next_274,c.method(v_current_273.get(),S("map"),&[c.func(v_callback_276,false,Some(this),&[])])?);
let _={let obj=c.val(v_next_274);let key=c.val(v_slot_269);c.set(obj,key,c.val(v_mapping_270))?};
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?])?,S("some"),&[c.func(v_callback_278,false,Some(this),&[v_next_274])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left Click assigned to at least one mouse button.")])?);
}}
store(&v_report_275,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[c.val(v_next_274)])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,c.method(v_report_275.get(),S("subarray"),&[D(1.0)])?,c.val(v_session_268)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_280=Cell::new(U);store(&v_error_280,caught);{

if c.truth(B(c.eq(c.get(this,S("sessionId"))?,c.val(v_session_268)))){{

let _={let obj=v_runtime_272.get();let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=v_runtime_272.get();let key=S("buttonsRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
}}
return Err(v_error_280.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("writeSettleMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_268)])?;
let _={let obj=v_runtime_272.get();let key=S("buttons");c.set(obj,key,c.val(v_next_274))?};
let _={let obj=v_runtime_272.get();let key=S("buttonsRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _=c.method(this,S("commitWriteEpoch"),&[S("buttons")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
}
Ok(U)
}
// VortexSeriesHidClient_setButtonMapping @ 804
fn v_VortexSeriesHidClient_setButtonMapping_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_266=Cell::new(U);
let v_action_267=Cell::new(U);
store(&v_button_266,arg(args,0));
store(&v_action_267,arg(args,1));
{
let v_session_268=c.slot(U);
let v_slot_269=c.slot(U);
let v_mapping_270=c.slot(U);
c.assign(v_session_268,c.get(this,S("sessionId"))?);
c.assign(v_slot_269,c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_SLOTS")?,v_button_266.get())?);
c.assign(v_mapping_270,{if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?,v_action_267.get()])?){c.get(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_BUTTON_ACTIONS")?,v_action_267.get())?}else{Null}});
if c.truth({let left=B(c.eq(c.val(v_slot_269),U));if !c.truth(left){B(!c.truth(c.val(v_mapping_270)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported button \""),v_button_266.get(),S("\" or action \""),v_action_267.get(),S("\".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_268)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_271,true,Some(this),&[v_session_268,v_mapping_270,v_slot_269])])?)?;
}
Ok(U)
}
// callback @ 863
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_288=Cell::new(U);
store(&v_entry_288,arg(args,0));
Ok(c.list(&[c.get(v_entry_288.get(),D(0.0))?,c.get(v_entry_288.get(),D(1.0))?,c.get(v_entry_288.get(),D(2.0))?]))
}
// callback @ 859
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_session_282=caps[0];


{
let v_runtime_284=Cell::new(U);
let v_factory_285=Cell::new(U);
let v_report_286=Cell::new(U);
let _=c.method(this,S("assertSession"),&[c.val(v_session_282)])?;
let _=c.method(this,S("syncConfigEpoch"),&[])?;
store(&v_runtime_284,c.get(this,S("runtime"))?);
store(&v_factory_285,c.method(c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_FACTORY_BUTTONS")?,S("map"),&[c.func(v_callback_287,false,Some(this),&[])])?);
store(&v_report_286,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"buildX11ButtonReport")?,U,&[v_factory_285.get()])?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendFeatureWithRetry"),&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,c.method(v_report_286.get(),S("subarray"),&[D(1.0)])?,c.val(v_session_282)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_289=Cell::new(U);store(&v_error_289,caught);{

if c.truth(B(c.eq(c.get(this,S("sessionId"))?,c.val(v_session_282)))){{

let _={let obj=v_runtime_284.get();let key=S("buttons");c.set(obj,key,Null)?};
let _={let obj=v_runtime_284.get();let key=S("buttonsRefreshedAt");c.set(obj,key,D(0.0))?};
let _=c.method(this,S("commitWriteEpoch"),&[])?;
}}
return Err(v_error_289.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.method(this,S("delay"),&[c.get(this,S("writeSettleMs"))?])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_282)])?;
let _={let obj=v_runtime_284.get();let key=S("buttons");c.set(obj,key,v_factory_285.get())?};
let _={let obj=v_runtime_284.get();let key=S("buttonsRefreshedAt");c.set(obj,key,c.method(c.global("Date"),S("now"),&[])?)?};
let _=c.method(this,S("commitWriteEpoch"),&[S("buttons")])?;
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
}
Ok(U)
}
// VortexSeriesHidClient_resetButtonMappings @ 855
fn v_VortexSeriesHidClient_resetButtonMappings_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_session_282=c.slot(U);
c.assign(v_session_282,c.get(this,S("sessionId"))?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("assertSession"),&[c.val(v_session_282)])?;
let _=c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_283,true,Some(this),&[v_session_282])])?)?;
}
Ok(U)
}
// callback @ 179
fn v_callback_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_292=Cell::new(U);
store(&v_event_292,arg(args,0));
{
let v_raw_293=Cell::new(U);
let v_packet_294=Cell::new(U);
let v_pct_295=Cell::new(U);
let v_batteryState_296=Cell::new(U);
let v_changed_297=Cell::new(U);
store(&v_raw_293,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_292.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_292.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_292.get(),S("data"))?,S("byteLength"))?])?);
store(&v_packet_294,U);
if c.truth({let left={let left=B(c.eq(c.get(v_event_292.get(),S("reportId"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_raw_293.get(),S("length"))?,c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"BATTERY_PACKET_BYTES")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_raw_293.get(),D(0.0))?,c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"BATTERY_REPORT_ID")?))}else{left}}){{

let _={store(&v_packet_294,v_raw_293.get())};
}}else{if c.truth({let left=B(c.eq(c.get(v_event_292.get(),S("reportId"))?,c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"BATTERY_REPORT_ID")?));if c.truth(left){B(c.cmp(c.get(v_raw_293.get(),S("length"))?,D(4.0))>=0.0)}else{left}}){{

let _={store(&v_packet_294,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_raw_293.get(),S("length"))?,D(1.0))])?)};
let _={let obj=v_packet_294.get();let key=D(0.0);c.set(obj,key,c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"BATTERY_REPORT_ID")?)?};
let _=c.method(v_packet_294.get(),S("set"),&[v_raw_293.get(),D(1.0)])?;
}}else{{

return Ok(U);
}}}
if c.truth(B(!c.eq(c.get(v_packet_294.get(),D(1.0))?,c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID")?))){return Ok(U);}
if c.truth(B(c.eq(c.get(v_packet_294.get(),D(2.0))?,D(16.0)))){{
let v_stage_298=Cell::new(U);
store(&v_stage_298,c.get(v_packet_294.get(),D(3.0))?);
if c.truth({let left={let left=B(c.cmp(v_stage_298.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_stage_298.get(),c.load("m_compx_paw3395_config",super::m_compx_paw3395_config::init,"PAW3395_DPI_STAGE_COUNT")?)<=0.0)}else{left}};if c.truth(left){D((c.int(D((c.int(c.get(c.get(this,S("dpiState"))?,S("enabledMask"))?)>>(c.int(D(c.num(v_stage_298.get())-c.num(D(1.0))))&31))as f64))&c.int(D(1.0)))as f64)}else{left}}){{

let _={let obj=c.get(this,S("dpiState"))?;let key=S("activeStage");c.set(obj,key,v_stage_298.get())?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("dpiRefreshedAt");c.set(obj,key,D(0.0))?};
if c.truth(c.get(this,S("lastStatus"))?){let _=c.method(this,S("buildStatus"),&[])?;}
let _='v_opt_299: {{let recv=this;let meth={let optional=c.get(recv,S("onChangeCallback"))?;if optional.nil(){break 'v_opt_299 U;}optional};c.call(meth,recv,&[])?}};
}}
return Ok(U);
}}
if c.truth(B(!c.eq(c.get(v_packet_294.get(),D(2.0))?,D(64.0)))){return Ok(U);}
if c.truth({let left=B(!c.eq(c.get(v_packet_294.get(),D(3.0))?,D(1.0)));if c.truth(left){B(!c.eq(c.get(v_packet_294.get(),D(3.0))?,D(3.0)))}else{left}}){return Ok(U);}
store(&v_pct_295,c.get(v_packet_294.get(),D(4.0))?);
if c.truth(B(c.cmp(v_pct_295.get(),D(100.0))>0.0)){return Ok(U);}
store(&v_batteryState_296,{if c.truth(B(c.eq(c.get(v_packet_294.get(),D(3.0))?,D(3.0)))){S("Charging")}else{S("Discharging")}});
store(&v_changed_297,{let left=B(!c.eq(c.get(c.get(this,S("runtime"))?,S("batteryPercent"))?,v_pct_295.get()));if !c.truth(left){B(!c.eq(c.get(c.get(this,S("runtime"))?,S("batteryState"))?,v_batteryState_296.get()))}else{left}});
let _={let obj=c.get(this,S("runtime"))?;let key=S("batteryPercent");c.set(obj,key,v_pct_295.get())?};
let _={let obj=c.get(this,S("runtime"))?;let key=S("batteryState");c.set(obj,key,v_batteryState_296.get())?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=this;let key=S("lastStatus");c.set(obj,key,{let v_obj_300=c.obj(&[]);c.copy(v_obj_300,c.get(this,S("lastStatus"))?)?;
c.set(v_obj_300,S("batteryPercent"),v_pct_295.get())?;
c.set(v_obj_300,S("batteryState"),v_batteryState_296.get())?;
c.set(v_obj_300,S("ui"),{if c.truth(c.get(c.get(this,S("lastStatus"))?,S("ui"))?){{let v_obj_301=c.obj(&[]);c.copy(v_obj_301,c.get(c.get(this,S("lastStatus"))?,S("ui"))?)?;
c.set(v_obj_301,S("forceShowBattery"),B(true))?;v_obj_301}}else{U}})?;v_obj_300})?};
}}
if c.truth(v_changed_297.get()){let _='v_opt_302: {{let recv=this;let meth={let optional=c.get(recv,S("onChangeCallback"))?;if optional.nil(){break 'v_opt_302 U;}optional};c.call(meth,recv,&[])?}};}
}
Ok(U)
}
// VortexSeriesHidClient_fields @ 0
fn v_VortexSeriesHidClient_fields_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queryWaitMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("pollWaitMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("fetchWaitMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("stallRetryDelayMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("writeSettleMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("editCacheTtlMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("maxStallRetries");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("exclusiveQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("dpiState");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"createDpiState")?,U,&[])?)?};
let _={let obj=this;let key=S("runtime");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"createRuntimeState")?,U,&[])?)?};
let _={let obj=this;let key=S("configEpoch");c.set(obj,key,c.call(c.load("m_drivers_vortexseries_hid",super::m_drivers_vortexseries_hid::init,"getPaw3395ConfigEpoch")?,U,&[])?)?};
let _={let obj=this;let key=S("sessionId");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("listening");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("onChangeCallback");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_291,false,Some(this),&[]))?};
}
Ok(U)
}
