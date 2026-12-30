// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/rival-3-wireless-v2.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2DpiOptions",c.func(v_steelseriesRival3WirelessV2DpiOptions_1,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","dpiToByte",c.func(v_dpiToByte_6,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2EncodeDpiPresets",c.func(v_steelseriesRival3WirelessV2EncodeDpiPresets_9,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2EncodePollingRate",c.func(v_steelseriesRival3WirelessV2EncodePollingRate_17,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2SaveCommand",c.func(v_steelseriesRival3WirelessV2SaveCommand_21,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2BatteryQuery",c.func(v_steelseriesRival3WirelessV2BatteryQuery_22,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2DecodeBattery",c.func(v_steelseriesRival3WirelessV2DecodeBattery_23,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2FirmwareQuery",c.func(v_steelseriesRival3WirelessV2FirmwareQuery_25,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2DecodeFirmware",c.func(v_steelseriesRival3WirelessV2DecodeFirmware_26,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","encodeKeyCode",c.func(v_encodeKeyCode_29,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","encodeAction",c.func(v_encodeAction_32,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2EncodeButtonsMapping",c.func(v_steelseriesRival3WirelessV2EncodeButtonsMapping_38,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","steelseriesRival3WirelessV2EncodeWheelMapping",c.func(v_steelseriesRival3WirelessV2EncodeWheelMapping_49,false,None,&[]));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_REPORT_ID",D(0.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(44.0)])),
(S("pollingRate"),c.list(&[D(23.0)])),
(S("buttonsMapping"),c.list(&[D(25.0)])),
(S("wheelMapping"),c.list(&[D(26.0)])),
(S("batteryLevel"),c.list(&[D(170.0),D(1.0)])),
(S("firmware"),c.list(&[D(16.0)]))]));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_SAVE_COMMAND",c.list(&[D(9.0)]));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_rival_3_wireless_v2","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_DPI_MIN",D(100.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_DPI_MAX",D(18000.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_DPI_STEP",D(100.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1600.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_rival_3_wireless_v2","Rival3WirelessV2ProtocolError",{let class=c.class("Rival3WirelessV2ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30}}")?);
c.define("m_steelseries_rival_3_wireless_v2","RIVAL3_WIRELESS_V2_WHEEL_BUTTONS",c.obj(&[(S("scrollUp"),c.obj(&[(S("id"),D(49.0)),
(S("offset"),D(0.0))])),
(S("scrollDown"),c.obj(&[(S("id"),D(50.0)),
(S("offset"),D(5.0))]))]));
c.define("m_steelseries_rival_3_wireless_v2","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_rival_3_wireless_v2","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_rival_3_wireless_v2","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_rival_3_wireless_v2","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_rival_3_wireless_v2","BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// callback @ 91
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesRival3WirelessV2DpiOptions @ 90
fn v_steelseriesRival3WirelessV2DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// dpiToByte @ 93
fn v_dpiToByte_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_7=Cell::new(U);
store(&v_dpi_7,arg(args,0));
{
let v_byte_8=Cell::new(U);
store(&v_byte_8,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_7.get()])?);
if c.truth(B(c.eq(v_byte_8.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Wireless Gen 2 DPI must be "),c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_8.get());
}
Ok(U)
}
// callback @ 119
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_14=Cell::new(U);
store(&v_preset_14,arg(args,0));
Ok(c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"dpiToByte")?,U,&[c.get(v_preset_14.get(),S("x"))?])?)
}
// callback @ 120
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_16=Cell::new(U);
store(&v_preset_16,arg(args,0));
Ok(c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"dpiToByte")?,U,&[c.get(v_preset_16.get(),S("y"))?])?)
}
// steelseriesRival3WirelessV2EncodeDpiPresets @ 108
fn v_steelseriesRival3WirelessV2EncodeDpiPresets_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_10=Cell::new(U);
let v_selectedIndex_11=Cell::new(U);
store(&v_presets_10,arg(args,0));
store(&v_selectedIndex_11,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_presets_10.get(),S("length"))?,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_MAX_DPI_PRESETS")?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("SteelSeries Rival 3 Wireless Gen 2 requires exactly "),c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_11.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),c.get(v_presets_10.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_10.get(),S("length"))?,S(" presets being written.")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("dpiPresets"))?)?);v_v_12.push(c.get(v_presets_10.get(),S("length"))?);v_v_12.push(c.add(v_selectedIndex_11.get(),D(1.0)));v_v_12.extend(c.items(c.method(v_presets_10.get(),S("map"),&[c.func(v_callback_13,false,Some(this),&[])])?)?);v_v_12.extend(c.items(c.method(v_presets_10.get(),S("map"),&[c.func(v_callback_15,false,Some(this),&[])])?)?);v_v_12})])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2EncodePollingRate @ 124
fn v_steelseriesRival3WirelessV2EncodePollingRate_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_18=Cell::new(U);
store(&v_pollingRateHz_18,arg(args,0));
{
let v_byte_19=Cell::new(U);
store(&v_byte_19,c.method(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_18.get()])?);
if c.truth(B(c.eq(v_byte_19.get(),U))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[S("SteelSeries Rival 3 Wireless Gen 2 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_20=Vec::new();v_v_20.extend(c.items(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("pollingRate"))?)?);v_v_20.push(v_byte_19.get());v_v_20})])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2SaveCommand @ 132
fn v_steelseriesRival3WirelessV2SaveCommand_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2BatteryQuery @ 136
fn v_steelseriesRival3WirelessV2BatteryQuery_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("batteryLevel"))?])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2DecodeBattery @ 144
fn v_steelseriesRival3WirelessV2DecodeBattery_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_24=Cell::new(U);
store(&v_payload_24,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_24.get(),S("length"))?,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[S("SteelSeries Rival 3 Wireless Gen 2 battery response is shorter than two bytes.")])?);
}}
return Ok(c.obj(&[(S("level"),D((c.int(c.get(v_payload_24.get(),D(0.0))?)|c.int(D((c.int(c.get(v_payload_24.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))]));
}
Ok(U)
}
// steelseriesRival3WirelessV2FirmwareQuery @ 151
fn v_steelseriesRival3WirelessV2FirmwareQuery_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("firmware"))?])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2DecodeFirmware @ 155
fn v_steelseriesRival3WirelessV2DecodeFirmware_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_27=Cell::new(U);
store(&v_payload_27,arg(args,0));
{
let v_bytes_28=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_27.get(),S("length"))?,D(2.0))<0.0)){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[S("SteelSeries Rival 3 Wireless Gen 2 firmware response is shorter than two bytes.")])?);
}}
store(&v_bytes_28,c.list(&[c.get(v_payload_27.get(),D(0.0))?,c.get(v_payload_27.get(),D(1.0))?]));
return Ok(c.obj(&[(S("bytes"),v_bytes_28.get()),
(S("display"),c.concat(&[S(""),c.get(v_bytes_28.get(),D(0.0))?,S("."),c.get(v_bytes_28.get(),D(1.0))?,S("")]))]));
}
Ok(U)
}
// encodeKeyCode @ 187
fn v_encodeKeyCode_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_30=Cell::new(U);
let v_kind_31=Cell::new(U);
store(&v_code_30,arg(args,0));
store(&v_kind_31,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_30.get()])?));if !c.truth(left){B(c.cmp(v_code_30.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_30.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S(""),v_kind_31.get(),S(" codes must be integers 0–255.")])])?);
}}
return Ok(v_code_30.get());
}
Ok(U)
}
// encodeAction @ 193
fn v_encodeAction_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_33=Cell::new(U);
let v_offset_34=Cell::new(U);
let v_action_35=Cell::new(U);
store(&v_packet_33,arg(args,0));
store(&v_offset_34,arg(args,1));
store(&v_action_35,arg(args,2));
{

'v_switch_36:{let disc=c.get(v_action_35.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("scrollUp")){3}else if c.eq(disc,S("scrollDown")){4}else if c.eq(disc,S("keyboard")){5}else if c.eq(disc,S("multimedia")){6}else {7};if start<=0 {{
let v_target_37=Cell::new(U);
store(&v_target_37,{let left=c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_BUTTONS")?,c.get(v_action_35.get(),S("target"))?)?;if left.nil(){c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?,c.get(v_action_35.get(),S("target"))?)?}else{left}});
if c.truth(B(!c.truth(v_target_37.get()))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Wireless Gen 2 button \""),c.get(v_action_35.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.get(v_target_37.get(),S("id"))?)?};
break 'v_switch_36;
}}
if start<=1 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_DISABLE")?)?};
break 'v_switch_36;
}}
if start<=2 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_36;
}}
if start<=3 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?,S("scrollUp"))?,S("id"))?)?};
break 'v_switch_36;
}}
if start<=4 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?,S("scrollDown"))?,S("id"))?)?};
break 'v_switch_36;
}}
if start<=5 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_33.get();let key=c.add(v_offset_34.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"encodeKeyCode")?,U,&[c.get(v_action_35.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_36;
}}
if start<=6 {{

let _={let obj=v_packet_33.get();let key=v_offset_34.get();c.set(obj,key,c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_33.get();let key=c.add(v_offset_34.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"encodeKeyCode")?,U,&[c.get(v_action_35.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_36;
}}
if start<=7 {{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[S("Unsupported SteelSeries Rival 3 Wireless Gen 2 button action.")])?);
}}}
}
Ok(U)
}
// steelseriesRival3WirelessV2EncodeButtonsMapping @ 240
fn v_steelseriesRival3WirelessV2EncodeButtonsMapping_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_39=Cell::new(U);
store(&v_mapping_39,arg(args,0));
{
let v_names_40=Cell::new(U);
let v_packet_41=Cell::new(U);
{'v_loop_42: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_39.get()])?)?{c.step()?;let v_name_43=Cell::new(U);store(&v_name_43,elem);'v_loop_42_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_BUTTONS")?,v_name_43.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Wireless Gen 2 button \""),v_name_43.get(),S("\".")])])?);
}}
}}}}
store(&v_names_40,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_BUTTONS")?])?);
store(&v_packet_41,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_40.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_44: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_39.get()])?)?{c.step()?;let v_name_45=Cell::new(U);
let v_action_46=Cell::new(U);let v_v_47=elem;store(&v_name_45,c.get(v_v_47,D(0.0))?);store(&v_action_46,c.get(v_v_47,D(1.0))?);'v_loop_44_next: {{

let _=c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"encodeAction")?,U,&[v_packet_41.get(),c.get(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_BUTTONS")?,v_name_45.get())?,S("offset"))?,v_action_46.get()])?;
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_48=Vec::new();v_v_48.extend(c.items(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("buttonsMapping"))?)?);v_v_48.extend(c.items(v_packet_41.get())?);v_v_48})])?);
}
Ok(U)
}
// steelseriesRival3WirelessV2EncodeWheelMapping @ 257
fn v_steelseriesRival3WirelessV2EncodeWheelMapping_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_50=Cell::new(U);
store(&v_mapping_50,arg(args,0));
{
let v_names_51=Cell::new(U);
let v_packet_52=Cell::new(U);
{'v_loop_53: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_50.get()])?)?{c.step()?;let v_name_54=Cell::new(U);store(&v_name_54,elem);'v_loop_53_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?,v_name_54.get()])?))){{

return Err(c.new_(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"Rival3WirelessV2ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Rival 3 Wireless Gen 2 wheel \""),v_name_54.get(),S("\".")])])?);
}}
}}}}
store(&v_names_51,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?])?);
store(&v_packet_52,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_51.get(),S("length"))?)*c.num(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_55: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_50.get()])?)?{c.step()?;let v_name_56=Cell::new(U);
let v_action_57=Cell::new(U);let v_v_58=elem;store(&v_name_56,c.get(v_v_58,D(0.0))?);store(&v_action_57,c.get(v_v_58,D(1.0))?);'v_loop_55_next: {{

let _=c.call(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"encodeAction")?,U,&[v_packet_52.get(),c.get(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_WHEEL_BUTTONS")?,v_name_56.get())?,S("offset"))?,v_action_57.get()])?;
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_59=Vec::new();v_v_59.extend(c.items(c.get(c.load("m_steelseries_rival_3_wireless_v2",super::m_steelseries_rival_3_wireless_v2::init,"RIVAL3_WIRELESS_V2_COMMAND")?,S("wheelMapping"))?)?);v_v_59.extend(c.items(v_packet_52.get())?);v_v_59})])?);
}
Ok(U)
}
