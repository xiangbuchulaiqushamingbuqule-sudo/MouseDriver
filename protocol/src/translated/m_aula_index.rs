// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// aula/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_aula_index","encodeSc380ProReport",c.func(v_encodeSc380ProReport_1,false,None,&[]));
c.define("m_aula_index","decodeSc380ProReply",c.func(v_decodeSc380ProReply_10,false,None,&[]));
c.define("m_aula_index","decodeSc380ProSettings",c.func(v_decodeSc380ProSettings_22,false,None,&[]));
c.define("m_aula_index","setSc380ProStageDpi",c.func(v_setSc380ProStageDpi_41,false,None,&[]));
c.define("m_aula_index","SC380_PRO_VENDOR_ID",D(9610.0));
c.define("m_aula_index","SC380_PRO_RECEIVER_ID",D(312.0));
c.define("m_aula_index","SC380_PRO_USAGE_PAGE",D(65282.0));
c.define("m_aula_index","SC380_PRO_USAGE",D(2.0));
c.define("m_aula_index","SC380_PRO_REPORT_ID",D(9.0));
c.define("m_aula_index","SC380_PRO_READ_SETTINGS",D(68.0));
c.define("m_aula_index","SC380_PRO_SETTINGS_LENGTH",D(400.0));
c.define("m_aula_index","SC380_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_aula_index","SC380_PRO_DPI_STEP",D(100.0));
c.define("m_aula_index","SC380_PRO_MAX_DPI",D(12000.0));
c.define("m_aula_index","REPORT_LENGTH",D(520.0));
c.define("m_aula_index","HEADER_LENGTH",D(8.0));
c.define("m_aula_index","SETTINGS_MARKER",D(100.0));
c.define("m_aula_index","PAW3311_CODE",D(24.0));
c.define("m_aula_index","DPI_X_OFFSET",D(7.0));
c.define("m_aula_index","DPI_Y_OFFSET",D(27.0));
Ok(U)
}
// callback @ 28
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_8=Cell::new(U);
let v_byte_9=Cell::new(U);
store(&v_sum_8,arg(args,0));
store(&v_byte_9,arg(args,1));
Ok(c.add(v_sum_8.get(),v_byte_9.get()))
}
// encodeSc380ProReport @ 18
fn v_encodeSc380ProReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_argument_3=Cell::new(U);
let v_length_4=Cell::new(U);
let v_data_5=Cell::new(U);
store(&v_command_2,arg(args,0));
store(&v_argument_3,arg(args,1));
store(&v_length_4,arg(args,2));
store(&v_data_5,arg(args,3));
{
let v_payload_6=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_4.get()])?));if !c.truth(left){B(c.cmp(v_length_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_4.get(),D(c.num(c.load("m_aula_index",super::m_aula_index::init,"REPORT_LENGTH")?)-c.num(c.load("m_aula_index",super::m_aula_index::init,"HEADER_LENGTH")?)))>0.0)}else{left}};if !c.truth(left){{let left=v_data_5.get();if c.truth(left){B(!c.eq(c.get(v_data_5.get(),S("length"))?,v_length_4.get()))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC380 Pro report length.")])?);
}}
store(&v_payload_6,c.new_(c.global("Uint8Array"),&[D(c.num(c.load("m_aula_index",super::m_aula_index::init,"REPORT_LENGTH")?)-c.num(D(1.0)))])?);
let _=c.method(v_payload_6.get(),S("set"),&[c.list(&[v_command_2.get(),v_argument_3.get(),D(1.0),D(0.0),D((c.int(v_length_4.get())&c.int(D(255.0)))as f64),D((c.int(v_length_4.get())>>(c.int(D(8.0))&31))as f64)]),D(1.0)])?;
if c.truth(v_data_5.get()){let _=c.method(v_payload_6.get(),S("set"),&[v_data_5.get(),D(c.num(c.load("m_aula_index",super::m_aula_index::init,"HEADER_LENGTH")?)-c.num(D(1.0)))])?;}
let _={let obj=v_payload_6.get();let key=D(0.0);c.set(obj,key,D((c.int(c.method(v_payload_6.get(),S("reduce"),&[c.func(v_callback_7,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64))?};
return Ok(v_payload_6.get());
}
Ok(U)
}
// callback @ 39
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_20=Cell::new(U);
let v_byte_21=Cell::new(U);
store(&v_sum_20,arg(args,0));
store(&v_byte_21,arg(args,1));
Ok(c.add(v_sum_20.get(),v_byte_21.get()))
}
// decodeSc380ProReply @ 31
fn v_decodeSc380ProReply_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_11=Cell::new(U);
let v_command_12=Cell::new(U);
let v_argument_13=Cell::new(U);
let v_length_14=Cell::new(U);
store(&v_reply_11,arg(args,0));
store(&v_command_12,arg(args,1));
store(&v_argument_13,arg(args,2));
store(&v_length_14,arg(args,3));
{

{'v_loop_15: for elem in c.items({if c.truth(B(c.eq(c.get(v_reply_11.get(),D(0.0))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?))){c.list(&[D(1.0),D(0.0)])}else{c.list(&[D(0.0)])}})?{c.step()?;let v_offset_16=Cell::new(U);store(&v_offset_16,elem);'v_loop_15_next: {{
let v_start_17=Cell::new(U);
store(&v_start_17,D(c.num(c.add(v_offset_16.get(),c.load("m_aula_index",super::m_aula_index::init,"HEADER_LENGTH")?))-c.num(D(1.0))));
if c.truth({let left={let left={let left={let left={let left={let left=B(c.cmp(c.get(v_reply_11.get(),S("length"))?,c.add(v_start_17.get(),v_length_14.get()))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(1.0)))?,v_command_12.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(2.0)))?,v_argument_13.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(3.0)))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(4.0)))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(5.0)))?,D((c.int(v_length_14.get())&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_11.get(),c.add(v_offset_16.get(),D(6.0)))?,D((c.int(v_length_14.get())>>(c.int(D(8.0))&31))as f64)))}else{left}}){{

if c.truth(B(c.eq(v_command_12.get(),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_READ_SETTINGS")?))){{
let v_checksum_18=Cell::new(U);
store(&v_checksum_18,D((c.int(c.method(c.method(v_reply_11.get(),S("subarray"),&[c.add(v_offset_16.get(),D(1.0)),c.add(v_start_17.get(),v_length_14.get())])?,S("reduce"),&[c.func(v_callback_19,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(c.get(v_reply_11.get(),v_offset_16.get())?,v_checksum_18.get()))){{

if c.truth(B(c.eq(v_offset_16.get(),D(1.0)))){break 'v_loop_15_next;}
return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC380 Pro settings checksum.")])?);
}}
}}
return Ok(c.method(v_reply_11.get(),S("slice"),&[v_start_17.get(),c.add(v_start_17.get(),v_length_14.get())])?);
}}
}}}}
return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC380 Pro reply.")])?);
}
Ok(U)
}
// callback @ 63
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_start_34=caps[0];
let v_view_29=caps[1];
let v___36=Cell::new(U);
let v_stage_37=Cell::new(U);
store(&v___36,arg(args,0));
store(&v_stage_37,arg(args,1));
Ok(D(c.num(c.add(c.method(c.val(v_view_29),S("getUint16"),&[c.add(c.val(v_start_34),D(c.num(D(2.0))*c.num(v_stage_37.get()))),B(true)])?,D(1.0)))*c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))
}
// callback @ 63
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_26=caps[0];
let v_view_29=caps[1];
let v_start_34=c.slot(U);
c.assign(v_start_34,arg(args,0));
Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.val(v_count_26))]),c.func(v_callback_35,false,Some(this),&[v_start_34,v_view_29])])?)
}
// callback @ 66
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_maxDpi_24=caps[0];
let v_dpi_39=Cell::new(U);
store(&v_dpi_39,arg(args,0));
Ok(B(c.cmp(v_dpi_39.get(),c.val(v_maxDpi_24))>0.0))
}
// decodeSc380ProSettings @ 51
fn v_decodeSc380ProSettings_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_23=Cell::new(U);
let v_maxDpi_24=c.slot(U);
store(&v_block_23,arg(args,0));
let v_v_25=arg(args,1);c.assign(v_maxDpi_24,if v_v_25.undef(){c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_MAX_DPI")?}else{v_v_25});
{
let v_count_26=c.slot(U);
let v_active_27=Cell::new(U);
let v_polling_28=Cell::new(U);
let v_view_29=c.slot(U);
let v_readStages_30=Cell::new(U);
let v_x_31=Cell::new(U);
let v_y_32=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_block_23.get(),S("length"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_SETTINGS_LENGTH")?))){return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC380 Pro settings block.")])?);}
c.assign(v_count_26,D((c.int(c.get(v_block_23.get(),D(3.0))?)&c.int(D(15.0)))as f64));
store(&v_active_27,D(c.num(D((c.int(c.get(v_block_23.get(),D(3.0))?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0))));
store(&v_polling_28,c.get(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_POLLING_RATES")?,D(c.num(D((c.int(c.get(v_block_23.get(),D(2.0))?)&c.int(D(15.0)))as f64))-c.num(D(1.0))))?);
if c.truth({let left={let left={let left={let left={let left={let left=B(!c.eq(c.get(v_block_23.get(),D(0.0))?,c.load("m_aula_index",super::m_aula_index::init,"SETTINGS_MARKER")?));if !c.truth(left){B(!c.eq(D((c.int(c.get(v_block_23.get(),D(1.0))?)&c.int(D(31.0)))as f64),c.load("m_aula_index",super::m_aula_index::init,"PAW3311_CODE")?))}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_26),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_26),D(6.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_27.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_27.get(),c.val(v_count_26))>=0.0)}else{left}};if !c.truth(left){B(c.eq(v_polling_28.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC380 Pro settings block.")])?);
}}
c.assign(v_view_29,c.new_(c.global("DataView"),&[c.get(v_block_23.get(),S("buffer"))?,c.get(v_block_23.get(),S("byteOffset"))?,c.get(v_block_23.get(),S("byteLength"))?])?);
store(&v_readStages_30,c.func(v_callback_33,false,Some(this),&[v_count_26,v_view_29]));
store(&v_x_31,c.call(v_readStages_30.get(),U,&[c.load("m_aula_index",super::m_aula_index::init,"DPI_X_OFFSET")?])?);
store(&v_y_32,c.call(v_readStages_30.get(),U,&[c.load("m_aula_index",super::m_aula_index::init,"DPI_Y_OFFSET")?])?);
if c.truth(c.method(c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(v_x_31.get())?);v_v_40.extend(c.items(v_y_32.get())?);v_v_40}),S("some"),&[c.func(v_callback_38,false,Some(this),&[v_maxDpi_24])])?){{

return Err(c.new_(c.global("Error"),&[S("Unexpected AULA SC380 Pro DPI value.")])?);
}}
return Ok(c.obj(&[(S("active"),v_active_27.get()),
(S("polling"),v_polling_28.get()),
(S("x"),v_x_31.get()),
(S("y"),v_y_32.get())]));
}
Ok(U)
}
// callback @ 76
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_maxDpi_46=caps[0];
let v_dpi_52=Cell::new(U);
store(&v_dpi_52,arg(args,0));
Ok({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_52.get()])?));if !c.truth(left){B(c.cmp(v_dpi_52.get(),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_52.get(),c.val(v_maxDpi_46))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_52.get())%c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)),D(0.0)))}else{left}})
}
// setSc380ProStageDpi @ 71
fn v_setSc380ProStageDpi_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_42=Cell::new(U);
let v_stage_43=Cell::new(U);
let v_x_44=Cell::new(U);
let v_y_45=Cell::new(U);
let v_maxDpi_46=c.slot(U);
store(&v_block_42,arg(args,0));
store(&v_stage_43,arg(args,1));
store(&v_x_44,arg(args,2));
store(&v_y_45,arg(args,3));
let v_v_47=arg(args,4);c.assign(v_maxDpi_46,if v_v_47.undef(){c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_MAX_DPI")?}else{v_v_47});
{
let v_stages_48=Cell::new(U);
let v_view_49=Cell::new(U);
let v_v_50=c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[v_block_42.get(),c.val(v_maxDpi_46)])?;store(&v_stages_48,c.get(v_v_50,S("x"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_43.get()])?));if !c.truth(left){B(c.cmp(v_stage_43.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_43.get(),c.get(v_stages_48.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC380 Pro DPI stage.")])?);
}}
if c.truth(c.method(c.list(&[v_x_44.get(),v_y_45.get()]),S("some"),&[c.func(v_callback_51,false,Some(this),&[v_maxDpi_46])])?){{

return Err(c.new_(c.global("Error"),&[S("Invalid AULA SC380 Pro DPI value.")])?);
}}
store(&v_view_49,c.new_(c.global("DataView"),&[c.get(v_block_42.get(),S("buffer"))?,c.get(v_block_42.get(),S("byteOffset"))?,c.get(v_block_42.get(),S("byteLength"))?])?);
let _=c.method(v_view_49.get(),S("setUint16"),&[c.add(c.load("m_aula_index",super::m_aula_index::init,"DPI_X_OFFSET")?,D(c.num(D(2.0))*c.num(v_stage_43.get()))),D(c.num(D(c.num(v_x_44.get())/c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))-c.num(D(1.0))),B(true)])?;
let _=c.method(v_view_49.get(),S("setUint16"),&[c.add(c.load("m_aula_index",super::m_aula_index::init,"DPI_Y_OFFSET")?,D(c.num(D(2.0))*c.num(v_stage_43.get()))),D(c.num(D(c.num(v_y_45.get())/c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))-c.num(D(1.0))),B(true)])?;
}
Ok(U)
}
