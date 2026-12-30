// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/polaris.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_polaris","aqirysPolarisEncodeDpiStage",c.func(v_aqirysPolarisEncodeDpiStage_1,false,None,&[]));
c.define("m_redragon_polaris","AQIRYS_POLARIS_VENDOR_ID",D(9639.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_WIRELESS_PRODUCT_ID",D(64015.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_WIRED_PRODUCT_ID",D(64012.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_WIRELESS_ALT_PRODUCT_ID",D(64011.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_PRODUCT_IDS",c.list(&[c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_WIRELESS_PRODUCT_ID")?,c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_WIRELESS_ALT_PRODUCT_ID")?,c.load("m_redragon_polaris",super::m_redragon_polaris::init,"AQIRYS_POLARIS_WIRED_PRODUCT_ID")?]));
c.define("m_redragon_polaris","AQIRYS_POLARIS_HANDSHAKE_KEY",D(7.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_DPI_MIN",D(100.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_DPI_MAX",D(16000.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_DPI_OPTIONS",c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M913_DPI_OPTIONS")?);
c.define("m_redragon_polaris","aqirysPolarisNearestDpi",c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913NearestDpi")?);
c.define("m_redragon_polaris","aqirysPolarisDecodeDpiStage",c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913DecodeDpiStage")?);
c.define("m_redragon_polaris","AQIRYS_POLARIS_BUTTONS",c.literal("[{\"label\":\"Left (1)\",\"slot\":0,\"offset\":96},{\"label\":\"Right (2)\",\"slot\":1,\"offset\":100},{\"label\":\"Wheel click (3)\",\"slot\":2,\"offset\":104},{\"label\":\"Forward (4)\",\"slot\":4,\"offset\":112},{\"label\":\"Back (5)\",\"slot\":3,\"offset\":108},{\"label\":\"DPI up (6)\",\"slot\":10,\"offset\":136},{\"label\":\"DPI down (7)\",\"slot\":11,\"offset\":140}]")?);
c.define("m_redragon_polaris","AQIRYS_POLARIS_MAX_DPI_STAGES",D(7.0));
c.define("m_redragon_polaris","AQIRYS_POLARIS_LOD_ADDRESS",D(10.0));
Ok(U)
}
// aqirysPolarisEncodeDpiStage @ 45
fn v_aqirysPolarisEncodeDpiStage_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_code_3=Cell::new(U);
let v_v_4=c.call(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"redragonM913EncodeDpiStage")?,U,&[v_dpi_2.get()])?;let v_v_5=c.get(v_v_4,D(0.0))?;store(&v_code_3,if v_v_5.undef(){D(0.0)}else{v_v_5});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_code_3.get(),v_code_3.get(),D(0.0),D((c.int(D(c.num(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(v_code_3.get())))-c.num(v_code_3.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
