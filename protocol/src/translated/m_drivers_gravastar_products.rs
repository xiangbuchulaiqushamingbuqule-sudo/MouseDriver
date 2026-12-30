// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/gravastar/products.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_gravastar_products","GRAVASTAR_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(62795.0),D(62837.0),D(62792.0),D(62839.0),D(62838.0),D(62793.0)])])?);
Ok(U)
}
