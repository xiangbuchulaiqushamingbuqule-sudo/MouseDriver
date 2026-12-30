// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// vgn/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_vgn_index","assertByte",c.func(v_assertByte_1,false,None,&[]));
c.define("m_vgn_index","vgnReportChecksum",c.func(v_vgnReportChecksum_4,false,None,&[]));
c.define("m_vgn_index","vgnReportChecksumIsValid",c.func(v_vgnReportChecksumIsValid_9,false,None,&[]));
c.define("m_vgn_index","finalize",c.func(v_finalize_15,false,None,&[]));
c.define("m_vgn_index","vgnBuildSimplePayload",c.func(v_vgnBuildSimplePayload_17,false,None,&[]));
c.define("m_vgn_index","vgnBuildReadPayload",c.func(v_vgnBuildReadPayload_20,false,None,&[]));
c.define("m_vgn_index","vgnBuildWritePayload",c.func(v_vgnBuildWritePayload_24,false,None,&[]));
c.define("m_vgn_index","vgnBuildWriteScalarPayload",c.func(v_vgnBuildWriteScalarPayload_30,false,None,&[]));
c.define("m_vgn_index","vgnParseReadResponse",c.func(v_vgnParseReadResponse_33,false,None,&[]));
c.define("m_vgn_index","vgnParseBattery",c.func(v_vgnParseBattery_37,false,None,&[]));
c.define("m_vgn_index","vgnEncodePollingRate",c.func(v_vgnEncodePollingRate_40,false,None,&[]));
c.define("m_vgn_index","vgnDecodePollingRate",c.func(v_vgnDecodePollingRate_44,false,None,&[]));
c.define("m_vgn_index","vgnEncodeDpi",c.func(v_vgnEncodeDpi_46,false,None,&[]));
c.define("m_vgn_index","vgnDecodeDpi",c.func(v_vgnDecodeDpi_52,false,None,&[]));
c.define("m_vgn_index","vgnUnpackScalar",c.func(v_vgnUnpackScalar_58,false,None,&[]));
c.define("m_vgn_index","vgnDecodeProfile",c.func(v_vgnDecodeProfile_61,false,None,&[]));
c.define("m_vgn_index","VGN_REPORT_ID",D(8.0));
c.define("m_vgn_index","VGN_PAYLOAD_LENGTH",D(16.0));
c.define("m_vgn_index","VGN_MAX_CHUNK",D(10.0));
c.define("m_vgn_index","VGN_COMMAND",c.obj(&[(S("handshake"),D(1.0)),
(S("online"),D(3.0)),
(S("battery"),D(4.0)),
(S("write"),D(7.0)),
(S("read"),D(8.0)),
(S("profile"),D(14.0)),
(S("firmware"),D(18.0)),
(S("dongleFirmware"),D(29.0))]));
c.define("m_vgn_index","VGN_ADDRESS",c.obj(&[(S("pollingRate"),D(0.0)),
(S("dpiStageCount"),D(2.0)),
(S("activeDpiStage"),D(4.0)),
(S("lod"),D(10.0)),
(S("dpiStages"),D(12.0)),
(S("debounce"),D(169.0)),
(S("motionSync"),D(171.0)),
(S("sleep"),D(173.0)),
(S("angleSnapping"),D(175.0)),
(S("rippleControl"),D(177.0)),
(S("performanceMode"),D(181.0))]));
Ok(U)
}
// assertByte @ 27
fn v_assertByte_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_label_3=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_label_3,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_label_3.get(),S(" must be one byte.")])])?);
}}
}
Ok(U)
}
// vgnReportChecksum @ 32
fn v_vgnReportChecksum_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data15_5=Cell::new(U);
store(&v_data15_5,arg(args,0));
{
let v_sum_6=Cell::new(U);
store(&v_sum_6,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?);
{'v_loop_7: for elem in c.items(v_data15_5.get())?{c.step()?;let v_byte_8=Cell::new(U);store(&v_byte_8,elem);'v_loop_7_next: {let _={let old=v_sum_6.get();let new=c.add(old,D((c.int(v_byte_8.get())&c.int(D(255.0)))as f64));store(&v_sum_6,new);new};}}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_6.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 41
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_12=Cell::new(U);
let v_byte_13=Cell::new(U);
store(&v_sum_12,arg(args,0));
store(&v_byte_13,arg(args,1));
Ok(c.add(v_sum_12.get(),D((c.int(v_byte_13.get())&c.int(D(255.0)))as f64)))
}
// vgnReportChecksumIsValid @ 38
fn v_vgnReportChecksumIsValid_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_10.get(),S("length"))?,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_PAYLOAD_LENGTH")?))){return Ok(B(false));}
return Ok(B(c.eq(D((c.int(c.add(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_REPORT_ID")?,c.method(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(v_payload_10.get())?);v_v_14}),S("reduce"),&[c.func(v_callback_11,false,Some(this),&[]),D(0.0)])?))&c.int(D(255.0)))as f64),D(85.0))));
}
Ok(U)
}
// finalize @ 43
fn v_finalize_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{

let _={let obj=v_payload_16.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksum")?,U,&[c.method(v_payload_16.get(),S("subarray"),&[D(0.0),D(15.0)])?])?)?};
return Ok(v_payload_16.get());
}
Ok(U)
}
// vgnBuildSimplePayload @ 47
fn v_vgnBuildSimplePayload_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_18=Cell::new(U);
store(&v_command_18,arg(args,0));
{
let v_payload_19=Cell::new(U);
let _=c.call(c.load("m_vgn_index",super::m_vgn_index::init,"assertByte")?,U,&[v_command_18.get(),S("VGN command")])?;
store(&v_payload_19,c.new_(c.global("Uint8Array"),&[c.load("m_vgn_index",super::m_vgn_index::init,"VGN_PAYLOAD_LENGTH")?])?);
let _={let obj=v_payload_19.get();let key=D(0.0);c.set(obj,key,v_command_18.get())?};
return Ok(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"finalize")?,U,&[v_payload_19.get()])?);
}
Ok(U)
}
// vgnBuildReadPayload @ 53
fn v_vgnBuildReadPayload_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_21=Cell::new(U);
let v_length_22=Cell::new(U);
store(&v_address_21,arg(args,0));
store(&v_length_22,arg(args,1));
{
let v_payload_23=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_21.get()])?));if !c.truth(left){B(c.cmp(v_address_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_21.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("VGN address is out of range.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_22.get()])?));if !c.truth(left){B(c.cmp(v_length_22.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_22.get(),c.load("m_vgn_index",super::m_vgn_index::init,"VGN_MAX_CHUNK")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("VGN read length must be 1–10 bytes.")])?);}
store(&v_payload_23,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildSimplePayload")?,U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("read"))?])?);
let _={let obj=v_payload_23.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_21.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_23.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_21.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_23.get();let key=D(4.0);c.set(obj,key,v_length_22.get())?};
return Ok(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"finalize")?,U,&[v_payload_23.get()])?);
}
Ok(U)
}
// callback @ 73
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_29=Cell::new(U);
store(&v_byte_29,arg(args,0));
Ok(D((c.int(v_byte_29.get())&c.int(D(255.0)))as f64))
}
// vgnBuildWritePayload @ 64
fn v_vgnBuildWritePayload_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_25=Cell::new(U);
let v_data_26=Cell::new(U);
store(&v_address_25,arg(args,0));
store(&v_data_26,arg(args,1));
{
let v_payload_27=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_25.get()])?));if !c.truth(left){B(c.cmp(v_address_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_25.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("VGN address is out of range.")])?);}
if c.truth({let left=B(c.cmp(c.get(v_data_26.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_26.get(),S("length"))?,c.load("m_vgn_index",super::m_vgn_index::init,"VGN_MAX_CHUNK")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("VGN write length must be 1–10 bytes.")])?);}
store(&v_payload_27,c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildSimplePayload")?,U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("write"))?])?);
let _={let obj=v_payload_27.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_25.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_27.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_25.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_27.get();let key=D(4.0);c.set(obj,key,c.get(v_data_26.get(),S("length"))?)?};
let _=c.method(v_payload_27.get(),S("set"),&[c.method(v_data_26.get(),S("map"),&[c.func(v_callback_28,false,Some(this),&[])])?,D(5.0)])?;
return Ok(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"finalize")?,U,&[v_payload_27.get()])?);
}
Ok(U)
}
// vgnBuildWriteScalarPayload @ 76
fn v_vgnBuildWriteScalarPayload_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_31=Cell::new(U);
let v_value_32=Cell::new(U);
store(&v_address_31,arg(args,0));
store(&v_value_32,arg(args,1));
{

let _=c.call(c.load("m_vgn_index",super::m_vgn_index::init,"assertByte")?,U,&[v_value_32.get(),S("VGN scalar")])?;
return Ok(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnBuildWritePayload")?,U,&[v_address_31.get(),c.list(&[v_value_32.get(),D((c.int(D(c.num(D(85.0))-c.num(v_value_32.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// vgnParseReadResponse @ 80
fn v_vgnParseReadResponse_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_34=Cell::new(U);
let v_address_35=Cell::new(U);
let v_length_36=Cell::new(U);
store(&v_response_34,arg(args,0));
store(&v_address_35,arg(args,1));
store(&v_length_36,arg(args,2));
{

if c.truth(B(!c.truth(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksumIsValid")?,U,&[v_response_34.get()])?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(0.0))?,c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("read"))?));if !c.truth(left){B(!c.eq(c.get(v_response_34.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(2.0))?,D((c.int(D((c.int(v_address_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)));if !c.truth(left){B(!c.eq(c.get(v_response_34.get(),D(3.0))?,D((c.int(v_address_35.get())&c.int(D(255.0)))as f64)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(4.0))?,v_length_36.get()));if !c.truth(left){B(c.cmp(c.get(v_response_34.get(),S("length"))?,c.add(D(5.0),v_length_36.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(v_response_34.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_length_36.get())])?);
}
Ok(U)
}
// vgnParseBattery @ 91
fn v_vgnParseBattery_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_38=Cell::new(U);
store(&v_response_38,arg(args,0));
{
let v_percent_39=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnReportChecksumIsValid")?,U,&[v_response_38.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_38.get(),D(0.0))?,c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_COMMAND")?,S("battery"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_38.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_percent_39,c.get(v_response_38.get(),D(5.0))?);
if c.truth({let left=B(c.eq(v_percent_39.get(),U));if !c.truth(left){B(c.cmp(v_percent_39.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),v_percent_39.get()),
(S("charging"),B(c.eq(c.get(v_response_38.get(),D(6.0))?,D(1.0)))),
(S("voltageMv"),D((c.int(D((c.int({let left=c.get(v_response_38.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_response_38.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));
}
Ok(U)
}
// vgnEncodePollingRate @ 103
fn v_vgnEncodePollingRate_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_41=Cell::new(U);
store(&v_rate_41,arg(args,0));
{
let v_raw_42=Cell::new(U);
let v_value_43=Cell::new(U);
store(&v_raw_42,c.obj(&[(S("125"),D(8.0)),
(S("250"),D(4.0)),
(S("500"),D(2.0)),
(S("1000"),D(1.0)),
(S("2000"),D(16.0)),
(S("4000"),D(32.0)),
(S("8000"),D(64.0))]));
store(&v_value_43,c.get(v_raw_42.get(),v_rate_41.get())?);
if c.truth(B(c.eq(v_value_43.get(),U))){return Err(c.new_(c.global("Error"),&[S("VGN polling rate must be 125, 250, 500, 1000, 2000, 4000, or 8000 Hz.")])?);}
return Ok(v_value_43.get());
}
Ok(U)
}
// vgnDecodePollingRate @ 110
fn v_vgnDecodePollingRate_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_45=Cell::new(U);
store(&v_raw_45,arg(args,0));
{

return Ok({let left=c.get(c.obj(&[(S("8"),D(125.0)),
(S("4"),D(250.0)),
(S("2"),D(500.0)),
(S("1"),D(1000.0)),
(S("16"),D(2000.0)),
(S("32"),D(4000.0)),
(S("64"),D(8000.0))]),v_raw_45.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// vgnEncodeDpi @ 113
fn v_vgnEncodeDpi_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_47=Cell::new(U);
store(&v_dpi_47,arg(args,0));
{
let v_encoded_48=Cell::new(U);
let v_low_49=Cell::new(U);
let v_high_50=Cell::new(U);
let v_flags_51=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_47.get()])?));if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(26000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_47.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("VGN DPI must be 50–26,000 in 50 DPI steps.")])?);
}}
store(&v_encoded_48,D(c.num(D(c.num(v_dpi_47.get())/c.num(D(50.0))))-c.num(D(1.0))));
store(&v_low_49,D((c.int(v_encoded_48.get())&c.int(D(255.0)))as f64));
store(&v_high_50,D((c.int(D((c.int(v_encoded_48.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64));
store(&v_flags_51,D((c.int(D((c.int(v_high_50.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_50.get())<<(c.int(D(6.0))&31))as f64)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_low_49.get(),v_low_49.get(),v_flags_51.get(),D((c.int(D(c.num(D(c.num(D(c.num(D(85.0))-c.num(v_low_49.get())))-c.num(v_low_49.get())))-c.num(v_flags_51.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// vgnDecodeDpi @ 123
fn v_vgnDecodeDpi_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_53=Cell::new(U);
store(&v_stage_53,arg(args,0));
{
let v_low_54=Cell::new(U);
let v_duplicate_55=Cell::new(U);
let v_flags_56=Cell::new(U);
let v_checksum_57=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_stage_53.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_low_54,D((c.int(c.get(v_stage_53.get(),D(0.0))?)&c.int(D(255.0)))as f64));
store(&v_duplicate_55,D((c.int(c.get(v_stage_53.get(),D(1.0))?)&c.int(D(255.0)))as f64));
store(&v_flags_56,D((c.int(c.get(v_stage_53.get(),D(2.0))?)&c.int(D(255.0)))as f64));
store(&v_checksum_57,D((c.int(c.get(v_stage_53.get(),D(3.0))?)&c.int(D(255.0)))as f64));
if c.truth({let left=B(!c.eq(v_low_54.get(),v_duplicate_55.get()));if !c.truth(left){B(!c.eq(D((c.int(c.add(c.add(c.add(v_low_54.get(),v_duplicate_55.get()),v_flags_56.get()),v_checksum_57.get()))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){return Ok(Null);}
return Ok(D(c.num(c.add(c.add(D((c.int(D((c.int(D((c.int(v_flags_56.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64),v_low_54.get()),D(1.0)))*c.num(D(50.0))));
}
Ok(U)
}
// vgnUnpackScalar @ 134
fn v_vgnUnpackScalar_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_59=Cell::new(U);
let v_parity_60=Cell::new(U);
store(&v_value_59,arg(args,0));
store(&v_parity_60,arg(args,1));
{

return Ok({if c.truth(B(c.eq(D((c.int(c.add(v_value_59.get(),v_parity_60.get()))&c.int(D(255.0)))as f64),D(85.0)))){v_value_59.get()}else{Null}});
}
Ok(U)
}
// callback @ 138
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_62=caps[0];
let v_address_72=Cell::new(U);
store(&v_address_72,arg(args,0));
Ok({if c.truth(B(c.cmp(c.get(c.val(v_profile_62),S("length"))?,c.add(v_address_72.get(),D(1.0)))>0.0)){c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnUnpackScalar")?,U,&[c.get(c.val(v_profile_62),v_address_72.get())?,c.get(c.val(v_profile_62),c.add(v_address_72.get(),D(1.0)))?])?}else{Null}})
}
// callback @ 147
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_scalar_63=caps[0];
let v_address_74=Cell::new(U);
store(&v_address_74,arg(args,0));
{
let v_value_75=Cell::new(U);
store(&v_value_75,c.call(c.val(v_scalar_63),U,&[v_address_74.get()])?);
return Ok({if c.truth(B(c.eq(v_value_75.get(),Null))){Null}else{B(!c.eq(v_value_75.get(),D(0.0)))}});
}
Ok(U)
}
// vgnDecodeProfile @ 137
fn v_vgnDecodeProfile_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_62=c.slot(U);
c.assign(v_profile_62,arg(args,0));
{
let v_scalar_63=c.slot(U);
let v_stageCount_64=Cell::new(U);
let v_activeStage_65=Cell::new(U);
let v_stageOffset_66=Cell::new(U);
let v_dpi_67=Cell::new(U);
let v_lodRaw_68=Cell::new(U);
let v_pollingRaw_69=Cell::new(U);
let v_boolean_70=Cell::new(U);
c.assign(v_scalar_63,c.func(v_callback_71,false,Some(this),&[v_profile_62]));
store(&v_stageCount_64,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("dpiStageCount"))?])?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,D(8.0)])?);
store(&v_activeStage_65,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("activeDpiStage"))?])?;if left.nil(){D(0.0)}else{left}},D(0.0)])?,D(c.num(v_stageCount_64.get())-c.num(D(1.0)))])?);
store(&v_stageOffset_66,c.add(c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("dpiStages"))?,D(c.num(v_activeStage_65.get())*c.num(D(4.0)))));
store(&v_dpi_67,{let left=c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodeDpi")?,U,&[c.method(c.val(v_profile_62),S("subarray"),&[v_stageOffset_66.get(),c.add(v_stageOffset_66.get(),D(4.0))])?])?;if left.nil(){D(800.0)}else{left}});
store(&v_lodRaw_68,c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("lod"))?])?);
store(&v_pollingRaw_69,c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("pollingRate"))?])?);
store(&v_boolean_70,c.func(v_callback_73,false,Some(this),&[v_scalar_63]));
return Ok(c.obj(&[(S("dpi"),v_dpi_67.get()),
(S("dpiStageCount"),v_stageCount_64.get()),
(S("activeDpiStage"),v_activeStage_65.get()),
(S("pollingRateHz"),{if c.truth(B(c.eq(v_pollingRaw_69.get(),Null))){D(1000.0)}else{{let left=c.call(c.load("m_vgn_index",super::m_vgn_index::init,"vgnDecodePollingRate")?,U,&[v_pollingRaw_69.get()])?;if left.nil(){D(1000.0)}else{left}}}}),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lodRaw_68.get(),D(3.0)))){S("Low")}else{{if c.truth(B(c.eq(v_lodRaw_68.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_lodRaw_68.get(),D(2.0)))){S("High")}else{Null}}}}}}),
(S("debounceMs"),c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("debounce"))?])?),
(S("sleepTimeout"),{let left=D(c.num({let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("sleep"))?])?;if left.nil(){D(0.0)}else{left}})*c.num(D(10.0)));if !c.truth(left){Null}else{left}}),
(S("motionSync"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("motionSync"))?])?),
(S("angleSnapping"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("angleSnapping"))?])?),
(S("rippleControl"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("rippleControl"))?])?),
(S("performanceMode"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_vgn_index",super::m_vgn_index::init,"VGN_ADDRESS")?,S("performanceMode"))?])?)]));
}
Ok(U)
}
