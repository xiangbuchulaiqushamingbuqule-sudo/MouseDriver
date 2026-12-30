// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ajazz/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ajazz_hid","sleep",c.func(v_sleep_1,false,None,&[]));
c.define("m_drivers_ajazz_hid","copyDataView",c.func(v_copyDataView_5,false,None,&[]));
c.define("m_drivers_ajazz_hid","configLooksValid",c.func(v_configLooksValid_7,false,None,&[]));
c.define("m_drivers_ajazz_hid","equalBinding",c.func(v_equalBinding_9,false,None,&[]));
c.define("m_drivers_ajazz_hid","REPLY_TIMEOUT_MS",D(800.0));
c.define("m_drivers_ajazz_hid","SETTLE_AFTER_WRITE_MS",D(250.0));
c.define("m_drivers_ajazz_hid","CONFIRM_TIMEOUT_MS",D(2500.0));
c.define("m_drivers_ajazz_hid","POLL_INTERVAL_MS",D(250.0));
c.define("m_drivers_ajazz_hid","WRITE_ATTEMPTS",D(2.0));
c.define("m_drivers_ajazz_hid","AjazzTimeoutError",{let class=c.class("AjazzTimeoutError",c.global("Error"),U,c.func(v_AjazzTimeoutError_constructor_12,false,None,&[]),&[]);class});
c.define("m_drivers_ajazz_hid","AjazzHidClient",{let class=c.class("AjazzHidClient",U,c.func(v_AjazzHidClient_fields_202,false,None,&[]),c.func(v_AjazzHidClient_constructor_13,false,None,&[]),&[(true,false,"isSupported",c.func(v_AjazzHidClient_isSupported_17,false,None,&[])),
(false,true,"product",c.func(v_AjazzHidClient_product_24,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_AjazzHidClient_supportedPollingRates_25,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AjazzHidClient_getDpiOptions_27,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_AjazzHidClient_getSleepOptions_32,false,None,&[])),
(false,false,"open",c.func(v_AjazzHidClient_open_34,true,None,&[])),
(false,false,"close",c.func(v_AjazzHidClient_close_35,true,None,&[])),
(false,false,"exchange",c.func(v_AjazzHidClient_exchange_36,false,None,&[])),
(false,false,"sendOnly",c.func(v_AjazzHidClient_sendOnly_55,false,None,&[])),
(false,false,"readConfig",c.func(v_AjazzHidClient_readConfig_60,true,None,&[])),
(false,false,"readStatus",c.func(v_AjazzHidClient_readStatus_68,true,None,&[])),
(false,false,"updateConfig",c.func(v_AjazzHidClient_updateConfig_90,true,None,&[])),
(false,false,"readBackConfigMatching",c.func(v_AjazzHidClient_readBackConfigMatching_103,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_AjazzHidClient_setDpiStageValue_111,true,None,&[])),
(false,false,"setDpi",c.func(v_AjazzHidClient_setDpi_123,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_AjazzHidClient_setActiveDpiStage_126,true,None,&[])),
(false,false,"setPollingRate",c.func(v_AjazzHidClient_setPollingRate_133,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_AjazzHidClient_setSleepTimeout_140,true,None,&[])),
(false,false,"setScrollDirection",c.func(v_AjazzHidClient_setScrollDirection_147,true,None,&[])),
(false,false,"getKeys",c.func(v_AjazzHidClient_getKeys_154,true,None,&[])),
(false,false,"getKeysOnce",c.func(v_AjazzHidClient_getKeysOnce_160,true,None,&[])),
(false,false,"setKeys",c.func(v_AjazzHidClient_setKeys_164,true,None,&[])),
(false,false,"keysMatch",c.func(v_AjazzHidClient_keysMatch_179,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_AjazzHidClient_setButtonMapping_188,true,None,&[])),
(false,false,"resetButtonMap",c.func(v_AjazzHidClient_resetButtonMap_198,true,None,&[]))]);class});
Ok(U)
}
// callback @ 19
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?)
}
// sleep @ 18
fn v_sleep_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?);
}
Ok(U)
}
// copyDataView @ 21
fn v_copyDataView_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_6=Cell::new(U);
store(&v_view_6,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_6.get(),S("buffer"))?,S("slice"),&[c.get(v_view_6.get(),S("byteOffset"))?,c.add(c.get(v_view_6.get(),S("byteOffset"))?,c.get(v_view_6.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// configLooksValid @ 418
fn v_configLooksValid_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_8=Cell::new(U);
store(&v_config_8,arg(args,0));
{

return Ok({let left={let left={let left=B(!c.eq(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodePollingRate")?,U,&[c.get(v_config_8.get(),S("reportRate"))?])?,Null));if c.truth(left){B(c.cmp(c.get(v_config_8.get(),S("dpiCount"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_config_8.get(),S("dpiCount"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STAGES")?)<=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_config_8.get(),S("dpiIndex"))?,c.get(v_config_8.get(),S("dpiCount"))?)<0.0)}else{left}});
}
Ok(U)
}
// equalBinding @ 424
fn v_equalBinding_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_10=Cell::new(U);
let v_b_11=Cell::new(U);
store(&v_a_10,arg(args,0));
store(&v_b_11,arg(args,1));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_a_10.get(),S("type"))?,c.get(v_b_11.get(),S("type"))?));if c.truth(left){B(c.eq(c.get(v_a_10.get(),S("code1"))?,c.get(v_b_11.get(),S("code1"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_10.get(),S("code2"))?,c.get(v_b_11.get(),S("code2"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_10.get(),S("code3"))?,c.get(v_b_11.get(),S("code3"))?))}else{left}});
}
Ok(U)
}
// AjazzTimeoutError_constructor @ 13
fn v_AjazzTimeoutError_constructor_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.base(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"AjazzTimeoutError")?,this,&[S("The mouse did not answer. It may be asleep or out of range.")])?;
let _={let obj=this;let key=S("name");c.set(obj,key,S("AjazzTimeoutError"))?};
}
Ok(U)
}
// AjazzHidClient_constructor @ 46
fn v_AjazzHidClient_constructor_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
let v_options_15=Cell::new(U);
store(&v_device_14,arg(args,0));
let v_v_16=arg(args,1);store(&v_options_15,if v_v_16.undef(){c.obj(&[])}else{v_v_16});
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_14.get())?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,{let left=c.get(v_options_15.get(),S("replyTimeoutMs"))?;if left.nil(){c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"REPLY_TIMEOUT_MS")?}else{left}})?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,{let left=c.get(v_options_15.get(),S("settleAfterWriteMs"))?;if left.nil(){c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"SETTLE_AFTER_WRITE_MS")?}else{left}})?};
let _={let obj=this;let key=S("confirmTimeoutMs");c.set(obj,key,{let left=c.get(v_options_15.get(),S("confirmTimeoutMs"))?;if left.nil(){c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"CONFIRM_TIMEOUT_MS")?}else{left}})?};
}
Ok(U)
}
// callback @ 57
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_19=caps[0];
let v_c_23=Cell::new(U);
store(&v_c_23,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_c_23.get(),S("usagePage"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_c_23.get(),S("usage"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_USAGE")?))}else{left}};if !c.truth(left){c.call(c.val(v_search_19),U,&[c.get(v_c_23.get(),S("children"))?])?}else{left}})
}
// callback @ 57
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_19=caps[0];
let v_list_21=Cell::new(U);
store(&v_list_21,arg(args,0));
Ok(c.method(v_list_21.get(),S("some"),&[c.func(v_callback_22,false,Some(this),&[v_search_19])])?)
}
// AjazzHidClient_isSupported @ 52
fn v_AjazzHidClient_isSupported_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{
let v_search_19=c.slot(U);
if c.truth(B(!c.truth(c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_PRODUCTS")?,S("has"),&[c.get(v_device_18.get(),S("productId"))?])?))){return Ok(B(false));}
if c.truth({let left=B(!c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_USB_VENDOR_ID")?));if c.truth(left){B(!c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DONGLE_VENDOR_ID")?))}else{left}}){return Ok(B(false));}
c.assign(v_search_19,c.func(v_callback_20,false,Some(this),&[v_search_19]));
return Ok(c.call(c.val(v_search_19),U,&[c.get(v_device_18.get(),S("collections"))?])?);
}
Ok(U)
}
// AjazzHidClient_product @ 60
fn v_AjazzHidClient_product_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// AjazzHidClient_supportedPollingRates @ 63
fn v_AjazzHidClient_supportedPollingRates_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_OFFERED_POLLING_RATES")?)?);v_v_26}));
}
Ok(U)
}
// AjazzHidClient_getDpiOptions @ 66
fn v_AjazzHidClient_getDpiOptions_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_28=Cell::new(U);
store(&v_options_28,c.list(&[]));
{let v_dpi_30=Cell::new(U);store(&v_dpi_30,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_MIN")?);'v_loop_29: while c.truth(B(c.cmp(v_dpi_30.get(),{let left='v_opt_31: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_31 U;}optional},S("maxDpi"))?};if left.nil(){D(0.0)}else{left}})<=0.0)){c.step()?;'v_loop_29_next: {let _=c.method(v_options_28.get(),S("push"),&[v_dpi_30.get()])?;}let _={let old=v_dpi_30.get();let new=c.add(old,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STEP")?);store(&v_dpi_30,new);new};}}
return Ok(v_options_28.get());
}
Ok(U)
}
// AjazzHidClient_getSleepOptions @ 72
fn v_AjazzHidClient_getSleepOptions_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_SLEEP_OPTIONS")?)?);v_v_33}));
}
Ok(U)
}
// AjazzHidClient_open @ 75
fn v_AjazzHidClient_open_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// AjazzHidClient_close @ 79
fn v_AjazzHidClient_close_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 89
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_45=caps[0];
let v_listener_46=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_45)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_46)])?;
}
Ok(U)
}
// callback @ 93
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_44=caps[0];
let v_reject_43=caps[1];


