// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// amkette/xs-flow.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_amkette_xs_flow","amketteXsFlowDpiStage",c.func(v_amketteXsFlowDpiStage_1,false,None,&[]));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_VENDOR_ID",D(12994.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_RECEIVER_PRODUCT_ID",D(102.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_BLUETOOTH_PRODUCT_ID",D(26145.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_USAGE_PAGE",D(65461.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_USAGE",D(1.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_REPORT_ID",D(181.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_DPI_EVENT",D(102.0));
c.define("m_amkette_xs_flow","AMKETTE_XS_FLOW_DPI_STAGES",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0)]));
Ok(U)
}
// amketteXsFlowDpiStage @ 26
fn v_amketteXsFlowDpiStage_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_2=Cell::new(U);
let v_body_3=Cell::new(U);
store(&v_reportId_2,arg(args,0));
store(&v_body_3,arg(args,1));
{
let v_stage_4=Cell::new(U);
if c.truth({let left={let left=B(!c.eq(v_reportId_2.get(),c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_REPORT_ID")?));if !c.truth(left){B(c.cmp(c.get(v_body_3.get(),S("length"))?,D(7.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_3.get(),D(0.0))?,c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_DPI_EVENT")?))}else{left}}){return Ok(Null);}
store(&v_stage_4,c.get(v_body_3.get(),D(6.0))?);
return Ok({if c.truth(B(c.cmp(v_stage_4.get(),c.get(c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_DPI_STAGES")?,S("length"))?)<0.0)){v_stage_4.get()}else{Null}});
}
Ok(U)
}
