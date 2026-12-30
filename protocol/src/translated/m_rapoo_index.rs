// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// rapoo/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_rapoo_index","rapooPollingRateHz",c.func(v_rapooPollingRateHz_1,false,None,&[]));
c.define("m_rapoo_index","encodeRapooFrame",c.func(v_encodeRapooFrame_3,false,None,&[]));
c.define("m_rapoo_index","encodeRapooRead",c.func(v_encodeRapooRead_13,false,None,&[]));
c.define("m_rapoo_index","encodeRapooWrite",c.func(v_encodeRapooWrite_18,false,None,&[]));
c.define("m_rapoo_index","encodeRapooBatteryQuery",c.func(v_encodeRapooBatteryQuery_23,false,None,&[]));
c.define("m_rapoo_index","rapooAnswerOffset",c.func(v_rapooAnswerOffset_26,false,None,&[]));
c.define("m_rapoo_index","decodeRapooAnswer",c.func(v_decodeRapooAnswer_28,false,None,&[]));
c.define("m_rapoo_index","rapooAnswerBlock",c.func(v_rapooAnswerBlock_33,false,None,&[]));
c.define("m_rapoo_index","readUint16",c.func(v_readUint16_36,false,None,&[]));
c.define("m_rapoo_index","decodeRapooPerformance",c.func(v_decodeRapooPerformance_39,false,None,&[]));
c.define("m_rapoo_index","decodeRapooSensor",c.func(v_decodeRapooSensor_41,false,None,&[]));
c.define("m_rapoo_index","decodeRapooDpiTable",c.func(v_decodeRapooDpiTable_43,false,None,&[]));
c.define("m_rapoo_index","decodeRapooActiveStage",c.func(v_decodeRapooActiveStage_50,false,None,&[]));
c.define("m_rapoo_index","decodeRapooTiming",c.func(v_decodeRapooTiming_53,false,None,&[]));
c.define("m_rapoo_index","decodeRapooAngle",c.func(v_decodeRapooAngle_56,false,None,&[]));
c.define("m_rapoo_index","decodeRapooBatteryAnswer",c.func(v_decodeRapooBatteryAnswer_58,false,None,&[]));
c.define("m_rapoo_index","decodeRapooNotification",c.func(v_decodeRapooNotification_62,false,None,&[]));
c.define("m_rapoo_index","rapooLinkConnection",c.func(v_rapooLinkConnection_65,false,None,&[]));
c.define("m_rapoo_index","rapooStatusBatteryPercent",c.func(v_rapooStatusBatteryPercent_67,false,None,&[]));
c.define("m_rapoo_index","RAPOO_VENDOR_ID",D(9390.0));
c.define("m_rapoo_index","RAPOO_WIRELESS_PRODUCT_ID",D(4613.0));
c.define("m_rapoo_index","RAPOO_WIRED_PRODUCT_ID",D(17413.0));
c.define("m_rapoo_index","RAPOO_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_WIRELESS_PRODUCT_ID")?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_WIRED_PRODUCT_ID")?])])?);
c.define("m_rapoo_index","RAPOO_CONFIG_USAGE_PAGE",D(65280.0));
c.define("m_rapoo_index","RAPOO_CONFIG_USAGE",D(14.0));
c.define("m_rapoo_index","RAPOO_CONFIG_REPORT_ID",D(186.0));
c.define("m_rapoo_index","RAPOO_NOTIFY_REPORT_ID",D(187.0));
c.define("m_rapoo_index","RAPOO_STATUS_USAGE_PAGE",D(65291.0));
c.define("m_rapoo_index","RAPOO_STATUS_USAGE",D(260.0));
c.define("m_rapoo_index","RAPOO_STATUS_REPORT_ID",D(42.0));
c.define("m_rapoo_index","RAPOO_FRAME_LENGTH",D(31.0));
c.define("m_rapoo_index","RAPOO_CMD_READ",D(164.0));
c.define("m_rapoo_index","RAPOO_CMD_WRITE",D(165.0));
c.define("m_rapoo_index","RAPOO_CMD_BATTERY",D(170.0));
c.define("m_rapoo_index","RAPOO_STATUS_OK",D(1.0));
c.define("m_rapoo_index","RAPOO_CONNECTION_WIRED",D(255.0));
c.define("m_rapoo_index","RAPOO_CONNECTION_RECEIVER",D(165.0));
c.define("m_rapoo_index","RAPOO_ADDRESS",c.literal("{\"performance\":2176,\"sensor\":2180,\"dpiX\":2184,\"activeStage\":2200,\"timing\":2240,\"angle\":2244,\"dpiY\":2248}")?);
c.define("m_rapoo_index","RAPOO_BLOCK_LENGTH",c.obj(&[(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("performance"))?,D(4.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("sensor"))?,D(4.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiX"))?,D(16.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("activeStage"))?,D(4.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("timing"))?,D(4.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("angle"))?,D(4.0)),
(c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_ADDRESS")?,S("dpiY"))?,D(16.0))]));
c.define("m_rapoo_index","RAPOO_POLLING_RATES",c.obj(&[(S("8"),D(125.0)),
(S("4"),D(250.0)),
(S("2"),D(500.0)),
(S("1"),D(1000.0)),
(S("132"),D(2000.0)),
(S("130"),D(4000.0)),
(S("129"),D(8000.0))]));
c.define("m_rapoo_index","RAPOO_DEBOUNCE_MS",c.list(&[D(1.0),D(2.0),D(4.0),D(8.0),D(16.0),D(24.0),D(32.0)]));
c.define("m_rapoo_index","RAPOO_DPI_STAGES",D(7.0));
c.define("m_rapoo_index","RAPOO_FLAG_ANGLE_SNAP_OFF",D(1.0));
c.define("m_rapoo_index","RAPOO_FLAG_RIPPLE_OFF",D(2.0));
Ok(U)
}
// rapooPollingRateHz @ 134
fn v_rapooPollingRateHz_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_2=Cell::new(U);
store(&v_code_2,arg(args,0));
{

return Ok({let left=c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_POLLING_RATES")?,v_code_2.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// encodeRapooFrame @ 155
fn v_encodeRapooFrame_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_4=Cell::new(U);
let v_address_5=Cell::new(U);
let v_options_6=Cell::new(U);
store(&v_command_4,arg(args,0));
store(&v_address_5,arg(args,1));
let v_v_7=arg(args,2);store(&v_options_6,if v_v_7.undef(){c.obj(&[])}else{v_v_7});
{
let v_data_8=Cell::new(U);
let v_capacity_9=Cell::new(U);
let v_frame_10=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_5.get()])?));if !c.truth(left){B(c.cmp(v_address_5.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_5.get(),D(4294967295.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Rapoo address out of range: "),v_address_5.get(),S("")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_command_4.get()])?));if !c.truth(left){B(c.cmp(v_command_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_command_4.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Rapoo command out of range: "),v_command_4.get(),S("")])])?);
}}
store(&v_data_8,{let left=c.get(v_options_6.get(),S("data"))?;if left.nil(){c.list(&[])}else{left}});
store(&v_capacity_9,D(c.num(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_FRAME_LENGTH")?)-c.num(D(7.0))));
if c.truth(B(c.cmp(c.get(v_data_8.get(),S("length"))?,v_capacity_9.get())>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Rapoo frame holds "),v_capacity_9.get(),S(" data bytes, got "),c.get(v_data_8.get(),S("length"))?,S("")])])?);
}}
store(&v_frame_10,c.new_(c.global("Uint8Array"),&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_FRAME_LENGTH")?])?);
let _={let obj=v_frame_10.get();let key=D(0.0);c.set(obj,key,{let left=c.get(v_options_6.get(),S("connection"))?;if left.nil(){c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_RECEIVER")?}else{left}})?};
let _={let obj=v_frame_10.get();let key=D(1.0);c.set(obj,key,v_command_4.get())?};
let _={let obj=v_frame_10.get();let key=D(2.0);c.set(obj,key,{let left=c.get(v_options_6.get(),S("length"))?;if left.nil(){c.get(v_data_8.get(),S("length"))?}else{left}})?};
let _={let obj=v_frame_10.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_5.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_10.get();let key=D(4.0);c.set(obj,key,D((c.int(D(((c.int(v_address_5.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_10.get();let key=D(5.0);c.set(obj,key,D((c.int(D(((c.int(v_address_5.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_10.get();let key=D(6.0);c.set(obj,key,D((c.int(D(((c.int(v_address_5.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
{let v_index_12=Cell::new(U);store(&v_index_12,D(0.0));'v_loop_11: while c.truth(B(c.cmp(v_index_12.get(),c.get(v_data_8.get(),S("length"))?)<0.0)){c.step()?;'v_loop_11_next: {let _={let obj=v_frame_10.get();let key=c.add(D(7.0),v_index_12.get());c.set(obj,key,c.get(v_data_8.get(),v_index_12.get())?)?};}let _={let old=v_index_12.get();let new=c.add(old,D(1.0));store(&v_index_12,new);new};}}
return Ok(v_frame_10.get());
}
Ok(U)
}
// encodeRapooRead @ 179
fn v_encodeRapooRead_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_14=Cell::new(U);
let v_length_15=Cell::new(U);
let v_connection_16=Cell::new(U);
store(&v_address_14,arg(args,0));
store(&v_length_15,arg(args,1));
let v_v_17=arg(args,2);store(&v_connection_16,if v_v_17.undef(){c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_RECEIVER")?}else{v_v_17});
{

return Ok(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooFrame")?,U,&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CMD_READ")?,v_address_14.get(),c.obj(&[(S("connection"),v_connection_16.get()),
(S("length"),v_length_15.get())])])?);
}
Ok(U)
}
// encodeRapooWrite @ 182
fn v_encodeRapooWrite_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_19=Cell::new(U);
let v_data_20=Cell::new(U);
let v_connection_21=Cell::new(U);
store(&v_address_19,arg(args,0));
store(&v_data_20,arg(args,1));
let v_v_22=arg(args,2);store(&v_connection_21,if v_v_22.undef(){c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_RECEIVER")?}else{v_v_22});
{

return Ok(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooFrame")?,U,&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CMD_WRITE")?,v_address_19.get(),c.obj(&[(S("connection"),v_connection_21.get()),
(S("data"),v_data_20.get())])])?);
}
Ok(U)
}
// encodeRapooBatteryQuery @ 190
fn v_encodeRapooBatteryQuery_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_connection_24=Cell::new(U);
let v_v_25=arg(args,0);store(&v_connection_24,if v_v_25.undef(){c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONNECTION_RECEIVER")?}else{v_v_25});
{

return Ok(c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"encodeRapooFrame")?,U,&[c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CMD_BATTERY")?,D(0.0),c.obj(&[(S("connection"),v_connection_24.get()),
(S("length"),D(0.0))])])?);
}
Ok(U)
}
// rapooAnswerOffset @ 201
fn v_rapooAnswerOffset_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_27=Cell::new(U);
store(&v_bytes_27,arg(args,0));
{

return Ok({if c.truth(B(c.eq(c.get(v_bytes_27.get(),D(0.0))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_CONFIG_REPORT_ID")?))){D(1.0)}else{D(0.0)}});
}
Ok(U)
}
// decodeRapooAnswer @ 209
fn v_decodeRapooAnswer_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_29=Cell::new(U);
store(&v_bytes_29,arg(args,0));
{
let v_offset_30=Cell::new(U);
let v_data_31=Cell::new(U);
let v_status_32=Cell::new(U);
store(&v_offset_30,c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooAnswerOffset")?,U,&[v_bytes_29.get()])?);
store(&v_data_31,c.method(v_bytes_29.get(),S("subarray"),&[v_offset_30.get()])?);
if c.truth(B(c.cmp(c.get(v_data_31.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_status_32,c.get(v_data_31.get(),D(0.0))?);
return Ok(c.obj(&[(S("status"),v_status_32.get()),
(S("ok"),B(c.eq(v_status_32.get(),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_STATUS_OK")?))),
(S("busy"),B(!c.eq(v_status_32.get(),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_STATUS_OK")?))),
(S("marker"),c.get(v_data_31.get(),D(1.0))?),
(S("payload"),c.method(v_data_31.get(),S("subarray"),&[D(4.0)])?),
(S("data"),v_data_31.get())]));
}
Ok(U)
}
// rapooAnswerBlock @ 225
fn v_rapooAnswerBlock_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_34=Cell::new(U);
let v_length_35=Cell::new(U);
store(&v_answer_34,arg(args,0));
store(&v_length_35,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.get(v_answer_34.get(),S("ok"))?));if !c.truth(left){B(c.cmp(c.get(c.get(v_answer_34.get(),S("payload"))?,S("length"))?,v_length_35.get())<0.0)}else{left}}){return Ok(Null);}
return Ok(c.method(c.get(v_answer_34.get(),S("payload"))?,S("subarray"),&[D(0.0),v_length_35.get()])?);
}
Ok(U)
}
// readUint16 @ 230
fn v_readUint16_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_37=Cell::new(U);
let v_offset_38=Cell::new(U);
store(&v_bytes_37,arg(args,0));
store(&v_offset_38,arg(args,1));
{

return Ok(D((c.int(c.get(v_bytes_37.get(),v_offset_38.get())?)|c.int(D((c.int(c.get(v_bytes_37.get(),c.add(v_offset_38.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// decodeRapooPerformance @ 234
fn v_decodeRapooPerformance_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_40=Cell::new(U);
store(&v_block_40,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_block_40.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("receiverHz"),c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooPollingRateHz")?,U,&[c.get(v_block_40.get(),D(0.0))?])?),
(S("wiredHz"),c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"rapooPollingRateHz")?,U,&[c.get(v_block_40.get(),D(2.0))?])?),
(S("reserved"),c.list(&[c.get(v_block_40.get(),D(1.0))?,c.get(v_block_40.get(),D(3.0))?]))]));
}
Ok(U)
}
// decodeRapooSensor @ 244
fn v_decodeRapooSensor_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_42=Cell::new(U);
store(&v_block_42,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_block_42.get(),S("length"))?,D(2.0))<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("liftOffIndex"),c.get(v_block_42.get(),D(0.0))?),
(S("motionSync"),B(c.eq(c.get(v_block_42.get(),D(1.0))?,D(1.0))))]));
}
Ok(U)
}
// decodeRapooDpiTable @ 250
fn v_decodeRapooDpiTable_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_44=Cell::new(U);
store(&v_block_44,arg(args,0));
{
let v_countOffset_45=Cell::new(U);
let v_stages_46=Cell::new(U);
let v_countByte_47=Cell::new(U);
store(&v_countOffset_45,D(c.num(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DPI_STAGES")?)*c.num(D(2.0))));
if c.truth(B(c.cmp(c.get(v_block_44.get(),S("length"))?,c.add(v_countOffset_45.get(),D(1.0)))<0.0)){return Ok(Null);}
store(&v_stages_46,c.list(&[]));
{let v_index_49=Cell::new(U);store(&v_index_49,D(0.0));'v_loop_48: while c.truth(B(c.cmp(v_index_49.get(),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_48_next: {{

let _=c.method(v_stages_46.get(),S("push"),&[c.call(c.load("m_rapoo_index",super::m_rapoo_index::init,"readUint16")?,U,&[v_block_44.get(),D(c.num(v_index_49.get())*c.num(D(2.0)))])?])?;
}}let _={let old=v_index_49.get();let new=c.add(old,D(1.0));store(&v_index_49,new);new};}}
store(&v_countByte_47,c.get(v_block_44.get(),v_countOffset_45.get())?);
return Ok(c.obj(&[(S("stages"),v_stages_46.get()),
(S("enabledStages"),c.method(c.global("Math"),S("min"),&[c.add(v_countByte_47.get(),D(1.0)),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DPI_STAGES")?])?),
(S("countByte"),v_countByte_47.get())]));
}
Ok(U)
}
// decodeRapooActiveStage @ 266
fn v_decodeRapooActiveStage_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_51=Cell::new(U);
store(&v_block_51,arg(args,0));
{
let v_index_52=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_51.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
store(&v_index_52,c.get(v_block_51.get(),D(0.0))?);
return Ok({if c.truth(B(c.cmp(v_index_52.get(),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DPI_STAGES")?)<0.0)){v_index_52.get()}else{Null}});
}
Ok(U)
}
// decodeRapooTiming @ 273
fn v_decodeRapooTiming_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_54=Cell::new(U);
store(&v_block_54,arg(args,0));
{
let v_flags_55=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_54.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_flags_55,c.get(v_block_54.get(),D(3.0))?);
return Ok(c.obj(&[(S("pressDebounceMs"),{let left=c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DEBOUNCE_MS")?,c.get(v_block_54.get(),D(0.0))?)?;if left.nil(){Null}else{left}}),
(S("releaseDebounceMs"),{let left=c.get(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_DEBOUNCE_MS")?,c.get(v_block_54.get(),D(1.0))?)?;if left.nil(){Null}else{left}}),
(S("sleepMinutes"),c.get(v_block_54.get(),D(2.0))?),
(S("angleSnapOff"),B(!c.eq(D((c.int(v_flags_55.get())&c.int(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_FLAG_ANGLE_SNAP_OFF")?))as f64),D(0.0)))),
(S("rippleOff"),B(!c.eq(D((c.int(v_flags_55.get())&c.int(c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_FLAG_RIPPLE_OFF")?))as f64),D(0.0)))),
(S("flags"),v_flags_55.get())]));
}
Ok(U)
}
// decodeRapooAngle @ 287
fn v_decodeRapooAngle_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_57=Cell::new(U);
store(&v_block_57,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_block_57.get(),S("length"))?,D(1.0))<0.0)){return Ok(Null);}
return Ok(c.get(v_block_57.get(),D(0.0))?);
}
Ok(U)
}
// decodeRapooBatteryAnswer @ 299
fn v_decodeRapooBatteryAnswer_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_59=Cell::new(U);
store(&v_answer_59,arg(args,0));
{
let v_marker_60=Cell::new(U);
let v_percent_61=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.get(v_answer_59.get(),S("data"))?,S("length"))?,D(3.0))<0.0)){return Ok(Null);}
store(&v_marker_60,c.get(c.get(v_answer_59.get(),S("data"))?,D(1.0))?);
if c.truth({let left=B(!c.eq(v_marker_60.get(),D(1.0)));if c.truth(left){B(!c.eq(v_marker_60.get(),D(2.0)))}else{left}}){return Ok(Null);}
store(&v_percent_61,c.get(c.get(v_answer_59.get(),S("data"))?,D(2.0))?);
if c.truth(B(c.cmp(v_percent_61.get(),D(100.0))>0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("percent"),v_percent_61.get()),
(S("charging"),B(c.eq(v_marker_60.get(),D(2.0))))]));
}
Ok(U)
}
// decodeRapooNotification @ 318
fn v_decodeRapooNotification_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_63=Cell::new(U);
store(&v_bytes_63,arg(args,0));
{
let v_percent_64=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_bytes_63.get(),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
if c.truth({let left=B(!c.eq(c.get(v_bytes_63.get(),D(0.0))?,D(176.0)));if !c.truth(left){B(!c.eq(c.get(v_bytes_63.get(),D(1.0))?,D(81.0)))}else{left}}){return Ok(Null);}
store(&v_percent_64,c.get(v_bytes_63.get(),D(5.0))?);
return Ok(c.obj(&[(S("linkCode"),c.get(v_bytes_63.get(),D(4.0))?),
(S("batteryPercent"),{if c.truth(B(c.cmp(v_percent_64.get(),D(100.0))<=0.0)){v_percent_64.get()}else{Null}})]));
}
Ok(U)
}
// rapooLinkConnection @ 337
fn v_rapooLinkConnection_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_linkCode_66=Cell::new(U);
store(&v_linkCode_66,arg(args,0));
{

if c.truth(B(c.eq(v_linkCode_66.get(),D(1.0)))){return Ok(S("Wireless"));}
if c.truth(B(c.eq(v_linkCode_66.get(),D(2.0)))){return Ok(S("Wired"));}
return Ok(Null);
}
Ok(U)
}
// rapooStatusBatteryPercent @ 355
fn v_rapooStatusBatteryPercent_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_68=Cell::new(U);
store(&v_bytes_68,arg(args,0));
{
let v_offset_69=Cell::new(U);
let v_percent_70=Cell::new(U);
store(&v_offset_69,{if c.truth(B(c.eq(c.get(v_bytes_68.get(),D(0.0))?,c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_STATUS_REPORT_ID")?))){D(1.0)}else{D(0.0)}});
if c.truth(B(c.cmp(c.get(v_bytes_68.get(),S("length"))?,c.add(v_offset_69.get(),D(9.0)))<0.0)){return Ok(Null);}
store(&v_percent_70,c.get(v_bytes_68.get(),c.add(v_offset_69.get(),D(8.0)))?);
return Ok({if c.truth(B(c.cmp(v_percent_70.get(),D(100.0))<=0.0)){v_percent_70.get()}else{Null}});
}
Ok(U)
}
