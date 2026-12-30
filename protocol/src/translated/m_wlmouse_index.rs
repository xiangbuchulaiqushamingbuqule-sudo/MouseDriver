// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// wlmouse/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_wlmouse_index","WLMOUSE_VENDOR_ID",D(13991.0));
c.define("m_wlmouse_index","WLMOUSE_POLLING_RATES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(1000.0)]),c.list(&[D(32.0),D(2000.0)]),c.list(&[D(64.0),D(4000.0)]),c.list(&[D(128.0),D(8000.0)])]));
Ok(U)
}
