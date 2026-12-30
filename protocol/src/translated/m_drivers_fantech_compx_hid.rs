// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/fantech/compx-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_fantech_compx_hid","FantechCompxHidClient",{let class=c.class("FantechCompxHidClient",c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,U,U,&[(true,false,"isSupported",c.func(v_FantechCompxHidClient_isSupported_1,false,None,&[])),
(false,false,"readStatus",c.func(v_FantechCompxHidClient_readStatus_3,true,None,&[]))]);class});
Ok(U)
}
// FantechCompxHidClient_isSupported @ 8
fn v_FantechCompxHidClient_isSupported_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_2.get(),S("vendorId"))?,c.load("m_fantech_index",super::m_fantech_index::init,"FANTECH_COMPX_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_fantech_index",super::m_fantech_index::init,"FANTECH_COMPX_PRODUCT_IDS")?,S("has"),&[c.get(v_device_2.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,S("hasConfigCollection"),&[v_device_2.get()])?}else{left}});
}
Ok(U)
}
// FantechCompxHidClient_readStatus @ 13
fn v_FantechCompxHidClient_readStatus_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_4=Cell::new(U);
let v_product_5=Cell::new(U);
store(&v_status_4,c.wait(c.call(c.super_get(c.load("m_drivers_fantech_compx_hid",super::m_drivers_fantech_compx_hid::init,"FantechCompxHidClient")?,this,S("readStatus"))?,this,&[])?)?);
store(&v_product_5,c.method(c.load("m_fantech_index",super::m_fantech_index::init,"FANTECH_COMPX_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok({let v_obj_6=c.obj(&[]);c.copy(v_obj_6,v_status_4.get())?;
c.set(v_obj_6,S("brand"),S("Fantech"))?;
c.set(v_obj_6,S("name"),{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){{if c.truth(v_product_5.get()){c.concat(&[S("Fantech "),c.get(v_product_5.get(),S("model"))?,S("")])}else{S("Fantech Mouse")}}}else{left}})?;v_obj_6});
}
Ok(U)
}
