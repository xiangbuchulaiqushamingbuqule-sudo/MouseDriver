// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/noir/m1-nex-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_noir_m1_nex_hid","NOIR_M1_NEX_PRODUCT_ID",D(62720.0));
c.define("m_drivers_noir_m1_nex_hid","M1_NEX_PRODUCT",c.literal("{\"brand\":\"Noir Gear\",\"model\":\"M1-NEX\",\"wireless\":false,\"pollingRates\":[125,250,500,1000],\"rateFamily\":\"wired\",\"verified\":true,\"minDpi\":400,\"maxDpi\":12000,\"dpiStep\":50,\"maxDpiStages\":7,\"profileCount\":0,\"supportsLiftOffDistance\":false,\"supportsSleepTimeout\":false,\"supportsMotionSync\":false,\"supportsAngleSnapping\":true,\"supportsRippleControl\":true,\"supportsPerformanceMode\":false,\"supportsHyperMode\":false}")?);
c.define("m_drivers_noir_m1_nex_hid","NoirM1NexHidClient",{let class=c.class("NoirM1NexHidClient",c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,U,c.func(v_NoirM1NexHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_NoirM1NexHidClient_isSupported_3,false,None,&[])),
(false,false,"displayName",c.func(v_NoirM1NexHidClient_displayName_5,false,None,&[])),
(false,false,"deviceBrand",c.func(v_NoirM1NexHidClient_deviceBrand_6,false,None,&[]))]);class});
Ok(U)
}
// NoirM1NexHidClient_constructor @ 34
fn v_NoirM1NexHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _=c.base(c.load("m_drivers_noir_m1_nex_hid",super::m_drivers_noir_m1_nex_hid::init,"NoirM1NexHidClient")?,this,&[v_device_2.get(),c.load("m_drivers_noir_m1_nex_hid",super::m_drivers_noir_m1_nex_hid::init,"M1_NEX_PRODUCT")?])?;
}
Ok(U)
}
// NoirM1NexHidClient_isSupported @ 37
fn v_NoirM1NexHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_lamzu_atlantis",super::m_lamzu_atlantis::init,"LAMZU_ATLANTIS_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_drivers_noir_m1_nex_hid",super::m_drivers_noir_m1_nex_hid::init,"NOIR_M1_NEX_PRODUCT_ID")?))}else{left}};if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_4.get()])?}else{left}});
}
Ok(U)
}
// NoirM1NexHidClient_displayName @ 42
fn v_NoirM1NexHidClient_displayName_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("M1-NEX"));
}
Ok(U)
}
// NoirM1NexHidClient_deviceBrand @ 45
fn v_NoirM1NexHidClient_deviceBrand_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("Noir Gear"));
}
Ok(U)
}
