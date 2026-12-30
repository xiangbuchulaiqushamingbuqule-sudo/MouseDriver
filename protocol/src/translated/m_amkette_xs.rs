// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// amkette/xs.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_amkette_xs","compactName",c.func(v_compactName_1,false,None,&[]));
c.define("m_amkette_xs","amketteXsModel",c.func(v_amketteXsModel_3,false,None,&[]));
c.define("m_amkette_xs","amketteIsReceiverName",c.func(v_amketteIsReceiverName_10,false,None,&[]));
c.define("m_amkette_xs","amketteBluetoothSlot",c.func(v_amketteBluetoothSlot_12,false,None,&[]));
c.define("m_amkette_xs","AMKETTE_XS_BLUETOOTH_PRODUCT_ID",D(621.0));
c.define("m_amkette_xs","AMKETTE_XS_USAGE",D(0.0));
c.define("m_amkette_xs","AMKETTE_XS_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_BLUETOOTH_PRODUCT_ID")?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRED_PRODUCT_ID")?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRELESS_PRODUCT_ID")?])])?);
c.define("m_amkette_xs","AMKETTE_XS_MODELS",c.literal("[{\"name\":\"XS Flow 2 Speed\",\"productStrings\":[\"XS Speed\"],\"bluetoothLabel\":\"XS speed\",\"lightingScheme\":1,\"verified\":true},{\"name\":\"XS Flow Plus\",\"productStrings\":[\"XS Flow+\"],\"bluetoothLabel\":null,\"lightingScheme\":3,\"verified\":false},{\"name\":\"XS Natural Plus\",\"productStrings\":[\"XS Natural+\"],\"bluetoothLabel\":null,\"lightingScheme\":4,\"verified\":false}]")?);
c.define("m_amkette_xs","AMKETTE_XS_FALLBACK_NAME",S("XS series"));
Ok(U)
}
// compactName @ 38
fn v_compactName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_2=Cell::new(U);
store(&v_name_2,arg(args,0));
{

return Ok(c.method(c.method(c.method(v_name_2.get(),S("trim"),&[])?,S("toLowerCase"),&[])?,S("replace"),&[c.pattern("[\\s_-]+","g"),S("")])?);
}
Ok(U)
}
// callback @ 50
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_compact_5=caps[0];
let v_label_9=Cell::new(U);
store(&v_label_9,arg(args,0));
Ok(B(c.eq(c.val(v_compact_5),c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"compactName")?,U,&[v_label_9.get()])?)))
}
// callback @ 50
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_compact_5=caps[0];
let v_productName_4=caps[1];
let v_model_7=Cell::new(U);
store(&v_model_7,arg(args,0));
Ok({let left=c.method(c.get(v_model_7.get(),S("productStrings"))?,S("some"),&[c.func(v_callback_8,false,Some(this),&[v_compact_5])])?;if !c.truth(left){B(!c.eq(c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"amketteBluetoothSlot")?,U,&[c.val(v_productName_4),v_model_7.get()])?,Null))}else{left}})
}
// amketteXsModel @ 46
fn v_amketteXsModel_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productName_4=c.slot(U);
c.assign(v_productName_4,arg(args,0));
{
let v_compact_5=c.slot(U);
c.assign(v_compact_5,c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"compactName")?,U,&[{let left=c.val(v_productName_4);if left.nil(){S("")}else{left}}])?);
if c.truth(B(c.eq(c.val(v_compact_5),S("")))){return Ok(Null);}
return Ok({let left=c.method(c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_MODELS")?,S("find"),&[c.func(v_callback_6,false,Some(this),&[v_compact_5,v_productName_4])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// amketteIsReceiverName @ 63
fn v_amketteIsReceiverName_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_11=Cell::new(U);
store(&v_name_11,arg(args,0));
{

return Ok(c.method(c.pattern("receiver|dongle","i"),S("test"),&[{let left=v_name_11.get();if left.nil(){S("")}else{left}}])?);
}
Ok(U)
}
// amketteBluetoothSlot @ 67
fn v_amketteBluetoothSlot_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productName_13=Cell::new(U);
let v_model_14=Cell::new(U);
store(&v_productName_13,arg(args,0));
store(&v_model_14,arg(args,1));
{
let v_compact_15=Cell::new(U);
store(&v_compact_15,c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"compactName")?,U,&[{let left=v_productName_13.get();if left.nil(){S("")}else{left}}])?);
{'v_loop_16: for elem in c.items({if c.truth(v_model_14.get()){c.list(&[v_model_14.get()])}else{c.load("m_amkette_xs",super::m_amkette_xs::init,"AMKETTE_XS_MODELS")?}})?{c.step()?;let v_candidate_17=Cell::new(U);store(&v_candidate_17,elem);'v_loop_16_next: {{
let v_base_18=Cell::new(U);
let v_slot_19=Cell::new(U);
if c.truth(B(c.eq(c.get(v_candidate_17.get(),S("bluetoothLabel"))?,Null))){break 'v_loop_16_next;}
store(&v_base_18,c.call(c.load("m_amkette_xs",super::m_amkette_xs::init,"compactName")?,U,&[c.get(v_candidate_17.get(),S("bluetoothLabel"))?])?);
store(&v_slot_19,c.method(c.pattern("^[123]$",""),S("exec"),&[c.method(v_compact_15.get(),S("slice"),&[c.get(v_base_18.get(),S("length"))?])?])?);
if c.truth({let left=c.method(v_compact_15.get(),S("startsWith"),&[v_base_18.get()])?;if c.truth(left){v_slot_19.get()}else{left}}){return Ok(c.call(c.global("Number"),U,&[c.get(v_slot_19.get(),D(0.0))?])?);}
}}}}
return Ok(Null);
}
Ok(U)
}
