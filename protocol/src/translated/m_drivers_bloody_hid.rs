// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/bloody/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_bloody_hid","findFeatureReportSize",c.func(v_findFeatureReportSize_1,false,None,&[]));
c.define("m_drivers_bloody_hid","hasControlCollection",c.func(v_hasControlCollection_13,false,None,&[]));
c.define("m_drivers_bloody_hid","BloodyHidClient",{let class=c.class("BloodyHidClient",U,c.func(v_BloodyHidClient_fields_156,false,None,&[]),c.func(v_BloodyHidClient_constructor_19,false,None,&[]),&[(true,false,"isSupported",c.func(v_BloodyHidClient_isSupported_21,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_BloodyHidClient_getDpiOptions_23,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_BloodyHidClient_getSupportedPollingRates_24,false,None,&[])),
(false,false,"open",c.func(v_BloodyHidClient_open_25,true,None,&[])),
(false,false,"close",c.func(v_BloodyHidClient_close_26,true,None,&[])),
(false,false,"fitBuffer",c.func(v_BloodyHidClient_fitBuffer_27,false,None,&[])),
(false,false,"readStatus",c.func(v_BloodyHidClient_readStatus_31,false,None,&[])),
(false,false,"serialized",c.func(v_BloodyHidClient_serialized_33,false,None,&[])),
(false,false,"readStatusNow",c.func(v_BloodyHidClient_readStatusNow_38,true,None,&[])),
(false,false,"requireStagesKnown",c.func(v_BloodyHidClient_requireStagesKnown_54,false,None,&[])),
(false,false,"enqueue",c.func(v_BloodyHidClient_enqueue_55,false,None,&[])),
(false,false,"sendStep",c.func(v_BloodyHidClient_sendStep_60,true,None,&[])),
(false,false,"readFlashSector",c.func(v_BloodyHidClient_readFlashSector_65,true,None,&[])),
(false,false,"writeFlashSector",c.func(v_BloodyHidClient_writeFlashSector_72,true,None,&[])),
(false,false,"writeLegacy",c.func(v_BloodyHidClient_writeLegacy_94,false,None,&[])),
(false,false,"persist",c.func(v_BloodyHidClient_persist_102,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_BloodyHidClient_setActiveDpiStage_109,false,None,&[])),
(false,false,"applyActiveDpiStage",c.func(v_BloodyHidClient_applyActiveDpiStage_112,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_BloodyHidClient_setDpiStageValue_116,false,None,&[])),
(false,false,"applyDpiStageValue",c.func(v_BloodyHidClient_applyDpiStageValue_120,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_BloodyHidClient_setDpiStageCount_129,false,None,&[])),
(false,false,"applyDpiStageCount",c.func(v_BloodyHidClient_applyDpiStageCount_132,true,None,&[])),
(false,false,"setDpi",c.func(v_BloodyHidClient_setDpi_138,false,None,&[])),
(false,false,"setPollingRate",c.func(v_BloodyHidClient_setPollingRate_141,true,None,&[])),
(false,false,"setBacklight",c.func(v_BloodyHidClient_setBacklight_144,true,None,&[])),
(false,false,"query",c.func(v_BloodyHidClient_query_148,false,None,&[]))]);class});
Ok(U)
}
// callback @ 13
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_10=Cell::new(U);
let v_item_11=Cell::new(U);
store(&v_sum_10,arg(args,0));
store(&v_item_11,arg(args,1));
Ok(c.add(v_sum_10.get(),D(c.num({let left=c.get(v_item_11.get(),S("reportSize"))?;if left.nil(){D(8.0)}else{left}})*c.num({let left=c.get(v_item_11.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// findFeatureReportSize @ 9
fn v_findFeatureReportSize_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
let v_reportId_3=Cell::new(U);
store(&v_collections_2,arg(args,0));
store(&v_reportId_3,arg(args,1));
{

{'v_loop_4: for elem in c.items(v_collections_2.get())?{c.step()?;let v_collection_5=Cell::new(U);store(&v_collection_5,elem);'v_loop_4_next: {{

{'v_loop_6: for elem in c.items({let left=c.get(v_collection_5.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_7=Cell::new(U);store(&v_report_7,elem);'v_loop_6_next: {{

if c.truth({let left={let left=B(c.eq(c.get(v_report_7.get(),S("reportId"))?,v_reportId_3.get()));if c.truth(left){c.get(v_report_7.get(),S("items"))?}else{left}};if c.truth(left){B(c.cmp(c.get(c.get(v_report_7.get(),S("items"))?,S("length"))?,D(0.0))>0.0)}else{left}}){{
let v_totalBits_8=Cell::new(U);
store(&v_totalBits_8,c.method(c.get(v_report_7.get(),S("items"))?,S("reduce"),&[c.func(v_callback_9,false,Some(this),&[]),D(0.0)])?);
return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_totalBits_8.get())/c.num(D(8.0)))])?);
}}
}}}}
if c.truth(c.get(v_collection_5.get(),S("children"))?){{
let v_childSize_12=Cell::new(U);
store(&v_childSize_12,c.call(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"findFeatureReportSize")?,U,&[c.get(v_collection_5.get(),S("children"))?,v_reportId_3.get()])?);
if c.truth(B(!c.eq(v_childSize_12.get(),Null))){return Ok(v_childSize_12.get());}
}}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 32
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_18=Cell::new(U);
store(&v_report_18,arg(args,0));
Ok(B(c.eq(c.get(v_report_18.get(),S("reportId"))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?)))
}
// callback @ 32
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_16=Cell::new(U);
store(&v_collection_16,arg(args,0));
Ok({let left={let left=B(c.cmp(c.get(v_collection_16.get(),S("usagePage"))?,D(65280.0))>=0.0);if c.truth(left){c.method({let left=c.get(v_collection_16.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_17,false,Some(this),&[])])?}else{left}};if !c.truth(left){{let left=c.get(v_collection_16.get(),S("children"))?;if c.truth(left){c.call(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_16.get(),S("children"))?])?}else{left}}}else{left}})
}
// hasControlCollection @ 31
fn v_hasControlCollection_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_14=Cell::new(U);
store(&v_collections_14,arg(args,0));
{

return Ok(c.method(v_collections_14.get(),S("some"),&[c.func(v_callback_15,false,Some(this),&[])])?);
}
Ok(U)
}
// BloodyHidClient_constructor @ 57
fn v_BloodyHidClient_constructor_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_20.get())?};
}
Ok(U)
}
// BloodyHidClient_isSupported @ 66
fn v_BloodyHidClient_isSupported_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_22=Cell::new(U);
store(&v_device_22,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_22.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"hasControlCollection")?,U,&[c.get(v_device_22.get(),S("collections"))?])?);
}
Ok(U)
}
// BloodyHidClient_getDpiOptions @ 78
fn v_BloodyHidClient_getDpiOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyGetDpiOptions")?,U,&[])?);
}
Ok(U)
}
// BloodyHidClient_getSupportedPollingRates @ 86
fn v_BloodyHidClient_getSupportedPollingRates_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// BloodyHidClient_open @ 92
fn v_BloodyHidClient_open_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// BloodyHidClient_close @ 99
fn v_BloodyHidClient_close_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// BloodyHidClient_fitBuffer @ 109
fn v_BloodyHidClient_fitBuffer_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=Cell::new(U);
store(&v_payload_28,arg(args,0));
{
let v_size_29=Cell::new(U);
let v_target_30=Cell::new(U);
store(&v_size_29,{let left=c.call(c.load("m_drivers_bloody_hid",super::m_drivers_bloody_hid::init,"findFeatureReportSize")?,U,&[c.get(c.get(this,S("device"))?,S("collections"))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?])?;if left.nil(){c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_SIZE")?}else{left}});
if c.truth(B(c.eq(c.get(v_payload_28.get(),S("byteLength"))?,v_size_29.get()))){return Ok(c.get(c.new_(c.global("Uint8Array"),&[v_payload_28.get()])?,S("buffer"))?);}
store(&v_target_30,c.new_(c.global("Uint8Array"),&[v_size_29.get()])?);
let _=c.method(v_target_30.get(),S("set"),&[c.method(v_payload_28.get(),S("subarray"),&[D(0.0),v_size_29.get()])?])?;
return Ok(c.get(v_target_30.get(),S("buffer"))?);
}
Ok(U)
}
// callback @ 127
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// BloodyHidClient_readStatus @ 126
fn v_BloodyHidClient_readStatus_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_32,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 131
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 131
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// BloodyHidClient_serialized @ 129
fn v_BloodyHidClient_serialized_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_34=Cell::new(U);
store(&v_operation_34,arg(args,0));
{
let v_run_35=Cell::new(U);
store(&v_run_35,c.method(c.get(this,S("mutations"))?,S("then"),&[v_operation_34.get(),v_operation_34.get()])?);
let _={let obj=this;let key=S("mutations");c.set(obj,key,c.method(v_run_35.get(),S("then"),&[c.func(v_callback_36,false,Some(this),&[]),c.func(v_callback_37,false,Some(this),&[])])?)?};
return Ok(v_run_35.get());
}
Ok(U)
}
// callback @ 150
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlashSector"),&[])?)
}
// BloodyHidClient_readStatusNow @ 134
fn v_BloodyHidClient_readStatusNow_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_sensRaw_39=Cell::new(U);
let v_sens_40=Cell::new(U);
let v_name_41=Cell::new(U);
let v_currentActiveStage_42=Cell::new(U);
let v_currentStages_43=Cell::new(U);
let v_currentDpi_44=Cell::new(U);
let v_status_45=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_sensRaw_39,c.wait(c.method(this,S("query"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSensitivityQuery")?,U,&[])?])?)?);
store(&v_sens_40,{if c.truth(v_sensRaw_39.get()){c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDecodeSensitivity")?,U,&[v_sensRaw_39.get()])?}else{Null}});
store(&v_name_41,{let left=c.method(c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){{let left='v_opt_46: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_46 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Bloody mouse")}else{left}}}else{left}});
if c.truth({let left=v_sens_40.get();if c.truth(left){v_sensRaw_39.get()}else{left}}){{

let _={let obj=this;let key=S("lastSensRaw");c.set(obj,key,v_sensRaw_39.get())?};
let _={let obj=this;let key=S("stagePool");c.set(obj,key,c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items(c.get(v_sens_40.get(),S("slots"))?)?);v_v_47}))?};
let _={let obj=this;let key=S("enabledStageCount");c.set(obj,key,c.get(c.get(v_sens_40.get(),S("stages"))?,S("length"))?)?};
let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,c.get(v_sens_40.get(),S("activeStageIndex"))?)?};
let _={let obj=this;let key=S("activeDpi");c.set(obj,key,c.get(v_sens_40.get(),S("currentDpi"))?)?};
let _={let obj=this;let key=S("stagesKnown");c.set(obj,key,B(true))?};
}}else{{
let v_sector_48=Cell::new(U);
let v_profile_49=Cell::new(U);
let _={let obj=this;let key=S("lastSensRaw");c.set(obj,key,Null)?};
store(&v_sector_48,c.wait(c.method(this,S("enqueue"),&[c.func(v_callback_50,false,Some(this),&[])])?)?);
store(&v_profile_49,{if c.truth(v_sector_48.get()){c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyDecodeFlashSector")?,U,&[v_sector_48.get()])?}else{Null}});
if c.truth(v_profile_49.get()){{

let _={let obj=this;let key=S("stagePool");c.set(obj,key,c.list(&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(c.get(v_profile_49.get(),S("stages"))?)?);v_v_51}))?};
let _={let obj=this;let key=S("enabledStageCount");c.set(obj,key,c.get(v_profile_49.get(),S("enabledStageCount"))?)?};
if c.truth(B(c.eq(c.get(this,S("lastStatus"))?,Null))){{

let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("activeDpi");c.set(obj,key,{let left=c.get(c.get(this,S("stagePool"))?,D(0.0))?;if left.nil(){Null}else{left}})?};
}}
let _={let obj=this;let key=S("stagesKnown");c.set(obj,key,B(true))?};
}}else{{

let _={let obj=this;let key=S("stagePool");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("enabledStageCount");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("stagesKnown");c.set(obj,key,B(false))?};
}}
}}
let _={let obj=this;let key=S("currentStages");c.set(obj,key,c.method(c.get(this,S("stagePool"))?,S("slice"),&[D(0.0),c.get(this,S("enabledStageCount"))?])?)?};
if c.truth(B(c.cmp(c.get(this,S("activeStageIndex"))?,c.get(c.get(this,S("currentStages"))?,S("length"))?)>=0.0)){{

let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(c.get(this,S("currentStages"))?,S("length"))?)-c.num(D(1.0)))])?)?};
}}
store(&v_currentActiveStage_42,c.get(this,S("activeStageIndex"))?);
store(&v_currentStages_43,c.list(&{let mut v_v_52=Vec::new();v_v_52.extend(c.items(c.get(this,S("currentStages"))?)?);v_v_52}));
store(&v_currentDpi_44,{if c.truth(c.get(this,S("stagesKnown"))?){{let left={let left=c.get(this,S("activeDpi"))?;if left.nil(){c.get(v_currentStages_43.get(),v_currentActiveStage_42.get())?}else{left}};if left.nil(){D(0.0)}else{left}}}else{D(0.0)}});
store(&v_status_45,c.obj(&[(S("brand"),S("Bloody")),
(S("name"),v_name_41.get()),
(S("ui"),c.obj(&[(S("family"),S("bloody")),
(S("settingsReady"),c.get(this,S("stagesKnown"))?),
(S("valuesVerified"),c.get(this,S("stagesKnown"))?),
(S("hidePollingCard"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),D(5.0)),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MIN")?),
(S("maxDpi"),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_MAX")?),
(S("stepDpi"),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_DPI_STEP")?)]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("connectionType"),S("Wired")),
(S("dpi"),v_currentDpi_44.get()),
(S("dpiStages"),v_currentStages_43.get()),
(S("activeDpiStage"),v_currentActiveStage_42.get()),
(S("pollingRateHz"),{let left='v_opt_53: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_53 U;}optional},S("pollingRateHz"))?};if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.list(&[])),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_status_45.get())?};
return Ok(v_status_45.get());
}
Ok(U)
}
// BloodyHidClient_requireStagesKnown @ 209
fn v_BloodyHidClient_requireStagesKnown_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(this,S("stagesKnown"))?))){{

return Err(c.new_(c.global("Error"),&[S("Bloody DPI stages are unknown (device state could not be read); refusing to write")])?);
}}
}
Ok(U)
}
// callback @ 222
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 222
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// BloodyHidClient_enqueue @ 220
fn v_BloodyHidClient_enqueue_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_56=Cell::new(U);
store(&v_operation_56,arg(args,0));
{
let v_run_57=Cell::new(U);
store(&v_run_57,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_56.get(),v_operation_56.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_57.get(),S("then"),&[c.func(v_callback_58,false,Some(this),&[]),c.func(v_callback_59,false,Some(this),&[])])?)?};
return Ok(v_run_57.get());
}
Ok(U)
}
// callback @ 233
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_delayMs_62=caps[0];
let v_resolve_64=Cell::new(U);
store(&v_resolve_64,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_64.get(),c.val(v_delayMs_62)])?)
}
// BloodyHidClient_sendStep @ 231
fn v_BloodyHidClient_sendStep_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_61=Cell::new(U);
let v_delayMs_62=c.slot(U);
store(&v_packet_61,arg(args,0));
c.assign(v_delayMs_62,arg(args,1));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?,c.method(this,S("fitBuffer"),&[v_packet_61.get()])?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_63,false,Some(this),&[v_delayMs_62])])?)?;
}
Ok(U)
}
// BloodyHidClient_readFlashSector @ 241
fn v_BloodyHidClient_readFlashSector_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_sector_66=Cell::new(U);
store(&v_sector_66,c.new_(c.global("Uint8Array"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_FLASH_SECTOR_SIZE")?])?);
{let v_offset_68=Cell::new(U);store(&v_offset_68,D(0.0));'v_loop_67: while c.truth(B(c.cmp(v_offset_68.get(),c.get(v_sector_66.get(),S("length"))?)<0.0)){c.step()?;'v_loop_67_next: {{
let v_view_69=Cell::new(U);
let v_chunk_70=Cell::new(U);
let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashReadChunk")?,U,&[v_offset_68.get(),D(224.0)])?,D(20.0)])?)?;
store(&v_view_69,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?])?)?);
store(&v_chunk_70,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyParseFlashReadChunk")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_69.get(),S("buffer"))?,c.get(v_view_69.get(),S("byteOffset"))?,c.get(v_view_69.get(),S("byteLength"))?])?])?);
if c.truth(B(!c.truth(v_chunk_70.get()))){return Ok(Flow::Return(Null));}
let _=c.method(v_sector_66.get(),S("set"),&[v_chunk_70.get(),v_offset_68.get()])?;
}}let _={let old=v_offset_68.get();let new=c.add(old,D(32.0));store(&v_offset_68,new);new};}}
return Ok(Flow::Return({if c.truth(c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyIsValidFlashSector")?,U,&[v_sector_66.get()])?){v_sector_66.get()}else{Null}}));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_err_71=Cell::new(U);store(&v_err_71,caught);{

let _=c.method(c.global("console"),S("warn"),&[S("[BloodyHidClient] flash sector read failed:"),v_err_71.get()])?;
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 274
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stages_73=caps[0];
let v_enabledStageCount_74=caps[1];
let v_activeDpi_75=caps[2];
let v_activeStageIndex_76=caps[3];
let v_pollingHz_77=caps[4];


{
let v_current_80=Cell::new(U);
let v_sector_81=Cell::new(U);
let v_dpiPacket_82=Cell::new(U);
let v_failure_83=Cell::new(U);
let v_failed_84=Cell::new(U);
let v_cleanupErrors_85=Cell::new(U);
store(&v_current_80,c.wait(c.method(this,S("readFlashSector"),&[])?)?);
if c.truth(B(!c.truth(v_current_80.get()))){{

return Err(c.new_(c.global("Error"),&[S("Could not read the Bloody profile sector; refusing to overwrite it")])?);
}}
store(&v_sector_81,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashSector")?,U,&[c.val(v_stages_73),c.val(v_enabledStageCount_74),v_current_80.get()])?);
store(&v_dpiPacket_82,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSetDpi")?,U,&[c.val(v_activeDpi_75),c.val(v_activeStageIndex_76),c.val(v_enabledStageCount_74),c.val(v_pollingHz_77)])?);
store(&v_failure_83,U);
store(&v_failed_84,B(false));
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashUnlock")?,U,&[B(true)])?,D(30.0)])?)?;
{let v_offset_87=Cell::new(U);store(&v_offset_87,D(0.0));'v_loop_86: while c.truth(B(c.cmp(v_offset_87.get(),c.get(v_sector_81.get(),S("length"))?)<0.0)){c.step()?;'v_loop_86_next: {{

let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashChunk")?,U,&[v_offset_87.get(),c.method(v_sector_81.get(),S("subarray"),&[v_offset_87.get(),c.add(v_offset_87.get(),D(32.0))])?,D(224.0)])?,D(20.0)])?)?;
}}let _={let old=v_offset_87.get();let new=c.add(old,D(32.0));store(&v_offset_87,new);new};}}
let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashMagicCommit")?,U,&[D(224.0)])?,D(30.0)])?)?;
let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashReset")?,U,&[])?,D(30.0)])?)?;
let _=c.wait(c.method(this,S("sendStep"),&[v_dpiPacket_82.get(),D(30.0)])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_err_88=Cell::new(U);store(&v_err_88,caught);{

let _={store(&v_failed_84,B(true))};
let _={store(&v_failure_83,v_err_88.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_cleanupErrors_85,c.list(&[]));
{'v_loop_89: for elem in c.items(c.list(&[c.list(&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildFlashUnlock")?,U,&[B(false)])?,D(30.0)]),c.list(&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSaveCommand")?,U,&[])?,D(40.0)])]))?{c.step()?;let v_packet_90=Cell::new(U);
let v_delay_91=Cell::new(U);let v_v_92=elem;store(&v_packet_90,c.get(v_v_92,D(0.0))?);store(&v_delay_91,c.get(v_v_92,D(1.0))?);'v_loop_89_next: {{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendStep"),&[v_packet_90.get(),v_delay_91.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_err_93=Cell::new(U);store(&v_err_93,caught);{

let _=c.method(v_cleanupErrors_85.get(),S("push"),&[v_err_93.get()])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_89;},Flow::Continue=>{break 'v_loop_89_next;}}}
}}}}
if c.truth(v_failed_84.get()){return Err(v_failure_83.get());}
if c.truth(B(c.cmp(c.get(v_cleanupErrors_85.get(),S("length"))?,D(0.0))>0.0)){{

return Err({if c.truth(B(c.eq(c.get(v_cleanupErrors_85.get(),S("length"))?,D(1.0)))){c.get(v_cleanupErrors_85.get(),D(0.0))?}else{c.new_(c.global("AggregateError"),&[v_cleanupErrors_85.get(),S("Bloody flash lock/save cleanup failed")])?}});
}}
}
Ok(U)
}
// BloodyHidClient_writeFlashSector @ 273
fn v_BloodyHidClient_writeFlashSector_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_73=c.slot(U);
let v_enabledStageCount_74=c.slot(U);
let v_activeDpi_75=c.slot(U);
let v_activeStageIndex_76=c.slot(U);
let v_pollingHz_77=c.slot(U);
c.assign(v_stages_73,arg(args,0));
c.assign(v_enabledStageCount_74,arg(args,1));
c.assign(v_activeDpi_75,arg(args,2));
c.assign(v_activeStageIndex_76,arg(args,3));
let v_v_78=arg(args,4);c.assign(v_pollingHz_77,if v_v_78.undef(){D(1000.0)}else{v_v_78});
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_79,true,Some(this),&[v_stages_73,v_enabledStageCount_74,v_activeDpi_75,v_activeStageIndex_76,v_pollingHz_77])])?);
}
Ok(U)
}
// callback @ 331
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stages_95=caps[0];
let v_activeStageIndex_96=caps[1];
let v_base_100=caps[2];
let v_total_98=caps[3];
let v_activeDpi_97=caps[4];
let v_pollingHz_99=caps[5];


