// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// endgame-gear/wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_endgame_gear_wireless","weExposedFeatures",c.func(v_weExposedFeatures_1,false,None,&[]));
c.define("m_endgame_gear_wireless","weReportChecksum",c.func(v_weReportChecksum_2,false,None,&[]));
c.define("m_endgame_gear_wireless","weBuildCmdPayload",c.func(v_weBuildCmdPayload_8,false,None,&[]));
c.define("m_endgame_gear_wireless","weBuildReadEepromPayload",c.func(v_weBuildReadEepromPayload_17,false,None,&[]));
c.define("m_endgame_gear_wireless","weBuildWriteEepromPayload",c.func(v_weBuildWriteEepromPayload_22,false,None,&[]));
c.define("m_endgame_gear_wireless","weParseReadEepromResponse",c.func(v_weParseReadEepromResponse_30,false,None,&[]));
c.define("m_endgame_gear_wireless","weParseWriteEepromResponse",c.func(v_weParseWriteEepromResponse_35,false,None,&[]));
c.define("m_endgame_gear_wireless","weScalarCrc",c.func(v_weScalarCrc_38,false,None,&[]));
c.define("m_endgame_gear_wireless","wePackScalarPair",c.func(v_wePackScalarPair_40,false,None,&[]));
c.define("m_endgame_gear_wireless","weUnpackScalarPair",c.func(v_weUnpackScalarPair_43,false,None,&[]));
c.define("m_endgame_gear_wireless","weCpiToByte",c.func(v_weCpiToByte_46,false,None,&[]));
c.define("m_endgame_gear_wireless","weByteToCpi",c.func(v_weByteToCpi_48,false,None,&[]));
c.define("m_endgame_gear_wireless","weStageCrc",c.func(v_weStageCrc_50,false,None,&[]));
c.define("m_endgame_gear_wireless","wePackDpiStage",c.func(v_wePackDpiStage_54,false,None,&[]));
c.define("m_endgame_gear_wireless","weUnpackDpiStage",c.func(v_weUnpackDpiStage_62,false,None,&[]));
c.define("m_endgame_gear_wireless","weEncodeLod",c.func(v_weEncodeLod_68,false,None,&[]));
c.define("m_endgame_gear_wireless","weDecodeLod",c.func(v_weDecodeLod_70,false,None,&[]));
c.define("m_endgame_gear_wireless","weDecodeReportRate",c.func(v_weDecodeReportRate_72,false,None,&[]));
c.define("m_endgame_gear_wireless","weEncodeReportRate",c.func(v_weEncodeReportRate_75,false,None,&[]));
c.define("m_endgame_gear_wireless","weIsValidPollingRate",c.func(v_weIsValidPollingRate_78,false,None,&[]));
c.define("m_endgame_gear_wireless","weDecodeProfile",c.func(v_weDecodeProfile_80,false,None,&[]));
c.define("m_endgame_gear_wireless","wePatchActiveDpi",c.func(v_wePatchActiveDpi_101,false,None,&[]));
c.define("m_endgame_gear_wireless","wePatchScalar",c.func(v_wePatchScalar_107,false,None,&[]));
c.define("m_endgame_gear_wireless","weIsValidCpi",c.func(v_weIsValidCpi_114,false,None,&[]));
c.define("m_endgame_gear_wireless","WE_REPORT_ID",D(8.0));
c.define("m_endgame_gear_wireless","WE_PAYLOAD_LEN",D(16.0));
c.define("m_endgame_gear_wireless","WE_CHECKSUM_TARGET",D(85.0));
c.define("m_endgame_gear_wireless","WE_CMD_GET_POWER",D(4.0));
c.define("m_endgame_gear_wireless","WE_CMD_READ_EEPROM",D(8.0));
c.define("m_endgame_gear_wireless","WE_CMD_WRITE_EEPROM",D(7.0));
c.define("m_endgame_gear_wireless","WE_CMD_GET_CONNECT",D(3.0));
c.define("m_endgame_gear_wireless","WE_CMD_GET_CUR_PROFILE",D(14.0));
c.define("m_endgame_gear_wireless","WE_MAX_EEPROM_CHUNK",D(8.0));
c.define("m_endgame_gear_wireless","WE_OFF",c.literal("{\"reportRate\":0,\"dpiStageCount\":2,\"activeDpiLevel\":4,\"lod\":10,\"dpiStages\":12,\"dpiStageBytes\":4,\"maxDpiStages\":8,\"debounce\":169,\"sleep\":173}")?);
c.define("m_endgame_gear_wireless","WE_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
// weExposedFeatures @ 37
fn v_weExposedFeatures_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[S("battery"),S("dpi"),S("polling-rate"),S("lift-off-distance")]));
}
Ok(U)
}
// weReportChecksum @ 41
fn v_weReportChecksum_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_3=Cell::new(U);
let v_data15_4=Cell::new(U);
store(&v_reportId_3,arg(args,0));
store(&v_data15_4,arg(args,1));
{
let v_sum_5=Cell::new(U);
store(&v_sum_5,v_reportId_3.get());
{'v_loop_6: for elem in c.items(v_data15_4.get())?{c.step()?;let v_byte_7=Cell::new(U);store(&v_byte_7,elem);'v_loop_6_next: {let _={let old=v_sum_5.get();let new=c.add(old,D((c.int(v_byte_7.get())&c.int(D(255.0)))as f64));store(&v_sum_5,new);new};}}}
return Ok(D((c.int(D(c.num(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CHECKSUM_TARGET")?)-c.num(D((c.int(v_sum_5.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// weBuildCmdPayload @ 48
fn v_weBuildCmdPayload_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cmd_9=Cell::new(U);
let v_dataAfterCmd_10=Cell::new(U);
store(&v_cmd_9,arg(args,0));
let v_v_11=arg(args,1);store(&v_dataAfterCmd_10,if v_v_11.undef(){c.list(&[])}else{v_v_11});
{
let v_payload_12=Cell::new(U);
let v_data15_13=Cell::new(U);
store(&v_payload_12,c.new_(c.global("Uint8Array"),&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_PAYLOAD_LEN")?])?);
let _={let obj=v_payload_12.get();let key=D(0.0);c.set(obj,key,D((c.int(v_cmd_9.get())&c.int(D(255.0)))as f64))?};
{let v_i_15=Cell::new(U);store(&v_i_15,D(0.0));'v_loop_14: while c.truth(B(c.cmp(v_i_15.get(),c.method(c.global("Math"),S("min"),&[D(14.0),c.get(v_dataAfterCmd_10.get(),S("length"))?])?)<0.0)){c.step()?;'v_loop_14_next: {{

let _={let obj=v_payload_12.get();let key=c.add(v_i_15.get(),D(1.0));c.set(obj,key,D((c.int(c.get(v_dataAfterCmd_10.get(),v_i_15.get())?)&c.int(D(255.0)))as f64))?};
}}let _={let old=v_i_15.get();let new=c.add(old,D(1.0));store(&v_i_15,new);new};}}
store(&v_data15_13,c.list(&{let mut v_v_16=Vec::new();v_v_16.extend(c.items(c.method(v_payload_12.get(),S("subarray"),&[D(0.0),D(15.0)])?)?);v_v_16}));
let _={let obj=v_payload_12.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weReportChecksum")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_REPORT_ID")?,v_data15_13.get()])?)?};
return Ok(v_payload_12.get());
}
Ok(U)
}
// weBuildReadEepromPayload @ 58
fn v_weBuildReadEepromPayload_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_addr_18=Cell::new(U);
let v_length_19=Cell::new(U);
store(&v_addr_18,arg(args,0));
store(&v_length_19,arg(args,1));
{
let v_hi_20=Cell::new(U);
let v_lo_21=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_19.get()])?));if !c.truth(left){B(c.cmp(v_length_19.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_19.get(),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_MAX_EEPROM_CHUNK")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("WE ReadEEPROM length must be 1–"),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_MAX_EEPROM_CHUNK")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_addr_18.get()])?));if !c.truth(left){B(c.cmp(v_addr_18.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_addr_18.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("WE EEPROM address out of range.")])?);
}}
store(&v_hi_20,D((c.int(D((c.int(v_addr_18.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_lo_21,D((c.int(v_addr_18.get())&c.int(D(255.0)))as f64));
return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_READ_EEPROM")?,c.list(&[D(0.0),v_hi_20.get(),v_lo_21.get(),v_length_19.get()])])?);
}
Ok(U)
}
// callback @ 78
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_29=Cell::new(U);
store(&v_b_29,arg(args,0));
Ok(D((c.int(v_b_29.get())&c.int(D(255.0)))as f64))
}
// weBuildWriteEepromPayload @ 69
fn v_weBuildWriteEepromPayload_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_addr_23=Cell::new(U);
let v_data_24=Cell::new(U);
store(&v_addr_23,arg(args,0));
store(&v_data_24,arg(args,1));
{
let v_hi_25=Cell::new(U);
let v_lo_26=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_data_24.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_data_24.get(),S("length"))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_MAX_EEPROM_CHUNK")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("WE WriteEEPROM length must be 1–"),c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_MAX_EEPROM_CHUNK")?,S(".")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_addr_23.get()])?));if !c.truth(left){B(c.cmp(v_addr_23.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_addr_23.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("WE EEPROM address out of range.")])?);
}}
store(&v_hi_25,D((c.int(D((c.int(v_addr_23.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));
store(&v_lo_26,D((c.int(v_addr_23.get())&c.int(D(255.0)))as f64));
return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weBuildCmdPayload")?,U,&[c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?,c.list(&{let mut v_v_27=Vec::new();v_v_27.push(D(0.0));v_v_27.push(v_hi_25.get());v_v_27.push(v_lo_26.get());v_v_27.push(c.get(v_data_24.get(),S("length"))?);v_v_27.extend(c.items(c.method(v_data_24.get(),S("map"),&[c.func(v_callback_28,false,Some(this),&[])])?)?);v_v_27})])?);
}
Ok(U)
}
// weParseReadEepromResponse @ 84
fn v_weParseReadEepromResponse_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_31=Cell::new(U);
let v_expectedAddr_32=Cell::new(U);
let v_expectedLen_33=Cell::new(U);
store(&v_response_31,arg(args,0));
store(&v_expectedAddr_32,arg(args,1));
store(&v_expectedLen_33,arg(args,2));
{
let v_data_34=Cell::new(U);
store(&v_data_34,v_response_31.get());
if c.truth({let left=B(c.cmp(c.get(v_data_34.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_data_34.get(),D(0.0))?,D(9.0)))}else{left}}){let _={store(&v_data_34,c.method(v_data_34.get(),S("subarray"),&[D(1.0)])?)};}
if c.truth(B(c.cmp(c.get(v_data_34.get(),S("length"))?,c.add(D(5.0),v_expectedLen_33.get()))<0.0)){return Ok(Null);}
if c.truth(B(!c.eq(c.get(v_data_34.get(),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_READ_EEPROM")?))){return Ok(Null);}
if c.truth(B(!c.eq(c.get(v_data_34.get(),D(1.0))?,D(0.0)))){return Ok(Null);}
if c.truth(B(!c.eq(c.get(v_data_34.get(),D(3.0))?,D((c.int(v_expectedAddr_32.get())&c.int(D(255.0)))as f64)))){return Ok(Null);}
if c.truth(B(!c.eq(c.get(v_data_34.get(),D(4.0))?,v_expectedLen_33.get()))){return Ok(Null);}
return Ok(c.method(v_data_34.get(),S("subarray"),&[D(5.0),c.add(D(5.0),v_expectedLen_33.get())])?);
}
Ok(U)
}
// weParseWriteEepromResponse @ 101
fn v_weParseWriteEepromResponse_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_36=Cell::new(U);
store(&v_response_36,arg(args,0));
{
let v_data_37=Cell::new(U);
store(&v_data_37,v_response_36.get());
if c.truth({let left=B(c.cmp(c.get(v_data_37.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.get(v_data_37.get(),D(0.0))?,D(9.0)))}else{left}}){let _={store(&v_data_37,c.method(v_data_37.get(),S("subarray"),&[D(1.0)])?)};}
if c.truth(B(c.cmp(c.get(v_data_37.get(),S("length"))?,D(2.0))<0.0)){return Ok(B(false));}
return Ok({let left=B(c.eq(c.get(v_data_37.get(),D(0.0))?,c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CMD_WRITE_EEPROM")?));if c.truth(left){B(c.eq(c.get(v_data_37.get(),D(1.0))?,D(0.0)))}else{left}});
}
Ok(U)
}
// weScalarCrc @ 109
fn v_weScalarCrc_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_39=Cell::new(U);
store(&v_value_39,arg(args,0));
{

return Ok(D((c.int(D(c.num(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CHECKSUM_TARGET")?)-c.num(D((c.int(v_value_39.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// wePackScalarPair @ 112
fn v_wePackScalarPair_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_41=Cell::new(U);
store(&v_value_41,arg(args,0));
{
let v_v_42=Cell::new(U);
store(&v_v_42,D((c.int(v_value_41.get())&c.int(D(255.0)))as f64));
return Ok(c.list(&[v_v_42.get(),c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weScalarCrc")?,U,&[v_v_42.get()])?]));
}
Ok(U)
}
// weUnpackScalarPair @ 116
fn v_weUnpackScalarPair_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_44=Cell::new(U);
let v_crc_45=Cell::new(U);
store(&v_value_44,arg(args,0));
store(&v_crc_45,arg(args,1));
{

if c.truth(B(!c.eq(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weScalarCrc")?,U,&[v_value_44.get()])?,D((c.int(v_crc_45.get())&c.int(D(255.0)))as f64)))){return Ok(Null);}
return Ok(D((c.int(v_value_44.get())&c.int(D(255.0)))as f64));
}
Ok(U)
}
// weCpiToByte @ 122
fn v_weCpiToByte_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cpi_47=Cell::new(U);
store(&v_cpi_47,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_cpi_47.get()])?));if !c.truth(left){B(c.cmp(v_cpi_47.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_cpi_47.get(),D(12800.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_cpi_47.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("WE CPI must be 50–12,800 in steps of 50.")])?);
}}
return Ok(D(c.num(D(c.num(v_cpi_47.get())/c.num(D(50.0))))-c.num(D(1.0))));
}
Ok(U)
}
// weByteToCpi @ 128
fn v_weByteToCpi_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_49=Cell::new(U);
store(&v_byte_49,arg(args,0));
{

return Ok(D(c.num(c.add(D((c.int(v_byte_49.get())&c.int(D(255.0)))as f64),D(1.0)))*c.num(D(50.0))));
}
Ok(U)
}
// weStageCrc @ 131
fn v_weStageCrc_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_51=Cell::new(U);
let v_y_52=Cell::new(U);
let v_flags_53=Cell::new(U);
store(&v_x_51,arg(args,0));
store(&v_y_52,arg(args,1));
store(&v_flags_53,arg(args,2));
{

return Ok(D((c.int(D(c.num(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_CHECKSUM_TARGET")?)-c.num(D((c.int(c.add(c.add(v_x_51.get(),v_y_52.get()),v_flags_53.get()))&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// wePackDpiStage @ 134
fn v_wePackDpiStage_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_xCpi_55=Cell::new(U);
let v_yCpi_56=Cell::new(U);
let v_flags_57=Cell::new(U);
store(&v_xCpi_55,arg(args,0));
store(&v_yCpi_56,arg(args,1));
let v_v_58=arg(args,2);store(&v_flags_57,if v_v_58.undef(){D(0.0)}else{v_v_58});
{
let v_x_59=Cell::new(U);
let v_y_60=Cell::new(U);
let v_f_61=Cell::new(U);
store(&v_x_59,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weCpiToByte")?,U,&[v_xCpi_55.get()])?);
store(&v_y_60,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weCpiToByte")?,U,&[v_yCpi_56.get()])?);
store(&v_f_61,D((c.int(v_flags_57.get())&c.int(D(255.0)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_x_59.get(),v_y_60.get(),v_f_61.get(),c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weStageCrc")?,U,&[v_x_59.get(),v_y_60.get(),v_f_61.get()])?])])?);
}
Ok(U)
}
// weUnpackDpiStage @ 140
fn v_weUnpackDpiStage_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_63=Cell::new(U);
store(&v_bytes_63,arg(args,0));
{
let v_x_64=Cell::new(U);
let v_y_65=Cell::new(U);
let v_flags_66=Cell::new(U);
let v_crc_67=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_63.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_x_64,D((c.int(c.get(v_bytes_63.get(),D(0.0))?)&c.int(D(255.0)))as f64));
store(&v_y_65,D((c.int(c.get(v_bytes_63.get(),D(1.0))?)&c.int(D(255.0)))as f64));
store(&v_flags_66,D((c.int(c.get(v_bytes_63.get(),D(2.0))?)&c.int(D(255.0)))as f64));
store(&v_crc_67,D((c.int(c.get(v_bytes_63.get(),D(3.0))?)&c.int(D(255.0)))as f64));
if c.truth(B(!c.eq(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weStageCrc")?,U,&[v_x_64.get(),v_y_65.get(),v_flags_66.get()])?,v_crc_67.get()))){return Ok(Null);}
return Ok(c.obj(&[(S("x"),c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weByteToCpi")?,U,&[v_x_64.get()])?),
(S("y"),c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weByteToCpi")?,U,&[v_y_65.get()])?),
(S("flags"),v_flags_66.get())]));
}
Ok(U)
}
// weEncodeLod @ 151
fn v_weEncodeLod_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_69=Cell::new(U);
store(&v_value_69,arg(args,0));
{

if c.truth(B(c.eq(v_value_69.get(),S("Medium")))){return Ok(D(1.0));}
if c.truth(B(c.eq(v_value_69.get(),S("High")))){return Ok(D(2.0));}
return Err(c.new_(c.global("Error"),&[S("OP1we LOD supports Medium (1 mm class) or High only.")])?);
}
Ok(U)
}
// weDecodeLod @ 158
fn v_weDecodeLod_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_71=Cell::new(U);
store(&v_raw_71,arg(args,0));
{

if c.truth(B(c.eq(v_raw_71.get(),D(1.0)))){return Ok(S("Medium"));}
if c.truth(B(c.eq(v_raw_71.get(),D(2.0)))){return Ok(S("High"));}
return Ok(Null);
}
Ok(U)
}
// weDecodeReportRate @ 166
fn v_weDecodeReportRate_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_73=Cell::new(U);
store(&v_raw_73,arg(args,0));
{
let v_map_74=Cell::new(U);
store(&v_map_74,c.obj(&[(S("1"),D(1000.0)),
(S("2"),D(500.0)),
(S("4"),D(250.0)),
(S("8"),D(125.0))]));
return Ok({let left=c.get(v_map_74.get(),D((c.int(v_raw_73.get())&c.int(D(255.0)))as f64))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// weEncodeReportRate @ 170
fn v_weEncodeReportRate_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_76=Cell::new(U);
store(&v_hz_76,arg(args,0));
{
let v_map_77=Cell::new(U);
store(&v_map_77,c.obj(&[(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
if c.truth(B(!c.truth(B(c.has(v_hz_76.get(),v_map_77.get()))))){{

return Err(c.new_(c.global("Error"),&[S("OP1we supports 125, 250, 500, or 1000 Hz report rate.")])?);
}}
return Ok(c.get(v_map_77.get(),v_hz_76.get())?);
}
Ok(U)
}
// weIsValidPollingRate @ 177
fn v_weIsValidPollingRate_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_79=Cell::new(U);
store(&v_hz_79,arg(args,0));
{

return Ok(c.method(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_POLLING_RATES")?,S("includes"),&[v_hz_79.get()])?);
}
Ok(U)
}
// callback @ 185
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mem_81=caps[0];
let v_addr_95=Cell::new(U);
store(&v_addr_95,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.val(v_mem_81),S("length"))?,c.add(v_addr_95.get(),D(2.0)))<0.0)){return Ok(Null);}
return Ok(c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackScalarPair")?,U,&[c.get(c.val(v_mem_81),v_addr_95.get())?,c.get(c.val(v_mem_81),c.add(v_addr_95.get(),D(1.0)))?])?);
}
Ok(U)
}
// weDecodeProfile @ 184
fn v_weDecodeProfile_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mem_81=c.slot(U);
c.assign(v_mem_81,arg(args,0));
{
let v_pair_82=Cell::new(U);
let v_activeDpiLevel_83=Cell::new(U);
let v_dpiStageCount_84=Cell::new(U);
let v_rateRaw_85=Cell::new(U);
let v_pollingRateHz_86=Cell::new(U);
let v_lodRaw_87=Cell::new(U);
let v_debounceMs_88=Cell::new(U);
let v_sleepRaw_89=Cell::new(U);
let v_stages_90=Cell::new(U);
let v_level_91=Cell::new(U);
let v_active_92=Cell::new(U);
let v_dpi_93=Cell::new(U);
store(&v_pair_82,c.func(v_callback_94,false,Some(this),&[v_mem_81]));
store(&v_activeDpiLevel_83,{let left=c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("activeDpiLevel"))?])?;if left.nil(){D(0.0)}else{left}});
store(&v_dpiStageCount_84,{let left=c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageCount"))?])?;if left.nil(){D(1.0)}else{left}});
let _={store(&v_dpiStageCount_84,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_dpiStageCount_84.get(),D(1.0)])?,c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("maxDpiStages"))?])?)};
store(&v_rateRaw_85,c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("reportRate"))?])?);
store(&v_pollingRateHz_86,{if c.truth(B(!c.eq(v_rateRaw_85.get(),Null))){{let left=c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeReportRate")?,U,&[v_rateRaw_85.get()])?;if left.nil(){D(1000.0)}else{left}}}else{D(1000.0)}});
store(&v_lodRaw_87,c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("lod"))?])?);
store(&v_debounceMs_88,c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("debounce"))?])?);
store(&v_sleepRaw_89,c.call(v_pair_82.get(),U,&[c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("sleep"))?])?);
store(&v_stages_90,c.list(&[]));
{let v_i_97=Cell::new(U);store(&v_i_97,D(0.0));'v_loop_96: while c.truth(B(c.cmp(v_i_97.get(),c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("maxDpiStages"))?)<0.0)){c.step()?;'v_loop_96_next: {{
let v_off_98=Cell::new(U);
let v_stage_99=Cell::new(U);
store(&v_off_98,c.add(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStages"))?,D(c.num(v_i_97.get())*c.num(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?))));
if c.truth(B(c.cmp(c.get(c.val(v_mem_81),S("length"))?,c.add(v_off_98.get(),D(4.0)))<0.0)){break 'v_loop_96;}
store(&v_stage_99,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackDpiStage")?,U,&[c.method(c.val(v_mem_81),S("subarray"),&[v_off_98.get(),c.add(v_off_98.get(),D(4.0))])?])?);
if c.truth(v_stage_99.get()){let _=c.method(v_stages_90.get(),S("push"),&[v_stage_99.get()])?;}else{let _=c.method(v_stages_90.get(),S("push"),&[c.obj(&[(S("x"),D(800.0)),
(S("y"),D(800.0)),
(S("flags"),D(0.0))])])?;}
}}let _={let old=v_i_97.get();let new=c.add(old,D(1.0));store(&v_i_97,new);new};}}
store(&v_level_91,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[v_activeDpiLevel_83.get(),D(0.0)])?,c.method(c.global("Math"),S("max"),&[D(c.num(c.get(v_stages_90.get(),S("length"))?)-c.num(D(1.0))),D(0.0)])?])?);
store(&v_active_92,{let left=c.get(v_stages_90.get(),v_level_91.get())?;if left.nil(){c.get(v_stages_90.get(),D(0.0))?}else{left}});
store(&v_dpi_93,{let left='v_opt_100: {c.get({let optional=v_active_92.get();if optional.nil(){break 'v_opt_100 U;}optional},S("x"))?};if left.nil(){D(800.0)}else{left}});
return Ok(c.obj(&[(S("activeDpiLevel"),v_level_91.get()),
(S("dpiStageCount"),v_dpiStageCount_84.get()),
(S("pollingRateHz"),v_pollingRateHz_86.get()),
(S("lod"),{if c.truth(B(!c.eq(v_lodRaw_87.get(),Null))){c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weDecodeLod")?,U,&[v_lodRaw_87.get()])?}else{Null}}),
(S("lodRaw"),v_lodRaw_87.get()),
(S("debounceMs"),v_debounceMs_88.get()),
(S("sleepRaw"),v_sleepRaw_89.get()),
(S("stages"),v_stages_90.get()),
(S("dpi"),v_dpi_93.get())]));
}
Ok(U)
}
// wePatchActiveDpi @ 225
fn v_wePatchActiveDpi_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mem_102=Cell::new(U);
let v_cpi_103=Cell::new(U);
let v_activeLevel_104=Cell::new(U);
store(&v_mem_102,arg(args,0));
store(&v_cpi_103,arg(args,1));
store(&v_activeLevel_104,arg(args,2));
{
let v_off_105=Cell::new(U);
let v_existing_106=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeLevel_104.get()])?));if !c.truth(left){B(c.cmp(v_activeLevel_104.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeLevel_104.get(),c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("maxDpiStages"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("WE active DPI stage is out of range.")])?);
}}
store(&v_off_105,c.add(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStages"))?,D(c.num(v_activeLevel_104.get())*c.num(c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?))));
if c.truth(B(c.cmp(c.get(v_mem_102.get(),S("length"))?,c.add(v_off_105.get(),c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?))<0.0)){return Err(c.new_(c.global("Error"),&[S("WE profile is missing the active DPI stage.")])?);}
store(&v_existing_106,c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"weUnpackDpiStage")?,U,&[c.method(v_mem_102.get(),S("subarray"),&[v_off_105.get(),c.add(v_off_105.get(),c.get(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"WE_OFF")?,S("dpiStageBytes"))?)])?])?);
if c.truth(B(!c.truth(v_existing_106.get()))){return Err(c.new_(c.global("Error"),&[S("WE active DPI stage checksum is invalid.")])?);}
let _=c.method(v_mem_102.get(),S("set"),&[c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackDpiStage")?,U,&[v_cpi_103.get(),v_cpi_103.get(),c.get(v_existing_106.get(),S("flags"))?])?,v_off_105.get()])?;
}
Ok(U)
}
// wePatchScalar @ 237
fn v_wePatchScalar_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mem_108=Cell::new(U);
let v_addr_109=Cell::new(U);
let v_value_110=Cell::new(U);
store(&v_mem_108,arg(args,0));
store(&v_addr_109,arg(args,1));
store(&v_value_110,arg(args,2));
{
let v_v_111=Cell::new(U);
let v_c_112=Cell::new(U);
let v_v_113=c.call(c.load("m_endgame_gear_wireless",super::m_endgame_gear_wireless::init,"wePackScalarPair")?,U,&[v_value_110.get()])?;store(&v_v_111,c.get(v_v_113,D(0.0))?);store(&v_c_112,c.get(v_v_113,D(1.0))?);
let _={let obj=v_mem_108.get();let key=v_addr_109.get();c.set(obj,key,v_v_111.get())?};
let _={let obj=v_mem_108.get();let key=c.add(v_addr_109.get(),D(1.0));c.set(obj,key,v_c_112.get())?};
}
Ok(U)
}
// weIsValidCpi @ 242
fn v_weIsValidCpi_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cpi_115=Cell::new(U);
store(&v_cpi_115,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_cpi_115.get()])?;if c.truth(left){B(c.cmp(v_cpi_115.get(),D(50.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_cpi_115.get(),D(12800.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_cpi_115.get())%c.num(D(50.0))),D(0.0)))}else{left}});
}
Ok(U)
}
