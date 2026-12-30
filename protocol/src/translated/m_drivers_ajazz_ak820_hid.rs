// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/ajazz/ak820-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_ajazz_ak820_hid","AjazzAk820HidClient",{let class=c.class("AjazzAk820HidClient",U,c.func(v_AjazzAk820HidClient_fields_14,false,None,&[]),c.func(v_AjazzAk820HidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_AjazzAk820HidClient_isSupported_3,false,None,&[])),
(true,false,"hasVendorCollection",c.func(v_AjazzAk820HidClient_hasVendorCollection_5,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_AjazzAk820HidClient_getDpiOptions_9,false,None,&[])),
(false,false,"open",c.func(v_AjazzAk820HidClient_open_10,true,None,&[])),
(false,false,"close",c.func(v_AjazzAk820HidClient_close_11,true,None,&[])),
(false,false,"readStatus",c.func(v_AjazzAk820HidClient_readStatus_12,true,None,&[]))]);class});
Ok(U)
}
// AjazzAk820HidClient_constructor @ 29
fn v_AjazzAk820HidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// AjazzAk820HidClient_isSupported @ 37
fn v_AjazzAk820HidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"AJAZZ_AK820_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"AJAZZ_AK820_PRODUCT_IDS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.method(c.load("m_drivers_ajazz_ak820_hid",super::m_drivers_ajazz_ak820_hid::init,"AjazzAk820HidClient")?,S("hasVendorCollection"),&[c.get(v_device_4.get(),S("collections"))?])?);
}
Ok(U)
}
// AjazzAk820HidClient_hasVendorCollection @ 44
fn v_AjazzAk820HidClient_hasVendorCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_6=Cell::new(U);
store(&v_collections_6,arg(args,0));
{

{'v_loop_7: for elem in c.items(v_collections_6.get())?{c.step()?;let v_col_8=Cell::new(U);store(&v_col_8,elem);'v_loop_7_next: {{

if c.truth(c.method(c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"AJAZZ_AK820_USAGE_PAGES")?,S("has"),&[c.get(v_col_8.get(),S("usagePage"))?])?){return Ok(B(true));}
if c.truth(c.method(c.load("m_drivers_ajazz_ak820_hid",super::m_drivers_ajazz_ak820_hid::init,"AjazzAk820HidClient")?,S("hasVendorCollection"),&[c.get(v_col_8.get(),S("children"))?])?){return Ok(B(true));}
}}}}
return Ok(B(false));
}
Ok(U)
}
// AjazzAk820HidClient_getDpiOptions @ 54
fn v_AjazzAk820HidClient_getDpiOptions_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// AjazzAk820HidClient_open @ 57
fn v_AjazzAk820HidClient_open_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// AjazzAk820HidClient_close @ 61
fn v_AjazzAk820HidClient_close_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// AjazzAk820HidClient_readStatus @ 70
fn v_AjazzAk820HidClient_readStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_13=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_name_13,c.call(c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"ajazzAk820ProductName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok(c.obj(&[(S("brand"),S("AJAZZ")),
(S("name"),v_name_13.get()),
(S("ui"),c.obj(&[(S("family"),S("ajazz-ak820")),
(S("settingsReady"),B(false)),
(S("defaultDisplayName"),v_name_13.get()),
(S("statusNote"),c.add(S("Settings not yet available — protocol capture needed. "),S("See src/drivers/ajazz/ak820-hid.ts for how to extend this driver.")))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[v_name_13.get()]))]));
}
Ok(U)
}
// AjazzAk820HidClient_fields @ 0
fn v_AjazzAk820HidClient_fields_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
