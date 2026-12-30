// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m901.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m901","redragonM901EncodeDpi",c.func(v_redragonM901EncodeDpi_1,false,None,&[]));
c.define("m_redragon_m901","REDRAGON_M901_PRODUCT_ID",D(64606.0));
c.define("m_redragon_m901","REDRAGON_M901_REPLY_ADDRESS_BASE",D(96.0));
c.define("m_redragon_m901","REDRAGON_M901_MODEL",c.obj(&[(S("model"),S("M901")),
(S("productId"),c.load("m_redragon_m901",super::m_redragon_m901::init,"REDRAGON_M901_PRODUCT_ID")?),
(S("replyAddressBase"),c.load("m_redragon_m901",super::m_redragon_m901::init,"REDRAGON_M901_REPLY_ADDRESS_BASE")?),
(S("dpi"),c.obj(&[(S("labels"),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?),
(S("step"),D(100.0)),
(S("encode"),c.load("m_redragon_m901",super::m_redragon_m901::init,"redragonM901EncodeDpi")?),
(S("decode"),c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724DecodeDpi")?)]))]));
Ok(U)
}
// redragonM901EncodeDpi @ 23
fn v_redragonM901EncodeDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_labels_3=Cell::new(U);
store(&v_labels_3,c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.get(v_labels_3.get(),D(0.0))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.get(v_labels_3.get(),D(c.num(c.get(v_labels_3.get(),S("length"))?)-c.num(D(1.0))))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M901 DPI "),v_dpi_2.get(),S(" is outside "),c.get(v_labels_3.get(),D(0.0))?,S("-"),c.get(v_labels_3.get(),D(c.num(c.get(v_labels_3.get(),S("length"))?)-c.num(D(1.0))))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[v_dpi_2.get()])?);
}
Ok(U)
}
