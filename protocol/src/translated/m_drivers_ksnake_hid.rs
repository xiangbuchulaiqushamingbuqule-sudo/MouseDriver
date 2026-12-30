// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ksnake/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ksnake_hid","sleep",c.func(v_sleep_1,false,None,&[]));
c.define("m_drivers_ksnake_hid","copyDataView",c.func(v_copyDataView_5,false,None,&[]));
c.define("m_drivers_ksnake_hid","equalBinding",c.func(v_equalBinding_7,false,None,&[]));
c.define("m_drivers_ksnake_hid","equalKeyMaps",c.func(v_equalKeyMaps_10,false,None,&[]));
c.define("m_drivers_ksnake_hid","REPLY_TIMEOUT_MS",D(800.0));
c.define("m_drivers_ksnake_hid","SETTLE_AFTER_WRITE_MS",D(250.0));
c.define("m_drivers_ksnake_hid","KsnakeTimeoutError",{let class=c.class("KsnakeTimeoutError",c.global("Error"),U,c.func(v_KsnakeTimeoutError_constructor_16,false,None,&[]),&[]);class});
c.define("m_drivers_ksnake_hid","KsnakeHidClient",{let class=c.class("KsnakeHidClient",U,c.func(v_KsnakeHidClient_fields_282,false,None,&[]),c.func(v_KsnakeHidClient_constructor_17,false,None,&[]),&[(true,false,"isSupported",c.func(v_KsnakeHidClient_isSupported_21,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_KsnakeHidClient_supportedPollingRates_28,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_KsnakeHidClient_getDpiOptions_30,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_KsnakeHidClient_getSleepOptions_34,false,None,&[])),
(false,false,"open",c.func(v_KsnakeHidClient_open_36,true,None,&[])),
(false,false,"close",c.func(v_KsnakeHidClient_close_37,true,None,&[])),
(false,false,"run",c.func(v_KsnakeHidClient_run_38,true,None,&[])),
(false,false,"exchange",c.func(v_KsnakeHidClient_exchange_42,true,None,&[])),
(false,false,"exchangeNow",c.func(v_KsnakeHidClient_exchangeNow_48,true,None,&[])),
(false,false,"macroReadReportId",c.func(v_KsnakeHidClient_macroReadReportId_63,false,None,&[])),
(false,false,"exchangeRetrying",c.func(v_KsnakeHidClient_exchangeRetrying_70,true,None,&[])),
(false,false,"readBackConfig",c.func(v_KsnakeHidClient_readBackConfig_77,true,None,&[])),
(false,false,"readValidated",c.func(v_KsnakeHidClient_readValidated_84,true,None,&[])),
(false,false,"readStatus",c.func(v_KsnakeHidClient_readStatus_94,true,None,&[])),
(false,false,"setDpi",c.func(v_KsnakeHidClient_setDpi_137,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_KsnakeHidClient_setActiveDpiStage_149,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_KsnakeHidClient_setDpiStageValue_158,true,None,&[])),
(false,false,"getKeys",c.func(v_KsnakeHidClient_getKeys_170,true,None,&[])),
(false,false,"getMacroData",c.func(v_KsnakeHidClient_getMacroData_179,true,None,&[])),
(false,false,"getMacros",c.func(v_KsnakeHidClient_getMacros_189,true,None,&[])),
(false,false,"setMacroData",c.func(v_KsnakeHidClient_setMacroData_191,true,None,&[])),
(false,false,"setMacros",c.func(v_KsnakeHidClient_setMacros_197,true,None,&[])),
(false,false,"setKeys",c.func(v_KsnakeHidClient_setKeys_199,true,None,&[])),
(false,false,"readBackKeys",c.func(v_KsnakeHidClient_readBackKeys_215,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_KsnakeHidClient_setButtonMapping_222,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_KsnakeHidClient_setLiftOffDistance_232,true,None,&[])),
(false,false,"setPollingRate",c.func(v_KsnakeHidClient_setPollingRate_241,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_KsnakeHidClient_setSleepTimeout_250,true,None,&[])),
(false,false,"setScrollDirection",c.func(v_KsnakeHidClient_setScrollDirection_260,true,None,&[])),
(false,false,"setLighting",c.func(v_KsnakeHidClient_setLighting_271,true,None,&[]))]);class});
Ok(U)
}
// callback @ 14
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// sleep @ 13
fn v_sleep_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// copyDataView @ 534
fn v_copyDataView_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_6=Cell::new(U);
store(&v_view_6,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_6.get(),S("buffer"))?,S("slice"),&[c.get(v_view_6.get(),S("byteOffset"))?,c.add(c.get(v_view_6.get(),S("byteOffset"))?,c.get(v_view_6.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// equalBinding @ 537
fn v_equalBinding_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_8=Cell::new(U);
let v_b_9=Cell::new(U);
store(&v_a_8,arg(args,0));
store(&v_b_9,arg(args,1));
{

return Ok({let left={let left={let left={let left=B(!c.eq(v_a_8.get(),U));if c.truth(left){B(c.eq(c.get(v_a_8.get(),S("type"))?,c.get(v_b_9.get(),S("type"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_8.get(),S("code1"))?,c.get(v_b_9.get(),S("code1"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_8.get(),S("code2"))?,c.get(v_b_9.get(),S("code2"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_8.get(),S("code3"))?,c.get(v_b_9.get(),S("code3"))?))}else{left}});
}
Ok(U)
}
// callback @ 541
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_b_12=caps[0];
let v_key_14=Cell::new(U);
let v_index_15=Cell::new(U);
store(&v_key_14,arg(args,0));
store(&v_index_15,arg(args,1));
Ok(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"equalBinding")?,U,&[v_key_14.get(),c.get(c.val(v_b_12),v_index_15.get())?])?)
}
// equalKeyMaps @ 540
fn v_equalKeyMaps_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_11=Cell::new(U);
let v_b_12=c.slot(U);
store(&v_a_11,arg(args,0));
c.assign(v_b_12,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_a_11.get(),S("length"))?,c.get(c.val(v_b_12),S("length"))?));if c.truth(left){c.method(v_a_11.get(),S("every"),&[c.func(v_callback_13,false,Some(this),&[v_b_12])])?}else{left}});
}
Ok(U)
}
// KsnakeTimeoutError_constructor @ 8
fn v_KsnakeTimeoutError_constructor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.base(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeTimeoutError")?,this,&[S("The mouse did not answer — it may be asleep or out of range.")])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("KsnakeTimeoutError"))?};
}
Ok(U)
}
// KsnakeHidClient_constructor @ 36
fn v_KsnakeHidClient_constructor_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
let v_options_19=Cell::new(U);
store(&v_device_18,arg(args,0));
let v_v_20=arg(args,1);store(&v_options_19,if v_v_20.undef(){c.obj(&[])}else{v_v_20});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_18.get())?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,{let left=c.get(v_options_19.get(),S("replyTimeoutMs"))?;if left.nil(){c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"REPLY_TIMEOUT_MS")?}else{left}})?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,{let left=c.get(v_options_19.get(),S("settleAfterWriteMs"))?;if left.nil(){c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"SETTLE_AFTER_WRITE_MS")?}else{left}})?};
}
Ok(U)
}
// callback @ 46
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_23=caps[0];
let v_c_27=Cell::new(U);
store(&v_c_27,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_c_27.get(),S("usagePage"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_c_27.get(),S("usage"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_USAGE")?))}else{left}};if !c.truth(left){c.call(c.val(v_search_23),U,&[c.get(v_c_27.get(),S("children"))?])?}else{left}})
}
// callback @ 46
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_23=caps[0];
let v_list_25=Cell::new(U);
store(&v_list_25,arg(args,0));
Ok(c.method(v_list_25.get(),S("some"),&[c.func(v_callback_26,false,Some(this),&[v_search_23])])?)
}
// KsnakeHidClient_isSupported @ 41
fn v_KsnakeHidClient_isSupported_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_22=Cell::new(U);
store(&v_device_22,arg(args,0));
{
let v_search_23=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_22.get(),S("productId"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_PRODUCT_ID")?))){return Ok(B(false));}
if c.truth({let left=B(!c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("ksnakeUsb"))?));if c.truth(left){B(!c.eq(c.get(v_device_22.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("ksnakeDongle"))?))}else{left}}){return Ok(B(false));}
c.assign(v_search_23,c.func(v_callback_24,false,Some(this),&[v_search_23]));
return Ok(c.call(c.val(v_search_23),U,&[c.get(v_device_22.get(),S("collections"))?])?);
}
Ok(U)
}
// KsnakeHidClient_supportedPollingRates @ 49
fn v_KsnakeHidClient_supportedPollingRates_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_29=Vec::new();v_v_29.extend(c.items(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_POLLING_RATES")?)?);v_v_29}));
}
Ok(U)
}
// KsnakeHidClient_getDpiOptions @ 52
fn v_KsnakeHidClient_getDpiOptions_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_31=Cell::new(U);
store(&v_options_31,c.list(&[]));
{let v_dpi_33=Cell::new(U);store(&v_dpi_33,D(200.0));'v_loop_32: while c.truth(B(c.cmp(v_dpi_33.get(),D(12000.0))<=0.0)){c.step()?;'v_loop_32_next: {let _=c.method(v_options_31.get(),S("push"),&[v_dpi_33.get()])?;}let _={let old=v_dpi_33.get();let new=c.add(old,D(100.0));store(&v_dpi_33,new);new};}}
return Ok(v_options_31.get());
}
Ok(U)
}
// KsnakeHidClient_getSleepOptions @ 59
fn v_KsnakeHidClient_getSleepOptions_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_SLEEP_OPTIONS")?)?);v_v_35}));
}
Ok(U)
}
// KsnakeHidClient_open @ 62
fn v_KsnakeHidClient_open_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// KsnakeHidClient_close @ 66
fn v_KsnakeHidClient_close_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 72
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// KsnakeHidClient_run @ 70
fn v_KsnakeHidClient_run_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_39=Cell::new(U);
store(&v_task_39,arg(args,0));
{
let v_started_40=Cell::new(U);
store(&v_started_40,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_39.get(),v_task_39.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_40.get(),S("catch"),&[c.func(v_callback_41,false,Some(this),&[])])?)?};
return Ok(v_started_40.get());
}
Ok(U)
}
// callback @ 77
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_43=caps[0];
let v_reportId_44=caps[1];
let v_timeoutMs_46=caps[2];


