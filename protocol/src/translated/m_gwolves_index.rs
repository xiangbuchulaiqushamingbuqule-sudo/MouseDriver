// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// gwolves/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_gwolves_index","assertByte",c.func(v_assertByte_1,false,None,&[]));
c.define("m_gwolves_index","gwolvesReportChecksum",c.func(v_gwolvesReportChecksum_4,false,None,&[]));
c.define("m_gwolves_index","gwolvesReportChecksumIsValid",c.func(v_gwolvesReportChecksumIsValid_9,false,None,&[]));
c.define("m_gwolves_index","finalize",c.func(v_finalize_15,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildSimplePayload",c.func(v_gwolvesBuildSimplePayload_17,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildReadPayload",c.func(v_gwolvesBuildReadPayload_20,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildWritePayload",c.func(v_gwolvesBuildWritePayload_24,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildWriteScalarPayload",c.func(v_gwolvesBuildWriteScalarPayload_30,false,None,&[]));
c.define("m_gwolves_index","gwolvesParseReadResponse",c.func(v_gwolvesParseReadResponse_33,false,None,&[]));
c.define("m_gwolves_index","gwolvesParseBattery",c.func(v_gwolvesParseBattery_37,false,None,&[]));
c.define("m_gwolves_index","gwolvesEncodePollingRate",c.func(v_gwolvesEncodePollingRate_40,false,None,&[]));
c.define("m_gwolves_index","gwolvesDecodePollingRate",c.func(v_gwolvesDecodePollingRate_44,false,None,&[]));
c.define("m_gwolves_index","gwolvesEncodeDpi",c.func(v_gwolvesEncodeDpi_46,false,None,&[]));
c.define("m_gwolves_index","gwolvesDecodeDpi",c.func(v_gwolvesDecodeDpi_52,false,None,&[]));
c.define("m_gwolves_index","gwolvesUnpackScalar",c.func(v_gwolvesUnpackScalar_58,false,None,&[]));
c.define("m_gwolves_index","gwolvesDecodeProfile",c.func(v_gwolvesDecodeProfile_61,false,None,&[]));
c.define("m_gwolves_index","gwolvesDecodeTriggerPoint",c.func(v_gwolvesDecodeTriggerPoint_76,false,None,&[]));
c.define("m_gwolves_index","gwolvesEncodeTriggerPoint",c.func(v_gwolvesEncodeTriggerPoint_79,false,None,&[]));
c.define("m_gwolves_index","gwolvesDecodeRapidTrigger",c.func(v_gwolvesDecodeRapidTrigger_81,false,None,&[]));
c.define("m_gwolves_index","gwolvesEncodeRapidTrigger",c.func(v_gwolvesEncodeRapidTrigger_84,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildCalibrationPayload",c.func(v_gwolvesBuildCalibrationPayload_87,false,None,&[]));
c.define("m_gwolves_index","gwolvesParseButtonDepth",c.func(v_gwolvesParseButtonDepth_89,false,None,&[]));
c.define("m_gwolves_index","gwolvesBuildModelPayload",c.func(v_gwolvesBuildModelPayload_91,false,None,&[]));
c.define("m_gwolves_index","gwolvesParseModelId",c.func(v_gwolvesParseModelId_96,false,None,&[]));
c.define("m_gwolves_index","gwolvesAdvanceCalibration",c.func(v_gwolvesAdvanceCalibration_98,false,None,&[]));
c.define("m_gwolves_index","GWOLVES_REPORT_ID",D(8.0));
c.define("m_gwolves_index","GWOLVES_PAYLOAD_LENGTH",D(16.0));
c.define("m_gwolves_index","GWOLVES_MAX_CHUNK",D(10.0));
c.define("m_gwolves_index","GWOLVES_COMMAND",c.obj(&[(S("handshake"),D(1.0)),
(S("online"),D(3.0)),
(S("battery"),D(4.0)),
(S("write"),D(7.0)),
(S("read"),D(8.0)),
(S("profile"),D(14.0)),
(S("firmware"),D(18.0)),
(S("dongleFirmware"),D(29.0)),
(S("calibrate"),D(46.0))]));
c.define("m_gwolves_index","GWOLVES_ADDRESS",c.literal("{\"pollingRate\":0,\"dpiStageCount\":2,\"activeDpiStage\":4,\"lod\":10,\"dpiStages\":12,\"debounce\":169,\"motionSync\":171,\"sleep\":173,\"angleSnapping\":175,\"rippleControl\":177,\"performanceMode\":181,\"leftTrigger\":239,\"leftRapidTrigger\":241,\"rightTrigger\":245,\"rightRapidTrigger\":247}")?);
c.define("m_gwolves_index","GWOLVES_NOTIFICATION",D(10.0));
c.define("m_gwolves_index","GWOLVES_TRIGGER_POINT_MAX",D(20.0));
c.define("m_gwolves_index","GWOLVES_RAPID_TRIGGER_MAX",D(10.0));
c.define("m_gwolves_index","GWOLVES_HTS_PLUS_PRO_MODEL_ID",D(11.0));
Ok(U)
}
// assertByte @ 62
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
// gwolvesReportChecksum @ 67
fn v_gwolvesReportChecksum_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data15_5=Cell::new(U);
store(&v_data15_5,arg(args,0));
{
let v_sum_6=Cell::new(U);
store(&v_sum_6,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?);
{'v_loop_7: for elem in c.items(v_data15_5.get())?{c.step()?;let v_byte_8=Cell::new(U);store(&v_byte_8,elem);'v_loop_7_next: {let _={let old=v_sum_6.get();let new=c.add(old,D((c.int(v_byte_8.get())&c.int(D(255.0)))as f64));store(&v_sum_6,new);new};}}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_6.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 76
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_12=Cell::new(U);
let v_byte_13=Cell::new(U);
store(&v_sum_12,arg(args,0));
store(&v_byte_13,arg(args,1));
Ok(c.add(v_sum_12.get(),D((c.int(v_byte_13.get())&c.int(D(255.0)))as f64)))
}
// gwolvesReportChecksumIsValid @ 73
fn v_gwolvesReportChecksumIsValid_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
store(&v_payload_10,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_10.get(),S("length"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_PAYLOAD_LENGTH")?))){return Ok(B(false));}
return Ok(B(c.eq(D((c.int(c.add(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_REPORT_ID")?,c.method(c.list(&{let mut v_v_14=Vec::new();v_v_14.extend(c.items(v_payload_10.get())?);v_v_14}),S("reduce"),&[c.func(v_callback_11,false,Some(this),&[]),D(0.0)])?))&c.int(D(255.0)))as f64),D(85.0))));
}
Ok(U)
}
// finalize @ 78
fn v_finalize_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{

let _={let obj=v_payload_16.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksum")?,U,&[c.method(v_payload_16.get(),S("subarray"),&[D(0.0),D(15.0)])?])?)?};
return Ok(v_payload_16.get());
}
Ok(U)
}
// gwolvesBuildSimplePayload @ 82
fn v_gwolvesBuildSimplePayload_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_18=Cell::new(U);
store(&v_command_18,arg(args,0));
{
let v_payload_19=Cell::new(U);
let _=c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"assertByte")?,U,&[v_command_18.get(),S("G-Wolves command")])?;
store(&v_payload_19,c.new_(c.global("Uint8Array"),&[c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_PAYLOAD_LENGTH")?])?);
let _={let obj=v_payload_19.get();let key=D(0.0);c.set(obj,key,v_command_18.get())?};
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"finalize")?,U,&[v_payload_19.get()])?);
}
Ok(U)
}
// gwolvesBuildReadPayload @ 88
fn v_gwolvesBuildReadPayload_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_21=Cell::new(U);
let v_length_22=Cell::new(U);
store(&v_address_21,arg(args,0));
store(&v_length_22,arg(args,1));
{
let v_payload_23=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_21.get()])?));if !c.truth(left){B(c.cmp(v_address_21.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_21.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("G-Wolves address is out of range.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_22.get()])?));if !c.truth(left){B(c.cmp(v_length_22.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_22.get(),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_MAX_CHUNK")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("G-Wolves read length must be 1–10 bytes.")])?);}
store(&v_payload_23,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("read"))?])?);
let _={let obj=v_payload_23.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_21.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_23.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_21.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_23.get();let key=D(4.0);c.set(obj,key,v_length_22.get())?};
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"finalize")?,U,&[v_payload_23.get()])?);
}
Ok(U)
}
// callback @ 108
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_29=Cell::new(U);
store(&v_byte_29,arg(args,0));
Ok(D((c.int(v_byte_29.get())&c.int(D(255.0)))as f64))
}
// gwolvesBuildWritePayload @ 99
fn v_gwolvesBuildWritePayload_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_25=Cell::new(U);
let v_data_26=Cell::new(U);
store(&v_address_25,arg(args,0));
store(&v_data_26,arg(args,1));
{
let v_payload_27=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_25.get()])?));if !c.truth(left){B(c.cmp(v_address_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_25.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("G-Wolves address is out of range.")])?);}
if c.truth({let left=B(c.cmp(c.get(v_data_26.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_26.get(),S("length"))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_MAX_CHUNK")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("G-Wolves write length must be 1–10 bytes.")])?);}
store(&v_payload_27,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("write"))?])?);
let _={let obj=v_payload_27.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_25.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_27.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_25.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_27.get();let key=D(4.0);c.set(obj,key,c.get(v_data_26.get(),S("length"))?)?};
let _=c.method(v_payload_27.get(),S("set"),&[c.method(v_data_26.get(),S("map"),&[c.func(v_callback_28,false,Some(this),&[])])?,D(5.0)])?;
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"finalize")?,U,&[v_payload_27.get()])?);
}
Ok(U)
}
// gwolvesBuildWriteScalarPayload @ 111
fn v_gwolvesBuildWriteScalarPayload_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_31=Cell::new(U);
let v_value_32=Cell::new(U);
store(&v_address_31,arg(args,0));
store(&v_value_32,arg(args,1));
{

let _=c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"assertByte")?,U,&[v_value_32.get(),S("G-Wolves scalar")])?;
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildWritePayload")?,U,&[v_address_31.get(),c.list(&[v_value_32.get(),D((c.int(D(c.num(D(85.0))-c.num(v_value_32.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// gwolvesParseReadResponse @ 115
fn v_gwolvesParseReadResponse_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_34=Cell::new(U);
let v_address_35=Cell::new(U);
let v_length_36=Cell::new(U);
store(&v_response_34,arg(args,0));
store(&v_address_35,arg(args,1));
store(&v_length_36,arg(args,2));
{

if c.truth(B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_34.get()])?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("read"))?));if !c.truth(left){B(!c.eq(c.get(v_response_34.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(2.0))?,D((c.int(D((c.int(v_address_35.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)));if !c.truth(left){B(!c.eq(c.get(v_response_34.get(),D(3.0))?,D((c.int(v_address_35.get())&c.int(D(255.0)))as f64)))}else{left}}){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_response_34.get(),D(4.0))?,v_length_36.get()));if !c.truth(left){B(c.cmp(c.get(v_response_34.get(),S("length"))?,c.add(D(5.0),v_length_36.get()))<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(v_response_34.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_length_36.get())])?);
}
Ok(U)
}
// gwolvesParseBattery @ 126
fn v_gwolvesParseBattery_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_38=Cell::new(U);
store(&v_response_38,arg(args,0));
{
let v_percent_39=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_38.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_38.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("battery"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_38.get(),D(1.0))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_percent_39,c.get(v_response_38.get(),D(5.0))?);
if c.truth({let left=B(c.eq(v_percent_39.get(),U));if !c.truth(left){B(c.cmp(v_percent_39.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),v_percent_39.get()),
(S("charging"),B(c.eq(c.get(v_response_38.get(),D(6.0))?,D(1.0)))),
(S("voltageMv"),D((c.int(D((c.int({let left=c.get(v_response_38.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_response_38.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}))as f64))]));
}
Ok(U)
}
// gwolvesEncodePollingRate @ 142
fn v_gwolvesEncodePollingRate_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
if c.truth(B(c.eq(v_value_43.get(),U))){return Err(c.new_(c.global("Error"),&[S("G-Wolves polling rate must be 125, 250, 500, 1000, 2000, 4000, or 8000 Hz.")])?);}
return Ok(v_value_43.get());
}
Ok(U)
}
// gwolvesDecodePollingRate @ 149
fn v_gwolvesDecodePollingRate_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// gwolvesEncodeDpi @ 155
fn v_gwolvesEncodeDpi_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_47=Cell::new(U);
store(&v_dpi_47,arg(args,0));
{
let v_encoded_48=Cell::new(U);
let v_low_49=Cell::new(U);
let v_high_50=Cell::new(U);
let v_flags_51=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_47.get()])?));if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_47.get(),D(26000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_47.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("G-Wolves DPI must be 50–26,000 in 50 DPI steps.")])?);
}}
store(&v_encoded_48,D(c.num(D(c.num(v_dpi_47.get())/c.num(D(50.0))))-c.num(D(1.0))));
store(&v_low_49,D((c.int(v_encoded_48.get())&c.int(D(255.0)))as f64));
store(&v_high_50,D((c.int(D((c.int(v_encoded_48.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64));
store(&v_flags_51,D((c.int(D((c.int(v_high_50.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_50.get())<<(c.int(D(6.0))&31))as f64)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_low_49.get(),v_low_49.get(),v_flags_51.get(),D((c.int(D(c.num(D(c.num(D(c.num(D(85.0))-c.num(v_low_49.get())))-c.num(v_low_49.get())))-c.num(v_flags_51.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// gwolvesDecodeDpi @ 165
fn v_gwolvesDecodeDpi_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
// gwolvesUnpackScalar @ 176
fn v_gwolvesUnpackScalar_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_59=Cell::new(U);
let v_parity_60=Cell::new(U);
store(&v_value_59,arg(args,0));
store(&v_parity_60,arg(args,1));
{

return Ok({if c.truth(B(c.eq(D((c.int(c.add(v_value_59.get(),v_parity_60.get()))&c.int(D(255.0)))as f64),D(85.0)))){v_value_59.get()}else{Null}});
}
Ok(U)
}
// callback @ 182
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_62=caps[0];
let v_address_72=Cell::new(U);
store(&v_address_72,arg(args,0));
Ok({if c.truth(B(c.cmp(c.get(c.val(v_profile_62),S("length"))?,c.add(v_address_72.get(),D(1.0)))>0.0)){c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesUnpackScalar")?,U,&[c.get(c.val(v_profile_62),v_address_72.get())?,c.get(c.val(v_profile_62),c.add(v_address_72.get(),D(1.0)))?])?}else{Null}})
}
// callback @ 191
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
// gwolvesDecodeProfile @ 181
fn v_gwolvesDecodeProfile_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
store(&v_stageCount_64,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("dpiStageCount"))?])?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,D(8.0)])?);
store(&v_activeStage_65,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("activeDpiStage"))?])?;if left.nil(){D(0.0)}else{left}},D(0.0)])?,D(c.num(v_stageCount_64.get())-c.num(D(1.0)))])?);
store(&v_stageOffset_66,c.add(c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("dpiStages"))?,D(c.num(v_activeStage_65.get())*c.num(D(4.0)))));
store(&v_dpi_67,{let left=c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodeDpi")?,U,&[c.method(c.val(v_profile_62),S("subarray"),&[v_stageOffset_66.get(),c.add(v_stageOffset_66.get(),D(4.0))])?])?;if left.nil(){D(800.0)}else{left}});
store(&v_lodRaw_68,c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("lod"))?])?);
store(&v_pollingRaw_69,c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("pollingRate"))?])?);
store(&v_boolean_70,c.func(v_callback_73,false,Some(this),&[v_scalar_63]));
return Ok(c.obj(&[(S("dpi"),v_dpi_67.get()),
(S("dpiStageCount"),v_stageCount_64.get()),
(S("activeDpiStage"),v_activeStage_65.get()),
(S("pollingRateHz"),{if c.truth(B(c.eq(v_pollingRaw_69.get(),Null))){D(1000.0)}else{{let left=c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesDecodePollingRate")?,U,&[v_pollingRaw_69.get()])?;if left.nil(){D(1000.0)}else{left}}}}),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lodRaw_68.get(),D(3.0)))){S("Low")}else{{if c.truth(B(c.eq(v_lodRaw_68.get(),D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_lodRaw_68.get(),D(2.0)))){S("High")}else{Null}}}}}}),
(S("debounceMs"),c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("debounce"))?])?),
(S("sleepTimeout"),{let left=D(c.num({let left=c.call(c.val(v_scalar_63),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("sleep"))?])?;if left.nil(){D(0.0)}else{left}})*c.num(D(10.0)));if !c.truth(left){Null}else{left}}),
(S("motionSync"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("motionSync"))?])?),
(S("angleSnapping"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("angleSnapping"))?])?),
(S("rippleControl"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("rippleControl"))?])?),
(S("performanceMode"),c.call(v_boolean_70.get(),U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_ADDRESS")?,S("performanceMode"))?])?)]));
}
Ok(U)
}
// gwolvesDecodeTriggerPoint @ 214
fn v_gwolvesDecodeTriggerPoint_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pair_77=Cell::new(U);
store(&v_pair_77,arg(args,0));
{
let v_value_78=Cell::new(U);
store(&v_value_78,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesUnpackScalar")?,U,&[{let left=c.get(v_pair_77.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_pair_77.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}])?);
return Ok({if c.truth({let left=B(c.eq(v_value_78.get(),Null));if !c.truth(left){B(c.cmp(v_value_78.get(),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_TRIGGER_POINT_MAX")?)>=0.0)}else{left}}){Null}else{c.add(v_value_78.get(),D(1.0))}});
}
Ok(U)
}
// gwolvesEncodeTriggerPoint @ 218
fn v_gwolvesEncodeTriggerPoint_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_point_80=Cell::new(U);
store(&v_point_80,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_point_80.get()])?));if !c.truth(left){B(c.cmp(v_point_80.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_point_80.get(),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_TRIGGER_POINT_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("G-Wolves trigger point must be 1 to "),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_TRIGGER_POINT_MAX")?,S(".")])])?);
}}
return Ok(D(c.num(v_point_80.get())-c.num(D(1.0))));
}
Ok(U)
}
// gwolvesDecodeRapidTrigger @ 224
fn v_gwolvesDecodeRapidTrigger_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pair_82=Cell::new(U);
store(&v_pair_82,arg(args,0));
{
let v_value_83=Cell::new(U);
store(&v_value_83,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesUnpackScalar")?,U,&[{let left=c.get(v_pair_82.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_pair_82.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}])?);
return Ok({if c.truth(B(c.eq(v_value_83.get(),Null))){Null}else{c.obj(&[(S("enabled"),B(c.eq(D((c.int(v_value_83.get())>>(c.int(D(7.0))&31))as f64),D(1.0)))),
(S("level"),D((c.int(v_value_83.get())&c.int(D(15.0)))as f64))])}});
}
Ok(U)
}
// gwolvesEncodeRapidTrigger @ 228
fn v_gwolvesEncodeRapidTrigger_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_85=Cell::new(U);
let v_level_86=Cell::new(U);
store(&v_enabled_85,arg(args,0));
store(&v_level_86,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_86.get()])?));if !c.truth(left){B(c.cmp(v_level_86.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_86.get(),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_RAPID_TRIGGER_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("G-Wolves rapid trigger must be 1 to "),c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_RAPID_TRIGGER_MAX")?,S(".")])])?);
}}
return Ok(D((c.int(D((c.int({if c.truth(v_enabled_85.get()){D(1.0)}else{D(0.0)}})<<(c.int(D(7.0))&31))as f64))|c.int(v_level_86.get()))as f64));
}
Ok(U)
}
// gwolvesBuildCalibrationPayload @ 235
fn v_gwolvesBuildCalibrationPayload_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_88=Cell::new(U);
store(&v_payload_88,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("calibrate"))?])?);
let _={let obj=v_payload_88.get();let key=D(4.0);c.set(obj,key,D(10.0))?};
let _={let obj=v_payload_88.get();let key=D(5.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_payload_88.get();let key=D(7.0);c.set(obj,key,D(3.0))?};
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"finalize")?,U,&[v_payload_88.get()])?);
}
Ok(U)
}
// gwolvesParseButtonDepth @ 243
fn v_gwolvesParseButtonDepth_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_90=Cell::new(U);
store(&v_report_90,arg(args,0));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_report_90.get(),S("length"))?,D(15.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_report_90.get(),D(0.0))?,c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_NOTIFICATION")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_report_90.get(),D(5.0))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("left"),D((c.int(c.get(v_report_90.get(),D(13.0))?)&c.int(D(127.0)))as f64)),
(S("right"),D((c.int(c.get(v_report_90.get(),D(14.0))?)&c.int(D(127.0)))as f64))]));
}
Ok(U)
}
// gwolvesBuildModelPayload @ 249
fn v_gwolvesBuildModelPayload_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_random_92=Cell::new(U);
store(&v_random_92,arg(args,0));
{
let v_payload_93=Cell::new(U);
store(&v_payload_93,c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesBuildSimplePayload")?,U,&[c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("handshake"))?])?);
let _={let obj=v_payload_93.get();let key=D(4.0);c.set(obj,key,D(8.0))?};
{let v_index_95=Cell::new(U);store(&v_index_95,D(0.0));'v_loop_94: while c.truth(B(c.cmp(v_index_95.get(),D(4.0))<0.0)){c.step()?;'v_loop_94_next: {let _={let obj=v_payload_93.get();let key=c.add(D(5.0),v_index_95.get());c.set(obj,key,D((c.int({let left=c.get(v_random_92.get(),v_index_95.get())?;if left.nil(){D(0.0)}else{left}})&c.int(D(255.0)))as f64))?};}let _={let old=v_index_95.get();let new=c.add(old,D(1.0));store(&v_index_95,new);new};}}
return Ok(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"finalize")?,U,&[v_payload_93.get()])?);
}
Ok(U)
}
// gwolvesParseModelId @ 256
fn v_gwolvesParseModelId_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_97=Cell::new(U);
store(&v_response_97,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_gwolves_index",super::m_gwolves_index::init,"gwolvesReportChecksumIsValid")?,U,&[v_response_97.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_97.get(),D(0.0))?,c.get(c.load("m_gwolves_index",super::m_gwolves_index::init,"GWOLVES_COMMAND")?,S("handshake"))?))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("modelId"),{if c.truth(B(c.eq(c.get(v_response_97.get(),D(10.0))?,D(0.0)))){D(2.0)}else{c.get(v_response_97.get(),D(10.0))?}}),
(S("fourKReceiver"),B(c.eq(c.get(v_response_97.get(),D(11.0))?,D(1.0))))]));
}
Ok(U)
}
// gwolvesAdvanceCalibration @ 266
fn v_gwolvesAdvanceCalibration_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_99=Cell::new(U);
let v_depth_100=Cell::new(U);
store(&v_stage_99,arg(args,0));
store(&v_depth_100,arg(args,1));
{

if c.truth({let left={let left=B(c.eq(v_stage_99.get(),S("pressBoth")));if c.truth(left){B(c.cmp(c.get(v_depth_100.get(),S("left"))?,D(100.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_depth_100.get(),S("right"))?,D(100.0))>=0.0)}else{left}}){return Ok(S("releaseBoth"));}
if c.truth({let left={let left=B(c.eq(v_stage_99.get(),S("releaseBoth")));if c.truth(left){B(c.eq(c.get(v_depth_100.get(),S("left"))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_depth_100.get(),S("right"))?,D(0.0)))}else{left}}){return Ok(S("done"));}
return Ok(v_stage_99.get());
}
Ok(U)
}