{

let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSensitivitySet")?,U,&[c.val(v_stages_95),c.val(v_activeStageIndex_96),c.val(v_base_100),c.val(v_total_98)])?,D(30.0)])?)?;
let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSetDpi")?,U,&[c.val(v_activeDpi_97),c.val(v_activeStageIndex_96),c.val(v_total_98),c.val(v_pollingHz_99)])?,D(30.0)])?)?;
let _=c.wait(c.method(this,S("sendStep"),&[c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSaveCommand")?,U,&[])?,D(30.0)])?)?;
}
Ok(U)
}
// BloodyHidClient_writeLegacy @ 329
fn v_BloodyHidClient_writeLegacy_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_95=c.slot(U);
let v_activeStageIndex_96=c.slot(U);
let v_activeDpi_97=c.slot(U);
let v_total_98=c.slot(U);
let v_pollingHz_99=c.slot(U);
c.assign(v_stages_95,arg(args,0));
c.assign(v_activeStageIndex_96,arg(args,1));
c.assign(v_activeDpi_97,arg(args,2));
c.assign(v_total_98,arg(args,3));
c.assign(v_pollingHz_99,arg(args,4));
{
let v_base_100=c.slot(U);
c.assign(v_base_100,c.get(this,S("lastSensRaw"))?);
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_101,true,Some(this),&[v_stages_95,v_activeStageIndex_96,v_base_100,v_total_98,v_activeDpi_97,v_pollingHz_99])])?);
}
Ok(U)
}
// BloodyHidClient_persist @ 341
fn v_BloodyHidClient_persist_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_103=Cell::new(U);
let v_activeStageIndex_104=Cell::new(U);
let v_activeDpi_105=Cell::new(U);
let v_total_106=Cell::new(U);
store(&v_stages_103,arg(args,0));
store(&v_activeStageIndex_104,arg(args,1));
store(&v_activeDpi_105,arg(args,2));
store(&v_total_106,arg(args,3));
{
let v_pollingHz_107=Cell::new(U);
store(&v_pollingHz_107,{let left='v_opt_108: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_108 U;}optional},S("pollingRateHz"))?};if left.nil(){D(1000.0)}else{left}});
return Ok({if c.truth(c.get(this,S("lastSensRaw"))?){c.method(this,S("writeLegacy"),&[v_stages_103.get(),v_activeStageIndex_104.get(),v_activeDpi_105.get(),v_total_106.get(),v_pollingHz_107.get()])?}else{c.method(this,S("writeFlashSector"),&[v_stages_103.get(),v_total_106.get(),v_activeDpi_105.get(),v_activeStageIndex_104.get(),v_pollingHz_107.get()])?}});
}
Ok(U)
}
// callback @ 354
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_110=caps[0];


Ok(c.method(this,S("applyActiveDpiStage"),&[c.val(v_stage_110)])?)
}
// BloodyHidClient_setActiveDpiStage @ 353
fn v_BloodyHidClient_setActiveDpiStage_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_110=c.slot(U);
c.assign(v_stage_110,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_111,false,Some(this),&[v_stage_110])])?);
}
Ok(U)
}
// BloodyHidClient_applyActiveDpiStage @ 356
fn v_BloodyHidClient_applyActiveDpiStage_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_113=Cell::new(U);
store(&v_stage_113,arg(args,0));
{
let v_total_114=Cell::new(U);
let v_dpi_115=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("requireStagesKnown"),&[])?;
store(&v_total_114,c.get(this,S("enabledStageCount"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_113.get()])?));if !c.truth(left){B(c.cmp(v_stage_113.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_113.get(),v_total_114.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Stage "),v_stage_113.get(),S(" is outside valid range 0.."),D(c.num(v_total_114.get())-c.num(D(1.0))),S("")])])?);
}}
store(&v_dpi_115,c.get(c.get(this,S("stagePool"))?,v_stage_113.get())?);
let _=c.wait(c.method(this,S("persist"),&[c.get(this,S("stagePool"))?,v_stage_113.get(),v_dpi_115.get(),v_total_114.get()])?)?;
let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,v_stage_113.get())?};
let _={let obj=this;let key=S("activeDpi");c.set(obj,key,v_dpi_115.get())?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=c.get(this,S("lastStatus"))?;let key=S("activeDpiStage");c.set(obj,key,v_stage_113.get())?};
let _={let obj=c.get(this,S("lastStatus"))?;let key=S("dpi");c.set(obj,key,v_dpi_115.get())?};
}}
return Ok(v_stage_113.get());
}
Ok(U)
}
// callback @ 381
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_117=caps[0];
let v_dpi_118=caps[1];


