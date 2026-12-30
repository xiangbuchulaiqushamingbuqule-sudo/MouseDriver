// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// delux/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_delux_index","DELUX_OEM_VENDOR_ID",D(7511.0));
c.define("m_delux_index","DELUX_M800_MINI_WIRELESS_PID",D(64096.0));
c.define("m_delux_index","DELUX_M800_MINI_WIRED_PID",D(64085.0));
c.define("m_delux_index","DELUX_M600_PRO_WIRED_PID",D(64113.0));
c.define("m_delux_index","DELUX_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRELESS_PID")?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRED_PID")?,c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_WIRED_PID")?])])?);
c.define("m_delux_index","DELUX_M600_PRO_MODEL_ID",D(32.0));
c.define("m_delux_index","DELUX_UNBRANDED_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_WIRED_PID")?])])?);
c.define("m_delux_index","DELUX_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRELESS_PID")?,S("Delux M800 Mini (Wireless)")]),c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M800_MINI_WIRED_PID")?,S("Delux M800 Mini (Wired)")]),c.list(&[c.load("m_delux_index",super::m_delux_index::init,"DELUX_M600_PRO_WIRED_PID")?,S("Delux M600 Pro (Wired)")])])])?);
c.define("m_delux_index","DELUX_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
