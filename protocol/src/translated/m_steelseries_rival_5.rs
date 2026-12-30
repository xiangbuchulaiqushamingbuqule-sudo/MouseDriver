// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-5.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_5","steelseriesRival5DpiOptions",c.func(v_steelseriesRival5DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5EncodeDpiPresets",c.func(v_steelseriesRival5EncodeDpiPresets_6,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5EncodePollingRate",c.func(v_steelseriesRival5EncodePollingRate_14,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5SaveCommand",c.func(v_steelseriesRival5SaveCommand_18,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5FirmwareQuery",c.func(v_steelseriesRival5FirmwareQuery_19,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5DecodeFirmware",c.func(v_steelseriesRival5DecodeFirmware_20,false,None,&[]));
c.define("m_steelseries_rival_5","encodeKeyCode",c.func(v_encodeKeyCode_24,false,None,&[]));
c.define("m_steelseries_rival_5","steelseriesRival5EncodeButtonsMapping",c.func(v_steelseriesRival5EncodeButtonsMapping_27,false,None,&[]));
c.define("m_steelseries_rival_5","RIVAL5_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_5","RIVAL5_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)]))]));
c.define("m_steelseries_rival_5","RIVAL5_POLLING_QUERY",c.list(&[D(171.0)]));
c.define("m_steelseries_rival_5","RIVAL5_FIRMWARE_QUERY",c.list(&[D(144.0)]));
c.define("m_steelseries_rival_5","RIVAL5_SAVE_COMMAND",c.list(&[D(17.0)]));
c.define("m_steelseries_rival_5","RIVAL5_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_5","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_5","RIVAL5_DPI_MIN",D(100.0));
c.define("m_steelseries_rival_5","RIVAL5_DPI_MAX",D(18000.0));
c.define("m_steelseries_rival_5","RIVAL5_DPI_STEP",D(100.0));
c.define("m_steelseries_rival_5","RIVAL5_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_rival_5","RIVAL5_FIRMWARE_RESPONSE_LENGTH",D(32.0));
c.define("m_steelseries_rival_5","RIVAL5_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1200.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_rival_5","RIVAL5_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_5","Rival5ProtocolError",{let class=c.class("Rival5ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_5","RIVAL5_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30},\"button8\":{\"id\":8,\"offset\":35},\"button9\":{\"id\":9,\"offset\":40},\"scrollUp\":{\"id\":49,\"offset\":45},\"scrollDown\":{\"id\":50,\"offset\":50}}")?);
c.define("m_steelseries_rival_5","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival_5","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival_5","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival_5","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival_5","BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// callback @ 84
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival5DpiOptions @ 83
fn v_steelseriesRival5DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 100
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{
let v_byte_12=Cell::new(U);
store(&v_byte_12,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_11.get()])?);
if c.truth(B(c.eq(v_byte_12.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 5 DPI must be "),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_12.get());
}
Ok(U)
}
// steelseriesRival5EncodeDpiPresets @ 93
fn v_steelseriesRival5EncodeDpiPresets_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_7=Cell::new(U);
let v_selectedIndex_8=Cell::new(U);
store(&v_presets_7,arg(args,0));
store(&v_selectedIndex_8,arg(args,1));
{
let v_encoded_9=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_presets_7.get(),S("length"))?,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_MAX_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 5 requires exactly "),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_8.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),c.get(v_presets_7.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_7.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_9,c.method(v_presets_7.get(),S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items(c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_COMMAND")?,S("dpiPresets"))?)?);v_v_13.push(c.get(v_presets_7.get(),S("length"))?);v_v_13.push(v_selectedIndex_8.get());v_v_13.extend(c.items(v_encoded_9.get())?);v_v_13})])?);
}
Ok(U)
}
// steelseriesRival5EncodePollingRate @ 110
fn v_steelseriesRival5EncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_15=Cell::new(U);
store(&v_pollingRateHz_15,arg(args,0));
{
let v_byte_16=Cell::new(U);
store(&v_byte_16,c.method(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_15.get()])?);
if c.truth(B(c.eq(v_byte_16.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[S("SteelSeries Rival 5 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_COMMAND")?,S("pollingRate"))?)?);v_v_17.push(v_byte_16.get());v_v_17})])?);
}
Ok(U)
}
// steelseriesRival5SaveCommand @ 118
fn v_steelseriesRival5SaveCommand_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival5FirmwareQuery @ 122
fn v_steelseriesRival5FirmwareQuery_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_FIRMWARE_QUERY")?])?);
}
Ok(U)
}
// steelseriesRival5DecodeFirmware @ 130
fn v_steelseriesRival5DecodeFirmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_21=Cell::new(U);
store(&v_payload_21,arg(args,0));
{
let v_bytes_22=Cell::new(U);
let v_nul_23=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_21.get(),S("length"))?,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[S("SteelSeries Rival 5 firmware response is shorter than 32 bytes.")])?);
}}
store(&v_bytes_22,c.method(v_payload_21.get(),S("slice"),&[D(0.0),c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_FIRMWARE_RESPONSE_LENGTH")?])?);
store(&v_nul_23,c.method(v_bytes_22.get(),S("indexOf"),&[D(0.0)])?);
return Ok(c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[{if c.truth(B(c.eq(v_nul_23.get(),D(-c.num(D(1.0)))))){v_bytes_22.get()}else{c.method(v_bytes_22.get(),S("slice"),&[D(0.0),v_nul_23.get()])?}}])?);
}
Ok(U)
}
// encodeKeyCode @ 158
fn v_encodeKeyCode_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_25=Cell::new(U);
let v_kind_26=Cell::new(U);
store(&v_code_25,arg(args,0));
store(&v_kind_26,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_25.get()])?));if !c.truth(left){B(c.cmp(v_code_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_25.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S(""),v_kind_26.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_25.get());
}
Ok(U)
}
// steelseriesRival5EncodeButtonsMapping @ 169
fn v_steelseriesRival5EncodeButtonsMapping_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_28=Cell::new(U);
store(&v_mapping_28,arg(args,0));
{
let v_names_29=Cell::new(U);
let v_packet_30=Cell::new(U);
{'v_loop_31: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_28.get()])?)?{c.step()?;let v_name_32=Cell::new(U);store(&v_name_32,elem);'v_loop_31_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_BUTTONS")?,v_name_32.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 5 button \""),v_name_32.get(),S("\".")])])?);
}}
}}}}
store(&v_names_29,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_BUTTONS")?])?);
store(&v_packet_30,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_29.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_33: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_28.get()])?)?{c.step()?;let v_name_34=Cell::new(U);
let v_action_35=Cell::new(U);let v_v_36=elem;store(&v_name_34,c.get(v_v_36,D(0.0))?);store(&v_action_35,c.get(v_v_36,D(1.0))?);'v_loop_33_next: {{
let v_offset_37=Cell::new(U);
let v_v_38=c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_BUTTONS")?,v_name_34.get())?;store(&v_offset_37,c.get(v_v_38,S("offset"))?);
'v_switch_39:{let disc=c.get(v_action_35.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_BUTTONS")?,c.get(v_action_35.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 5 button \""),c.get(v_action_35.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_30.get();let key=v_offset_37.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_BUTTONS")?,c.get(v_action_35.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_39;
}}
if start<=1 {{

let _={let obj=v_packet_30.get();let key=v_offset_37.get();c.set(obj,key,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"BUTTON_DISABLE")?)?};
break 'v_switch_39;
}}
if start<=2 {{

let _={let obj=v_packet_30.get();let key=v_offset_37.get();c.set(obj,key,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_39;
}}
if start<=3 {{

let _={let obj=v_packet_30.get();let key=v_offset_37.get();c.set(obj,key,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_30.get();let key=c.add(v_offset_37.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"encodeKeyCode")?,U,&[c.get(v_action_35.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_39;
}}
if start<=4 {{

let _={let obj=v_packet_30.get();let key=v_offset_37.get();c.set(obj,key,c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_30.get();let key=c.add(v_offset_37.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"encodeKeyCode")?,U,&[c.get(v_action_35.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_39;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"Rival5ProtocolError")?,&[S("Unsupported SteelSeries Rival 5 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(c.get(c.load("m_steelseries_rival_5",super::m_steelseries_rival_5::init,"RIVAL5_COMMAND")?,S("buttonsMapping"))?)?);v_v_40.extend(c.items(v_packet_30.get())?);v_v_40})])?);
}
Ok(U)
}
