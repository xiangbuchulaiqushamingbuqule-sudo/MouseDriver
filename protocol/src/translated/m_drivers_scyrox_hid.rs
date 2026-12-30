// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/scyrox/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_scyrox_hid","HANDSHAKE_COMMAND",D(1.0));
c.define("m_drivers_scyrox_hid","IDENTIFY_RETRY_MS",D(30000.0));
c.define("m_drivers_scyrox_hid","ScyroxHidClient",{let class=c.class("ScyroxHidClient",c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,c.func(v_ScyroxHidClient_fields_26,false,None,&[]),c.func(v_ScyroxHidClient_constructor_1,false,None,&[]),&[(false,false,"identify",c.func(v_ScyroxHidClient_identify_3,true,None,&[])),
(false,false,"catalogEntry",c.func(v_ScyroxHidClient_catalogEntry_8,false,None,&[])),
(false,false,"identifiedModel",c.func(v_ScyroxHidClient_identifiedModel_9,false,None,&[])),
(false,false,"product",c.func(v_ScyroxHidClient_product_10,false,None,&[])),
(false,false,"displayName",c.func(v_ScyroxHidClient_displayName_20,false,None,&[])),
(true,false,"isSupported",c.func(v_ScyroxHidClient_isSupported_22,false,None,&[])),
(false,false,"turboModeAddress",c.func(v_ScyroxHidClient_turboModeAddress_24,false,None,&[])),
(false,false,"linksTurboToPerformanceMode",c.func(v_ScyroxHidClient_linksTurboToPerformanceMode_25,false,None,&[]))]);class});
Ok(U)
}
// ScyroxHidClient_constructor @ 35
fn v_ScyroxHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _=c.base(c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,this,&[v_device_2.get(),{let left=c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxProduct")?,U,&[c.get(v_device_2.get(),S("vendorId"))?,c.get(v_device_2.get(),S("productId"))?])?;if left.nil(){Null}else{left}}])?;
}
Ok(U)
}
// ScyroxHidClient_identify @ 45
fn v_ScyroxHidClient_identify_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.get(this,S("identitySettled"))?;if !c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("nextIdentifyAt"))?)<0.0)}else{left}}){return Ok(U);}
if c.truth(B(!c.eq('v_opt_4: {c.get({let optional=c.method(this,S("catalogEntry"),&[])?;if optional.nil(){break 'v_opt_4 U;}optional},S("model"))?},S("V8")))){{

let _={let obj=this;let key=S("identitySettled");c.set(obj,key,B(true))?};
return Ok(U);
}}
{let result=match (||->Result<Flow,V>{{
let v_reply_5=Cell::new(U);
let v_identity_6=Cell::new(U);
store(&v_reply_5,c.wait(c.method(this,S("request"),&[c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"HANDSHAKE_COMMAND")?,D(0.0),c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxEncodeHandshake")?,U,&[c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_HANDSHAKE_KEY")?])?])?)?);
let _={let obj=this;let key=S("identitySettled");c.set(obj,key,B(true))?};
store(&v_identity_6,c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxDecodeHandshake")?,U,&[v_reply_5.get()])?);
if c.truth(B(c.eq('v_opt_7: {c.get({let optional=v_identity_6.get();if optional.nil(){break 'v_opt_7 U;}optional},S("cid"))?},c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_CID")?))){let _={let obj=this;let key=S("identity");c.set(obj,key,v_identity_6.get())?};}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("nextIdentifyAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("identifyRetryMs"))?))?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// ScyroxHidClient_catalogEntry @ 64
fn v_ScyroxHidClient_catalogEntry_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxProduct")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// ScyroxHidClient_identifiedModel @ 67
fn v_ScyroxHidClient_identifiedModel_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("identity"))?){{let left=c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxModelForMid")?,U,&[c.get(c.get(this,S("identity"))?,S("mid"))?])?;if left.nil(){Null}else{left}}}else{Null}});
}
Ok(U)
}
// ScyroxHidClient_product @ 78
fn v_ScyroxHidClient_product_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_catalog_11=Cell::new(U);
let v_rates_12=Cell::new(U);
let v__stops_13=Cell::new(U);
let v__debounce_14=Cell::new(U);
let v_shared_15=Cell::new(U);
store(&v_catalog_11,c.call(c.super_get(c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,this,S("product"))?,this,&[])?);
if c.truth({let left=B(!c.truth(v_catalog_11.get()));if !c.truth(left){B(!c.eq(c.get(v_catalog_11.get(),S("model"))?,S("V8")))}else{left}}){return Ok(v_catalog_11.get());}
store(&v_rates_12,{if c.truth({let left=B(!c.truth(c.get(v_catalog_11.get(),S("wireless"))?));if c.truth(left){B(c.eq('v_opt_16: {c.get({let optional=c.get(this,S("identity"))?;if optional.nil(){break 'v_opt_16 U;}optional},S("type"))?},c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_TYPE_WIRED_8K")?))}else{left}}){c.obj(&[(S("pollingRates"),c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_POLLING_RATES_8K")?)])}else{c.obj(&[])}});
if c.truth(B(!c.eq(c.method(this,S("identifiedModel"),&[])?,Null))){return Ok({let v_obj_17=c.obj(&[]);c.copy(v_obj_17,v_catalog_11.get())?;
c.copy(v_obj_17,v_rates_12.get())?;v_obj_17});}
let v_v_18=v_catalog_11.get();store(&v__stops_13,c.get(v_v_18,S("liftOffStopCodes"))?);store(&v__debounce_14,c.get(v_v_18,S("maxDebounceMs"))?);store(&v_shared_15,c.except(v_v_18,&[S("liftOffStopCodes"),S("maxDebounceMs")])?);
return Ok({let v_obj_19=c.obj(&[]);c.copy(v_obj_19,v_shared_15.get())?;
c.copy(v_obj_19,v_rates_12.get())?;
c.set(v_obj_19,S("supportsAngleTuning"),B(false))?;
c.set(v_obj_19,S("supportsFactoryReset"),B(false))?;v_obj_19});
}
Ok(U)
}
// ScyroxHidClient_displayName @ 90
fn v_ScyroxHidClient_displayName_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_21=Cell::new(U);
store(&v_model_21,c.method(this,S("identifiedModel"),&[])?);
return Ok({if c.truth(v_model_21.get()){c.concat(&[S("Scyrox "),v_model_21.get(),S("")])}else{c.call(c.super_get(c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,this,S("displayName"))?,this,&[])?}});
}
Ok(U)
}
// ScyroxHidClient_isSupported @ 94
fn v_ScyroxHidClient_isSupported_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_23=Cell::new(U);
store(&v_device_23,arg(args,0));
{

return Ok({let left=B(!c.eq(c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxProduct")?,U,&[c.get(v_device_23.get(),S("vendorId"))?,c.get(v_device_23.get(),S("productId"))?])?,U));if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_23.get()])?}else{left}});
}
Ok(U)
}
// ScyroxHidClient_turboModeAddress @ 99
fn v_ScyroxHidClient_turboModeAddress_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_V8S_20K_ADDRESS")?);
}
Ok(U)
}
// ScyroxHidClient_linksTurboToPerformanceMode @ 106
fn v_ScyroxHidClient_linksTurboToPerformanceMode_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(true));
}
Ok(U)
}
// ScyroxHidClient_fields @ 0
fn v_ScyroxHidClient_fields_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identitySettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("nextIdentifyAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("identifyRetryMs");c.set(obj,key,c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"IDENTIFY_RETRY_MS")?)?};
}
Ok(U)
}
