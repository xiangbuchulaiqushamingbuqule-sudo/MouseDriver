// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// fantech/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_fantech_index","RATES_4K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
c.define("m_fantech_index","RATES_8K",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_fantech_index","FANTECH_VENDOR_ID",D(12625.0));
c.define("m_fantech_index","FANTECH_COMPX_VENDOR_ID",D(13652.0));
c.define("m_fantech_index","FANTECH_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(20541.0),c.obj(&[(S("model"),S("WG14P Yari Pro Wireless 8K Gaming Mouse")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_fantech_index",super::m_fantech_index::init,"RATES_8K")?),
(S("maxDpi"),D(42000.0))])])])])?);
c.define("m_fantech_index","FANTECH_COMPX_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(62753.0),c.obj(&[(S("model"),S("Helios II Pro")),
(S("wireless"),B(true)),
(S("pollingRates"),c.load("m_fantech_index",super::m_fantech_index::init,"RATES_4K")?),
(S("maxDpi"),D(26000.0))])])])])?);
c.define("m_fantech_index","FANTECH_COMPX_PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_fantech_index",super::m_fantech_index::init,"FANTECH_COMPX_PRODUCTS")?,S("keys"),&[])?])?);
Ok(U)
}
