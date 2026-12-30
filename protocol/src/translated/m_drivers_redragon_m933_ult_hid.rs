// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/redragon/m933-ult-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_redragon_m933_ult_hid","HANDSHAKE_COMMAND",D(1.0));
c.define("m_drivers_redragon_m933_ult_hid","RedragonCompxHidClient",{let class=c.class("RedragonCompxHidClient",c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,U,c.func(v_RedragonCompxHidClient_constructor_1,false,None,&[]),&[(false,false,"checkPairedMouse",c.func(v_RedragonCompxHidClient_checkPairedMouse_3,true,None,&[])),
(false,false,"transaction",c.func(v_RedragonCompxHidClient_transaction_5,true,None,&[])),
(false,false,"displayName",c.func(v_RedragonCompxHidClient_displayName_8,false,None,&[])),
(true,false,"isSupported",c.func(v_RedragonCompxHidClient_isSupported_9,false,None,&[]))]);class});
Ok(U)
}
// RedragonCompxHidClient_constructor @ 14
fn v_RedragonCompxHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _=c.base(c.load("m_drivers_redragon_m933_ult_hid",super::m_drivers_redragon_m933_ult_hid::init,"RedragonCompxHidClient")?,this,&[v_device_2.get(),{let left=c.call(c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"redragonCompxProduct")?,U,&[c.get(v_device_2.get(),S("vendorId"))?,c.get(v_device_2.get(),S("productId"))?])?;if left.nil(){Null}else{left}}])?;
}
Ok(U)
}
// RedragonCompxHidClient_checkPairedMouse @ 17
fn v_RedragonCompxHidClient_checkPairedMouse_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identity_4=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isWireless"),&[])?))){return Ok(U);}
store(&v_identity_4,c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxDecodeHandshake")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_redragon_m933_ult_hid",super::m_drivers_redragon_m933_ult_hid::init,"HANDSHAKE_COMMAND")?,D(0.0),c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxEncodeHandshake")?,U,&[c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_HANDSHAKE_KEY")?])?])?)?])?);
if c.truth({let left=B(!c.truth(v_identity_4.get()));if !c.truth(left){{let left=B(c.eq(c.get(v_identity_4.get(),S("cid"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_identity_4.get(),S("mid"))?,D(0.0)))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The receiver did not say which mouse is paired. The mouse may be asleep or out of range.")])?);
}}
if c.truth({let left=B(!c.eq(c.get(v_identity_4.get(),S("cid"))?,c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_COMPX_CID")?));if !c.truth(left){B(!c.eq(c.get(v_identity_4.get(),S("mid"))?,c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_M933_ULT_MID")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The paired mouse (CID "),c.get(v_identity_4.get(),S("cid"))?,S(", MID "),c.get(v_identity_4.get(),S("mid"))?,S(") is not a Redragon M933-ULT.")])])?);
}}
}
Ok(U)
}
// callback @ 29
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_operation_6=caps[0];


{

let _=c.wait(c.method(this,S("checkPairedMouse"),&[])?)?;
return Ok(c.wait(c.call(c.val(v_operation_6),U,&[])?)?);
}
Ok(U)
}
// RedragonCompxHidClient_transaction @ 28
fn v_RedragonCompxHidClient_transaction_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_6=c.slot(U);
c.assign(v_operation_6,arg(args,0));
{

return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_redragon_m933_ult_hid",super::m_drivers_redragon_m933_ult_hid::init,"RedragonCompxHidClient")?,this,S("transaction"))?,this,&[c.func(v_callback_7,true,Some(this),&[v_operation_6])])?)?);
}
Ok(U)
}
// RedragonCompxHidClient_displayName @ 34
fn v_RedragonCompxHidClient_displayName_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Redragon M933-ULT"));
}
Ok(U)
}
// RedragonCompxHidClient_isSupported @ 37
fn v_RedragonCompxHidClient_isSupported_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_10=Cell::new(U);
store(&v_device_10,arg(args,0));
{

return Ok({let left=B(!c.eq(c.call(c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"redragonCompxProduct")?,U,&[c.get(v_device_10.get(),S("vendorId"))?,c.get(v_device_10.get(),S("productId"))?])?,U));if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_10.get()])?}else{left}});
}
Ok(U)
}
