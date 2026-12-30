// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/fater/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_fater_hid","FaterHidClient",{let class=c.class("FaterHidClient",U,c.func(v_FaterHidClient_fields_24,false,None,&[]),c.func(v_FaterHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_FaterHidClient_isSupported_3,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_FaterHidClient_getDpiOptions_8,false,None,&[])),
(false,false,"open",c.func(v_FaterHidClient_open_9,true,None,&[])),
(false,false,"close",c.func(v_FaterHidClient_close_10,true,None,&[])),
(false,false,"readStatus",c.func(v_FaterHidClient_readStatus_11,true,None,&[])),
(false,false,"query",c.func(v_FaterHidClient_query_18,false,None,&[]))]);class});
Ok(U)
}
// FaterHidClient_constructor @ 13
fn v_FaterHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 21
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_5=caps[0];
let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_7.get(),S("usagePage"))?,c.load("m_fater_index",super::m_fater_index::init,"FATER_CONFIG_USAGE_PAGE")?));if !c.truth(left){c.method(c.get(v_collection_7.get(),S("children"))?,S("some"),&[c.val(v_search_5)])?}else{left}})
}
// FaterHidClient_isSupported @ 16
fn v_FaterHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_search_5=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_fater_index",super::m_fater_index::init,"FATER_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_fater_index",super::m_fater_index::init,"FATER_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_4.get(),S("productId"))?])?))){return Ok(B(false));}
c.assign(v_search_5,c.func(v_callback_6,false,Some(this),&[v_search_5]));
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.val(v_search_5)])?);
}
Ok(U)
}
// FaterHidClient_getDpiOptions @ 24
fn v_FaterHidClient_getDpiOptions_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// FaterHidClient_open @ 27
fn v_FaterHidClient_open_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// FaterHidClient_close @ 31
fn v_FaterHidClient_close_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// FaterHidClient_readStatus @ 35
fn v_FaterHidClient_readStatus_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_divider_12=Cell::new(U);
let v_profile_13=Cell::new(U);
let v_pollingRateHz_14=Cell::new(U);
let v_name_15=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_divider_12,c.wait(c.method(this,S("query"),&[c.get(c.load("m_fater_index",super::m_fater_index::init,"FATER_CMD")?,S("reportRateDivider"))?])?)?);
store(&v_profile_13,c.wait(c.method(this,S("query"),&[c.get(c.load("m_fater_index",super::m_fater_index::init,"FATER_CMD")?,S("profile"))?])?)?);
store(&v_pollingRateHz_14,{if c.truth(B(c.eq(v_divider_12.get(),Null))){Null}else{c.call(c.load("m_fater_index",super::m_fater_index::init,"faterDividerToHz")?,U,&[v_divider_12.get()])?}});
store(&v_name_15,{let left=c.method(c.load("m_fater_index",super::m_fater_index::init,"FATER_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){{let left='v_opt_16: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_16 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Fater mouse")}else{left}}}else{left}});
return Ok(c.obj(&[(S("brand"),S("Fater")),
(S("name"),v_name_15.get()),
(S("ui"),c.obj(&[(S("family"),S("fater")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(!c.eq(v_pollingRateHz_14.get(),Null))),
(S("hideUnsupportedPollingRates"),B(true)),
(S("statusNote"),{if c.truth(B(c.eq(v_pollingRateHz_14.get(),Null))){S("The mouse did not answer its polling-rate query, so nothing could be read.")}else{S("Read-only for now: polling rate and active profile. DPI lives in a config page WebHID cannot read on Windows.")}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),{let left=v_pollingRateHz_14.get();if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.load("m_fater_index",super::m_fater_index::init,"FATER_POLLING_RATES")?)?);v_v_17})),
(S("activeProfile"),v_profile_13.get()),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wired")),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// callback @ 67
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_19=caps[0];


{

{let result=match (||->Result<Flow,V>{{
let v_view_22=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_fater_index",super::m_fater_index::init,"FATER_REPORT_ID")?,c.call(c.load("m_fater_index",super::m_fater_index::init,"faterEncodeGet")?,U,&[c.val(v_command_19)])?])?)?;
store(&v_view_22,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_fater_index",super::m_fater_index::init,"FATER_REPORT_ID")?])?)?);
return Ok(Flow::Return(c.call(c.load("m_fater_index",super::m_fater_index::init,"faterDecodeValue")?,U,&[c.new_(c.global("Uint8Array"),&[c.get(v_view_22.get(),S("buffer"))?,c.get(v_view_22.get(),S("byteOffset"))?,c.get(v_view_22.get(),S("byteLength"))?])?,c.val(v_command_19)])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 77
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// FaterHidClient_query @ 66
fn v_FaterHidClient_query_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_19=c.slot(U);
c.assign(v_command_19,arg(args,0));
{
let v_run_20=Cell::new(U);
store(&v_run_20,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_21,true,Some(this),&[v_command_19])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_20.get(),S("catch"),&[c.func(v_callback_23,false,Some(this),&[])])?)?};
return Ok(v_run_20.get());
}
Ok(U)
}
// FaterHidClient_fields @ 0
fn v_FaterHidClient_fields_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
