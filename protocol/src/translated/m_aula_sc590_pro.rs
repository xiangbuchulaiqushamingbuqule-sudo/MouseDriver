// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// aula/sc590-pro.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_aula_sc590_pro","encodeSc590ProReport",c.func(v_encodeSc590ProReport_1,false,None,&[]));
c.define("m_aula_sc590_pro","decodeSc590ProReply",c.func(v_decodeSc590ProReply_7,false,None,&[]));
c.define("m_aula_sc590_pro","decodeSc590ProStatus",c.func(v_decodeSc590ProStatus_16,false,None,&[]));
c.define("m_aula_sc590_pro","dpiLimits",c.func(v_dpiLimits_19,false,None,&[]));
c.define("m_aula_sc590_pro","decodeSc590ProDpi",c.func(v_decodeSc590ProDpi_21,false,None,&[]));
c.define("m_aula_sc590_pro","setSc590ProStageDpi",c.func(v_setSc590ProStageDpi_36,false,None,&[]));
c.define("m_aula_sc590_pro","setSc590ProActiveDpiStage",c.func(v_setSc590ProActiveDpiStage_50,false,None,&[]));
c.define("m_aula_sc590_pro","SC590_PRO_VENDOR_ID",D(46756.0));
c.define("m_aula_sc590_pro","SC590_PRO_WIRED_ID",D(16384.0));
c.define("m_aula_sc590_pro","SC590_PRO_RECEIVER_ID",D(16385.0));
c.define("m_aula_sc590_pro","SC590_PRO_USAGE_PAGE",D(65281.0));
c.define("m_aula_sc590_pro","SC590_PRO_USAGE",D(1.0));
c.define("m_aula_sc590_pro","SC590_PRO_REPORT_ID",D(6.0));
c.define("m_aula_sc590_pro","SC590_PRO_PAYLOAD_BYTES",D(40.0));
c.define("m_aula_sc590_pro","SC590_PRO_STATUS_BYTES",D(3.0));
c.define("m_aula_sc590_pro","SC590_PRO_DPI_BLOCK_BYTES",D(20.0));
c.define("m_aula_sc590_pro","SC590_PRO_COMMAND",c.obj(&[(S("readStatus"),D(129.0)),
(S("readPolling"),D(131.0)),
(S("readDpi"),D(134.0)),
(S("writePolling"),D(3.0)),
(S("writeDpi"),D(6.0))]));
c.define("m_aula_sc590_pro","SC590_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_aula_sc590_pro","SC590_PRO_POLLING_CODES",c.list(&[D(8.0),D(4.0),D(2.0),D(1.0)]));
c.define("m_aula_sc590_pro","SC590_PRO_CHIP_3311",D(8.0));
c.define("m_aula_sc590_pro","HEADER_BYTES",D(8.0));
c.define("m_aula_sc590_pro","DPI_CODES_3311",c.literal("[0,2,3,4,5,6,7,9,10,11,12,13,14,16,17,18,19,20,22,23,24,25,26,27,29,30,31,32,33,35,37,38,39,40,41,42,44,45,46,47,48,50,51,52,53,54,56,57,58,59,60,62,63,64,65,66,68,69,70,71,72,74,75,76,77,78,80,81,82,83,84,86,87,88,89,90,92,93,94,95,96,98,99,100,101,102,104,105,106,107,108,110,111,112,113,114,116,117,118,119,120,122,123,124,125,126,128,129,130,131,132,134,135,136,137,138,140,141,142,143]")?);
c.define("m_aula_sc590_pro","SC590_PRO_DPI_LIMITS",c.obj(&[(S("minDpi"),D(100.0)),
(S("maxDpi"),D(c.num(c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"DPI_CODES_3311")?,S("length"))?)*c.num(D(100.0)))),
(S("stepDpi"),D(100.0))]));
c.define("m_aula_sc590_pro","SC590_PRO_HIGH_DPI_STAGE",D(5.0));
c.define("m_aula_sc590_pro","SC590_PRO_HIGH_DPI_LIMITS",c.obj(&[(S("minDpi"),D(200.0)),
(S("maxDpi"),D(20000.0)),
(S("stepDpi"),D(200.0))]));
c.define("m_aula_sc590_pro","SC590_PRO_DPI_OPTIONS",c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_LIMITS")?,S("maxDpi"))?)/c.num(c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_LIMITS")?,S("stepDpi"))?)))]),c.func(v_callback_57,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_55,false,Some(this),&[])])?);
Ok(U)
}
// encodeSc590ProReport @ 34
fn v_encodeSc590ProReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_opcode_2=Cell::new(U);
let v_sequence_3=Cell::new(U);
let v_length_4=Cell::new(U);
let v_data_5=Cell::new(U);
store(&v_opcode_2,arg(args,0));
store(&v_sequence_3,arg(args,1));
store(&v_length_4,arg(args,2));
store(&v_data_5,arg(args,3));
{
let v_payload_6=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_4.get()])?));if !c.truth(left){B(c.cmp(v_length_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_4.get(),D(c.num(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?)-c.num(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"HEADER_BYTES")?)))>0.0)}else{left}};if !c.truth(left){{let left=v_data_5.get();if c.truth(left){B(!c.eq(c.get(v_data_5.get(),S("length"))?,v_length_4.get()))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC590 Pro feature report length.")])?);
}}
store(&v_payload_6,c.new_(c.global("Uint8Array"),&[c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?])?);
let _=c.method(v_payload_6.get(),S("set"),&[c.list(&[D(0.0),D(0.0),v_opcode_2.get(),v_sequence_3.get(),D(0.0),D(0.0),D(0.0),v_length_4.get()])])?;
if c.truth(v_data_5.get()){let _=c.method(v_payload_6.get(),S("set"),&[v_data_5.get(),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"HEADER_BYTES")?])?;}
return Ok(v_payload_6.get());
}
Ok(U)
}
// callback @ 51
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offset_10=caps[0];
let v_reply_8=caps[1];
let v_byte_14=Cell::new(U);
let v_index_15=Cell::new(U);
store(&v_byte_14,arg(args,0));
store(&v_index_15,arg(args,1));
Ok(B(c.eq(v_byte_14.get(),c.method(c.val(v_reply_8),S("getUint8"),&[c.add(c.val(v_offset_10),v_index_15.get())])?)))
}
// decodeSc590ProReply @ 45
fn v_decodeSc590ProReply_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_8=c.slot(U);
let v_request_9=Cell::new(U);
c.assign(v_reply_8,arg(args,0));
store(&v_request_9,arg(args,1));
{
let v_offset_10=c.slot(U);
let v_header_11=Cell::new(U);
let v_length_12=Cell::new(U);
c.assign(v_offset_10,{if c.truth({let left=B(c.eq(c.get(c.val(v_reply_8),S("byteLength"))?,c.add(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?,D(1.0))));if c.truth(left){B(c.eq(c.method(c.val(v_reply_8),S("getUint8"),&[D(0.0)])?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_REPORT_ID")?))}else{left}}){D(1.0)}else{D(0.0)}});
store(&v_header_11,c.method(v_request_9.get(),S("subarray"),&[D(0.0),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"HEADER_BYTES")?])?);
store(&v_length_12,c.get(v_header_11.get(),D(7.0))?);
if c.truth({let left={let left={let left=B(!c.eq(c.get(v_request_9.get(),S("byteLength"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?));if !c.truth(left){B(c.cmp(v_length_12.get(),D(c.num(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?)-c.num(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"HEADER_BYTES")?)))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.get(c.val(v_reply_8),S("byteLength"))?)-c.num(c.val(v_offset_10))),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_PAYLOAD_BYTES")?))}else{left}};if !c.truth(left){B(!c.truth(c.method(v_header_11.get(),S("every"),&[c.func(v_callback_13,false,Some(this),&[v_offset_10,v_reply_8])])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC590 Pro feature reply.")])?);
}}
return Ok(c.method(c.new_(c.global("Uint8Array"),&[c.get(c.val(v_reply_8),S("buffer"))?,c.add(c.add(c.get(c.val(v_reply_8),S("byteOffset"))?,c.val(v_offset_10)),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"HEADER_BYTES")?),v_length_12.get()])?,S("slice"),&[])?);
}
Ok(U)
}
// decodeSc590ProStatus @ 56
fn v_decodeSc590ProStatus_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_17=Cell::new(U);
store(&v_status_17,arg(args,0));
{
let v_battery_18=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_status_17.get(),S("length"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_STATUS_BYTES")?))){return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC590 Pro status length.")])?);}
store(&v_battery_18,D((c.int(c.get(v_status_17.get(),D(1.0))?)&c.int(D(127.0)))as f64));
return Ok(c.obj(&[(S("batteryPercent"),{if c.truth(B(c.cmp(v_battery_18.get(),D(100.0))<=0.0)){v_battery_18.get()}else{Null}}),
(S("chip"),c.get(v_status_17.get(),D(2.0))?)]));
}
Ok(U)
}
// dpiLimits @ 62
fn v_dpiLimits_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_20=Cell::new(U);
store(&v_stage_20,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_stage_20.get(),c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_STAGE")?))){c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_LIMITS")?}else{c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_LIMITS")?}});
}
Ok(U)
}
// callback @ 75
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_view_25=caps[0];
let v___28=Cell::new(U);
let v_stage_29=Cell::new(U);
store(&v___28,arg(args,0));
store(&v_stage_29,arg(args,1));
{
let v_code_30=Cell::new(U);
let v_minDpi_31=Cell::new(U);
let v_maxDpi_32=Cell::new(U);
let v_stepDpi_33=Cell::new(U);
let v_dpi_34=Cell::new(U);
store(&v_code_30,c.method(c.val(v_view_25),S("getUint16"),&[c.add(D(2.0),D(c.num(v_stage_29.get())*c.num(D(2.0)))),B(true)])?);
let v_v_35=c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"dpiLimits")?,U,&[v_stage_29.get()])?;store(&v_minDpi_31,c.get(v_v_35,S("minDpi"))?);store(&v_maxDpi_32,c.get(v_v_35,S("maxDpi"))?);store(&v_stepDpi_33,c.get(v_v_35,S("stepDpi"))?);
store(&v_dpi_34,D(c.num(c.add(c.method(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"DPI_CODES_3311")?,S("indexOf"),&[v_code_30.get()])?,D(1.0)))*c.num(v_stepDpi_33.get())));
if c.truth({let left=B(c.cmp(v_dpi_34.get(),v_minDpi_31.get())<0.0);if !c.truth(left){B(c.cmp(v_dpi_34.get(),v_maxDpi_32.get())>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unknown AULA SC590 Pro DPI value.")])?);}
return Ok(v_dpi_34.get());
}
Ok(U)
}
// decodeSc590ProDpi @ 66
fn v_decodeSc590ProDpi_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_22=Cell::new(U);
store(&v_block_22,arg(args,0));
{
let v_count_23=Cell::new(U);
let v_active_24=Cell::new(U);
let v_view_25=c.slot(U);
let v_stages_26=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_block_22.get(),S("length"))?,c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_BLOCK_BYTES")?))){return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC590 Pro DPI block length.")])?);}
store(&v_count_23,c.method(c.global("Math"),S("log2"),&[c.add(c.get(v_block_22.get(),D(0.0))?,D(1.0))])?);
store(&v_active_24,D(c.num(c.get(v_block_22.get(),D(1.0))?)-c.num(D(1.0))));
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_23.get()])?));if !c.truth(left){B(c.cmp(v_count_23.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_24.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_24.get(),v_count_23.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unsupported AULA SC590 Pro DPI stage layout.")])?);
}}
c.assign(v_view_25,c.new_(c.global("DataView"),&[c.get(v_block_22.get(),S("buffer"))?,c.get(v_block_22.get(),S("byteOffset"))?,c.get(v_block_22.get(),S("byteLength"))?])?);
store(&v_stages_26,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_23.get())]),c.func(v_callback_27,false,Some(this),&[v_view_25])])?);
return Ok(c.obj(&[(S("active"),v_active_24.get()),
(S("stages"),v_stages_26.get())]));
}
Ok(U)
}
// setSc590ProStageDpi @ 86
fn v_setSc590ProStageDpi_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_37=Cell::new(U);
let v_stageIndex_38=Cell::new(U);
let v_dpi_39=Cell::new(U);
store(&v_block_37,arg(args,0));
store(&v_stageIndex_38,arg(args,1));
store(&v_dpi_39,arg(args,2));
{
let v_active_40=Cell::new(U);
let v_stages_41=Cell::new(U);
let v_stage_42=Cell::new(U);
let v_minDpi_43=Cell::new(U);
let v_maxDpi_44=Cell::new(U);
let v_stepDpi_45=Cell::new(U);
let v_code_46=Cell::new(U);
let v_offset_47=Cell::new(U);
let v_v_48=c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"decodeSc590ProDpi")?,U,&[v_block_37.get()])?;store(&v_active_40,c.get(v_v_48,S("active"))?);store(&v_stages_41,c.get(v_v_48,S("stages"))?);
store(&v_stage_42,{if c.truth(B(c.eq(v_stageIndex_38.get(),S("active")))){v_active_40.get()}else{v_stageIndex_38.get()}});
let v_v_49=c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"dpiLimits")?,U,&[v_stage_42.get()])?;store(&v_minDpi_43,c.get(v_v_49,S("minDpi"))?);store(&v_maxDpi_44,c.get(v_v_49,S("maxDpi"))?);store(&v_stepDpi_45,c.get(v_v_49,S("stepDpi"))?);
store(&v_code_46,c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"DPI_CODES_3311")?,D(c.num(D(c.num(v_dpi_39.get())/c.num(v_stepDpi_45.get())))-c.num(D(1.0))))?);
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_42.get()])?));if !c.truth(left){B(c.cmp(v_stage_42.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_42.get(),c.get(v_stages_41.get(),S("length"))?)>=0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_39.get(),v_minDpi_43.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_39.get(),v_maxDpi_44.get())>0.0)}else{left}};if !c.truth(left){B(c.eq(v_code_46.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC590 Pro DPI stage or value.")])?);
}}
store(&v_offset_47,c.add(D(2.0),D(c.num(v_stage_42.get())*c.num(D(2.0)))));
let _=c.method(c.new_(c.global("DataView"),&[c.get(v_block_37.get(),S("buffer"))?,c.get(v_block_37.get(),S("byteOffset"))?,c.get(v_block_37.get(),S("byteLength"))?])?,S("setUint16"),&[v_offset_47.get(),v_code_46.get(),B(true)])?;
return Ok(c.list(&[v_offset_47.get(),c.add(v_offset_47.get(),D(2.0))]));
}
Ok(U)
}
// setSc590ProActiveDpiStage @ 100
fn v_setSc590ProActiveDpiStage_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_51=Cell::new(U);
let v_stage_52=Cell::new(U);
store(&v_block_51,arg(args,0));
store(&v_stage_52,arg(args,1));
{
let v_stages_53=Cell::new(U);
let v_v_54=c.call(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"decodeSc590ProDpi")?,U,&[v_block_51.get()])?;store(&v_stages_53,c.get(v_v_54,S("stages"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_52.get()])?));if !c.truth(left){B(c.cmp(v_stage_52.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_52.get(),c.get(v_stages_53.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC590 Pro DPI stage.")])?);
}}
let _={let obj=v_block_51.get();let key=D(1.0);c.set(obj,key,c.add(v_stage_52.get(),D(1.0)))?};
return Ok(c.list(&[D(1.0),D(2.0)]));
}
Ok(U)
}
// callback @ 33
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_56=Cell::new(U);
store(&v_dpi_56,arg(args,0));
Ok({let left=B(c.cmp(v_dpi_56.get(),c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_LIMITS")?,S("maxDpi"))?)<=0.0);if !c.truth(left){B(c.eq(D(c.num(v_dpi_56.get())%c.num(c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_HIGH_DPI_LIMITS")?,S("stepDpi"))?)),D(0.0)))}else{left}})
}
// callback @ 33
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___58=Cell::new(U);
let v_index_59=Cell::new(U);
store(&v___58,arg(args,0));
store(&v_index_59,arg(args,1));
Ok(D(c.num(c.add(v_index_59.get(),D(1.0)))*c.num(c.get(c.load("m_aula_sc590_pro",super::m_aula_sc590_pro::init,"SC590_PRO_DPI_LIMITS")?,S("stepDpi"))?)))
}