Ok(c.method(this,S("applyDpiStageValue"),&[c.val(v_stage_117),c.val(v_dpi_118)])?)
}
// BloodyHidClient_setDpiStageValue @ 380
fn v_BloodyHidClient_setDpiStageValue_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_117=c.slot(U);
let v_dpi_118=c.slot(U);
c.assign(v_stage_117,arg(args,0));
c.assign(v_dpi_118,arg(args,1));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_119,false,Some(this),&[v_stage_117,v_dpi_118])])?);
}
Ok(U)
}
// BloodyHidClient_applyDpiStageValue @ 383
fn v_BloodyHidClient_applyDpiStageValue_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_121=Cell::new(U);
let v_dpi_122=Cell::new(U);
store(&v_stage_121,arg(args,0));
store(&v_dpi_122,arg(args,1));
{
let v_nextPool_123=Cell::new(U);
let v_total_124=Cell::new(U);
let v_isActive_125=Cell::new(U);
let v_activeDpi_126=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyValidateDpi")?,U,&[v_dpi_122.get()])?;
let _=c.method(this,S("requireStagesKnown"),&[])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_121.get()])?));if !c.truth(left){B(c.cmp(v_stage_121.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_121.get(),c.get(c.get(this,S("stagePool"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Stage "),v_stage_121.get(),S(" is outside supported 0.."),D(c.num(c.get(c.get(this,S("stagePool"))?,S("length"))?)-c.num(D(1.0))),S("")])])?);
}}
store(&v_nextPool_123,c.list(&{let mut v_v_127=Vec::new();v_v_127.extend(c.items(c.get(this,S("stagePool"))?)?);v_v_127}));
let _={let obj=v_nextPool_123.get();let key=v_stage_121.get();c.set(obj,key,v_dpi_122.get())?};
store(&v_total_124,c.get(this,S("enabledStageCount"))?);
store(&v_isActive_125,B(c.eq(v_stage_121.get(),c.get(this,S("activeStageIndex"))?)));
store(&v_activeDpi_126,{if c.truth(v_isActive_125.get()){v_dpi_122.get()}else{{let left=c.get(this,S("activeDpi"))?;if left.nil(){c.get(v_nextPool_123.get(),c.get(this,S("activeStageIndex"))?)?}else{left}}}});
let _=c.wait(c.method(this,S("persist"),&[v_nextPool_123.get(),c.get(this,S("activeStageIndex"))?,v_activeDpi_126.get(),v_total_124.get()])?)?;
let _={let obj=this;let key=S("stagePool");c.set(obj,key,v_nextPool_123.get())?};
let _={let obj=this;let key=S("currentStages");c.set(obj,key,c.method(v_nextPool_123.get(),S("slice"),&[D(0.0),v_total_124.get()])?)?};
if c.truth(v_isActive_125.get()){let _={let obj=this;let key=S("activeDpi");c.set(obj,key,v_dpi_122.get())?};}
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=c.get(this,S("lastStatus"))?;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_128=Vec::new();v_v_128.extend(c.items(c.get(this,S("currentStages"))?)?);v_v_128}))?};
if c.truth(v_isActive_125.get()){let _={let obj=c.get(this,S("lastStatus"))?;let key=S("dpi");c.set(obj,key,v_dpi_122.get())?};}
}}
return Ok(v_dpi_122.get());
}
Ok(U)
}
// callback @ 414
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_130=caps[0];


