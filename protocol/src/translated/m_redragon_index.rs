// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_index","REDRAGON_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(64634.0),c.obj(&[(S("model"),S("M724")),
(S("name"),S("K1NG 1K")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("stages"),D(5.0)),
(S("maxDpi"),D(12400.0))])]),c.list(&[D(64609.0),c.obj(&[(S("model"),S("M612")),
(S("name"),S("Predator M612")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("stages"),D(5.0)),
(S("maxDpi"),D(8000.0))])]),c.list(&[c.get(c.load("m_redragon_m901",super::m_redragon_m901::init,"REDRAGON_M901_MODEL")?,S("productId"))?,c.obj(&[(S("model"),S("M901")),
(S("name"),S("M901 Perdition")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("stages"),D(5.0)),
(S("maxDpi"),D(12400.0))])]),c.list(&[c.get(c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_MODEL")?,S("productId"))?,c.obj(&[(S("model"),S("M908")),
(S("name"),S("M908 Impact")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("stages"),D(5.0)),
(S("maxDpi"),D(12400.0))])]),c.list(&[c.get(c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MODEL")?,S("productId"))?,c.obj(&[(S("model"),S("M808")),
(S("name"),S("M808 Storm")),
(S("transport"),S("wired")),
(S("verified"),B(true)),
(S("stages"),D(5.0)),
(S("maxDpi"),D(6200.0))])])])])?);
c.define("m_redragon_index","REDRAGON_PRODUCT_IDS",c.list(&{let mut v_v_1=Vec::new();v_v_1.extend(c.items(c.method(c.load("m_redragon_index",super::m_redragon_index::init,"REDRAGON_PRODUCTS")?,S("keys"),&[])?)?);v_v_1}));
c.define("m_redragon_index","REDRAGON_MODELS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_MODEL")?,S("productId"))?,c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_MODEL")?]),c.list(&[c.get(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_MODEL")?,S("productId"))?,c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_MODEL")?]),c.list(&[c.get(c.load("m_redragon_m901",super::m_redragon_m901::init,"REDRAGON_M901_MODEL")?,S("productId"))?,c.load("m_redragon_m901",super::m_redragon_m901::init,"REDRAGON_M901_MODEL")?]),c.list(&[c.get(c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_MODEL")?,S("productId"))?,c.load("m_redragon_m908",super::m_redragon_m908::init,"REDRAGON_M908_MODEL")?]),c.list(&[c.get(c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MODEL")?,S("productId"))?,c.load("m_redragon_m808",super::m_redragon_m808::init,"REDRAGON_M808_MODEL")?])])])?);
Ok(U)
}
