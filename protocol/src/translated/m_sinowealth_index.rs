// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// sinowealth/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_sinowealth_index","sinowealthDeviceOfBlock",c.func(v_sinowealthDeviceOfBlock_1,false,None,&[]));
c.define("m_sinowealth_index","sinowealthEncodeCommand",c.func(v_sinowealthEncodeCommand_5,false,None,&[]));
c.define("m_sinowealth_index","sinowealthCheckCommandReply",c.func(v_sinowealthCheckCommandReply_8,false,None,&[]));
c.define("m_sinowealth_index","sinowealthCheckBlock",c.func(v_sinowealthCheckBlock_11,false,None,&[]));
c.define("m_sinowealth_index","sinowealthDecodeIdentity",c.func(v_sinowealthDecodeIdentity_15,false,None,&[]));
c.define("m_sinowealth_index","sinowealthDecodeLink",c.func(v_sinowealthDecodeLink_18,false,None,&[]));
c.define("m_sinowealth_index","sinowealthDecodeStatus",c.func(v_sinowealthDecodeStatus_20,false,None,&[]));
c.define("m_sinowealth_index","replyHex",c.func(v_replyHex_25,false,None,&[]));
c.define("m_sinowealth_index","sinowealthDecodeKilonovaConfig",c.func(v_sinowealthDecodeKilonovaConfig_29,false,None,&[]));
c.define("m_sinowealth_index","sinowealthWithKilonovaPollingRate",c.func(v_sinowealthWithKilonovaPollingRate_40,false,None,&[]));
c.define("m_sinowealth_index","sinowealthWithKilonovaActiveStage",c.func(v_sinowealthWithKilonovaActiveStage_45,false,None,&[]));
c.define("m_sinowealth_index","sinowealthWithKilonovaStageDpi",c.func(v_sinowealthWithKilonovaStageDpi_50,false,None,&[]));
c.define("m_sinowealth_index","SINOWEALTH_VENDOR_ID",D(9610.0));
c.define("m_sinowealth_index","SINOWEALTH_USAGE_PAGE",D(65280.0));
c.define("m_sinowealth_index","SINOWEALTH_USAGE",D(1.0));
c.define("m_sinowealth_index","SINOWEALTH_COMMAND_REPORT_ID",D(5.0));
c.define("m_sinowealth_index","SINOWEALTH_COMMAND_LENGTH",D(8.0));
c.define("m_sinowealth_index","SINOWEALTH_BLOCK_REPORT_ID",D(8.0));
c.define("m_sinowealth_index","SINOWEALTH_BLOCK_LENGTH",D(520.0));
c.define("m_sinowealth_index","SINOWEALTH_CMD_IDENTIFY",D(1.0));
c.define("m_sinowealth_index","SINOWEALTH_CMD_LINK",D(128.0));
c.define("m_sinowealth_index","SINOWEALTH_CMD_STATUS",D(144.0));
c.define("m_sinowealth_index","SINOWEALTH_CONFIG_LENGTH",D(154.0));
c.define("m_sinowealth_index","SINOWEALTH_BUTTONS_LENGTH",D(88.0));
c.define("m_sinowealth_index","OFFSET_MODEL",D(9.0));
c.define("m_sinowealth_index","SINOWEALTH_M690_PRO",c.obj(&[(S("deviceId"),S("2945")),
(S("modelByte"),D(19.0)),
(S("brand"),S("Redragon")),
(S("name"),S("M690 PRO"))]));
c.define("m_sinowealth_index","SINOWEALTH_KILONOVA_3335IC",c.obj(&[(S("deviceId"),S("2315")),
(S("modelByte"),D(17.0)),
(S("brand"),S("Cosmic Byte")),
(S("name"),S("Kilonova 3335IC"))]));
c.define("m_sinowealth_index","SINOWEALTH_BANK_DEVICES",c.list(&[c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_M690_PRO")?,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?]));
c.define("m_sinowealth_index","KILONOVA_STAGE_COUNT",D(6.0));
c.define("m_sinowealth_index","KILONOVA_STAGE_DPI_OFFSETS",c.list(&[D(13.0),D(15.0),D(17.0),D(19.0),D(21.0),D(23.0)]));
c.define("m_sinowealth_index","KILONOVA_POLLING_CODES",c.obj(&[(S("125"),D(1.0)),
(S("250"),D(2.0)),
(S("500"),D(3.0)),
(S("1000"),D(4.0))]));
c.define("m_sinowealth_index","KILONOVA_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
// callback @ 82
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_2=caps[0];
let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
Ok(B(c.eq(c.get(v_device_4.get(),S("modelByte"))?,c.get(c.val(v_block_2),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"OFFSET_MODEL")?)?)))
}
// sinowealthDeviceOfBlock @ 79
fn v_sinowealthDeviceOfBlock_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_2=c.slot(U);
c.assign(v_block_2,arg(args,0));
{

if c.truth(B(c.cmp(c.get(c.val(v_block_2),S("length"))?,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?)<0.0)){return Ok(Null);}
return Ok({let left=c.method(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_BANK_DEVICES")?,S("find"),&[c.func(v_callback_3,false,Some(this),&[v_block_2])])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// sinowealthEncodeCommand @ 85
fn v_sinowealthEncodeCommand_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_6=Cell::new(U);
store(&v_command_6,arg(args,0));
{
let v_frame_7=Cell::new(U);
store(&v_frame_7,c.new_(c.global("Uint8Array"),&[c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_COMMAND_LENGTH")?])?);
let _={let obj=v_frame_7.get();let key=D(0.0);c.set(obj,key,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_COMMAND_REPORT_ID")?)?};
let _={let obj=v_frame_7.get();let key=D(1.0);c.set(obj,key,v_command_6.get())?};
return Ok(v_frame_7.get());
}
Ok(U)
}
// sinowealthCheckCommandReply @ 92
fn v_sinowealthCheckCommandReply_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_9=Cell::new(U);
let v_command_10=Cell::new(U);
store(&v_reply_9,arg(args,0));
store(&v_command_10,arg(args,1));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_reply_9.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_9.get(),D(0.0))?,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_COMMAND_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_9.get(),D(1.0))?,v_command_10.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The SiNoWealth device answered command 0x"),c.method(v_command_10.get(),S("toString"),&[D(16.0)])?,S(" with "),c.get(v_reply_9.get(),S("length"))?,S(" bytes starting "),c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"replyHex")?,U,&[c.method(v_reply_9.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
}
Ok(U)
}
// sinowealthCheckBlock @ 103
fn v_sinowealthCheckBlock_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_12=Cell::new(U);
let v_command_13=Cell::new(U);
let v_length_14=Cell::new(U);
store(&v_block_12,arg(args,0));
store(&v_command_13,arg(args,1));
store(&v_length_14,arg(args,2));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_block_12.get(),S("length"))?,v_length_14.get())<0.0);if !c.truth(left){B(!c.eq(c.get(v_block_12.get(),D(0.0))?,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_BLOCK_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_block_12.get(),D(1.0))?,v_command_13.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The SiNoWealth device answered block 0x"),c.method(v_command_13.get(),S("toString"),&[D(16.0)])?,S(" with "),c.get(v_block_12.get(),S("length"))?,S(" bytes starting "),c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"replyHex")?,U,&[c.method(v_block_12.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
if c.truth({let left=B(c.eq(v_length_14.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?));if c.truth(left){B(!c.eq(c.get(v_block_12.get(),D(c.num(v_length_14.get())-c.num(D(2.0))))?,D(165.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The SiNoWealth settings bank lacks its a5 end marker; not using it.")])?);
}}
}
Ok(U)
}
// sinowealthDecodeIdentity @ 112
fn v_sinowealthDecodeIdentity_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_16=Cell::new(U);
store(&v_reply_16,arg(args,0));
{

let _=c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthCheckCommandReply")?,U,&[v_reply_16.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CMD_IDENTIFY")?])?;
return Ok(c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.method(v_reply_16.get(),S("subarray"),&[D(2.0),D(6.0)])?)?);v_v_17})?);
}
Ok(U)
}
// sinowealthDecodeLink @ 117
fn v_sinowealthDecodeLink_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_19=Cell::new(U);
store(&v_reply_19,arg(args,0));
{

let _=c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthCheckCommandReply")?,U,&[v_reply_19.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CMD_LINK")?])?;
return Ok(B(c.eq(c.get(v_reply_19.get(),D(2.0))?,D(1.0))));
}
Ok(U)
}
// sinowealthDecodeStatus @ 128
fn v_sinowealthDecodeStatus_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_21=Cell::new(U);
store(&v_reply_21,arg(args,0));
{
let v_wireless_22=Cell::new(U);
let v_raw_23=Cell::new(U);
let v_charge_24=Cell::new(U);
let _=c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthCheckCommandReply")?,U,&[v_reply_21.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CMD_STATUS")?])?;
store(&v_wireless_22,B(c.eq(D((c.int(c.get(v_reply_21.get(),D(2.0))?)&c.int(D(1.0)))as f64),D(1.0))));
store(&v_raw_23,c.get(v_reply_21.get(),D(3.0))?);
if c.truth(v_wireless_22.get()){return Ok(c.obj(&[(S("wireless"),v_wireless_22.get()),
(S("batteryPercent"),{if c.truth(B(c.cmp(v_raw_23.get(),D(100.0))<=0.0)){v_raw_23.get()}else{Null}}),
(S("charge"),Null),
(S("raw"),v_raw_23.get())]));}
store(&v_charge_24,{if c.truth(B(c.eq(v_raw_23.get(),D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(v_raw_23.get(),D(2.0)))){S("Full")}else{Null}}}});
return Ok(c.obj(&[(S("wireless"),v_wireless_22.get()),
(S("batteryPercent"),{if c.truth(B(c.eq(v_charge_24.get(),S("Full")))){D(100.0)}else{Null}}),
(S("charge"),v_charge_24.get()),
(S("raw"),v_raw_23.get())]));
}
Ok(U)
}
// callback @ 138
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_28=Cell::new(U);
store(&v_byte_28,arg(args,0));
Ok(c.method(c.method(v_byte_28.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// replyHex @ 137
fn v_replyHex_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_26=Cell::new(U);
store(&v_bytes_26,arg(args,0));
{

return Ok(c.method(c.method(c.global("Array"),S("from"),&[v_bytes_26.get(),c.func(v_callback_27,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
}
Ok(U)
}
// sinowealthDecodeKilonovaConfig @ 165
fn v_sinowealthDecodeKilonovaConfig_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_30=Cell::new(U);
store(&v_block_30,arg(args,0));
{
let v_stageCount_31=Cell::new(U);
let v_activeStage_32=Cell::new(U);
let v_dpiStages_33=Cell::new(U);
let v_pollingCode_34=Cell::new(U);
let v_pollingHz_35=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_30.get(),S("length"))?,c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?)<0.0)){return Err(c.new_(c.global("Error"),&[S("Kilonova block too short")])?);}
store(&v_stageCount_31,D((c.int(c.get(v_block_30.get(),D(11.0))?)&c.int(D(15.0)))as f64));
if c.truth({let left=B(c.eq(v_stageCount_31.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_stageCount_31.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_COUNT")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova stage count "),v_stageCount_31.get(),S(" invalid")])])?);}
store(&v_activeStage_32,D(c.num(D((c.int(c.get(v_block_30.get(),D(11.0))?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0))));
if c.truth({let left=B(c.cmp(v_activeStage_32.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_activeStage_32.get(),v_stageCount_31.get())>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova active stage "),v_activeStage_32.get(),S(" out of range")])])?);}
store(&v_dpiStages_33,c.list(&[]));
{let v_i_37=Cell::new(U);store(&v_i_37,D(0.0));'v_loop_36: while c.truth(B(c.cmp(v_i_37.get(),v_stageCount_31.get())<0.0)){c.step()?;'v_loop_36_next: {{
let v_offset_38=Cell::new(U);
let v_index_39=Cell::new(U);
store(&v_offset_38,c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_DPI_OFFSETS")?,v_i_37.get())?);
store(&v_index_39,D((c.int(c.get(v_block_30.get(),v_offset_38.get())?)|c.int(D((c.int(c.get(v_block_30.get(),c.add(v_offset_38.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.cmp(v_index_39.get(),D(65535.0))>0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova stage "),v_i_37.get(),S(" index "),v_index_39.get(),S(" out of range")])])?);}
let _=c.method(v_dpiStages_33.get(),S("push"),&[D(c.num(c.add(v_index_39.get(),D(1.0)))*c.num(D(100.0)))])?;
}}let _={let old=v_i_37.get();let new=c.add(old,D(1.0));store(&v_i_37,new);old};}}
store(&v_pollingCode_34,D((c.int(c.get(v_block_30.get(),D(10.0))?)&c.int(D(15.0)))as f64));
store(&v_pollingHz_35,{if c.truth(B(c.eq(v_pollingCode_34.get(),D(1.0)))){D(125.0)}else{{if c.truth(B(c.eq(v_pollingCode_34.get(),D(2.0)))){D(250.0)}else{{if c.truth(B(c.eq(v_pollingCode_34.get(),D(3.0)))){D(500.0)}else{{if c.truth(B(c.eq(v_pollingCode_34.get(),D(4.0)))){D(1000.0)}else{Null}}}}}}}});
return Ok(c.obj(&[(S("stageCount"),v_stageCount_31.get()),
(S("activeStage"),v_activeStage_32.get()),
(S("dpiStages"),v_dpiStages_33.get()),
(S("pollingHz"),v_pollingHz_35.get())]));
}
Ok(U)
}
// sinowealthWithKilonovaPollingRate @ 186
fn v_sinowealthWithKilonovaPollingRate_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_41=Cell::new(U);
let v_hz_42=Cell::new(U);
store(&v_block_41,arg(args,0));
store(&v_hz_42,arg(args,1));
{
let v_code_43=Cell::new(U);
let v_next_44=Cell::new(U);
store(&v_code_43,c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_POLLING_CODES")?,v_hz_42.get())?);
if c.truth(B(c.eq(v_code_43.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova polling rate "),v_hz_42.get(),S(" Hz is not one of "),c.method(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);}
store(&v_next_44,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_block_41.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?);
let _={let obj=v_next_44.get();let key=D(10.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_next_44.get(),D(10.0))?)&c.int(D(240.0)))as f64))|c.int(v_code_43.get()))as f64))?};
return Ok(v_next_44.get());
}
Ok(U)
}
// sinowealthWithKilonovaActiveStage @ 194
fn v_sinowealthWithKilonovaActiveStage_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_46=Cell::new(U);
let v_stage_47=Cell::new(U);
store(&v_block_46,arg(args,0));
store(&v_stage_47,arg(args,1));
{
let v_next_48=Cell::new(U);
let v_stageCount_49=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_47.get()])?));if !c.truth(left){B(c.cmp(v_stage_47.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_47.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova DPI stage "),v_stage_47.get(),S(" is outside 0-"),D(c.num(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
store(&v_next_48,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_block_46.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?);
store(&v_stageCount_49,D((c.int(c.get(v_next_48.get(),D(11.0))?)&c.int(D(15.0)))as f64));
if c.truth(B(c.cmp(v_stage_47.get(),v_stageCount_49.get())>=0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova DPI stage "),v_stage_47.get(),S(" is outside active stages.")])])?);}
let _={let obj=v_next_48.get();let key=D(11.0);c.set(obj,key,D((c.int(D((c.int(c.add(v_stage_47.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_next_48.get(),D(11.0))?)&c.int(D(15.0)))as f64)))as f64))?};
return Ok(v_next_48.get());
}
Ok(U)
}
// sinowealthWithKilonovaStageDpi @ 206
fn v_sinowealthWithKilonovaStageDpi_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_51=Cell::new(U);
let v_stage_52=Cell::new(U);
let v_dpi_53=Cell::new(U);
store(&v_block_51,arg(args,0));
store(&v_stage_52,arg(args,1));
store(&v_dpi_53,arg(args,2));
{
let v_index_54=Cell::new(U);
let v_next_55=Cell::new(U);
let v_offset_56=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_52.get()])?));if !c.truth(left){B(c.cmp(v_stage_52.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_52.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova DPI stage "),v_stage_52.get(),S(" is outside 0-"),D(c.num(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left={let left=B(!c.eq(D(c.num(v_dpi_53.get())%c.num(D(100.0))),D(0.0)));if !c.truth(left){B(c.cmp(v_dpi_53.get(),D(400.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_53.get(),D(16000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kilonova DPI "),v_dpi_53.get(),S(" is not supported.")])])?);
}}
store(&v_index_54,D(c.num(D(c.num(v_dpi_53.get())/c.num(D(100.0))))-c.num(D(1.0))));
store(&v_next_55,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_block_51.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?);
store(&v_offset_56,c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"KILONOVA_STAGE_DPI_OFFSETS")?,v_stage_52.get())?);
let _={let obj=v_next_55.get();let key=v_offset_56.get();c.set(obj,key,D((c.int(v_index_54.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_56.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_index_54.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
return Ok(v_next_55.get());
}
Ok(U)
}
