// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// vortexseries/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_vortexseries_index","VORTEXSERIES_OEM_VENDOR_ID",D(7511.0));
c.define("m_vortexseries_index","VORTEXSERIES_IGNIX_F3_PRO_WIRED_PID",D(8475.0));
c.define("m_vortexseries_index","VORTEXSERIES_IGNIX_F3_PRO_WIRELESS_PID",D(64096.0));
c.define("m_vortexseries_index","VORTEXSERIES_IGNIX_F3_PRO_MODEL_ID",D(188.0));
c.define("m_vortexseries_index","VORTEXSERIES_UNBRANDED_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_WIRED_PID")?])])?);
c.define("m_vortexseries_index","VORTEXSERIES_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_vortexseries_index",super::m_vortexseries_index::init,"VORTEXSERIES_IGNIX_F3_PRO_WIRED_PID")?,S("VortexSeries IGNIX F3 Pro (Wired)")])])])?);
Ok(U)
}
