// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m991.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m991","redragonM991NearestDpi",c.func(v_redragonM991NearestDpi_1,false,None,&[]));
c.define("m_redragon_m991","redragonM991EncodeDpiStage",c.func(v_redragonM991EncodeDpiStage_4,false,None,&[]));
c.define("m_redragon_m991","redragonM991DecodeDpiStage",c.func(v_redragonM991DecodeDpiStage_10,false,None,&[]));
c.define("m_redragon_m991","REDRAGON_M991_VENDOR_ID",D(9639.0));
c.define("m_redragon_m991","REDRAGON_M991_WIRELESS_PRODUCT_ID",D(64007.0));
c.define("m_redragon_m991","REDRAGON_M991_WIRED_PRODUCT_ID",D(64008.0));
c.define("m_redragon_m991","REDRAGON_M991_DPI_MIN",D(100.0));
c.define("m_redragon_m991","REDRAGON_M991_DPI_MAX",D(19000.0));
c.define("m_redragon_m991","REDRAGON_M991_DPI_STEP",D(50.0));
c.define("m_redragon_m991","LOW_RANGE_MAX",D(10000.0));
c.define("m_redragon_m991","product",c.func(v_callback_13,false,Some(this),&[]));
c.define("m_redragon_m991","REDRAGON_M991_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_WIRELESS_PRODUCT_ID")?,c.call(c.load("m_redragon_m991",super::m_redragon_m991::init,"product")?,U,&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_WIRELESS_PRODUCT_ID")?,S("Wireless")])?]),c.list(&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_WIRED_PRODUCT_ID")?,c.call(c.load("m_redragon_m991",super::m_redragon_m991::init,"product")?,U,&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_WIRED_PRODUCT_ID")?,S("Wired")])?])])])?);
c.define("m_redragon_m991","REDRAGON_M991_PRODUCT_IDS",c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.method(c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_PRODUCTS")?,S("keys"),&[])?)?);v_v_16}));
c.define("m_redragon_m991","REDRAGON_M991_DPI_OPTIONS",c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(199.0))]),c.func(v_callback_18,false,Some(this),&[])])?)?);v_v_17.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(90.0))]),c.func(v_callback_21,false,Some(this),&[])])?)?);v_v_17}));
c.define("m_redragon_m991","REDRAGON_M991_BUTTONS",c.literal("[{\"label\":\"Left (1)\",\"slot\":0,\"offset\":96},{\"label\":\"Right (2)\",\"slot\":1,\"offset\":100},{\"label\":\"Wheel click (3)\",\"slot\":2,\"offset\":104},{\"label\":\"Forward (4)\",\"slot\":4,\"offset\":112},{\"label\":\"Back (5)\",\"slot\":3,\"offset\":108},{\"label\":\"Fire (6)\",\"slot\":8,\"offset\":128},{\"label\":\"DPI up (7)\",\"slot\":10,\"offset\":136},{\"label\":\"DPI down (8)\",\"slot\":11,\"offset\":140},{\"label\":\"Polling rate (9)\",\"slot\":9,\"offset\":132}]")?);
Ok(U)
}
// redragonM991NearestDpi @ 52
fn v_redragonM991NearestDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_clamped_3=Cell::new(U);
store(&v_clamped_3,c.method(c.global("Math"),S("max"),&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MAX")?,c.method(c.global("Math"),S("round"),&[v_dpi_2.get()])?])?])?);
return Ok({if c.truth(B(c.cmp(v_clamped_3.get(),c.load("m_redragon_m991",super::m_redragon_m991::init,"LOW_RANGE_MAX")?)<=0.0)){D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_3.get())/c.num(D(50.0)))])?)*c.num(D(50.0)))}else{D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_3.get())/c.num(D(100.0)))])?)*c.num(D(100.0)))}});
}
Ok(U)
}
// redragonM991EncodeDpiStage @ 57
fn v_redragonM991EncodeDpiStage_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_5=Cell::new(U);
store(&v_dpi_5,arg(args,0));
{
let v_snapped_6=Cell::new(U);
let v_hiByte_7=Cell::new(U);
let v_code_8=Cell::new(U);
let v_chk_9=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_5.get()])?));if !c.truth(left){B(c.cmp(v_dpi_5.get(),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_5.get(),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Redragon M991 DPI must be between "),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MIN")?,S(" and "),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MAX")?,S(", got "),v_dpi_5.get(),S(".")])])?);
}}
store(&v_snapped_6,c.call(c.load("m_redragon_m991",super::m_redragon_m991::init,"redragonM991NearestDpi")?,U,&[v_dpi_5.get()])?);
store(&v_hiByte_7,{if c.truth(B(c.cmp(v_snapped_6.get(),c.load("m_redragon_m991",super::m_redragon_m991::init,"LOW_RANGE_MAX")?)>0.0)){D(1.0)}else{D(0.0)}});
store(&v_code_8,D(c.num(D(c.num(v_snapped_6.get())/c.num({if c.truth(v_hiByte_7.get()){D(100.0)}else{D(50.0)}})))-c.num(D(1.0))));
store(&v_chk_9,D((c.int(D(c.num(c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_CHECKSUM_TARGET")?)-c.num(D((c.int(c.add(c.add(v_code_8.get(),v_code_8.get()),v_hiByte_7.get()))&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_code_8.get(),v_code_8.get(),v_hiByte_7.get(),v_chk_9.get()])])?);
}
Ok(U)
}
// redragonM991DecodeDpiStage @ 68
fn v_redragonM991DecodeDpiStage_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_11=Cell::new(U);
store(&v_bytes_11,arg(args,0));
{
let v_code_12=Cell::new(U);
store(&v_code_12,{let left=c.get(v_bytes_11.get(),D(0.0))?;if left.nil(){D(19.0)}else{left}});
return Ok(D(c.num(c.add(v_code_12.get(),D(1.0)))*c.num({if c.truth(B(!c.eq({let left=c.get(v_bytes_11.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))){D(100.0)}else{D(50.0)}})));
}
Ok(U)
}
// callback @ 30
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_14=Cell::new(U);
let v_connection_15=Cell::new(U);
store(&v_productId_14,arg(args,0));
store(&v_connection_15,arg(args,1));
Ok(c.obj(&[(S("name"),S("M991")),
(S("productId"),v_productId_14.get()),
(S("connection"),v_connection_15.get()),
(S("sensor"),S("PAW3370")),
(S("maxDpi"),c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MAX")?),
(S("maxPollingRate"),D(1000.0)),
(S("dpiSteps"),D(5.0)),
(S("buttons"),D(9.0)),
(S("verified"),B(false))]))
}
// callback @ 48
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___19=Cell::new(U);
let v_i_20=Cell::new(U);
store(&v___19,arg(args,0));
store(&v_i_20,arg(args,1));
Ok(c.add(c.load("m_redragon_m991",super::m_redragon_m991::init,"REDRAGON_M991_DPI_MIN")?,D(c.num(v_i_20.get())*c.num(D(50.0)))))
}
// callback @ 49
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___22=Cell::new(U);
let v_i_23=Cell::new(U);
store(&v___22,arg(args,0));
store(&v_i_23,arg(args,1));
Ok(c.add(c.add(c.load("m_redragon_m991",super::m_redragon_m991::init,"LOW_RANGE_MAX")?,D(100.0)),D(c.num(v_i_23.get())*c.num(D(100.0)))))
}
