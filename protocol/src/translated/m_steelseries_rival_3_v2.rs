// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-3-v2.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2DpiOptions",c.func(v_steelseriesRival3Gen2DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_3_v2","dpiToByte",c.func(v_dpiToByte_6,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2EncodeDpiPresets",c.func(v_steelseriesRival3Gen2EncodeDpiPresets_9,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2EncodePollingRate",c.func(v_steelseriesRival3Gen2EncodePollingRate_15,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2SaveCommand",c.func(v_steelseriesRival3Gen2SaveCommand_19,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2FirmwareQuery",c.func(v_steelseriesRival3Gen2FirmwareQuery_20,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2DecodeFirmware",c.func(v_steelseriesRival3Gen2DecodeFirmware_21,false,None,&[]));
c.define("m_steelseries_rival_3_v2","encodeKeyCode",c.func(v_encodeKeyCode_25,false,None,&[]));
c.define("m_steelseries_rival_3_v2","steelseriesRival3Gen2EncodeButtonsMapping",c.func(v_steelseriesRival3Gen2EncodeButtonsMapping_28,false,None,&[]));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DPI_TO_BYTE",c.new_(c.global("Map"),&[c.literal("[[200,4],[300,6],[400,8],[500,11],[600,13],[700,15],[800,18],[900,20],[1000,22],[1100,25],[1200,27],[1300,29],[1400,32],[1500,34],[1600,36],[1700,39],[1800,41],[1900,43],[2000,46],[2100,48],[2200,50],[2300,52],[2400,55],[2500,57],[2600,59],[2700,62],[2800,64],[2900,66],[3000,69],[3100,71],[3200,73],[3300,76],[3400,78],[3500,80],[3600,83],[3700,85],[3800,87],[3900,90],[4000,92],[4100,94],[4200,97],[4300,99],[4400,101],[4500,104],[4600,106],[4700,108],[4800,111],[4900,113],[5000,115],[5100,118],[5200,120],[5300,122],[5400,125],[5500,127],[5600,129],[5700,132],[5800,134],[5900,136],[6000,139],[6100,141],[6200,143],[6300,146],[6400,148],[6500,150],[6600,153],[6700,155],[6800,157],[6900,160],[7000,162],[7100,164],[7200,167],[7300,169],[7400,171],[7500,173],[7600,176],[7700,178],[7800,180],[7900,183],[8000,185],[8100,188],[8200,190],[8300,192],[8400,195],[8500,197]]")?])?);
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(52.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)])),
(S("firmware"),c.list(&[D(144.0)]))]));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_SAVE_COMMAND",c.list(&[D(17.0)]));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_3_v2","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DPI_MIN",D(200.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DPI_MAX",D(8500.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DPI_STEP",D(100.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_FIRMWARE_RESPONSE_LENGTH",D(15.0));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_3_v2","Rival3Gen2ProtocolError",{let class=c.class("Rival3Gen2ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_3_v2","RIVAL3_GEN2_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_rival_3_v2","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival_3_v2","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival_3_v2","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival_3_v2","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival_3_v2","BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// callback @ 106
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival3Gen2DpiOptions @ 105
fn v_steelseriesRival3Gen2DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// dpiToByte @ 108
fn v_dpiToByte_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_7=Cell::new(U);
store(&v_dpi_7,arg(args,0));
{
let v_byte_8=Cell::new(U);
store(&v_byte_8,c.method(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DPI_TO_BYTE")?,S("get"),&[v_dpi_7.get()])?);
if c.truth(B(c.eq(v_byte_8.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Gen 2 DPI must be "),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_8.get());
}
Ok(U)
}
// callback @ 131
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_14=Cell::new(U);
store(&v_preset_14,arg(args,0));
Ok(c.list(&[c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"dpiToByte")?,U,&[c.get(v_preset_14.get(),S("x"))?])?,c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"dpiToByte")?,U,&[c.get(v_preset_14.get(),S("y"))?])?]))
}
// steelseriesRival3Gen2EncodeDpiPresets @ 120
fn v_steelseriesRival3Gen2EncodeDpiPresets_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_10=Cell::new(U);
let v_selectedIndex_11=Cell::new(U);
store(&v_presets_10,arg(args,0));
store(&v_selectedIndex_11,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_presets_10.get(),S("length"))?,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_MAX_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Gen 2 requires exactly "),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_11.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),c.get(v_presets_10.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_10.get(),S("length"))?,S(" presets being written.")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_COMMAND")?,S("dpiPresets"))?)?);v_v_12.push(c.get(v_presets_10.get(),S("length"))?);v_v_12.push(v_selectedIndex_11.get());v_v_12.extend(c.items(c.method(v_presets_10.get(),S("flatMap"),&[c.func(v_callback_13,false,Some(this),&[])])?)?);v_v_12})])?);
}
Ok(U)
}
// steelseriesRival3Gen2EncodePollingRate @ 135
fn v_steelseriesRival3Gen2EncodePollingRate_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_16=Cell::new(U);
store(&v_pollingRateHz_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[S("SteelSeries Rival 3 Gen 2 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_COMMAND")?,S("pollingRate"))?)?);v_v_18.push(v_byte_17.get());v_v_18})])?);
}
Ok(U)
}
// steelseriesRival3Gen2SaveCommand @ 143
fn v_steelseriesRival3Gen2SaveCommand_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival3Gen2FirmwareQuery @ 147
fn v_steelseriesRival3Gen2FirmwareQuery_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival3Gen2DecodeFirmware @ 155
fn v_steelseriesRival3Gen2DecodeFirmware_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_22=Cell::new(U);
store(&v_payload_22,arg(args,0));
{
let v_bytes_23=Cell::new(U);
let v_nul_24=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_22.get(),S("length"))?,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_FIRMWARE_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[S("SteelSeries Rival 3 Gen 2 firmware response is shorter than 15 bytes.")])?);
}}
store(&v_bytes_23,c.method(v_payload_22.get(),S("slice"),&[D(0.0),c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_FIRMWARE_RESPONSE_LENGTH")?])?);
store(&v_nul_24,c.method(v_bytes_23.get(),S("indexOf"),&[D(0.0)])?);
return Ok(c.method(c.new_(c.global("TextDecoder"),&[S("ascii")])?,S("decode"),&[{if c.truth(B(c.eq(v_nul_24.get(),D(-c.num(D(1.0)))))){v_bytes_23.get()}else{c.method(v_bytes_23.get(),S("slice"),&[D(0.0),v_nul_24.get()])?}}])?);
}
Ok(U)
}
// encodeKeyCode @ 180
fn v_encodeKeyCode_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_26=Cell::new(U);
let v_kind_27=Cell::new(U);
store(&v_code_26,arg(args,0));
store(&v_kind_27,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_26.get()])?));if !c.truth(left){B(c.cmp(v_code_26.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_26.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S(""),v_kind_27.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_26.get());
}
Ok(U)
}
// steelseriesRival3Gen2EncodeButtonsMapping @ 191
fn v_steelseriesRival3Gen2EncodeButtonsMapping_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_29=Cell::new(U);
store(&v_mapping_29,arg(args,0));
{
let v_names_30=Cell::new(U);
let v_packet_31=Cell::new(U);
{'v_loop_32: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_29.get()])?)?{c.step()?;let v_name_33=Cell::new(U);store(&v_name_33,elem);'v_loop_32_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,v_name_33.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Gen 2 button \""),v_name_33.get(),S("\".")])])?);
}}
}}}}
store(&v_names_30,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?])?);
store(&v_packet_31,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_30.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_34: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_29.get()])?)?{c.step()?;let v_name_35=Cell::new(U);
let v_action_36=Cell::new(U);let v_v_37=elem;store(&v_name_35,c.get(v_v_37,D(0.0))?);store(&v_action_36,c.get(v_v_37,D(1.0))?);'v_loop_34_next: {{
let v_offset_38=Cell::new(U);
let v_v_39=c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,v_name_35.get())?;store(&v_offset_38,c.get(v_v_39,S("offset"))?);
'v_switch_40:{let disc=c.get(v_action_36.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,c.get(v_action_36.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Gen 2 button \""),c.get(v_action_36.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,c.get(v_action_36.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_40;
}}
if start<=1 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"BUTTON_DISABLE")?)?};
break 'v_switch_40;
}}
if start<=2 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_40;
}}
if start<=3 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,S("scrollUp"))?,S("id"))?)?};
break 'v_switch_40;
}}
if start<=4 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_BUTTONS")?,S("scrollDown"))?,S("id"))?)?};
break 'v_switch_40;
}}
if start<=5 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_31.get();let key=c.add(v_offset_38.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"encodeKeyCode")?,U,&[c.get(v_action_36.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_40;
}}
if start<=6 {{

let _={let obj=v_packet_31.get();let key=v_offset_38.get();c.set(obj,key,c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_31.get();let key=c.add(v_offset_38.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"encodeKeyCode")?,U,&[c.get(v_action_36.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_40;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"Rival3Gen2ProtocolError")?,&[S("Unsupported SteelSeries Rival 3 Gen 2 button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_41=Vec::new();v_v_41.extend(c.items(c.get(c.load("m_steelseries_rival_3_v2",super::m_steelseries_rival_3_v2::init,"RIVAL3_GEN2_COMMAND")?,S("buttonsMapping"))?)?);v_v_41.extend(c.items(v_packet_31.get())?);v_v_41})])?);
}
Ok(U)
}