{

let _=c.call(c.val(v_done_44),U,&[])?;
let _=c.call(c.val(v_reject_43),U,&[c.new_(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"AjazzTimeoutError")?,&[])?])?;
}
Ok(U)
}
// callback @ 97
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_38=caps[0];
let v_done_44=caps[1];
let v_resolve_42=caps[2];
let v_event_50=Cell::new(U);
store(&v_event_50,arg(args,0));
{
let v_data_51=Cell::new(U);
store(&v_data_51,c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"copyDataView")?,U,&[c.get(v_event_50.get(),S("data"))?])?);
if c.truth(B(!c.eq(c.get(v_data_51.get(),D(0.0))?,c.val(v_command_38)))){return Ok(U);}
let _=c.call(c.val(v_done_44),U,&[])?;
let _=c.call(c.val(v_resolve_42),U,&[v_data_51.get()])?;
}
Ok(U)
}
// callback @ 105
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_44=caps[0];
let v_reject_43=caps[1];
let v_error_53=Cell::new(U);
store(&v_error_53,arg(args,0));
{

let _=c.call(c.val(v_done_44),U,&[])?;
let _=c.call(c.val(v_reject_43),U,&[v_error_53.get()])?;
}
Ok(U)
}
// callback @ 88
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_38=caps[0];
let v_request_37=caps[1];
let v_resolve_42=c.slot(U);
let v_reject_43=c.slot(U);
c.assign(v_resolve_42,arg(args,0));
c.assign(v_reject_43,arg(args,1));
{
let v_done_44=c.slot(U);
let v_timer_45=c.slot(U);
let v_listener_46=c.slot(U);
c.assign(v_done_44,c.func(v_callback_47,false,Some(this),&[v_timer_45,v_listener_46]));
c.assign(v_timer_45,c.call(c.global("setTimeout"),U,&[c.func(v_callback_48,false,Some(this),&[v_done_44,v_reject_43]),c.get(this,S("replyTimeoutMs"))?])?);
c.assign(v_listener_46,c.func(v_callback_49,false,Some(this),&[v_command_38,v_done_44,v_resolve_42]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_46)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_REPORT_ID")?,c.method(c.val(v_request_37),S("slice"),&[])?])?,S("catch"),&[c.func(v_callback_52,false,Some(this),&[v_done_44,v_reject_43])])?;
}
Ok(U)
}
// callback @ 86
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_38=caps[0];
let v_request_37=caps[1];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_41,false,Some(this),&[v_command_38,v_request_37])])?);
}
Ok(U)
}
// callback @ 111
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AjazzHidClient_exchange @ 84
fn v_AjazzHidClient_exchange_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_37=c.slot(U);
c.assign(v_request_37,arg(args,0));
{
let v_command_38=c.slot(U);
let v_started_39=Cell::new(U);
c.assign(v_command_38,c.get(c.val(v_request_37),D(0.0))?);
store(&v_started_39,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_40,true,Some(this),&[v_command_38,v_request_37])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_39.get(),S("catch"),&[c.func(v_callback_54,false,Some(this),&[])])?)?};
return Ok(v_started_39.get());
}
Ok(U)
}
// callback @ 121
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_56=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_REPORT_ID")?,c.method(c.val(v_request_56),S("slice"),&[])?])?)?;
}
Ok(U)
}
// callback @ 125
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// AjazzHidClient_sendOnly @ 120
fn v_AjazzHidClient_sendOnly_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_56=c.slot(U);
c.assign(v_request_56,arg(args,0));
{
let v_started_57=Cell::new(U);
store(&v_started_57,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_58,true,Some(this),&[v_request_56])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_57.get(),S("catch"),&[c.func(v_callback_59,false,Some(this),&[])])?)?};
return Ok(v_started_57.get());
}
Ok(U)
}
// callback @ 130
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AjazzHidClient_readConfig @ 128
fn v_AjazzHidClient_readConfig_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_61=Cell::new(U);
let v_v_62=arg(args,0);store(&v_attempts_61,if v_v_62.undef(){D(3.0)}else{v_v_62});
{

{let v_attempt_64=Cell::new(U);store(&v_attempt_64,D(0.0));'v_loop_63: while c.truth(B(c.cmp(v_attempt_64.get(),v_attempts_61.get())<0.0)){c.step()?;'v_loop_63_next: {{
let v_reply_65=Cell::new(U);
let v_config_66=Cell::new(U);
store(&v_reply_65,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetConfigRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_67,false,Some(this),&[])])?)?);
store(&v_config_66,{if c.truth(v_reply_65.get()){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeConfig")?,U,&[v_reply_65.get()])?}else{Null}});
if c.truth({let left=v_config_66.get();if c.truth(left){c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"configLooksValid")?,U,&[v_config_66.get()])?}else{left}}){return Ok({let obj=this;let key=S("lastGoodConfig");c.set(obj,key,v_config_66.get())?});}
}}let _={let old=v_attempt_64.get();let new=c.add(old,D(1.0));store(&v_attempt_64,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 143
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 144
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 147
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 191
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_keys_75=caps[0];
let v_name_85=Cell::new(U);
let v_index_86=Cell::new(U);
store(&v_name_85,arg(args,0));
store(&v_index_86,arg(args,1));
{
let v_binding_87=Cell::new(U);
store(&v_binding_87,c.get(c.val(v_keys_75),v_index_86.get())?);
return Ok(c.list(&[v_name_85.get(),{if c.truth(v_binding_87.get()){{let left=c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzBindingLabel")?,U,&[v_binding_87.get()])?;if left.nil(){c.concat(&[S("Custom ("),c.get(v_binding_87.get(),S("type"))?,S(","),c.get(v_binding_87.get(),S("code1"))?,S(","),c.get(v_binding_87.get(),S("code2"))?,S(","),c.get(v_binding_87.get(),S("code3"))?,S(")")])}else{left}}}else{S("Unknown")}}]));
}
Ok(U)
}
// callback @ 202
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_89=Cell::new(U);
store(&v_action_89,arg(args,0));
Ok(c.get(v_action_89.get(),S("label"))?)
}
// AjazzHidClient_readStatus @ 137
fn v_AjazzHidClient_readStatus_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_69=Cell::new(U);
let v_model_70=Cell::new(U);
let v_wired_71=Cell::new(U);
let v_config_72=Cell::new(U);
let v_battery_73=Cell::new(U);
let v_version_74=Cell::new(U);
let v_keys_75=c.slot(U);
let v_stages_76=Cell::new(U);
let v_activeStage_77=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_product_69,c.get(this,S("product"))?);
store(&v_model_70,{let left='v_opt_78: {c.get({let optional=v_product_69.get();if optional.nil(){break 'v_opt_78 U;}optional},S("model"))?};if left.nil(){S("NJ07")}else{left}});
store(&v_wired_71,B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_USB_VENDOR_ID")?)));
store(&v_config_72,{let left=c.wait(c.method(this,S("readConfig"),&[D(2.0)])?)?;if left.nil(){c.get(this,S("lastGoodConfig"))?}else{left}});
store(&v_battery_73,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetBatteryRequest")?,U,&[])?])?,S("then"),&[c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeBattery")?,c.func(v_callback_79,false,Some(this),&[])])?)?);
store(&v_version_74,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetVersionRequest")?,U,&[])?])?,S("then"),&[c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeVersion")?,c.func(v_callback_80,false,Some(this),&[])])?)?);
c.assign(v_keys_75,c.wait(c.method(c.method(this,S("getKeys"),&[])?,S("catch"),&[c.func(v_callback_81,false,Some(this),&[])])?)?);
store(&v_stages_76,{let left='v_opt_82: {c.method(c.get({let optional=v_config_72.get();if optional.nil(){break 'v_opt_82 U;}optional},S("stages"))?,S("slice"),&[D(0.0),c.get(v_config_72.get(),S("dpiCount"))?])?};if left.nil(){c.list(&[])}else{left}});
store(&v_activeStage_77,{if c.truth(v_config_72.get()){c.method(c.global("Math"),S("min"),&[c.get(v_config_72.get(),S("dpiIndex"))?,D(c.num(c.get(v_stages_76.get(),S("length"))?)-c.num(D(1.0)))])?}else{D(0.0)}});
return Ok(c.obj(&[(S("brand"),S("AJAZZ")),
(S("name"),c.concat(&[S("AJAZZ "),v_model_70.get(),S("")])),
(S("ui"),c.obj(&[(S("family"),S("ajazz")),
(S("settingsReady"),B(!c.eq(v_config_72.get(),Null))),
(S("valuesVerified"),B(!c.eq(v_config_72.get(),Null))),
(S("showAdvancedSection"),B(!c.eq(c.val(v_keys_75),Null))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("defaultDisplayName"),c.concat(&[S("AJAZZ "),v_model_70.get(),S("")])),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STAGES")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_MIN")?),
(S("maxDpi"),{let left='v_opt_83: {c.get({let optional=v_product_69.get();if optional.nil(){break 'v_opt_83 U;}optional},S("maxDpi"))?};if left.nil(){D(12800.0)}else{left}}),
(S("stepDpi"),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_STEP")?)]))])),
(S("batteryPercent"),{if c.truth(v_battery_73.get()){c.method(c.global("Math"),S("min"),&[c.get(v_battery_73.get(),S("percent"))?,D(100.0)])?}else{Null}}),
(S("batteryState"),{if c.truth(v_battery_73.get()){{if c.truth(c.get(v_battery_73.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}else{S("Unknown")}}),
(S("dpi"),{if c.truth(v_config_72.get()){c.get(v_stages_76.get(),v_activeStage_77.get())?}else{D(0.0)}}),
(S("dpiStages"),{if c.truth(c.get(v_stages_76.get(),S("length"))?){v_stages_76.get()}else{U}}),
(S("activeDpiStage"),{if c.truth(c.get(v_stages_76.get(),S("length"))?){v_activeStage_77.get()}else{U}}),
(S("pollingRateHz"),{if c.truth(v_config_72.get()){{let left=c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodePollingRate")?,U,&[c.get(v_config_72.get(),S("reportRate"))?])?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),{if c.truth(v_wired_71.get()){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth(v_wired_71.get()){S("Wired USB")}else{S("2.4 GHz receiver")}}),
(S("sleepTimeout"),{if c.truth(v_config_72.get()){D(c.num(c.get(v_config_72.get(),S("sleepMinutes"))?)*c.num(D(60.0)))}else{Null}}),
(S("scrollDirection"),{if c.truth(v_config_72.get()){{if c.truth(B(c.eq(c.get(v_config_72.get(),S("scrollFlag"))?,D(1.0)))){S("Reverse")}else{S("Forward")}}}else{Null}}),
(S("firmware"),{if c.truth(v_version_74.get()){c.list(&[c.concat(&[S(""),v_model_70.get(),S(" "),v_version_74.get(),S("")])])}else{c.list(&[v_model_70.get()])}}),
(S("buttonMappings"),{if c.truth(c.val(v_keys_75)){c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_84,false,Some(this),&[v_keys_75])])?])?}else{U}}),
(S("buttonOptions"),c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_88,false,Some(this),&[])])?)]));
}
Ok(U)
}
// AjazzHidClient_updateConfig @ 217
fn v_AjazzHidClient_updateConfig_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_patch_91=Cell::new(U);
let v_kept_92=Cell::new(U);
let v_describe_93=Cell::new(U);
let v_wanted_94=Cell::new(U);
store(&v_patch_91,arg(args,0));
store(&v_kept_92,arg(args,1));
store(&v_describe_93,arg(args,2));
store(&v_wanted_94,arg(args,3));
{
let v_latest_95=Cell::new(U);
let v_last_96=Cell::new(U);
let v_seen_97=Cell::new(U);
store(&v_latest_95,Null);
{let v_attempt_99=Cell::new(U);store(&v_attempt_99,D(0.0));'v_loop_98: while c.truth(B(c.cmp(v_attempt_99.get(),c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"WRITE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_98_next: {{
let v_current_100=Cell::new(U);
let v_confirmed_101=Cell::new(U);
store(&v_current_100,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(v_current_100.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
let _={store(&v_latest_95,v_current_100.get())};
let _=c.wait(c.method(this,S("sendOnly"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzEncodeSetConfig")?,U,&[{let v_obj_102=c.obj(&[]);c.copy(v_obj_102,v_current_100.get())?;
c.copy(v_obj_102,v_patch_91.get())?;v_obj_102}])?])?)?;
store(&v_confirmed_101,c.wait(c.method(this,S("readBackConfigMatching"),&[v_kept_92.get()])?)?);
if c.truth(v_confirmed_101.get()){return Ok(U);}
}}let _={let old=v_attempt_99.get();let new=c.add(old,D(1.0));store(&v_attempt_99,new);old};}}
store(&v_last_96,c.wait(c.method(this,S("readConfig"),&[D(1.0)])?)?);
store(&v_seen_97,{let left=v_last_96.get();if left.nil(){v_latest_95.get()}else{left}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{if c.truth(v_seen_97.get()){c.call(v_describe_93.get(),U,&[v_seen_97.get()])?}else{S("an unreadable config")}},S(" instead of "),v_wanted_94.get(),S(".")])])?);
}
Ok(U)
}
// callback @ 242
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AjazzHidClient_readBackConfigMatching @ 237
fn v_AjazzHidClient_readBackConfigMatching_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_kept_104=Cell::new(U);
store(&v_kept_104,arg(args,0));
{
let v_deadline_105=Cell::new(U);
let v_silent_106=Cell::new(U);
store(&v_deadline_105,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("confirmTimeoutMs"))?));
store(&v_silent_106,D(0.0));
let _=c.wait(c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
{'v_loop_107: while true{c.step()?;'v_loop_107_next: {{
let v_reply_108=Cell::new(U);
let v_config_109=Cell::new(U);
store(&v_reply_108,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetConfigRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_110,false,Some(this),&[])])?)?);
store(&v_config_109,{if c.truth(v_reply_108.get()){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeConfig")?,U,&[v_reply_108.get()])?}else{Null}});
if c.truth({let left=v_config_109.get();if c.truth(left){c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"configLooksValid")?,U,&[v_config_109.get()])?}else{left}}){{

let _={let obj=this;let key=S("lastGoodConfig");c.set(obj,key,v_config_109.get())?};
if c.truth(c.call(v_kept_104.get(),U,&[v_config_109.get()])?){return Ok(v_config_109.get());}
let _={store(&v_silent_106,D(0.0))};
}}else{if c.truth(B(c.cmp({let old=v_silent_106.get();let new=c.add(old,D(1.0));store(&v_silent_106,new);new},D(3.0))>=0.0)){{

return Ok(Null);
}}}
if c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadline_105.get())>=0.0)){return Ok(Null);}
let _=c.wait(c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"sleep")?,U,&[c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"POLL_INTERVAL_MS")?])?)?;
}}}}
}
Ok(U)
}
// callback @ 271
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_112=caps[0];
let v_dpi_113=caps[1];
let v_c_120=Cell::new(U);
store(&v_c_120,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_c_120.get(),S("stages"))?,c.val(v_stage_112))?,c.val(v_dpi_113))))
}
// callback @ 271
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_112=caps[0];
let v_c_122=Cell::new(U);
store(&v_c_122,arg(args,0));
Ok(c.concat(&[S(""),c.get(c.get(v_c_122.get(),S("stages"))?,c.val(v_stage_112))?,S(" DPI")]))
}
// AjazzHidClient_setDpiStageValue @ 258
fn v_AjazzHidClient_setDpiStageValue_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_112=c.slot(U);
let v_dpi_113=c.slot(U);
c.assign(v_stage_112,arg(args,0));
c.assign(v_dpi_113,arg(args,1));
{
let v_maxDpi_114=Cell::new(U);
let v_current_115=Cell::new(U);
let v_stages_116=Cell::new(U);
store(&v_maxDpi_114,{let left='v_opt_117: {c.get({let optional=c.get(this,S("product"))?;if optional.nil(){break 'v_opt_117 U;}optional},S("maxDpi"))?};if left.nil(){D(12800.0)}else{left}});
if c.truth(B(!c.truth(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzIsValidDpi")?,U,&[c.val(v_dpi_113),v_maxDpi_114.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DPI_MIN")?,S(" and "),v_maxDpi_114.get(),S(" (got "),c.val(v_dpi_113),S(").")])])?);
}}
store(&v_current_115,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(v_current_115.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_112)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_112),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_112),c.get(v_current_115.get(),S("dpiCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(v_current_115.get(),S("dpiCount"))?,S(".")])])?);
}}
store(&v_stages_116,c.list(&{let mut v_v_118=Vec::new();v_v_118.extend(c.items(c.get(v_current_115.get(),S("stages"))?)?);v_v_118}));
let _={let obj=v_stages_116.get();let key=c.val(v_stage_112);c.set(obj,key,c.val(v_dpi_113))?};
let _=c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("stages"),v_stages_116.get())]),c.func(v_callback_119,false,Some(this),&[v_stage_112,v_dpi_113]),c.func(v_callback_121,false,Some(this),&[v_stage_112]),c.concat(&[S(""),c.val(v_dpi_113),S(" DPI")])])?)?;
return Ok(c.val(v_dpi_113));
}
Ok(U)
}
// AjazzHidClient_setDpi @ 274
fn v_AjazzHidClient_setDpi_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_124=Cell::new(U);
store(&v_dpi_124,arg(args,0));
{
let v_current_125=Cell::new(U);
store(&v_current_125,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(v_current_125.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
return Ok(c.method(this,S("setDpiStageValue"),&[c.get(v_current_125.get(),S("dpiIndex"))?,v_dpi_124.get()])?);
}
Ok(U)
}
// callback @ 287
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_127=caps[0];
let v_c_130=Cell::new(U);
store(&v_c_130,arg(args,0));
Ok(B(c.eq(c.get(v_c_130.get(),S("dpiIndex"))?,c.val(v_stage_127))))
}
// callback @ 287
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_132=Cell::new(U);
store(&v_c_132,arg(args,0));
Ok(c.concat(&[S("DPI stage "),c.add(c.get(v_c_132.get(),S("dpiIndex"))?,D(1.0)),S("")]))
}
// AjazzHidClient_setActiveDpiStage @ 280
fn v_AjazzHidClient_setActiveDpiStage_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_127=c.slot(U);
c.assign(v_stage_127,arg(args,0));
{
let v_current_128=Cell::new(U);
store(&v_current_128,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(v_current_128.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current config from the mouse.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_127)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_127),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_127),c.get(v_current_128.get(),S("dpiCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(v_current_128.get(),S("dpiCount"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("dpiIndex"),c.val(v_stage_127))]),c.func(v_callback_129,false,Some(this),&[v_stage_127]),c.func(v_callback_131,false,Some(this),&[]),c.concat(&[S("DPI stage "),c.add(c.val(v_stage_127),D(1.0)),S("")])])?)?;
return Ok(c.val(v_stage_127));
}
Ok(U)
}
// callback @ 297
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_135=caps[0];
let v_c_137=Cell::new(U);
store(&v_c_137,arg(args,0));
Ok(B(c.eq(c.get(v_c_137.get(),S("reportRate"))?,c.val(v_index_135))))
}
// callback @ 297
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_139=Cell::new(U);
store(&v_c_139,arg(args,0));
Ok(c.concat(&[S(""),{let left=c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodePollingRate")?,U,&[c.get(v_c_139.get(),S("reportRate"))?])?;if left.nil(){S("?")}else{left}},S(" Hz")]))
}
// AjazzHidClient_setPollingRate @ 290
fn v_AjazzHidClient_setPollingRate_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_134=Cell::new(U);
store(&v_rate_134,arg(args,0));
{
let v_index_135=c.slot(U);
c.assign(v_index_135,{if c.truth(c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_OFFERED_POLLING_RATES")?,S("includes"),&[v_rate_134.get()])?){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzEncodePollingRate")?,U,&[v_rate_134.get()])?}else{Null}});
if c.truth(B(c.eq(c.val(v_index_135),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_rate_134.get(),S(" Hz.")])])?);
}}
let _=c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("reportRate"),c.val(v_index_135))]),c.func(v_callback_136,false,Some(this),&[v_index_135]),c.func(v_callback_138,false,Some(this),&[]),c.concat(&[S(""),v_rate_134.get(),S(" Hz")])])?)?;
return Ok(v_rate_134.get());
}
Ok(U)
}
// callback @ 305
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_142=caps[0];
let v_c_144=Cell::new(U);
store(&v_c_144,arg(args,0));
Ok(B(c.eq(c.get(v_c_144.get(),S("sleepMinutes"))?,c.val(v_minutes_142))))
}
// callback @ 305
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_146=Cell::new(U);
store(&v_c_146,arg(args,0));
Ok(c.concat(&[S("a "),c.get(v_c_146.get(),S("sleepMinutes"))?,S("-minute sleep timeout")]))
}
// AjazzHidClient_setSleepTimeout @ 300
fn v_AjazzHidClient_setSleepTimeout_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_141=Cell::new(U);
store(&v_seconds_141,arg(args,0));
{
let v_minutes_142=c.slot(U);
if c.truth(B(!c.truth(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzIsValidSleepSeconds")?,U,&[v_seconds_141.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),v_seconds_141.get(),S("-second sleep timeout.")])])?);
}}
c.assign(v_minutes_142,D(c.num(v_seconds_141.get())/c.num(D(60.0))));
let _=c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("sleepMinutes"),c.val(v_minutes_142))]),c.func(v_callback_143,false,Some(this),&[v_minutes_142]),c.func(v_callback_145,false,Some(this),&[]),c.concat(&[S(""),c.val(v_minutes_142),S(" minutes")])])?)?;
return Ok(v_seconds_141.get());
}
Ok(U)
}
// callback @ 313
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_scrollFlag_149=caps[0];
let v_c_151=Cell::new(U);
store(&v_c_151,arg(args,0));
Ok(B(c.eq(c.get(v_c_151.get(),S("scrollFlag"))?,c.val(v_scrollFlag_149))))
}
// callback @ 313
fn v_callback_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_c_153=Cell::new(U);
store(&v_c_153,arg(args,0));
Ok(c.concat(&[S(""),{if c.truth(B(c.eq(c.get(v_c_153.get(),S("scrollFlag"))?,D(1.0)))){S("Reverse")}else{S("Forward")}},S(" scroll direction")]))
}
// AjazzHidClient_setScrollDirection @ 308
fn v_AjazzHidClient_setScrollDirection_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_direction_148=Cell::new(U);
store(&v_direction_148,arg(args,0));
{
let v_scrollFlag_149=c.slot(U);
if c.truth({let left=B(!c.eq(v_direction_148.get(),S("Forward")));if c.truth(left){B(!c.eq(v_direction_148.get(),S("Reverse")))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Scroll direction must be Forward or Reverse (got "),v_direction_148.get(),S(").")])])?);
}}
c.assign(v_scrollFlag_149,{if c.truth(B(c.eq(v_direction_148.get(),S("Reverse")))){D(1.0)}else{D(0.0)}});
let _=c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("scrollFlag"),c.val(v_scrollFlag_149))]),c.func(v_callback_150,false,Some(this),&[v_scrollFlag_149]),c.func(v_callback_152,false,Some(this),&[]),v_direction_148.get()])?)?;
return Ok(v_direction_148.get());
}
Ok(U)
}
// callback @ 323
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AjazzHidClient_getKeys @ 321
fn v_AjazzHidClient_getKeys_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_attempt_156=Cell::new(U);store(&v_attempt_156,D(0.0));'v_loop_155: while c.truth(B(c.cmp(v_attempt_156.get(),D(3.0))<0.0)){c.step()?;'v_loop_155_next: {{
let v_reply_157=Cell::new(U);
let v_keys_158=Cell::new(U);
store(&v_reply_157,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetKeysRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_159,false,Some(this),&[])])?)?);
store(&v_keys_158,{if c.truth(v_reply_157.get()){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeKeys")?,U,&[v_reply_157.get()])?}else{Null}});
if c.truth({let left=v_keys_158.get();if c.truth(left){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzKeysLookPlausible")?,U,&[v_keys_158.get()])?}else{left}}){return Ok(c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzApplyKeyDefaults")?,U,&[v_keys_158.get()])?);}
}}let _={let old=v_attempt_156.get();let new=c.add(old,D(1.0));store(&v_attempt_156,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 335
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AjazzHidClient_getKeysOnce @ 334
fn v_AjazzHidClient_getKeysOnce_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_161=Cell::new(U);
let v_keys_162=Cell::new(U);
store(&v_reply_161,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzGetKeysRequest")?,U,&[])?])?,S("catch"),&[c.func(v_callback_163,false,Some(this),&[])])?)?);
store(&v_keys_162,{if c.truth(v_reply_161.get()){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzDecodeKeys")?,U,&[v_reply_161.get()])?}else{Null}});
return Ok({if c.truth({let left=v_keys_162.get();if c.truth(left){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzKeysLookPlausible")?,U,&[v_keys_162.get()])?}else{left}}){c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzApplyKeyDefaults")?,U,&[v_keys_162.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 352
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_176=Cell::new(U);
store(&v_b_176,arg(args,0));
Ok({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_b_176.get()])?;if c.truth(left){B(c.cmp(v_b_176.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_b_176.get(),D(255.0))<=0.0)}else{left}})
}
// AjazzHidClient_setKeys @ 345
fn v_AjazzHidClient_setKeys_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_keys_165=Cell::new(U);
store(&v_keys_165,arg(args,0));
{
let v_slots_166=Cell::new(U);
let v_wanted_167=Cell::new(U);
let v_last_168=Cell::new(U);
store(&v_slots_166,c.method(c.list(&{let mut v_v_169=Vec::new();v_v_169.extend(c.items(v_keys_165.get())?);v_v_169}),S("slice"),&[D(0.0),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,S("length"))?])?);
if c.truth(B(!c.eq(c.get(v_slots_166.get(),S("length"))?,c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,S("length"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Exactly "),c.get(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,S("length"))?,S(" key bindings are required (got "),c.get(v_keys_165.get(),S("length"))?,S(").")])])?);
}}
{'v_loop_170: for elem in c.items(c.method(v_slots_166.get(),S("entries"),&[])?)?{c.step()?;let v_index_171=Cell::new(U);
let v_key_172=Cell::new(U);let v_v_173=elem;store(&v_index_171,c.get(v_v_173,D(0.0))?);store(&v_key_172,c.get(v_v_173,D(1.0))?);'v_loop_170_next: {{
let v_bytes_174=Cell::new(U);
store(&v_bytes_174,c.list(&[c.get(v_key_172.get(),S("type"))?,c.get(v_key_172.get(),S("code1"))?,c.get(v_key_172.get(),S("code2"))?,c.get(v_key_172.get(),S("code3"))?]));
if c.truth(B(!c.truth(c.method(v_bytes_174.get(),S("every"),&[c.func(v_callback_175,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button "),c.add(v_index_171.get(),D(1.0)),S(": binding bytes must be 0-255.")])])?);
}}
}}}}
store(&v_wanted_167,c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzApplyKeyDefaults")?,U,&[v_slots_166.get()])?);
{let v_attempt_178=Cell::new(U);store(&v_attempt_178,D(0.0));'v_loop_177: while c.truth(B(c.cmp(v_attempt_178.get(),c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"WRITE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_177_next: {{

let _=c.wait(c.method(this,S("sendOnly"),&[c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzEncodeSetKeys")?,U,&[v_slots_166.get()])?])?)?;
if c.truth(c.wait(c.method(this,S("keysMatch"),&[v_wanted_167.get()])?)?){return Ok(v_slots_166.get());}
}}let _={let old=v_attempt_178.get();let new=c.add(old,D(1.0));store(&v_attempt_178,new);old};}}
store(&v_last_168,c.wait(c.method(this,S("getKeys"),&[])?)?);
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the new button map (read back "),{if c.truth(v_last_168.get()){c.method(c.global("JSON"),S("stringify"),&[v_last_168.get()])?}else{S("no readable reply")}},S(").")])])?);
}
Ok(U)
}
// callback @ 377
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_184=caps[0];
let v_key_186=Cell::new(U);
let v_index_187=Cell::new(U);
store(&v_key_186,arg(args,0));
store(&v_index_187,arg(args,1));
Ok(c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"equalBinding")?,U,&[c.get(c.val(v_confirmed_184),v_index_187.get())?,v_key_186.get()])?)
}
// AjazzHidClient_keysMatch @ 370
fn v_AjazzHidClient_keysMatch_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wanted_180=Cell::new(U);
store(&v_wanted_180,arg(args,0));
{
let v_deadline_181=Cell::new(U);
let v_silent_182=Cell::new(U);
store(&v_deadline_181,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("confirmTimeoutMs"))?));
store(&v_silent_182,D(0.0));
let _=c.wait(c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"sleep")?,U,&[c.get(this,S("settleAfterWriteMs"))?])?)?;
{'v_loop_183: while true{c.step()?;'v_loop_183_next: {{
let v_confirmed_184=c.slot(U);
c.assign(v_confirmed_184,c.wait(c.method(this,S("getKeysOnce"),&[])?)?);
if c.truth(c.val(v_confirmed_184)){{

if c.truth(c.method(v_wanted_180.get(),S("every"),&[c.func(v_callback_185,false,Some(this),&[v_confirmed_184])])?){return Ok(B(true));}
let _={store(&v_silent_182,D(0.0))};
}}else{if c.truth(B(c.cmp({let old=v_silent_182.get();let new=c.add(old,D(1.0));store(&v_silent_182,new);new},D(3.0))>=0.0)){{

return Ok(B(false));
}}}
if c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadline_181.get())>=0.0)){return Ok(B(false));}
let _=c.wait(c.call(c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"sleep")?,U,&[c.load("m_drivers_ajazz_hid",super::m_drivers_ajazz_hid::init,"POLL_INTERVAL_MS")?])?)?;
}}}}
}
Ok(U)
}
// callback @ 408
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_196=Cell::new(U);
store(&v_slot_196,arg(args,0));
Ok({let v_obj_197=c.obj(&[]);c.copy(v_obj_197,v_slot_196.get())?;v_obj_197})
}
// AjazzHidClient_setButtonMapping @ 396
fn v_AjazzHidClient_setButtonMapping_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_189=Cell::new(U);
let v_actionLabel_190=Cell::new(U);
store(&v_button_189,arg(args,0));
store(&v_actionLabel_190,arg(args,1));
{
let v_index_191=Cell::new(U);
let v_binding_192=Cell::new(U);
let v_current_193=Cell::new(U);
let v_slots_194=Cell::new(U);
store(&v_index_191,c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_BUTTON_NAMES")?,S("indexOf"),&[v_button_189.get()])?);
if c.truth(B(c.cmp(v_index_191.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_189.get(),S("\" button.")])])?);}
if c.truth(B(c.eq(v_index_191.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[S("Left Click is fixed and cannot be reassigned.")])?);}
store(&v_binding_192,c.call(c.load("m_ajazz_index",super::m_ajazz_index::init,"ajazzFindButtonAction")?,U,&[v_actionLabel_190.get()])?);
if c.truth(B(!c.truth(v_binding_192.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_actionLabel_190.get(),S("\".")])])?);}
store(&v_current_193,c.wait(c.method(this,S("getKeys"),&[])?)?);
if c.truth(B(!c.truth(v_current_193.get()))){return Err(c.new_(c.global("Error"),&[S("Could not read the current button map from the mouse.")])?);}
store(&v_slots_194,c.method(v_current_193.get(),S("map"),&[c.func(v_callback_195,false,Some(this),&[])])?);
let _={let obj=v_slots_194.get();let key=v_index_191.get();c.set(obj,key,v_binding_192.get())?};
let _=c.wait(c.method(this,S("setKeys"),&[v_slots_194.get()])?)?;
}
Ok(U)
}
// callback @ 414
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_200=Cell::new(U);
store(&v_key_200,arg(args,0));
Ok({let v_obj_201=c.obj(&[]);c.copy(v_obj_201,v_key_200.get())?;v_obj_201})
}
// AjazzHidClient_resetButtonMap @ 413
fn v_AjazzHidClient_resetButtonMap_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("setKeys"),&[c.method(c.load("m_ajazz_index",super::m_ajazz_index::init,"AJAZZ_DEFAULT_KEYS")?,S("map"),&[c.func(v_callback_199,false,Some(this),&[])])?])?)?;
}
Ok(U)
}
// AjazzHidClient_fields @ 0
fn v_AjazzHidClient_fields_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("replyTimeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("settleAfterWriteMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("confirmTimeoutMs");c.set(obj,key,U)?};
let _={let obj=this;let key=S("lastGoodConfig");c.set(obj,key,Null)?};
}
Ok(U)
}
