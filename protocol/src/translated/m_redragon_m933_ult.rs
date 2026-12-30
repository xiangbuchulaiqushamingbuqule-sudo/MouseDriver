// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m933-ult.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m933_ult","redragonCompxProduct",c.func(v_redragonCompxProduct_1,false,None,&[]));
c.define("m_redragon_m933_ult","REDRAGON_COMPX_VENDOR_ID",D(13652.0));
c.define("m_redragon_m933_ult","REDRAGON_M933_ULT_WIRELESS_PID",D(64309.0));
c.define("m_redragon_m933_ult","REDRAGON_M933_ULT_WIRED_PID",D(64310.0));
c.define("m_redragon_m933_ult","REDRAGON_COMPX_CID",D(23.0));
c.define("m_redragon_m933_ult","REDRAGON_M933_ULT_MID",D(47.0));
c.define("m_redragon_m933_ult","RATES_WIRED",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_redragon_m933_ult","RATES_8K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_redragon_m933_ult","REDRAGON_COMPX_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_M933_ULT_WIRELESS_PID")?,c.obj(&[(S("model"),S("M933-ULT")),
(S("brand"),S("Redragon")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"RATES_8K")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("om76")),
(S("verified"),B(true)),
(S("minDpi"),D(10.0)),
(S("maxDpi"),D(45000.0)),
(S("dpiStep"),D(10.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(true)),
(S("liftOffStopCodes"),c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(2.0))])),
(S("supportsAngleTuning"),B(false)),
(S("supportsFactoryReset"),B(false))])]),c.list(&[c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_M933_ULT_WIRED_PID")?,c.obj(&[(S("model"),S("M933-ULT")),
(S("brand"),S("Redragon")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"RATES_WIRED")?),
(S("rateFamily"),S("pulsar")),
(S("dpiLayout"),S("om76")),
(S("verified"),B(true)),
(S("minDpi"),D(10.0)),
(S("maxDpi"),D(45000.0)),
(S("dpiStep"),D(10.0)),
(S("maxDpiStages"),D(5.0)),
(S("supportsLiftOffDistance"),B(true)),
(S("liftOffStopCodes"),c.obj(&[(S("Low"),D(1.0)),
(S("Medium"),D(2.0))])),
(S("supportsAngleTuning"),B(false)),
(S("supportsFactoryReset"),B(false))])])])])?);
c.define("m_redragon_m933_ult","REDRAGON_COMPX_PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_COMPX_PRODUCTS")?,S("keys"),&[])?])?);
Ok(U)
}
// redragonCompxProduct @ 55
fn v_redragonCompxProduct_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_2=Cell::new(U);
let v_productId_3=Cell::new(U);
store(&v_vendorId_2,arg(args,0));
store(&v_productId_3,arg(args,1));
{

if c.truth(B(!c.eq(v_vendorId_2.get(),c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_COMPX_VENDOR_ID")?))){return Ok(U);}
return Ok(c.method(c.load("m_redragon_m933_ult",super::m_redragon_m933_ult::init,"REDRAGON_COMPX_PRODUCTS")?,S("get"),&[v_productId_3.get()])?);
}
Ok(U)
}
