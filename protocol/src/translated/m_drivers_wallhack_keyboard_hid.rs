// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/wallhack/keyboard-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_wallhack_keyboard_hid","WallhackKeyboardHidClient",{let class=c.class("WallhackKeyboardHidClient",U,c.func(v_WallhackKeyboardHidClient_fields_15,false,None,&[]),c.func(v_WallhackKeyboardHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_WallhackKeyboardHidClient_isSupported_3,false,None,&[])),
(true,false,"commandCollection",c.func(v_WallhackKeyboardHidClient_commandCollection_6,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_WallhackKeyboardHidClient_getDpiOptions_11,false,None,&[])),
(false,false,"open",c.func(v_WallhackKeyboardHidClient_open_12,true,None,&[])),
(false,false,"close",c.func(v_WallhackKeyboardHidClient_close_13,true,None,&[])),
(false,false,"readStatus",c.func(v_WallhackKeyboardHidClient_readStatus_14,true,None,&[]))]);class});
Ok(U)
}
// WallhackKeyboardHidClient_constructor @ 14
fn v_WallhackKeyboardHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// WallhackKeyboardHidClient_isSupported @ 22
fn v_WallhackKeyboardHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_vendorOk_5=Cell::new(U);
store(&v_vendorOk_5,{let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_VENDOR_ID")?));if !c.truth(left){B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEYBOARD_ALT_VENDOR_ID")?))}else{left}});
if c.truth(B(!c.truth(v_vendorOk_5.get()))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEYBOARD_PRODUCT_IDS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(B(!c.eq(c.method(c.load("m_drivers_wallhack_keyboard_hid",super::m_drivers_wallhack_keyboard_hid::init,"WallhackKeyboardHidClient")?,S("commandCollection"),&[c.get(v_device_4.get(),S("collections"))?])?,Null)));
}
Ok(U)
}
// WallhackKeyboardHidClient_commandCollection @ 31
fn v_WallhackKeyboardHidClient_commandCollection_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_7=Cell::new(U);
store(&v_collections_7,arg(args,0));
{

{'v_loop_8: for elem in c.items(v_collections_7.get())?{c.step()?;let v_collection_9=Cell::new(U);store(&v_collection_9,elem);'v_loop_8_next: {{
let v_nested_10=Cell::new(U);
if c.truth(B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEYBOARD_USAGE_PAGE")?))){{

return Ok(v_collection_9.get());
}}
store(&v_nested_10,c.method(c.load("m_drivers_wallhack_keyboard_hid",super::m_drivers_wallhack_keyboard_hid::init,"WallhackKeyboardHidClient")?,S("commandCollection"),&[c.get(v_collection_9.get(),S("children"))?])?);
if c.truth(v_nested_10.get()){return Ok(v_nested_10.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// WallhackKeyboardHidClient_getDpiOptions @ 44
fn v_WallhackKeyboardHidClient_getDpiOptions_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// WallhackKeyboardHidClient_open @ 47
fn v_WallhackKeyboardHidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// WallhackKeyboardHidClient_close @ 51
fn v_WallhackKeyboardHidClient_close_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// WallhackKeyboardHidClient_readStatus @ 55
fn v_WallhackKeyboardHidClient_readStatus_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.obj(&[(S("brand"),S("WALLHACK")),
(S("name"),c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackKeyboardName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?),
(S("ui"),c.obj(&[(S("family"),S("wallhack-keyboard")),
(S("settingsReady"),B(false)),
(S("defaultDisplayName"),c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackKeyboardName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?)])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("USB")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[c.call(c.load("m_wallhack_index",super::m_wallhack_index::init,"wallhackKeyboardName")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?]))]));
}
Ok(U)
}
// WallhackKeyboardHidClient_fields @ 0
fn v_WallhackKeyboardHidClient_fields_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
