// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/zaopin/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_zaopin_hid","HANDSHAKE_COMMAND",D(1.0));
c.define("m_drivers_zaopin_hid","IDENTIFY_RETRY_MS",D(30000.0));
c.define("m_drivers_zaopin_hid","ZaopinHidClient",{let class=c.class("ZaopinHidClient",c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,c.func(v_ZaopinHidClient_fields_16,false,None,&[]),c.func(v_ZaopinHidClient_constructor_1,false,None,&[]),&[(false,false,"identify",c.func(v_ZaopinHidClient_identify_3,true,None,&[])),
(false,false,"product",c.func(v_ZaopinHidClient_product_7,false,None,&[])),
(false,false,"displayName",c.func(v_ZaopinHidClient_displayName_13,false,None,&[])),
(true,false,"isSupported",c.func(v_ZaopinHidClient_isSupported_14,false,None,&[]))]);class});
Ok(U)
}
// ZaopinHidClient_constructor @ 22
fn v_ZaopinHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _=c.base(c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"ZaopinHidClient")?,this,&[v_device_2.get(),{let left=c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinProduct")?,U,&[c.get(v_device_2.get(),S("vendorId"))?,c.get(v_device_2.get(),S("productId"))?])?;if left.nil(){Null}else{left}}])?;
}
Ok(U)
}
// ZaopinHidClient_identify @ 31
fn v_ZaopinHidClient_identify_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.get(this,S("identitySettled"))?;if !c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("nextIdentifyAt"))?)<0.0)}else{left}}){return Ok(U);}
{let result=match (||->Result<Flow,V>{{
let v_reply_4=Cell::new(U);
let v_model_5=Cell::new(U);
store(&v_reply_4,c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinDecodeHandshake")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"HANDSHAKE_COMMAND")?,D(0.0),c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinEncodeHandshake")?,U,&[c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_HANDSHAKE_KEY")?])?])?)?])?);
if c.truth({let left=B(!c.truth(v_reply_4.get()));if !c.truth(left){{let left=B(c.eq(c.get(v_reply_4.get(),S("cid"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_reply_4.get(),S("mid"))?,D(0.0)))}else{left}}}else{left}}){{

let _={let obj=this;let key=S("nextIdentifyAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("identifyRetryMs"))?))?};
return Ok(Flow::Return(U));
}}
let _={let obj=this;let key=S("identitySettled");c.set(obj,key,B(true))?};
store(&v_model_5,{if c.truth(B(c.eq(c.get(v_reply_4.get(),S("cid"))?,c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_CID")?))){c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinModelForMid")?,U,&[c.get(v_reply_4.get(),S("mid"))?])?}else{U}});
if c.truth(v_model_5.get()){let _={let obj=this;let key=S("identity");c.set(obj,key,{let v_obj_6=c.obj(&[]);c.copy(v_obj_6,v_reply_4.get())?;
c.copy(v_obj_6,v_model_5.get())?;v_obj_6})?};}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("nextIdentifyAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("identifyRetryMs"))?))?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 61
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_maxHz_9=caps[0];
let v_rate_12=Cell::new(U);
store(&v_rate_12,arg(args,0));
Ok(B(c.cmp(v_rate_12.get(),c.val(v_maxHz_9))<=0.0))
}
// ZaopinHidClient_product @ 53
fn v_ZaopinHidClient_product_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_catalog_8=Cell::new(U);
let v_maxHz_9=c.slot(U);
store(&v_catalog_8,c.call(c.super_get(c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"ZaopinHidClient")?,this,S("product"))?,this,&[])?);
if c.truth({let left=B(!c.truth(v_catalog_8.get()));if !c.truth(left){B(!c.truth(c.get(this,S("identity"))?))}else{left}}){return Ok(v_catalog_8.get());}
c.assign(v_maxHz_9,c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinMaxPollingHz")?,U,&[c.get(c.get(this,S("identity"))?,S("type"))?])?);
return Ok({let v_obj_10=c.obj(&[]);c.copy(v_obj_10,v_catalog_8.get())?;
c.set(v_obj_10,S("maxDpi"),c.get(c.get(this,S("identity"))?,S("maxDpi"))?)?;
c.copy(v_obj_10,{if c.truth(c.val(v_maxHz_9)){c.obj(&[(S("pollingRates"),c.method(c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_POLLING_RATES")?,S("filter"),&[c.func(v_callback_11,false,Some(this),&[v_maxHz_9])])?)])}else{c.obj(&[])}})?;
c.copy(v_obj_10,{if c.truth(B(c.eq(c.get(c.get(this,S("identity"))?,S("sensor"))?,S("PAW3950")))){c.obj(&[(S("liftOffStopCodes"),c.load("m_zaopin_index",super::m_zaopin_index::init,"ZAOPIN_3950_LIFT_OFF_STOP_CODES")?)])}else{c.obj(&[(S("supportsLiftOffDistance"),B(true))])}})?;v_obj_10});
}
Ok(U)
}
// ZaopinHidClient_displayName @ 67
fn v_ZaopinHidClient_displayName_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("identity"))?){c.concat(&[S("Zaopin "),c.get(c.get(this,S("identity"))?,S("model"))?,S("")])}else{c.call(c.super_get(c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"ZaopinHidClient")?,this,S("displayName"))?,this,&[])?}});
}
Ok(U)
}
// ZaopinHidClient_isSupported @ 70
fn v_ZaopinHidClient_isSupported_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_15=Cell::new(U);
store(&v_device_15,arg(args,0));
{

return Ok({let left=B(!c.eq(c.call(c.load("m_zaopin_index",super::m_zaopin_index::init,"zaopinProduct")?,U,&[c.get(v_device_15.get(),S("vendorId"))?,c.get(v_device_15.get(),S("productId"))?])?,U));if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_15.get()])?}else{left}});
}
Ok(U)
}
// ZaopinHidClient_fields @ 0
fn v_ZaopinHidClient_fields_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("identity");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("identitySettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("nextIdentifyAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("identifyRetryMs");c.set(obj,key,c.load("m_drivers_zaopin_hid",super::m_drivers_zaopin_hid::init,"IDENTIFY_RETRY_MS")?)?};
}
Ok(U)
}