Ok(c.method(this,S("exchangeNow"),&[c.val(v_body_43),c.val(v_reportId_44),c.val(v_timeoutMs_46)])?)
}
// KsnakeHidClient_exchange @ 75
fn v_KsnakeHidClient_exchange_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_43=c.slot(U);
let v_reportId_44=c.slot(U);
c.assign(v_body_43,arg(args,0));
let v_v_45=arg(args,1);c.assign(v_reportId_44,if v_v_45.undef(){c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_ID")?}else{v_v_45});
{
let v_timeoutMs_46=c.slot(U);
c.assign(v_timeoutMs_46,c.get(this,S("replyTimeoutMs"))?);
return Ok(c.method(this,S("run"),&[c.func(v_callback_47,false,Some(this),&[v_body_43,v_reportId_44,v_timeoutMs_46])])?);
}
Ok(U)
}
// callback @ 82
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_57=caps[0];
let v_reject_55=caps[1];


{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_57)])?;
let _=c.call(c.val(v_reject_55),U,&[c.new_(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeTimeoutError")?,&[])?])?;
}
Ok(U)
}
// callback @ 86
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_50=caps[0];
let v_timer_56=caps[1];
let v_listener_57=caps[2];
let v_resolve_54=caps[3];
let v_event_60=Cell::new(U);
store(&v_event_60,arg(args,0));
{

if c.truth({let left=B(c.eq(S(c.typeof_(c.get(v_event_60.get(),S("reportId"))?)),S("number")));if c.truth(left){B(!c.eq(c.get(v_event_60.get(),S("reportId"))?,c.val(v_reportId_50)))}else{left}}){return Ok(U);}
let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_56)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_57)])?;
let _=c.call(c.val(v_resolve_54),U,&[c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"copyDataView")?,U,&[c.get(v_event_60.get(),S("data"))?])?])?;
}
Ok(U)
}
// callback @ 97
fn v_callback_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_56=caps[0];
let v_listener_57=caps[1];
let v_reject_55=caps[2];
let v_error_62=Cell::new(U);
store(&v_error_62,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_56)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_57)])?;
let _=c.call(c.val(v_reject_55),U,&[v_error_62.get()])?;
}
Ok(U)
}
// callback @ 81
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeoutMs_51=caps[0];
let v_reportId_50=caps[1];
let v_body_49=caps[2];
let v_resolve_54=c.slot(U);
let v_reject_55=c.slot(U);
c.assign(v_resolve_54,arg(args,0));
c.assign(v_reject_55,arg(args,1));
{
let v_timer_56=c.slot(U);
let v_listener_57=c.slot(U);
c.assign(v_timer_56,c.call(c.global("setTimeout"),U,&[c.func(v_callback_58,false,Some(this),&[v_listener_57,v_reject_55]),c.val(v_timeoutMs_51)])?);
c.assign(v_listener_57,c.func(v_callback_59,false,Some(this),&[v_reportId_50,v_timer_56,v_listener_57,v_resolve_54]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_57)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.val(v_reportId_50),c.get(c.new_(c.global("Uint8Array"),&[c.method(c.val(v_body_49),S("slice"),&[D(0.0),D(64.0)])?])?,S("buffer"))?])?,S("catch"),&[c.func(v_callback_61,false,Some(this),&[v_timer_56,v_listener_57,v_reject_55])])?;
}
Ok(U)
}
// KsnakeHidClient_exchangeNow @ 79
fn v_KsnakeHidClient_exchangeNow_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_49=c.slot(U);
let v_reportId_50=c.slot(U);
let v_timeoutMs_51=c.slot(U);
c.assign(v_body_49,arg(args,0));
c.assign(v_reportId_50,arg(args,1));
let v_v_52=arg(args,2);c.assign(v_timeoutMs_51,if v_v_52.undef(){c.get(this,S("replyTimeoutMs"))?}else{v_v_52});
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_53,false,Some(this),&[v_timeoutMs_51,v_reportId_50,v_body_49])])?);
}
Ok(U)
}
// callback @ 114
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_67=Cell::new(U);
store(&v_collection_67,arg(args,0));
Ok({let left=c.get(v_collection_67.get(),S("outputReports"))?;if left.nil(){c.list(&[])}else{left}})
}
// callback @ 120
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_69=Cell::new(U);
store(&v_report_69,arg(args,0));
Ok(B(c.eq(c.get(v_report_69.get(),S("reportId"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?)))
}
// KsnakeHidClient_macroReadReportId @ 110
fn v_KsnakeHidClient_macroReadReportId_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_collections_64=Cell::new(U);
let v_outputReports_65=Cell::new(U);
store(&v_collections_64,c.get(c.get(this,S("device"))?,S("collections"))?);
if c.truth(B(!c.truth(v_collections_64.get()))){return Ok(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?);}
store(&v_outputReports_65,c.method(v_collections_64.get(),S("flatMap"),&[c.func(v_callback_66,false,Some(this),&[])])?);
if c.truth(B(c.eq(c.get(v_outputReports_65.get(),S("length"))?,D(0.0)))){return Ok(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?);}
return Ok({if c.truth(c.method(v_outputReports_65.get(),S("some"),&[c.func(v_callback_68,false,Some(this),&[])])?){c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_REPORT_ID")?}else{c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_ID")?}});
}
Ok(U)
}
// KsnakeHidClient_exchangeRetrying @ 125
fn v_KsnakeHidClient_exchangeRetrying_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_71=Cell::new(U);
let v_attempts_72=Cell::new(U);
store(&v_body_71,arg(args,0));
store(&v_attempts_72,arg(args,1));
{
let v_lastError_73=Cell::new(U);
store(&v_lastError_73,Null);
{let v_attempt_75=Cell::new(U);store(&v_attempt_75,D(0.0));'v_loop_74: while c.truth(B(c.cmp(v_attempt_75.get(),v_attempts_72.get())<0.0)){c.step()?;'v_loop_74_next: {{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("exchange"),&[v_body_71.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_76=Cell::new(U);store(&v_error_76,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_76.get(),c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"KsnakeTimeoutError")?))))){return Err(v_error_76.get());}
let _={store(&v_lastError_73,v_error_76.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_74;},Flow::Continue=>{break 'v_loop_74_next;}}}
}}let _={let old=v_attempt_75.get();let new=c.add(old,D(1.0));store(&v_attempt_75,new);old};}}
return Err(v_lastError_73.get());
}
Ok(U)
}
// callback @ 142
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_readBackConfig @ 140
fn v_KsnakeHidClient_readBackConfig_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_78=Cell::new(U);
store(&v_attempts_78,arg(args,0));
{

{let v_attempt_80=Cell::new(U);store(&v_attempt_80,D(0.0));'v_loop_79: while c.truth(B(c.cmp(v_attempt_80.get(),v_attempts_78.get())<0.0)){c.step()?;'v_loop_79_next: {{
let v_reply_81=Cell::new(U);
let v_config_82=Cell::new(U);
store(&v_reply_81,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_83,false,Some(this),&[])])?)?);
store(&v_config_82,{if c.truth(v_reply_81.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_reply_81.get()])?}else{Null}});
if c.truth(v_config_82.get()){return Ok(v_config_82.get());}
}}let _={let old=v_attempt_80.get();let new=c.add(old,D(1.0));store(&v_attempt_80,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 155
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_valid_86=caps[0];
let v_value_90=Cell::new(U);
store(&v_value_90,arg(args,0));
Ok({if c.truth({let left=B(!c.eq(v_value_90.get(),Null));if c.truth(left){c.call(c.val(v_valid_86),U,&[v_value_90.get()])?}else{left}}){v_value_90.get()}else{Null}})
}
// callback @ 155
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 155
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_valid_86=caps[0];
let v_read_85=caps[1];


Ok(c.method(c.method(c.call(c.val(v_read_85),U,&[])?,S("catch"),&[c.func(v_callback_91,false,Some(this),&[])])?,S("then"),&[c.func(v_callback_89,false,Some(this),&[v_valid_86])])?)
}
// callback @ 156
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_attempt_87=caps[0];
let v_value_93=Cell::new(U);
store(&v_value_93,arg(args,0));
Ok({let left=v_value_93.get();if left.nil(){c.call(c.val(v_attempt_87),U,&[])?}else{left}})
}
// KsnakeHidClient_readValidated @ 154
fn v_KsnakeHidClient_readValidated_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_85=c.slot(U);
let v_valid_86=c.slot(U);
c.assign(v_read_85,arg(args,0));
c.assign(v_valid_86,arg(args,1));
{
let v_attempt_87=c.slot(U);
c.assign(v_attempt_87,c.func(v_callback_88,false,Some(this),&[v_valid_86,v_read_85]));
return Ok(c.method(c.call(c.val(v_attempt_87),U,&[])?,S("then"),&[c.func(v_callback_92,false,Some(this),&[v_attempt_87])])?);
}
Ok(U)
}
// callback @ 161
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_114=Cell::new(U);
store(&v_r_114,arg(args,0));
Ok(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_r_114.get()])?)
}
// callback @ 161
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?])?,S("then"),&[c.func(v_callback_113,false,Some(this),&[])])?)
}
// callback @ 161
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_116=Cell::new(U);
store(&v_c_116,arg(args,0));
Ok({let left={let left=B(!c.eq(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodePollingRate")?,U,&[c.get(v_c_116.get(),S("reportRate"))?])?,Null));if c.truth(left){B(c.cmp(c.get(v_c_116.get(),S("dpiIndex"))?,D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_c_116.get(),S("dpiIndex"))?,c.get(c.get(v_c_116.get(),S("stages"))?,S("length"))?)<0.0)}else{left}})
}
// callback @ 162
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_119=Cell::new(U);
store(&v_r_119,arg(args,0));
Ok(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeBattery")?,U,&[v_r_119.get()])?)
}
// callback @ 162
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetBatteryRequest")?,U,&[])?])?,S("then"),&[c.func(v_callback_118,false,Some(this),&[])])?)
}
// callback @ 162
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_121=Cell::new(U);
store(&v_b_121,arg(args,0));
Ok(B(c.cmp(c.get(v_b_121.get(),S("percent"))?,D(100.0))<=0.0))
}
// callback @ 163
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_124=Cell::new(U);
store(&v_r_124,arg(args,0));
Ok(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeVersion")?,U,&[v_r_124.get()])?)
}
// callback @ 163
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetVersionRequest")?,U,&[])?])?,S("then"),&[c.func(v_callback_123,false,Some(this),&[])])?)
}
// callback @ 163
fn v_callback_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_v_126=Cell::new(U);
store(&v_v_126,arg(args,0));
Ok(B(c.cmp(c.get(v_v_126.get(),S("length"))?,D(0.0))>0.0))
}
// callback @ 167
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 241
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_keys_98=caps[0];
let v_name_132=Cell::new(U);
let v_index_133=Cell::new(U);
store(&v_name_132,arg(args,0));
store(&v_index_133,arg(args,1));
{
let v_binding_134=Cell::new(U);
store(&v_binding_134,c.get(c.val(v_keys_98),c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_WIRE_INDICES")?,v_index_133.get())?)?);
return Ok(c.list(&[v_name_132.get(),{if c.truth(v_binding_134.get()){{let left=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeBindingLabel")?,U,&[v_binding_134.get()])?;if left.nil(){c.concat(&[S("Custom ("),c.get(v_binding_134.get(),S("type"))?,S(","),c.get(v_binding_134.get(),S("code1"))?,S(","),c.get(v_binding_134.get(),S("code2"))?,S(","),c.get(v_binding_134.get(),S("code3"))?,S(")")])}else{left}}}else{S("Unknown")}}]));
}
Ok(U)
}
// callback @ 252
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_136=Cell::new(U);
store(&v_action_136,arg(args,0));
Ok(c.get(v_action_136.get(),S("label"))?)
}
// KsnakeHidClient_readStatus @ 158
fn v_KsnakeHidClient_readStatus_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_freshConfig_95=Cell::new(U);
let v_battery_96=Cell::new(U);
let v_version_97=Cell::new(U);
let v_keys_98=c.slot(U);
let v_config_99=Cell::new(U);
let v_stages_100=Cell::new(U);
let v_activeStage_101=Cell::new(U);
let v_dpi_102=Cell::new(U);
let v_pollingRateHz_103=Cell::new(U);
let v_isNoirM2Nex_104=Cell::new(U);
let v_isAj139V2Mc_105=Cell::new(U);
let v_brand_106=Cell::new(U);
let v_firmwareModel_107=Cell::new(U);
let v_model_108=Cell::new(U);
let v_lightingMode_109=Cell::new(U);
let v_liftOffDistance_110=Cell::new(U);
let v_supportedLiftOffDistances_111=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_127=c.wait(c.method(c.global("Promise"),S("all"),&[c.list(&[c.method(this,S("readValidated"),&[c.func(v_callback_112,false,Some(this),&[]),c.func(v_callback_115,false,Some(this),&[])])?,c.method(this,S("readValidated"),&[c.func(v_callback_117,false,Some(this),&[]),c.func(v_callback_120,false,Some(this),&[])])?,c.method(this,S("readValidated"),&[c.func(v_callback_122,false,Some(this),&[]),c.func(v_callback_125,false,Some(this),&[])])?])])?)?;store(&v_freshConfig_95,c.get(v_v_127,D(0.0))?);store(&v_battery_96,c.get(v_v_127,D(1.0))?);store(&v_version_97,c.get(v_v_127,D(2.0))?);
c.assign(v_keys_98,c.wait(c.method(c.method(this,S("getKeys"),&[])?,S("catch"),&[c.func(v_callback_128,false,Some(this),&[])])?)?);
if c.truth(v_freshConfig_95.get()){let _={let obj=this;let key=S("lastGoodConfig");c.set(obj,key,v_freshConfig_95.get())?};}
store(&v_config_99,{let left=v_freshConfig_95.get();if left.nil(){c.get(this,S("lastGoodConfig"))?}else{left}});
store(&v_stages_100,{let left='v_opt_129: {c.get({let optional=v_config_99.get();if optional.nil(){break 'v_opt_129 U;}optional},S("stages"))?};if left.nil(){c.list(&[])}else{left}});
store(&v_activeStage_101,{if c.truth(v_config_99.get()){c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_config_99.get(),S("dpiIndex"))?,D(0.0)])?,c.method(c.global("Math"),S("max"),&[D(c.num(c.get(v_stages_100.get(),S("length"))?)-c.num(D(1.0))),D(0.0)])?])?}else{D(0.0)}});
store(&v_dpi_102,{let left=c.get(v_stages_100.get(),v_activeStage_101.get())?;if left.nil(){D(1600.0)}else{left}});
store(&v_pollingRateHz_103,{if c.truth(v_config_99.get()){{let left=c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodePollingRate")?,U,&[c.get(v_config_99.get(),S("reportRate"))?])?;if left.nil(){D(1000.0)}else{left}}}else{D(1000.0)}});
store(&v_isNoirM2Nex_104,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"isNoirM2NexDevice")?,U,&[c.get(this,S("device"))?])?);
store(&v_isAj139V2Mc_105,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"isAjazzAj139V2McDevice")?,U,&[c.get(this,S("device"))?])?);
store(&v_brand_106,{if c.truth(v_isNoirM2Nex_104.get()){c.load("m_ksnake_index",super::m_ksnake_index::init,"NOIR_M2_NEX_BRAND")?}else{{if c.truth(v_isAj139V2Mc_105.get()){c.load("m_ksnake_index",super::m_ksnake_index::init,"AJAZZ_AJ139_V2_MC_BRAND")?}else{S("K-snake")}}}});
store(&v_firmwareModel_107,{if c.truth(v_isNoirM2Nex_104.get()){c.load("m_ksnake_index",super::m_ksnake_index::init,"NOIR_M2_NEX_MODEL")?}else{{if c.truth(v_isAj139V2Mc_105.get()){c.load("m_ksnake_index",super::m_ksnake_index::init,"AJAZZ_AJ139_V2_MC_MODEL")?}else{S("X11")}}}});
store(&v_model_108,{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){{if c.truth(v_isNoirM2Nex_104.get()){c.load("m_ksnake_index",super::m_ksnake_index::init,"NOIR_M2_NEX_MODEL")?}else{S("K-snake X11")}}}else{left}});
store(&v_lightingMode_109,{if c.truth(v_config_99.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeLightMode")?,U,&[c.get(v_config_99.get(),S("lightMode"))?])?}else{Null}});
store(&v_liftOffDistance_110,{if c.truth(v_config_99.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeLiftOff")?,U,&[c.get(v_config_99.get(),S("lodValue"))?])?}else{Null}});
store(&v_supportedLiftOffDistances_111,{if c.truth(v_liftOffDistance_110.get()){c.list(&[S("Low"),S("High")])}else{c.list(&[])}});
return Ok(c.obj(&[(S("brand"),v_brand_106.get()),
(S("name"),v_model_108.get()),
(S("ui"),c.obj(&[(S("family"),S("ksnake")),
(S("settingsReady"),B(!c.eq(v_config_99.get(),Null))),
(S("showAdvancedSection"),B(!c.eq(c.val(v_keys_98),Null))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),v_model_108.get()),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),D(6.0)),
(S("countEditable"),B(false)),
(S("minDpi"),D(200.0)),
(S("maxDpi"),D(12000.0)),
(S("stepDpi"),D(100.0))]))])),
(S("batteryPercent"),{if c.truth(v_battery_96.get()){c.method(c.global("Math"),S("min"),&[c.get(v_battery_96.get(),S("percent"))?,D(100.0)])?}else{Null}}),
(S("batteryState"),{if c.truth(v_battery_96.get()){{if c.truth(B(!c.eq(c.get(v_battery_96.get(),S("charging"))?,D(0.0)))){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),v_dpi_102.get()),
(S("dpiStages"),{if c.truth(c.get(v_stages_100.get(),S("length"))?){v_stages_100.get()}else{U}}),
(S("activeDpiStage"),{if c.truth(c.get(v_stages_100.get(),S("length"))?){v_activeStage_101.get()}else{U}}),
(S("pollingRateHz"),v_pollingRateHz_103.get()),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_USB_VENDOR_ID")?))){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_USB_VENDOR_ID")?))){S("Wired USB")}else{S("2.4 GHz receiver")}}),
(S("liftOffDistance"),v_liftOffDistance_110.get()),
(S("supportedLiftOffDistances"),v_supportedLiftOffDistances_111.get()),
(S("sleepTimeout"),{if c.truth({let left=v_config_99.get();if c.truth(left){B(c.cmp(c.get(v_config_99.get(),S("sleepLight"))?,D(0.0))>0.0)}else{left}}){D(c.num(c.get(v_config_99.get(),S("sleepLight"))?)*c.num(D(60.0)))}else{Null}}),
(S("scrollDirection"),{if c.truth(v_config_99.get()){{if c.truth(B(c.eq(c.get(v_config_99.get(),S("scrollFlag"))?,D(1.0)))){S("Reverse")}else{S("Forward")}}}else{Null}}),
(S("lighting"),{if c.truth(v_lightingMode_109.get()){c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&{let mut v_v_130=Vec::new();v_v_130.extend(c.items(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_LIGHT_MODE_LABELS")?)?);v_v_130})),
(S("mode"),v_lightingMode_109.get()),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)])}else{U}}),
(S("buttonMappings"),{if c.truth(c.val(v_keys_98)){c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_131,false,Some(this),&[v_keys_98])])?])?}else{U}}),
(S("buttonOptions"),c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_135,false,Some(this),&[])])?),
(S("firmware"),{if c.truth(v_version_97.get()){c.list(&[c.add(c.add(v_firmwareModel_107.get(),S(" ")),v_version_97.get())])}else{c.list(&[v_model_108.get()])}})]));
}
Ok(U)
}
// callback @ 260
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setDpi @ 256
fn v_KsnakeHidClient_setDpi_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_138=Cell::new(U);
store(&v_dpi_138,arg(args,0));
{
let v_raw_139=Cell::new(U);
let v_config_140=Cell::new(U);
let v_stages_141=Cell::new(U);
let v_index_142=Cell::new(U);
let v_confirmed_143=Cell::new(U);
let v_got_144=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeIsValidDpi")?,U,&[v_dpi_138.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between 200 and 12000 for the K-snake X11 (got "),v_dpi_138.get(),S(").")])])?);
}}
store(&v_raw_139,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_145,false,Some(this),&[])])?)?);
store(&v_config_140,{if c.truth(v_raw_139.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_139.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_140.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
store(&v_stages_141,c.list(&{let mut v_v_146=Vec::new();v_v_146.extend(c.items(c.get(v_config_140.get(),S("stages"))?)?);v_v_146}));
store(&v_index_142,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_config_140.get(),S("dpiIndex"))?,D(0.0)])?,D(c.num(c.get(v_stages_141.get(),S("length"))?)-c.num(D(1.0)))])?);
let _={let obj=v_stages_141.get();let key=v_index_142.get();c.set(obj,key,v_dpi_138.get())?};
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_147=c.obj(&[]);c.copy(v_obj_147,v_config_140.get())?;
c.set(v_obj_147,S("stages"),v_stages_141.get())?;v_obj_147}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_143,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
store(&v_got_144,'v_opt_148: {c.get(c.get({let optional=v_confirmed_143.get();if optional.nil(){break 'v_opt_148 U;}optional},S("stages"))?,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(v_confirmed_143.get(),S("dpiIndex"))?,D(0.0)])?,D(c.num(c.get(c.get(v_confirmed_143.get(),S("stages"))?,S("length"))?)-c.num(D(1.0)))])?)?});
if c.truth(B(!c.eq(v_got_144.get(),v_dpi_138.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_got_144.get();if left.nil(){S("?")}else{left}},S(" DPI instead of "),v_dpi_138.get(),S(".")])])?);}
return Ok(v_dpi_138.get());
}
Ok(U)
}
// callback @ 276
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setActiveDpiStage @ 275
fn v_KsnakeHidClient_setActiveDpiStage_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_150=Cell::new(U);
store(&v_stage_150,arg(args,0));
{
let v_raw_151=Cell::new(U);
let v_config_152=Cell::new(U);
let v_confirmed_153=Cell::new(U);
store(&v_raw_151,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_154,false,Some(this),&[])])?)?);
store(&v_config_152,{if c.truth(v_raw_151.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_151.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_152.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_150.get()])?));if !c.truth(left){B(c.cmp(v_stage_150.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_150.get(),c.get(c.get(v_config_152.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(c.get(v_config_152.get(),S("stages"))?,S("length"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_155=c.obj(&[]);c.copy(v_obj_155,v_config_152.get())?;
c.set(v_obj_155,S("dpiIndex"),v_stage_150.get())?;v_obj_155}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_153,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
if c.truth(B(!c.eq('v_opt_156: {c.get({let optional=v_confirmed_153.get();if optional.nil(){break 'v_opt_156 U;}optional},S("dpiIndex"))?},v_stage_150.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add({let left='v_opt_157: {c.get({let optional=v_confirmed_153.get();if optional.nil(){break 'v_opt_157 U;}optional},S("dpiIndex"))?};if left.nil(){D(0.0)}else{left}},D(1.0)),S(" instead of "),c.add(v_stage_150.get(),D(1.0)),S(".")])])?);
}}
return Ok(v_stage_150.get());
}
Ok(U)
}
// callback @ 295
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setDpiStageValue @ 291
fn v_KsnakeHidClient_setDpiStageValue_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_159=Cell::new(U);
let v_dpi_160=Cell::new(U);
store(&v_stage_159,arg(args,0));
store(&v_dpi_160,arg(args,1));
{
let v_raw_161=Cell::new(U);
let v_config_162=Cell::new(U);
let v_stages_163=Cell::new(U);
let v_confirmed_164=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeIsValidDpi")?,U,&[v_dpi_160.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between 200 and 12000 for the K-snake X11 (got "),v_dpi_160.get(),S(").")])])?);
}}
store(&v_raw_161,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_165,false,Some(this),&[])])?)?);
store(&v_config_162,{if c.truth(v_raw_161.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_161.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_162.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_159.get()])?));if !c.truth(left){B(c.cmp(v_stage_159.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_159.get(),c.get(c.get(v_config_162.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(c.get(v_config_162.get(),S("stages"))?,S("length"))?,S(".")])])?);
}}
store(&v_stages_163,c.list(&{let mut v_v_166=Vec::new();v_v_166.extend(c.items(c.get(v_config_162.get(),S("stages"))?)?);v_v_166}));
let _={let obj=v_stages_163.get();let key=v_stage_159.get();c.set(obj,key,v_dpi_160.get())?};
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_167=c.obj(&[]);c.copy(v_obj_167,v_config_162.get())?;
c.set(v_obj_167,S("stages"),v_stages_163.get())?;v_obj_167}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_164,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
if c.truth(B(!c.eq('v_opt_168: {c.get(c.get({let optional=v_confirmed_164.get();if optional.nil(){break 'v_opt_168 U;}optional},S("stages"))?,v_stage_159.get())?},v_dpi_160.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left='v_opt_169: {c.get(c.get({let optional=v_confirmed_164.get();if optional.nil(){break 'v_opt_169 U;}optional},S("stages"))?,v_stage_159.get())?};if left.nil(){S("?")}else{left}},S(" DPI instead of "),v_dpi_160.get(),S(".")])])?);
}}
return Ok(v_dpi_160.get());
}
Ok(U)
}
// callback @ 318
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 322
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_keys_175=caps[0];
let v_prev_178=Cell::new(U);
store(&v_prev_178,arg(args,0));
Ok(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"equalKeyMaps")?,U,&[v_prev_178.get(),c.val(v_keys_175)])?)
}
// KsnakeHidClient_getKeys @ 313
fn v_KsnakeHidClient_getKeys_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_seen_171=Cell::new(U);
store(&v_seen_171,c.list(&[]));
{let v_attempt_173=Cell::new(U);store(&v_attempt_173,D(0.0));'v_loop_172: while c.truth(B(c.cmp(v_attempt_173.get(),D(5.0))<0.0)){c.step()?;'v_loop_172_next: {{
let v_reply_174=Cell::new(U);
let v_keys_175=c.slot(U);
store(&v_reply_174,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetKeysRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_176,false,Some(this),&[])])?)?);
c.assign(v_keys_175,{if c.truth(v_reply_174.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeKeys")?,U,&[v_reply_174.get()])?}else{Null}});
if c.truth({let left=B(!c.truth(c.val(v_keys_175)));if !c.truth(left){B(!c.truth(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeKeysLookPlausible")?,U,&[c.val(v_keys_175)])?))}else{left}}){break 'v_loop_172_next;}
if c.truth(c.method(v_seen_171.get(),S("some"),&[c.func(v_callback_177,false,Some(this),&[v_keys_175])])?){return Ok(c.val(v_keys_175));}
let _=c.method(v_seen_171.get(),S("push"),&[c.val(v_keys_175)])?;
}}let _={let old=v_attempt_173.get();let new=c.add(old,D(1.0));store(&v_attempt_173,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 334
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_181=Cell::new(U);
let v_reportId_182=Cell::new(U);
store(&v_data_181,c.new_(c.global("Uint8Array"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?])?);
store(&v_reportId_182,c.method(this,S("macroReadReportId"),&[])?);
{let v_offset_184=Cell::new(U);store(&v_offset_184,D(0.0));'v_loop_183: while c.truth(B(c.cmp(v_offset_184.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)<0.0)){c.step()?;'v_loop_183_next: {{
let v_length_185=Cell::new(U);
let v_request_186=Cell::new(U);
let v_reply_187=Cell::new(U);
let v_chunk_188=Cell::new(U);
store(&v_length_185,c.method(c.global("Math"),S("min"),&[c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?,D(c.num(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)-c.num(v_offset_184.get()))])?);
store(&v_request_186,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetMacroChunkRequest")?,U,&[v_offset_184.get(),v_length_185.get()])?);
store(&v_reply_187,c.wait(c.method(this,S("exchangeNow"),&[c.get(v_request_186.get(),S("body"))?,v_reportId_182.get()])?)?);
store(&v_chunk_188,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeMacroChunk")?,U,&[v_reply_187.get(),v_length_185.get()])?);
if c.truth(B(!c.truth(v_chunk_188.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned an invalid macro chunk at offset "),v_offset_184.get(),S(".")])])?);}
let _=c.method(v_data_181.get(),S("set"),&[v_chunk_188.get(),v_offset_184.get()])?;
}}let _={let old=v_offset_184.get();let new=c.add(old,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?);store(&v_offset_184,new);new};}}
return Ok(v_data_181.get());
}
Ok(U)
}
// KsnakeHidClient_getMacroData @ 333
fn v_KsnakeHidClient_getMacroData_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_180,true,Some(this),&[])])?);
}
Ok(U)
}
// KsnakeHidClient_getMacros @ 350
fn v_KsnakeHidClient_getMacros_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profiles_190=Cell::new(U);
store(&v_profiles_190,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeMacroData")?,U,&[c.wait(c.method(this,S("getMacroData"),&[])?)?])?);
if c.truth(B(!c.truth(v_profiles_190.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse returned an invalid macro store.")])?);}
return Ok(v_profiles_190.get());
}
Ok(U)
}
// callback @ 368
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_192=caps[0];


{

{let v_offset_195=Cell::new(U);store(&v_offset_195,D(0.0));'v_loop_194: while c.truth(B(c.cmp(v_offset_195.get(),c.get(c.val(v_data_192),S("length"))?)<0.0)){c.step()?;'v_loop_194_next: {{
let v_chunk_196=Cell::new(U);
store(&v_chunk_196,c.method(c.val(v_data_192),S("slice"),&[v_offset_195.get(),c.method(c.global("Math"),S("min"),&[c.add(v_offset_195.get(),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?),c.get(c.val(v_data_192),S("length"))?])?])?);
let _=c.wait(c.method(this,S("exchangeNow"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeMacroChunk")?,U,&[v_offset_195.get(),v_chunk_196.get()])?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_ID")?])?)?;
}}let _={let old=v_offset_195.get();let new=c.add(old,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_CHUNK_BYTES")?);store(&v_offset_195,new);new};}}
let _=c.wait(c.method(this,S("exchangeNow"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeMacroCommit")?,U,&[])?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_REPORT_ID")?])?)?;
}
Ok(U)
}
// KsnakeHidClient_setMacroData @ 364
fn v_KsnakeHidClient_setMacroData_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_192=c.slot(U);
c.assign(v_data_192,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.val(v_data_192),S("length"))?,c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?)>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Macro data cannot exceed "),c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_MACRO_BYTES")?,S(" bytes.")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_193,true,Some(this),&[v_data_192])])?)?;
}
Ok(U)
}
// KsnakeHidClient_setMacros @ 377
fn v_KsnakeHidClient_setMacros_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profiles_198=Cell::new(U);
store(&v_profiles_198,arg(args,0));
{

let _=c.wait(c.method(this,S("setMacroData"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeMacroData")?,U,&[v_profiles_198.get()])?])?)?;
}
Ok(U)
}
// callback @ 391
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_210=Cell::new(U);
store(&v_b_210,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_b_210.get()])?;if c.truth(left){B(c.cmp(v_b_210.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_b_210.get(),D(255.0))<=0.0)}else{left}})
}
// callback @ 401
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_202=caps[0];
let v_key_212=Cell::new(U);
let v_index_213=Cell::new(U);
store(&v_key_212,arg(args,0));
store(&v_index_213,arg(args,1));
Ok(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"equalBinding")?,U,&[c.get(c.val(v_confirmed_202),v_index_213.get())?,v_key_212.get()])?)
}
// KsnakeHidClient_setKeys @ 385
fn v_KsnakeHidClient_setKeys_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_200=Cell::new(U);
store(&v_keys_200,arg(args,0));
{
let v_slots_201=Cell::new(U);
let v_confirmed_202=c.slot(U);
store(&v_slots_201,c.method(c.list(&{let mut v_v_203=Vec::new();v_v_203.extend(c.items(v_keys_200.get())?);v_v_203}),S("slice"),&[D(0.0),D(8.0)])?);
if c.truth(B(!c.eq(c.get(v_slots_201.get(),S("length"))?,D(8.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Exactly 8 key bindings are required (got "),c.get(v_keys_200.get(),S("length"))?,S(").")])])?);}
{'v_loop_204: for elem in c.items(c.method(v_slots_201.get(),S("entries"),&[])?)?{c.step()?;let v_index_205=Cell::new(U);
let v_key_206=Cell::new(U);let v_v_207=elem;store(&v_index_205,c.get(v_v_207,D(0.0))?);store(&v_key_206,c.get(v_v_207,D(1.0))?);'v_loop_204_next: {{
let v_bytes_208=Cell::new(U);
store(&v_bytes_208,c.list(&[c.get(v_key_206.get(),S("type"))?,c.get(v_key_206.get(),S("code1"))?,c.get(v_key_206.get(),S("code2"))?,c.get(v_key_206.get(),S("code3"))?]));
if c.truth(B(!c.truth(c.method(v_bytes_208.get(),S("every"),&[c.func(v_callback_209,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button "),c.add(v_index_205.get(),D(1.0)),S(": binding bytes must be 0-255.")])])?);
}}
}}}}
if c.truth(B(!c.truth(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"equalBinding")?,U,&[c.get(v_slots_201.get(),D(5.0))?,c.obj(&[(S("type"),D(33.0)),
(S("code1"),D(85.0)),
(S("code2"),D(0.0)),
(S("code3"),D(0.0))])])?))){{

return Err(c.new_(c.global("Error"),&[S("The fixed DPI button binding may not be changed.")])?);
}}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetKeys")?,U,&[v_slots_201.get()])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
c.assign(v_confirmed_202,c.wait(c.method(this,S("readBackKeys"),&[D(3.0)])?)?);
if c.truth({let left=B(!c.truth(c.val(v_confirmed_202)));if !c.truth(left){B(!c.truth(c.method(v_slots_201.get(),S("every"),&[c.func(v_callback_211,false,Some(this),&[v_confirmed_202])])?))}else{left}}){{
let v_seen_214=Cell::new(U);
store(&v_seen_214,{if c.truth(c.val(v_confirmed_202)){c.method(c.global("JSON"),S("stringify"),&[c.val(v_confirmed_202)])?}else{S("no readable reply")}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the new button map (read back "),v_seen_214.get(),S(").")])])?);
}}
return Ok(v_slots_201.get());
}
Ok(U)
}
// callback @ 410
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_readBackKeys @ 408
fn v_KsnakeHidClient_readBackKeys_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_216=Cell::new(U);
store(&v_attempts_216,arg(args,0));
{

{let v_attempt_218=Cell::new(U);store(&v_attempt_218,D(0.0));'v_loop_217: while c.truth(B(c.cmp(v_attempt_218.get(),v_attempts_216.get())<0.0)){c.step()?;'v_loop_217_next: {{
let v_reply_219=Cell::new(U);
let v_keys_220=Cell::new(U);
store(&v_reply_219,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetKeysRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_221,false,Some(this),&[])])?)?);
store(&v_keys_220,{if c.truth(v_reply_219.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeKeys")?,U,&[v_reply_219.get()])?}else{Null}});
if c.truth({let left=v_keys_220.get();if c.truth(left){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeKeysLookPlausible")?,U,&[v_keys_220.get()])?}else{left}}){return Ok(v_keys_220.get());}
}}let _={let old=v_attempt_218.get();let new=c.add(old,D(1.0));store(&v_attempt_218,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 436
fn v_callback_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_230=Cell::new(U);
store(&v_slot_230,arg(args,0));
Ok({let v_obj_231=c.obj(&[]);c.copy(v_obj_231,v_slot_230.get())?;v_obj_231})
}
// KsnakeHidClient_setButtonMapping @ 424
fn v_KsnakeHidClient_setButtonMapping_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_223=Cell::new(U);
let v_actionLabel_224=Cell::new(U);
store(&v_button_223,arg(args,0));
store(&v_actionLabel_224,arg(args,1));
{
let v_index_225=Cell::new(U);
let v_binding_226=Cell::new(U);
let v_current_227=Cell::new(U);
let v_slots_228=Cell::new(U);
store(&v_index_225,c.method(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_NAMES")?,S("indexOf"),&[v_button_223.get()])?);
if c.truth(B(c.cmp(v_index_225.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_223.get(),S("\" button.")])])?);}
if c.truth(B(c.eq(v_index_225.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("Left Click is fixed and cannot be reassigned.")])?);}
store(&v_binding_226,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeFindButtonAction")?,U,&[v_actionLabel_224.get()])?);
if c.truth(B(!c.truth(v_binding_226.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_actionLabel_224.get(),S("\".")])])?);}
store(&v_current_227,c.wait(c.method(this,S("getKeys"),&[])?)?);
if c.truth(B(!c.truth(v_current_227.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current button map from the mouse.")])?);}
store(&v_slots_228,c.method(v_current_227.get(),S("map"),&[c.func(v_callback_229,false,Some(this),&[])])?);
let _={let obj=v_slots_228.get();let key=c.get(c.load("m_ksnake_index",super::m_ksnake_index::init,"KSNAKE_BUTTON_WIRE_INDICES")?,v_index_225.get())?;c.set(obj,key,v_binding_226.get())?};
let _=c.wait(c.method(this,S("setKeys"),&[v_slots_228.get()])?)?;
}
Ok(U)
}
// callback @ 444
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setLiftOffDistance @ 440
fn v_KsnakeHidClient_setLiftOffDistance_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_233=Cell::new(U);
store(&v_value_233,arg(args,0));
{
let v_encoded_234=Cell::new(U);
let v_raw_235=Cell::new(U);
let v_config_236=Cell::new(U);
let v_confirmed_237=Cell::new(U);
let v_back_238=Cell::new(U);
store(&v_encoded_234,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeLiftOff")?,U,&[v_value_233.get()])?);
if c.truth(B(c.eq(v_encoded_234.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(v_value_233.get(),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
store(&v_raw_235,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_239,false,Some(this),&[])])?)?);
store(&v_config_236,{if c.truth(v_raw_235.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_235.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_236.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
if c.truth(B(c.eq(c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeLiftOff")?,U,&[c.get(v_config_236.get(),S("lodValue"))?])?,Null))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not report a readable lift-off setting; changing it is disabled.")])?);
}}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_240=c.obj(&[]);c.copy(v_obj_240,v_config_236.get())?;
c.set(v_obj_240,S("lodValue"),v_encoded_234.get())?;v_obj_240}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_237,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
store(&v_back_238,{if c.truth(v_confirmed_237.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeLiftOff")?,U,&[c.get(v_confirmed_237.get(),S("lodValue"))?])?}else{Null}});
if c.truth(B(!c.eq(v_back_238.get(),v_value_233.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),c.method(c.call(c.global("String"),U,&[v_back_238.get()])?,S("toLowerCase"),&[])?,S(" lift-off distance instead of "),c.method(v_value_233.get(),S("toLowerCase"),&[])?,S(".")])])?);}
return Ok(v_value_233.get());
}
Ok(U)
}
// callback @ 463
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setPollingRate @ 459
fn v_KsnakeHidClient_setPollingRate_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_242=Cell::new(U);
store(&v_rate_242,arg(args,0));
{
let v_index_243=Cell::new(U);
let v_raw_244=Cell::new(U);
let v_config_245=Cell::new(U);
let v_confirmed_246=Cell::new(U);
let v_back_247=Cell::new(U);
store(&v_index_243,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodePollingRate")?,U,&[v_rate_242.get()])?);
if c.truth(B(c.eq(v_index_243.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_rate_242.get(),S(" Hz.")])])?);}
store(&v_raw_244,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_248,false,Some(this),&[])])?)?);
store(&v_config_245,{if c.truth(v_raw_244.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_244.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_245.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_249=c.obj(&[]);c.copy(v_obj_249,v_config_245.get())?;
c.set(v_obj_249,S("reportRate"),v_index_243.get())?;v_obj_249}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_246,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
store(&v_back_247,{if c.truth(v_confirmed_246.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodePollingRate")?,U,&[c.get(v_confirmed_246.get(),S("reportRate"))?])?}else{Null}});
if c.truth(B(!c.eq(v_back_247.get(),v_rate_242.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_back_247.get();if left.nil(){S("?")}else{left}},S(" Hz instead of "),v_rate_242.get(),S(" Hz.")])])?);}
return Ok(v_rate_242.get());
}
Ok(U)
}
// callback @ 479
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setSleepTimeout @ 475
fn v_KsnakeHidClient_setSleepTimeout_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_251=Cell::new(U);
store(&v_seconds_251,arg(args,0));
{
let v_raw_252=Cell::new(U);
let v_config_253=Cell::new(U);
let v_sleepLight_254=Cell::new(U);
let v_confirmed_255=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSleepOptions"),&[])?,S("includes"),&[v_seconds_251.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),v_seconds_251.get(),S("-second sleep timeout.")])])?);
}}
store(&v_raw_252,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_256,false,Some(this),&[])])?)?);
store(&v_config_253,{if c.truth(v_raw_252.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_252.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_253.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
store(&v_sleepLight_254,D(c.num(v_seconds_251.get())/c.num(D(60.0))));
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_257=c.obj(&[]);c.copy(v_obj_257,v_config_253.get())?;
c.set(v_obj_257,S("sleepLight"),v_sleepLight_254.get())?;v_obj_257}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_255,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
if c.truth(B(!c.eq('v_opt_258: {c.get({let optional=v_confirmed_255.get();if optional.nil(){break 'v_opt_258 U;}optional},S("sleepLight"))?},v_sleepLight_254.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),{let left='v_opt_259: {c.get({let optional=v_confirmed_255.get();if optional.nil(){break 'v_opt_259 U;}optional},S("sleepLight"))?};if left.nil(){S("?")}else{left}},S("-minute sleep timeout instead of "),v_sleepLight_254.get(),S(".")])])?);
}}
return Ok(v_seconds_251.get());
}
Ok(U)
}
// callback @ 497
fn v_callback_267(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setScrollDirection @ 493
fn v_KsnakeHidClient_setScrollDirection_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_261=Cell::new(U);
store(&v_direction_261,arg(args,0));
{
let v_raw_262=Cell::new(U);
let v_config_263=Cell::new(U);
let v_scrollFlag_264=Cell::new(U);
let v_confirmed_265=Cell::new(U);
let v_confirmedDirection_266=Cell::new(U);
if c.truth({let left=B(!c.eq(v_direction_261.get(),S("Forward")));if c.truth(left){B(!c.eq(v_direction_261.get(),S("Reverse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Scroll direction must be Forward or Reverse (got "),v_direction_261.get(),S(").")])])?);
}}
store(&v_raw_262,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_267,false,Some(this),&[])])?)?);
store(&v_config_263,{if c.truth(v_raw_262.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_262.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_263.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
store(&v_scrollFlag_264,{if c.truth(B(c.eq(v_direction_261.get(),S("Reverse")))){D(1.0)}else{D(0.0)}});
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_268=c.obj(&[]);c.copy(v_obj_268,v_config_263.get())?;
c.set(v_obj_268,S("scrollFlag"),v_scrollFlag_264.get())?;v_obj_268}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_265,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
store(&v_confirmedDirection_266,{if c.truth(B(c.eq('v_opt_269: {c.get({let optional=v_confirmed_265.get();if optional.nil(){break 'v_opt_269 U;}optional},S("scrollFlag"))?},D(1.0)))){S("Reverse")}else{{if c.truth(B(c.eq('v_opt_270: {c.get({let optional=v_confirmed_265.get();if optional.nil(){break 'v_opt_270 U;}optional},S("scrollFlag"))?},D(0.0)))){S("Forward")}else{Null}}}});
if c.truth(B(!c.eq(v_confirmedDirection_266.get(),v_direction_261.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmedDirection_266.get();if left.nil(){S("?")}else{left}},S(" scroll direction instead of "),v_direction_261.get(),S(".")])])?);
}}
return Ok(v_direction_261.get());
}
Ok(U)
}
// callback @ 521
fn v_callback_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// KsnakeHidClient_setLighting @ 512
fn v_KsnakeHidClient_setLighting_271(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_272=Cell::new(U);
store(&v_lighting_272,arg(args,0));
{
let v_lightMode_273=Cell::new(U);
let v_raw_274=Cell::new(U);
let v_config_275=Cell::new(U);
let v_confirmed_276=Cell::new(U);
if c.truth(B(!c.truth(c.get(v_lighting_272.get(),S("mode"))?))){return Err(c.new_(c.global("Error"),&[S("A lighting mode is required.")])?);}
store(&v_lightMode_273,c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeLightMode")?,U,&[c.get(v_lighting_272.get(),S("mode"))?])?);
if c.truth(B(c.eq(v_lightMode_273.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported K-snake lighting mode: "),c.get(v_lighting_272.get(),S("mode"))?,S(".")])])?);}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetLightMode")?,U,&[v_lightMode_273.get()])?,D(2.0)])?)?;
store(&v_raw_274,c.wait(c.method(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeGetConfigRequest")?,U,&[])?,D(3.0)])?,S("catch"),&[c.func(v_callback_277,false,Some(this),&[])])?)?);
store(&v_config_275,{if c.truth(v_raw_274.get()){c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeConfig")?,U,&[v_raw_274.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_275.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
let _=c.wait(c.method(this,S("exchangeRetrying"),&[c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeEncodeSetConfig")?,U,&[{let v_obj_278=c.obj(&[]);c.copy(v_obj_278,v_config_275.get())?;
c.set(v_obj_278,S("lightMode"),v_lightMode_273.get())?;v_obj_278}])?,D(2.0)])?)?;
let _=c.wait(c.call(c.load("m_drivers_ksnake_hid",super::m_drivers_ksnake_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
store(&v_confirmed_276,c.wait(c.method(this,S("readBackConfig"),&[D(3.0)])?)?);
if c.truth(B(!c.eq('v_opt_279: {c.get({let optional=v_confirmed_276.get();if optional.nil(){break 'v_opt_279 U;}optional},S("lightMode"))?},v_lightMode_273.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting mode "),{let left='v_opt_280: {c.get({let optional=v_confirmed_276.get();if optional.nil(){break 'v_opt_280 U;}optional},S("lightMode"))?};if left.nil(){S("?")}else{left}},S(" instead of "),v_lightMode_273.get(),S(".")])])?);
}}
return Ok({let v_obj_281=c.obj(&[]);c.copy(v_obj_281,v_lighting_272.get())?;
c.set(v_obj_281,S("mode"),c.call(c.load("m_ksnake_index",super::m_ksnake_index::init,"ksnakeDecodeLightMode")?,U,&[v_lightMode_273.get()])?)?;v_obj_281});
}
Ok(U)
}
// KsnakeHidClient_fields @ 0
fn v_KsnakeHidClient_fields_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastGoodConfig");c.set(obj,key,Null)?};
}
Ok(U)
}
