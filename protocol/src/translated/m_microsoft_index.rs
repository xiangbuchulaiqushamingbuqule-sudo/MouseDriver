// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// microsoft/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_microsoft_index","MICROSOFT_VENDOR_ID",D(1118.0));
c.define("m_microsoft_index","MICROSOFT_PRODUCT_CLASSIC",D(2083.0));
c.define("m_microsoft_index","MICROSOFT_PRODUCT_PRO",D(2090.0));
c.define("m_microsoft_index","MICROSOFT_PRODUCTS",c.new_(c.global("Set"),&[c.list(&[c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCT_PRO")?,c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCT_CLASSIC")?])])?);
c.define("m_microsoft_index","REPORT_ID_WRITE",D(36.0));
c.define("m_microsoft_index","REPORT_ID_READ",D(39.0));
c.define("m_microsoft_index","PROPERTY_DPI_WRITE",D(150.0));
c.define("m_microsoft_index","PROPERTY_DPI_READ",D(151.0));
c.define("m_microsoft_index","PROPERTY_COLOR_WRITE",D(178.0));
c.define("m_microsoft_index","PROPERTY_COLOR_READ",D(179.0));
c.define("m_microsoft_index","PROPERTY_POLLING_WRITE",D(131.0));
c.define("m_microsoft_index","PROPERTY_POLLING_READ",D(132.0));
c.define("m_microsoft_index","PROPERTY_DISTANCE_WRITE",D(184.0));
c.define("m_microsoft_index","PROPERTY_DISTANCE_READ",D(182.0));
c.define("m_microsoft_index","MICROSOFT_CLASSIC_USAGE_PAGE",D(12.0));
c.define("m_microsoft_index","MICROSOFT_CLASSIC_USAGE",D(1.0));
c.define("m_microsoft_index","MICROSOFT_PRO_USAGE_PAGE",D(65287.0));
c.define("m_microsoft_index","MICROSOFT_PRO_USAGE",D(530.0));
Ok(U)
}