Ok(c.method(this,S("applyDpiStageCount"),&[c.val(v_count_130)])?)
}
// BloodyHidClient_setDpiStageCount @ 413
fn v_BloodyHidClient_setDpiStageCount_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_130=c.slot(U);
c.assign(v_count_130,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_131,false,Some(this),&[v_count_130])])?);
}
Ok(U)
}
// BloodyHidClient_applyDpiStageCount @ 416
fn v_BloodyHidClient_applyDpiStageCount_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_133=Cell::new(U);
store(&v_count_133,arg(args,0));
{
let v_clamped_134=Cell::new(U);
let v_activeStageIndex_135=Cell::new(U);
let v_activeDpi_136=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.method(this,S("requireStagesKnown"),&[])?;
store(&v_clamped_134,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(5.0),c.method(c.global("Math"),S("round"),&[v_count_133.get()])?])?])?);
if c.truth(B(c.cmp(v_clamped_134.get(),c.get(c.get(this,S("stagePool"))?,S("length"))?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Stage count "),v_clamped_134.get(),S(" exceeds the "),c.get(c.get(this,S("stagePool"))?,S("length"))?,S(" stages known from the device")])])?);
}}
store(&v_activeStageIndex_135,c.method(c.global("Math"),S("min"),&[c.get(this,S("activeStageIndex"))?,D(c.num(v_clamped_134.get())-c.num(D(1.0)))])?);
store(&v_activeDpi_136,c.get(c.get(this,S("stagePool"))?,v_activeStageIndex_135.get())?);
let _=c.wait(c.method(this,S("persist"),&[c.get(this,S("stagePool"))?,v_activeStageIndex_135.get(),v_activeDpi_136.get(),v_clamped_134.get()])?)?;
let _={let obj=this;let key=S("enabledStageCount");c.set(obj,key,v_clamped_134.get())?};
let _={let obj=this;let key=S("currentStages");c.set(obj,key,c.method(c.get(this,S("stagePool"))?,S("slice"),&[D(0.0),v_clamped_134.get()])?)?};
let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,v_activeStageIndex_135.get())?};
let _={let obj=this;let key=S("activeDpi");c.set(obj,key,v_activeDpi_136.get())?};
if c.truth(c.get(this,S("lastStatus"))?){{

let _={let obj=c.get(this,S("lastStatus"))?;let key=S("dpiStages");c.set(obj,key,c.list(&{let mut v_v_137=Vec::new();v_v_137.extend(c.items(c.get(this,S("currentStages"))?)?);v_v_137}))?};
let _={let obj=c.get(this,S("lastStatus"))?;let key=S("activeDpiStage");c.set(obj,key,v_activeStageIndex_135.get())?};
let _={let obj=c.get(this,S("lastStatus"))?;let key=S("dpi");c.set(obj,key,v_activeDpi_136.get())?};
}}
return Ok(v_clamped_134.get());
}
Ok(U)
}
// callback @ 444
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_139=caps[0];


