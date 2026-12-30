// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hecate/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hecate_index","encodeReport",c.func(v_encodeReport_1,false,None,&[]));
c.define("m_hecate_index","encodeHecateG3mProRead",c.func(v_encodeHecateG3mProRead_11,false,None,&[]));
c.define("m_hecate_index","encodeHecateG3mProWrite",c.func(v_encodeHecateG3mProWrite_17,false,None,&[]));
c.define("m_hecate_index","decodeHecateG3mProReply",c.func(v_decodeHecateG3mProReply_22,false,None,&[]));
c.define("m_hecate_index","readHecateG3mProChunkLength",c.func(v_readHecateG3mProChunkLength_35,false,None,&[]));
c.define("m_hecate_index","decodeHecateG3mProSettings",c.func(v_decodeHecateG3mProSettings_38,false,None,&[]));
c.define("m_hecate_index","decodeHecateG3mProBattery",c.func(v_decodeHecateG3mProBattery_65,false,None,&[]));
c.define("m_hecate_index","editHecateG3mProProfile",c.func(v_editHecateG3mProProfile_70,false,None,&[]));
c.define("m_hecate_index","HECATE_VENDOR_ID",D(12815.0));
c.define("m_hecate_index","HECATE_G3M_PRO_RECEIVER_ID",D(28782.0));
c.define("m_hecate_index","HECATE_G3M_PRO_WIRED_ID",D(28779.0));
c.define("m_hecate_index","HECATE_G3M_PRO_USAGE_PAGE",D(65308.0));
c.define("m_hecate_index","HECATE_G3M_PRO_USAGE",D(146.0));
c.define("m_hecate_index","HECATE_G3M_PRO_REPORT_ID",D(4.0));
c.define("m_hecate_index","HECATE_G3M_PRO_REPORT_LENGTH",D(63.0));
c.define("m_hecate_index","HECATE_G3M_PRO_READ_COMMAND",c.obj(&[(S("online"),D(170.0)),
(S("begin"),D(1.0)),
(S("end"),D(2.0)),
(S("header"),D(3.0)),
(S("profile"),D(5.0)),
(S("battery"),D(26.0))]));
c.define("m_hecate_index","HECATE_G3M_PRO_WRITE_COMMAND",c.obj(&[(S("profile"),D(6.0)),
(S("activeStage"),D(40.0)),
(S("pollingRate"),D(41.0))]));
c.define("m_hecate_index","DATA_OFFSET",D(7.0));
c.define("m_hecate_index","MAX_CHUNK_LENGTH",D(c.num(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_LENGTH")?)-c.num(c.load("m_hecate_index",super::m_hecate_index::init,"DATA_OFFSET")?)));
c.define("m_hecate_index","HECATE_G3M_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_hecate_index","REPORTED_POLLING_RATES",c.list(&{let mut v_v_83=Vec::new();v_v_83.extend(c.items(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_POLLING_RATES")?)?);v_v_83.push(D(2000.0));v_v_83}));
c.define("m_hecate_index","HECATE_G3M_PRO_DEBOUNCE_OPTIONS",c.list(&[D(4.0),D(6.0),D(8.0),D(10.0),D(12.0)]));
c.define("m_hecate_index","HECATE_G3M_PRO_LIFT_OPTIONS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_hecate_index","HECATE_G3M_PRO_HEADER_LENGTH",D(34.0));
c.define("m_hecate_index","HECATE_G3M_PRO_HEADER_CHUNK",D(24.0));
c.define("m_hecate_index","HECATE_G3M_PRO_PROFILE_LENGTH",D(84.0));
c.define("m_hecate_index","HECATE_G3M_PRO_PROFILE_STRIDE",D(86.0));
c.define("m_hecate_index","HECATE_G3M_PRO_MAX_DPI",D(26000.0));
c.define("m_hecate_index","RATE_OFFSET",D(11.0));
c.define("m_hecate_index","ACTIVE_STAGE_OFFSET",D(12.0));
c.define("m_hecate_index","ANGLE_SNAPPING_OFFSET",D(78.0));
c.define("m_hecate_index","DEBOUNCE_OFFSET",D(79.0));
c.define("m_hecate_index","LIFT_OFFSET",D(80.0));
c.define("m_hecate_index","RIPPLE_OFFSET",D(82.0));
c.define("m_hecate_index","stageOffset",c.func(v_callback_84,false,Some(this),&[]));
Ok(U)
}
// callback @ 55
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_9=Cell::new(U);
let v_byte_10=Cell::new(U);
store(&v_sum_9,arg(args,0));
store(&v_byte_10,arg(args,1));
Ok(c.add(v_sum_9.get(),v_byte_10.get()))
}
// encodeReport @ 39
fn v_encodeReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_length_3=Cell::new(U);
let v_offset_4=Cell::new(U);
let v_payload_5=Cell::new(U);
store(&v_command_2,arg(args,0));
store(&v_length_3,arg(args,1));
store(&v_offset_4,arg(args,2));
store(&v_payload_5,arg(args,3));
{
let v_report_6=Cell::new(U);
let v_view_7=Cell::new(U);
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_3.get()])?));if !c.truth(left){B(c.cmp(v_length_3.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_3.get(),c.load("m_hecate_index",super::m_hecate_index::init,"MAX_CHUNK_LENGTH")?)>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_offset_4.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_offset_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_offset_4.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid G3M Pro report range.")])?);
}}
store(&v_report_6,c.new_(c.global("Uint8Array"),&[c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_LENGTH")?])?);
store(&v_view_7,c.new_(c.global("DataView"),&[c.get(v_report_6.get(),S("buffer"))?])?);
let _={let obj=v_report_6.get();let key=D(2.0);c.set(obj,key,v_command_2.get())?};
let _={let obj=v_report_6.get();let key=D(3.0);c.set(obj,key,v_length_3.get())?};
let _=c.method(v_view_7.get(),S("setUint16"),&[D(4.0),v_offset_4.get(),B(true)])?;
if c.truth(v_payload_5.get()){let _=c.method(v_report_6.get(),S("set"),&[v_payload_5.get(),c.load("m_hecate_index",super::m_hecate_index::init,"DATA_OFFSET")?])?;}
let _=c.method(v_view_7.get(),S("setUint16"),&[D(0.0),c.method(v_report_6.get(),S("reduce"),&[c.func(v_callback_8,false,Some(this),&[]),D(0.0)])?,B(true)])?;
return Ok(v_report_6.get());
}
Ok(U)
}
// encodeHecateG3mProRead @ 59
fn v_encodeHecateG3mProRead_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_12=Cell::new(U);
let v_length_13=Cell::new(U);
let v_offset_14=Cell::new(U);
store(&v_command_12,arg(args,0));
let v_v_15=arg(args,1);store(&v_length_13,if v_v_15.undef(){D(0.0)}else{v_v_15});
let v_v_16=arg(args,2);store(&v_offset_14,if v_v_16.undef(){D(0.0)}else{v_v_16});
{

return Ok(c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeReport")?,U,&[v_command_12.get(),v_length_13.get(),v_offset_14.get()])?);
}
Ok(U)
}
// encodeHecateG3mProWrite @ 62
fn v_encodeHecateG3mProWrite_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_18=Cell::new(U);
let v_payload_19=Cell::new(U);
let v_offset_20=Cell::new(U);
store(&v_command_18,arg(args,0));
store(&v_payload_19,arg(args,1));
let v_v_21=arg(args,2);store(&v_offset_20,if v_v_21.undef(){D(0.0)}else{v_v_21});
{

if c.truth({let left=B(c.eq(c.get(v_payload_19.get(),S("length"))?,D(0.0)));if !c.truth(left){{let left=B(!c.eq(v_command_18.get(),c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WRITE_COMMAND")?,S("profile"))?));if c.truth(left){{let left=B(!c.eq(c.get(v_payload_19.get(),S("length"))?,D(1.0)));if !c.truth(left){B(!c.eq(v_offset_20.get(),D(0.0)))}else{left}}}else{left}}}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid G3M Pro write payload.")])?);
}}
return Ok(c.call(c.load("m_hecate_index",super::m_hecate_index::init,"encodeReport")?,U,&[v_command_18.get(),c.get(v_payload_19.get(),S("length"))?,v_offset_20.get(),v_payload_19.get()])?);
}
Ok(U)
}
// callback @ 89
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_24=caps[0];
let v_opcode_31=Cell::new(U);
store(&v_opcode_31,arg(args,0));
Ok(B(c.eq(v_opcode_31.get(),c.get(c.val(v_request_24),D(2.0))?)))
}
// callback @ 95
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_33=Cell::new(U);
let v_byte_34=Cell::new(U);
store(&v_sum_33,arg(args,0));
store(&v_byte_34,arg(args,1));
Ok(c.add(v_sum_33.get(),v_byte_34.get()))
}
// decodeHecateG3mProReply @ 70
fn v_decodeHecateG3mProReply_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_23=Cell::new(U);
let v_request_24=c.slot(U);
store(&v_reply_23,arg(args,0));
c.assign(v_request_24,arg(args,1));
{
let v_status_25=Cell::new(U);
let v_bytes_26=Cell::new(U);
let v_requestChecksum_27=Cell::new(U);
let v_isWrite_28=Cell::new(U);
let v_checksum_29=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_reply_23.get(),S("byteLength"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_REPORT_LENGTH")?))){return Ok(Null);}
if c.truth(B(c.eq(c.method(v_reply_23.get(),S("getUint8"),&[D(2.0)])?,D(255.0)))){return Err(c.new_(c.global("Error"),&[S("The G3M Pro rejected the request.")])?);}
if c.truth(B(!c.eq(c.method(v_reply_23.get(),S("getUint8"),&[D(2.0)])?,c.get(c.val(v_request_24),D(2.0))?))){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.method(v_reply_23.get(),S("getUint8"),&[D(3.0)])?,c.get(c.val(v_request_24),D(3.0))?));if !c.truth(left){B(!c.eq(c.method(v_reply_23.get(),S("getUint16"),&[D(4.0),B(true)])?,D((c.int(c.get(c.val(v_request_24),D(4.0))?)|c.int(D((c.int(c.get(c.val(v_request_24),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)))}else{left}}){{

return Ok(Null);
}}
store(&v_status_25,c.method(v_reply_23.get(),S("getUint8"),&[D(6.0)])?);
if c.truth({let left=B(c.eq(v_status_25.get(),D(254.0)));if !c.truth(left){B(c.eq(v_status_25.get(),D(255.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The G3M Pro reported a command error.")])?);
}}
if c.truth(B(!c.eq(v_status_25.get(),D(0.0)))){return Ok(Null);}
store(&v_bytes_26,c.new_(c.global("Uint8Array"),&[c.get(v_reply_23.get(),S("buffer"))?,c.get(v_reply_23.get(),S("byteOffset"))?,c.get(v_reply_23.get(),S("byteLength"))?])?);
store(&v_requestChecksum_27,D((c.int(c.get(c.val(v_request_24),D(0.0))?)|c.int(D((c.int(c.get(c.val(v_request_24),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_isWrite_28,c.method(c.method(c.global("Object"),S("values"),&[c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WRITE_COMMAND")?])?,S("some"),&[c.func(v_callback_30,false,Some(this),&[v_request_24])])?);
store(&v_checksum_29,c.method(v_reply_23.get(),S("getUint16"),&[D(0.0),B(true)])?);
if c.truth({let left=B(!c.eq(v_checksum_29.get(),v_requestChecksum_27.get()));if c.truth(left){{let left=B(!c.truth(v_isWrite_28.get()));if !c.truth(left){B(!c.eq(v_checksum_29.get(),c.method(c.method(v_bytes_26.get(),S("subarray"),&[D(2.0)])?,S("reduce"),&[c.func(v_callback_32,false,Some(this),&[]),D(0.0)])?))}else{left}}}else{left}}){{

return Ok(Null);
}}
return Ok(c.method(v_bytes_26.get(),S("slice"),&[c.load("m_hecate_index",super::m_hecate_index::init,"DATA_OFFSET")?])?);
}
Ok(U)
}
// readHecateG3mProChunkLength @ 100
fn v_readHecateG3mProChunkLength_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_36=Cell::new(U);
store(&v_header_36,arg(args,0));
{
let v_length_37=Cell::new(U);
store(&v_length_37,c.get(v_header_36.get(),D(6.0))?);
if c.truth({let left={let left=B(!c.eq(c.get(v_header_36.get(),S("length"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_HEADER_LENGTH")?));if !c.truth(left){B(c.cmp(v_length_37.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_37.get(),c.load("m_hecate_index",super::m_hecate_index::init,"MAX_CHUNK_LENGTH")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid G3M Pro device header.")])?);
}}
return Ok(v_length_37.get());
}
Ok(U)
}
// callback @ 134
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_40=caps[0];
let v_slot_54=Cell::new(U);
store(&v_slot_54,arg(args,0));
Ok(B(!c.eq(c.get(c.val(v_profile_40),c.call(c.load("m_hecate_index",super::m_hecate_index::init,"stageOffset")?,U,&[v_slot_54.get()])?)?,D(0.0))))
}
// callback @ 134
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___56=Cell::new(U);
let v_slot_57=Cell::new(U);
store(&v___56,arg(args,0));
store(&v_slot_57,arg(args,1));
Ok(v_slot_57.get())
}
// callback @ 139
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiBase_43=caps[0];
let v_settings_50=caps[1];
let v_dpiStep_44=caps[2];
let v_slot_59=Cell::new(U);
store(&v_slot_59,arg(args,0));
Ok(c.add(c.val(v_dpiBase_43),D(c.num(c.method(c.val(v_settings_50),S("getUint16"),&[c.add(c.call(c.load("m_hecate_index",super::m_hecate_index::init,"stageOffset")?,U,&[v_slot_59.get()])?,D(2.0)),B(true)])?)*c.num(c.val(v_dpiStep_44)))))
}
// callback @ 143
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_64=Cell::new(U);
store(&v_byte_64,arg(args,0));
Ok(c.method(c.method(v_byte_64.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 140
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_40=caps[0];
let v_slot_61=Cell::new(U);
store(&v_slot_61,arg(args,0));
{
let v_start_62=Cell::new(U);
store(&v_start_62,c.add(c.call(c.load("m_hecate_index",super::m_hecate_index::init,"stageOffset")?,U,&[v_slot_61.get()])?,D(6.0)));
return Ok(c.add(S("#"),c.method(c.method(c.global("Array"),S("from"),&[c.method(c.val(v_profile_40),S("subarray"),&[v_start_62.get(),c.add(v_start_62.get(),D(3.0))])?,c.func(v_callback_63,false,Some(this),&[])])?,S("join"),&[S("")])?));
}
Ok(U)
}
// decodeHecateG3mProSettings @ 109
fn v_decodeHecateG3mProSettings_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_39=Cell::new(U);
let v_profile_40=c.slot(U);
store(&v_header_39,arg(args,0));
c.assign(v_profile_40,arg(args,1));
{
let v_sensor_41=Cell::new(U);
let v_sensorId_42=Cell::new(U);
let v_dpiBase_43=c.slot(U);
let v_dpiStep_44=c.slot(U);
let v_stageCount_45=Cell::new(U);
let v_activeSlot_46=Cell::new(U);
let v_pollingRateHz_47=Cell::new(U);
let v_enabledSlots_48=Cell::new(U);
let v_activeDpiStage_49=Cell::new(U);
let v_settings_50=c.slot(U);
let v_dpiStages_51=Cell::new(U);
let v_dpiStageColors_52=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_header_39.get(),S("length"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_HEADER_LENGTH")?));if !c.truth(left){B(!c.eq(c.get(c.val(v_profile_40),S("length"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_PROFILE_LENGTH")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Incomplete G3M Pro settings.")])?);
}}
store(&v_sensor_41,c.new_(c.global("DataView"),&[c.get(v_header_39.get(),S("buffer"))?,c.get(v_header_39.get(),S("byteOffset"))?,c.get(v_header_39.get(),S("byteLength"))?])?);
store(&v_sensorId_42,c.method(v_sensor_41.get(),S("getUint16"),&[D(9.0),B(true)])?);
if c.truth(B(!c.eq(v_sensorId_42.get(),D(13205.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported G3M Pro sensor ID "),v_sensorId_42.get(),S(".")])])?);}
c.assign(v_dpiBase_43,c.method(v_sensor_41.get(),S("getUint16"),&[D(14.0),B(true)])?);
c.assign(v_dpiStep_44,c.get(v_header_39.get(),D(11.0))?);
store(&v_stageCount_45,c.get(v_header_39.get(),D(12.0))?);
store(&v_activeSlot_46,c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"ACTIVE_STAGE_OFFSET")?)?);
store(&v_pollingRateHz_47,c.get(c.load("m_hecate_index",super::m_hecate_index::init,"REPORTED_POLLING_RATES")?,c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"RATE_OFFSET")?)?)?);
if c.truth({let left={let left={let left={let left={let left={let left=B(c.eq(c.val(v_dpiBase_43),D(0.0)));if !c.truth(left){B(c.cmp(c.val(v_dpiBase_43),c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_MAX_DPI")?)>0.0)}else{left}};if !c.truth(left){B(c.eq(c.val(v_dpiStep_44),D(0.0)))}else{left}};if !c.truth(left){B(c.cmp(v_stageCount_45.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stageCount_45.get(),D(7.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeSlot_46.get(),v_stageCount_45.get())>=0.0)}else{left}};if !c.truth(left){B(c.eq(v_pollingRateHz_47.get(),U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid G3M Pro DPI stage or polling rate.")])?);
}}
store(&v_enabledSlots_48,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_stageCount_45.get())]),c.func(v_callback_55,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_53,false,Some(this),&[v_profile_40])])?);
store(&v_activeDpiStage_49,c.method(v_enabledSlots_48.get(),S("indexOf"),&[v_activeSlot_46.get()])?);
if c.truth(B(c.cmp(v_activeDpiStage_49.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("The active G3M Pro DPI stage is disabled.")])?);}
c.assign(v_settings_50,c.new_(c.global("DataView"),&[c.get(c.val(v_profile_40),S("buffer"))?,c.get(c.val(v_profile_40),S("byteOffset"))?,c.get(c.val(v_profile_40),S("byteLength"))?])?);
store(&v_dpiStages_51,c.method(v_enabledSlots_48.get(),S("map"),&[c.func(v_callback_58,false,Some(this),&[v_dpiBase_43,v_settings_50,v_dpiStep_44])])?);
store(&v_dpiStageColors_52,c.method(v_enabledSlots_48.get(),S("map"),&[c.func(v_callback_60,false,Some(this),&[v_profile_40])])?);
return Ok(c.obj(&[(S("dpi"),c.get(v_dpiStages_51.get(),v_activeDpiStage_49.get())?),
(S("dpiBase"),c.val(v_dpiBase_43)),
(S("dpiStep"),c.val(v_dpiStep_44)),
(S("activeDpiStage"),v_activeDpiStage_49.get()),
(S("dpiStages"),v_dpiStages_51.get()),
(S("dpiStageColors"),v_dpiStageColors_52.get()),
(S("enabledSlots"),v_enabledSlots_48.get()),
(S("pollingRateHz"),v_pollingRateHz_47.get()),
(S("debounceMs"),{let left=c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_DEBOUNCE_OPTIONS")?,c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"DEBOUNCE_OFFSET")?)?)?;if left.nil(){Null}else{left}}),
(S("liftOffDistance"),{let left=c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_LIFT_OPTIONS")?,c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"LIFT_OFFSET")?)?)?;if left.nil(){Null}else{left}}),
(S("angleSnapping"),B(!c.eq(c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"ANGLE_SNAPPING_OFFSET")?)?,D(0.0)))),
(S("rippleControl"),B(!c.eq(c.get(c.val(v_profile_40),c.load("m_hecate_index",super::m_hecate_index::init,"RIPPLE_OFFSET")?)?,D(0.0))))]));
}
Ok(U)
}
// decodeHecateG3mProBattery @ 160
fn v_decodeHecateG3mProBattery_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_66=Cell::new(U);
let v_wired_67=Cell::new(U);
store(&v_data_66,arg(args,0));
store(&v_wired_67,arg(args,1));
{
let v_percent_68=Cell::new(U);
let v_code_69=Cell::new(U);
store(&v_percent_68,c.get(v_data_66.get(),D(0.0))?);
store(&v_code_69,c.get(v_data_66.get(),D(1.0))?);
if c.truth({let left=B(c.cmp(c.get(v_data_66.get(),S("length"))?,D(2.0))<0.0);if !c.truth(left){B(c.cmp(v_percent_68.get(),D(100.0))>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.eq(v_code_69.get(),D(2.0)));if !c.truth(left){{let left=v_wired_67.get();if c.truth(left){B(c.eq(v_code_69.get(),D(1.0)))}else{left}}}else{left}}){{

return Ok(c.obj(&[(S("percent"),v_percent_68.get()),
(S("state"),{if c.truth(B(c.eq(v_percent_68.get(),D(100.0)))){S("Full")}else{S("Charging")}})]));
}}
return Ok(c.obj(&[(S("percent"),v_percent_68.get()),
(S("state"),{if c.truth({let left=B(c.eq(v_code_69.get(),D(0.0)));if c.truth(left){B(!c.truth(v_wired_67.get()))}else{left}}){S("Discharging")}else{S("Unknown")}})]));
}
Ok(U)
}
// editHecateG3mProProfile @ 178
fn v_editHecateG3mProProfile_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_71=Cell::new(U);
let v_current_72=Cell::new(U);
let v_edit_73=Cell::new(U);
store(&v_profile_71,arg(args,0));
store(&v_current_72,arg(args,1));
store(&v_edit_73,arg(args,2));
{
let v_updated_74=Cell::new(U);
let v_runtime_75=Cell::new(U);
store(&v_updated_74,c.method(c.global("Uint8Array"),S("from"),&[v_profile_71.get()])?);
store(&v_runtime_75,U);
if c.truth({let left={let left=B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("dpi")));if !c.truth(left){B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("color")))}else{left}};if !c.truth(left){B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("stage")))}else{left}}){{
let v_slot_76=Cell::new(U);
let v_start_77=Cell::new(U);
store(&v_slot_76,c.get(c.get(v_current_72.get(),S("enabledSlots"))?,{let left=c.get(v_edit_73.get(),S("stage"))?;if left.nil(){c.get(v_current_72.get(),S("activeDpiStage"))?}else{left}})?);
if c.truth(B(c.eq(v_slot_76.get(),U))){return Err(c.new_(c.global("RangeError"),&[S("Invalid G3M Pro DPI stage.")])?);}
store(&v_start_77,c.call(c.load("m_hecate_index",super::m_hecate_index::init,"stageOffset")?,U,&[v_slot_76.get()])?);
if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("dpi")))){{
let v_encoded_78=Cell::new(U);
store(&v_encoded_78,D(c.num(D(c.num(c.get(v_edit_73.get(),S("dpi"))?)-c.num(c.get(v_current_72.get(),S("dpiBase"))?)))/c.num(c.get(v_current_72.get(),S("dpiStep"))?)));
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_encoded_78.get()])?));if !c.truth(left){B(c.cmp(v_encoded_78.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_encoded_78.get(),D(65535.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_edit_73.get(),S("dpi"))?,c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_MAX_DPI")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("DPI is outside the G3M Pro sensitivity grid.")])?);
}}
let _=c.method(c.new_(c.global("DataView"),&[c.get(v_updated_74.get(),S("buffer"))?])?,S("setUint16"),&[c.add(v_start_77.get(),D(2.0)),v_encoded_78.get(),B(true)])?;
}}else{if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("color")))){{
let v_rgb_79=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.pattern("^#[\\da-f]{6}$","i"),S("test"),&[c.get(v_edit_73.get(),S("color"))?])?))){return Err(c.new_(c.global("RangeError"),&[S("Invalid G3M Pro DPI indicator color.")])?);}
store(&v_rgb_79,c.method(c.global("Number"),S("parseInt"),&[c.method(c.get(v_edit_73.get(),S("color"))?,S("slice"),&[D(1.0)])?,D(16.0)])?);
let _=c.method(v_updated_74.get(),S("set"),&[c.list(&[D(((c.int(v_rgb_79.get())as u32)>>(c.int(D(16.0))&31))as f64),D((c.int(D(((c.int(v_rgb_79.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_rgb_79.get())&c.int(D(255.0)))as f64)]),c.add(v_start_77.get(),D(6.0))])?;
}}else{{

let _={let obj=v_updated_74.get();let key=c.load("m_hecate_index",super::m_hecate_index::init,"ACTIVE_STAGE_OFFSET")?;c.set(obj,key,v_slot_76.get())?};
let _={store(&v_runtime_75,c.obj(&[(S("command"),c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WRITE_COMMAND")?,S("activeStage"))?),
(S("value"),v_slot_76.get())]))};
}}}
}}else{if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("rate")))){{
let v_code_80=Cell::new(U);
store(&v_code_80,c.method(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_POLLING_RATES")?,S("indexOf"),&[c.get(v_edit_73.get(),S("rate"))?])?);
if c.truth(B(c.cmp(v_code_80.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported G3M Pro polling rate.")])?);}
let _={let obj=v_updated_74.get();let key=c.load("m_hecate_index",super::m_hecate_index::init,"RATE_OFFSET")?;c.set(obj,key,v_code_80.get())?};
let _={store(&v_runtime_75,c.obj(&[(S("command"),c.get(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_WRITE_COMMAND")?,S("pollingRate"))?),
(S("value"),v_code_80.get())]))};
}}else{if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("debounce")))){{
let v_code_81=Cell::new(U);
store(&v_code_81,c.method(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_DEBOUNCE_OPTIONS")?,S("indexOf"),&[c.get(v_edit_73.get(),S("milliseconds"))?])?);
if c.truth(B(c.cmp(v_code_81.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported G3M Pro debounce time.")])?);}
let _={let obj=v_updated_74.get();let key=c.load("m_hecate_index",super::m_hecate_index::init,"DEBOUNCE_OFFSET")?;c.set(obj,key,v_code_81.get())?};
}}else{if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("lift")))){{
let v_code_82=Cell::new(U);
store(&v_code_82,c.method(c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_G3M_PRO_LIFT_OPTIONS")?,S("indexOf"),&[c.get(v_edit_73.get(),S("level"))?])?);
if c.truth(B(c.cmp(v_code_82.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported G3M Pro lift-off distance.")])?);}
let _={let obj=v_updated_74.get();let key=c.load("m_hecate_index",super::m_hecate_index::init,"LIFT_OFFSET")?;c.set(obj,key,v_code_82.get())?};
}}else{{

let _={let obj=v_updated_74.get();let key={if c.truth(B(c.eq(c.get(v_edit_73.get(),S("kind"))?,S("angle")))){c.load("m_hecate_index",super::m_hecate_index::init,"ANGLE_SNAPPING_OFFSET")?}else{c.load("m_hecate_index",super::m_hecate_index::init,"RIPPLE_OFFSET")?}};c.set(obj,key,c.call(c.global("Number"),U,&[c.get(v_edit_73.get(),S("enabled"))?])?)?};
}}}}}
return Ok(c.obj(&[(S("profile"),v_updated_74.get()),
(S("runtime"),v_runtime_75.get())]));
}
Ok(U)
}
// callback @ 38
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_85=Cell::new(U);
store(&v_slot_85,arg(args,0));
Ok(c.add(D(14.0),D(c.num(v_slot_85.get())*c.num(D(9.0)))))
}
