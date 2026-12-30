// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m808.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m808","redragonM808EncodeDpi",c.func(v_redragonM808EncodeDpi_1,false,None,&[]));
c.define("m_redragon_m808","REDRAGON_M808_PRODUCT_ID",D(64607.0));
c.define("m_redragon_m808","REDRAGON_M808_MAX_DPI",D(6200.0));
c.define("m_redragon_m808","REDRAGON_M808_DPI_LABELS",c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?,S("filter"),&[c.func(v_callback_4,false,Some(this),&[])])?);
c.define("m_redragon_m808","REDRAGON_M808_EFFECTS",c.method(c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_EFFECTS")?,S("map"),&[c.func(v_callback_6,false,Some(this),&[])])?);
c.define("m_redragon_m808","REDRAGON_M808_MODEL",c.obj(&[(S("model"),S("M808")),
(S("productId"),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_PRODUCT_ID")?),
(S("replyAddressBase"),D(96.0)),
(S("dpi"),c.obj(&[(S("labels"),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_DPI_LABELS")?),
(S("step"),D(100.0)),
(S("encode"),c.load("m_redragon_m808",super::m_redragon_m808::init,"redragonM808EncodeDpi")?),
(S("decode"),c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724DecodeDpi")?)])),
(S("lighting"),S("profileEffects")),
(S("profileEffects"),c.obj(&[(S("effects"),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_EFFECTS")?),
(S("defaultSpeed"),D(4.0)),
(S("fixedByte7"),D(2.0))]))]));
Ok(U)
}
// redragonM808EncodeDpi @ 20
fn v_redragonM808EncodeDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_labels_3=Cell::new(U);
store(&v_labels_3,c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_DPI_LABELS")?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.get(v_labels_3.get(),D(0.0))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MAX_DPI")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M808 DPI "),v_dpi_2.get(),S(" is outside "),c.get(v_labels_3.get(),D(0.0))?,S("-"),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MAX_DPI")?,S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[v_dpi_2.get()])?);
}
Ok(U)
}
// callback @ 18
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_5=Cell::new(U);
store(&v_dpi_5,arg(args,0));
Ok(B(c.cmp(v_dpi_5.get(),c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MAX_DPI")?)<=0.0))
}
// callback @ 28
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_7=Cell::new(U);
store(&v_effect_7,arg(args,0));
Ok({if c.truth(B(c.eq(c.get(v_effect_7.get(),S("name"))?,S("Single Flash")))){{let v_obj_8=c.obj(&[]);c.copy(v_obj_8,v_effect_7.get())?;
c.set(v_obj_8,S("color"),B(true))?;v_obj_8}}else{v_effect_7.get()}})
}