Ok(c.method(this,S("applyDpiStageValue"),&[c.get(this,S("activeStageIndex"))?,c.val(v_dpi_139)])?)
}
// BloodyHidClient_setDpi @ 443
fn v_BloodyHidClient_setDpi_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_139=c.slot(U);
c.assign(v_dpi_139,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_140,false,Some(this),&[v_dpi_139])])?);
}
Ok(U)
}
// BloodyHidClient_setPollingRate @ 452
fn v_BloodyHidClient_setPollingRate_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_142=Cell::new(U);
store(&v_rate_142,arg(args,0));
{

return Ok({let left='v_opt_143: {c.get({let optional=c.get(this,S("lastStatus"))?;if optional.nil(){break 'v_opt_143 U;}optional},S("pollingRateHz"))?};if left.nil(){v_rate_142.get()}else{left}});
}
Ok(U)
}
// callback @ 464
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_level_145=caps[0];


{
let v_packet_147=Cell::new(U);
store(&v_packet_147,c.call(c.load("m_bloody_index",super::m_bloody_index::init,"bloodyBuildSetBacklight")?,U,&[c.val(v_level_145)])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?,c.method(this,S("fitBuffer"),&[v_packet_147.get()])?])?)?;
return Ok(c.val(v_level_145));
}
Ok(U)
}
// BloodyHidClient_setBacklight @ 462
fn v_BloodyHidClient_setBacklight_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_145=c.slot(U);
c.assign(v_level_145,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_146,true,Some(this),&[v_level_145])])?);
}
Ok(U)
}
// callback @ 481
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_154=Cell::new(U);
store(&v_resolve_154,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_154.get(),D(50.0)])?)
}
// callback @ 477
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_149=caps[0];


