// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ajazz/ak820.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ajazz_ak820","ajazzAk820ProductName",c.func(v_ajazzAk820ProductName_1,false,None,&[]));
c.define("m_ajazz_ak820","AJAZZ_AK820_VENDOR_ID",D(6700.0));
c.define("m_ajazz_ak820","AJAZZ_AK820_WIRED_PID",D(38405.0));
c.define("m_ajazz_ak820","AJAZZ_AK820_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"AJAZZ_AK820_WIRED_PID")?])])?);
c.define("m_ajazz_ak820","AJAZZ_AK820_USAGE_PAGES",c.new_(c.global("Set"),&[c.list(&[D(65280.0),D(65376.0)])])?);
Ok(U)
}
// ajazzAk820ProductName @ 36
fn v_ajazzAk820ProductName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=Cell::new(U);
store(&v_productId_2,arg(args,0));
{

'v_switch_3:{let disc=v_productId_2.get();let start=if c.eq(disc,c.load("m_ajazz_ak820",super::m_ajazz_ak820::init,"AJAZZ_AK820_WIRED_PID")?){0}else {1};if start<=0 {return Ok(S("Ajazz AK820 (Wired)"));}
if start<=1 {return Ok(c.concat(&[S("Ajazz (PID 0x"),c.method(c.method(v_productId_2.get(),S("toString"),&[D(16.0)])?,S("toUpperCase"),&[])?,S(")")]));}}
}
Ok(U)
}
