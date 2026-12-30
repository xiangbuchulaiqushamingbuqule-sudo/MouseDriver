// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// rapoo/vt2.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_rapoo_vt2","decodeRapooVt2Dpi",c.func(v_decodeRapooVt2Dpi_1,false,None,&[]));
c.define("m_rapoo_vt2","encodeRapooVt2Dpi",c.func(v_encodeRapooVt2Dpi_18,false,None,&[]));
c.define("m_rapoo_vt2","rapooVt2FeatureData",c.func(v_rapooVt2FeatureData_24,false,None,&[]));
c.define("m_rapoo_vt2","RAPOO_VT2_WIRED_PRODUCT_ID",D(17954.0));
c.define("m_rapoo_vt2","RAPOO_VT2_RECEIVER_PRODUCT_ID",D(5154.0));
c.define("m_rapoo_vt2","RAPOO_VT2_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_WIRED_PRODUCT_ID")?,c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_RECEIVER_PRODUCT_ID")?])])?);
c.define("m_rapoo_vt2","RAPOO_VT2_NAME",S("Rapoo VT2"));
c.define("m_rapoo_vt2","RAPOO_VT2_USAGE",D(2.0));
c.define("m_rapoo_vt2","RAPOO_VT2_OUTPUT_REPORT_ID",D(6.0));
c.define("m_rapoo_vt2","RAPOO_VT2_INPUT_REPORT_ID",D(7.0));
c.define("m_rapoo_vt2","RAPOO_VT2_FEATURE_REPORT_ID",D(8.0));
c.define("m_rapoo_vt2","RAPOO_VT2_ACTIVE_PROFILE",D(268.0));
c.define("m_rapoo_vt2","RAPOO_VT2_PROFILE_COUNT",D(8.0));
c.define("m_rapoo_vt2","RAPOO_VT2_PROFILE_STRIDE",D(1024.0));
c.define("m_rapoo_vt2","RAPOO_VT2_DPI",c.obj(&[(S("min"),D(50.0)),
(S("max"),D(26000.0)),
(S("step"),D(50.0)),
(S("stages"),D(7.0))]));
Ok(U)
}
// callback @ 27
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_view_11=caps[0];
let v___13=Cell::new(U);
let v_stage_14=Cell::new(U);
store(&v___13,arg(args,0));
store(&v_stage_14,arg(args,1));
Ok(c.method(c.val(v_view_11),S("getUint16"),&[D(c.num(v_stage_14.get())*c.num(D(2.0))),B(true)])?)
}
// callback @ 25
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_4=caps[0];
let v_bytes_10=Cell::new(U);
store(&v_bytes_10,arg(args,0));
{
let v_view_11=c.slot(U);
c.assign(v_view_11,c.new_(c.global("DataView"),&[c.get(v_bytes_10.get(),S("buffer"))?,c.get(v_bytes_10.get(),S("byteOffset"))?,c.get(v_bytes_10.get(),S("byteLength"))?])?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_count_4))]),c.func(v_callback_12,false,Some(this),&[v_view_11])])?);
}
Ok(U)
}
// callback @ 31
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_16=Cell::new(U);
store(&v_dpi_16,arg(args,0));
Ok({let left=B(c.cmp(v_dpi_16.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("min"))?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_16.get(),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("max"))?)>0.0)}else{left}})
}
// decodeRapooVt2Dpi @ 16
fn v_decodeRapooVt2Dpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_xAndStage_2=Cell::new(U);
let v_y_3=Cell::new(U);
store(&v_xAndStage_2,arg(args,0));
store(&v_y_3,arg(args,1));
{
let v_count_4=c.slot(U);
let v_active_5=Cell::new(U);
let v_decodeAxis_6=Cell::new(U);
let v_xStages_7=Cell::new(U);
let v_yStages_8=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_xAndStage_2.get(),S("length"))?,D(17.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_y_3.get(),S("length"))?,D(14.0))<0.0)}else{left}}){return Ok(Null);}
c.assign(v_count_4,c.add(c.get(v_xAndStage_2.get(),D(14.0))?,D(1.0)));
store(&v_active_5,c.get(v_xAndStage_2.get(),D(16.0))?);
if c.truth({let left=B(c.cmp(c.val(v_count_4),c.get(c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?,S("stages"))?)>0.0);if !c.truth(left){B(c.cmp(v_active_5.get(),c.val(v_count_4))>=0.0)}else{left}}){return Ok(Null);}
store(&v_decodeAxis_6,c.func(v_callback_9,false,Some(this),&[v_count_4]));
store(&v_xStages_7,c.call(v_decodeAxis_6.get(),U,&[v_xAndStage_2.get()])?);
store(&v_yStages_8,c.call(v_decodeAxis_6.get(),U,&[v_y_3.get()])?);
if c.truth(c.method(c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(v_xStages_7.get())?);v_v_17.extend(c.items(v_yStages_8.get())?);v_v_17}),S("some"),&[c.func(v_callback_15,false,Some(this),&[])])?){return Ok(Null);}
return Ok(c.obj(&[(S("x"),v_xStages_7.get()),
(S("y"),v_yStages_8.get()),
(S("active"),v_active_5.get())]));
}
Ok(U)
}
// encodeRapooVt2Dpi @ 35
fn v_encodeRapooVt2Dpi_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_19=Cell::new(U);
store(&v_dpi_19,arg(args,0));
{
let v_min_20=Cell::new(U);
let v_max_21=Cell::new(U);
let v_step_22=Cell::new(U);
let v_v_23=c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_DPI")?;store(&v_min_20,c.get(v_v_23,S("min"))?);store(&v_max_21,c.get(v_v_23,S("max"))?);store(&v_step_22,c.get(v_v_23,S("step"))?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_19.get()])?));if !c.truth(left){B(c.cmp(v_dpi_19.get(),v_min_20.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_19.get(),v_max_21.get())>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_19.get())%c.num(v_step_22.get())),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Unsupported Rapoo VT2 DPI: "),v_dpi_19.get(),S("")])])?);
}}
return Ok(c.list(&[D((c.int(v_dpi_19.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_19.get())>>(c.int(D(8.0))&31))as f64)]));
}
Ok(U)
}
// rapooVt2FeatureData @ 42
fn v_rapooVt2FeatureData_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_25=Cell::new(U);
let v_length_26=Cell::new(U);
store(&v_report_25,arg(args,0));
store(&v_length_26,arg(args,1));
{
let v_headerLength_27=Cell::new(U);
if c.truth(B(c.eq(c.get(v_report_25.get(),D(0.0))?,c.load("m_rapoo_vt2",super::m_rapoo_vt2::init,"RAPOO_VT2_FEATURE_REPORT_ID")?))){let _={store(&v_report_25,c.method(v_report_25.get(),S("subarray"),&[D(1.0)])?)};}
store(&v_headerLength_27,D(4.0));
if c.truth({let left=B(!c.eq(c.get(v_report_25.get(),D(0.0))?,D(1.0)));if !c.truth(left){B(c.cmp(c.get(v_report_25.get(),S("length"))?,c.add(v_headerLength_27.get(),v_length_26.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(v_report_25.get(),S("subarray"),&[v_headerLength_27.get(),c.add(v_headerLength_27.get(),v_length_26.get())])?);
}
Ok(U)
}