{

{let result=match (||->Result<Flow,V>{{
let v_view_151=Cell::new(U);
let v_bytes_152=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?,c.method(this,S("fitBuffer"),&[c.val(v_request_149)])?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_153,false,Some(this),&[])])?)?;
store(&v_view_151,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?])?)?);
store(&v_bytes_152,c.new_(c.global("Uint8Array"),&[c.get(v_view_151.get(),S("buffer"))?,c.get(v_view_151.get(),S("byteOffset"))?,c.get(v_view_151.get(),S("byteLength"))?])?);
if c.truth({let left=B(c.cmp(c.get(v_bytes_152.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_bytes_152.get(),D(0.0))?,c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_REPORT_ID")?))}else{left}}){{

return Ok(Flow::Return(c.method(v_bytes_152.get(),S("subarray"),&[D(1.0)])?));
}}
return Ok(Flow::Return(v_bytes_152.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_err_155=Cell::new(U);store(&v_err_155,caught);{

let _=c.method(c.global("console"),S("warn"),&[S("[BloodyHidClient] query failed:"),v_err_155.get()])?;
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// BloodyHidClient_query @ 476
fn v_BloodyHidClient_query_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_149=c.slot(U);
c.assign(v_request_149,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_150,true,Some(this),&[v_request_149])])?);
}
Ok(U)
}
// BloodyHidClient_fields @ 0
fn v_BloodyHidClient_fields_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("mutations");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastSensRaw");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("activeDpi");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("activeStageIndex");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("stagePool");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("enabledStageCount");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("currentStages");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("stagesKnown");c.set(obj,key,B(false))?};
}
Ok(U)
}
