// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/aerox3-wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_aerox3_wireless","applyAerox3WirelessFlag",c.func(v_applyAerox3WirelessFlag_1,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","frame",c.func(v_frame_4,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessDpiOptions",c.func(v_steelseriesAerox3WirelessDpiOptions_8,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeDpiPresets",c.func(v_steelseriesAerox3WirelessEncodeDpiPresets_13,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodePollingRate",c.func(v_steelseriesAerox3WirelessEncodePollingRate_22,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","encodeRgb",c.func(v_encodeRgb_27,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeZoneColor",c.func(v_steelseriesAerox3WirelessEncodeZoneColor_34,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeReactiveColor",c.func(v_steelseriesAerox3WirelessEncodeReactiveColor_39,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","encodeMillisecondsLE24",c.func(v_encodeMillisecondsLE24_45,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeSleepTimer",c.func(v_steelseriesAerox3WirelessEncodeSleepTimer_51,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeDimTimer",c.func(v_steelseriesAerox3WirelessEncodeDimTimer_56,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeRainbowEffect",c.func(v_steelseriesAerox3WirelessEncodeRainbowEffect_61,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeDefaultLighting",c.func(v_steelseriesAerox3WirelessEncodeDefaultLighting_63,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessSaveCommand",c.func(v_steelseriesAerox3WirelessSaveCommand_68,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessBatteryQuery",c.func(v_steelseriesAerox3WirelessBatteryQuery_70,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessDecodeBattery",c.func(v_steelseriesAerox3WirelessDecodeBattery_72,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","encodeKeyCode",c.func(v_encodeKeyCode_76,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","steelseriesAerox3WirelessEncodeButtonsMapping",c.func(v_steelseriesAerox3WirelessEncodeButtonsMapping_79,false,None,&[]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_REPORT_ID",D(0.0));
c.define("m_steelseries_aerox3_wireless","WIRELESS_FLAG",D(64.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_COMMAND",c.literal("{\"dpiPresets\":[45],\"pollingRate\":[43],\"zoneColor\":[33,1],\"reactiveColor\":[38],\"sleepTimer\":[41],\"dimTimer\":[35,15,1,0,0],\"buttonsMapping\":[42],\"rainbowEffect\":[34,255],\"defaultLighting\":[39],\"batteryLevel\":[146]}")?);
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_SAVE_COMMAND",c.list(&[D(17.0),D(0.0)]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_aerox3_wireless","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DPI_MIN",D(100.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DPI_MAX",D(18000.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DPI_STEP",D(100.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_SLEEP_TIMER_MAX_MINUTES",D(20.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DIM_TIMER_MAX_SECONDS",D(1200.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_DPI_PRESETS",c.list(&[D(400.0),D(800.0),D(1200.0),D(2400.0),D(3200.0)]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_POLLING_RATE",D(1000.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_SLEEP_TIMER_MINUTES",D(5.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_DIM_TIMER_SECONDS",D(30.0));
c.define("m_steelseries_aerox3_wireless","BATTERY_CHARGING_FLAG",D(128.0));
c.define("m_steelseries_aerox3_wireless","Aerox3WirelessProtocolError",{let class=c.class("Aerox3WirelessProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_ZONES",c.list(&[D(1.0),D(2.0),D(3.0)]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_ZONE_COLORS",c.obj(&[(S("1"),c.obj(&[(S("r"),D(255.0)),
(S("g"),D(0.0)),
(S("b"),D(0.0))])),
(S("2"),c.obj(&[(S("r"),D(0.0)),
(S("g"),D(255.0)),
(S("b"),D(0.0))])),
(S("3"),c.obj(&[(S("r"),D(0.0)),
(S("g"),D(0.0)),
(S("b"),D(255.0))]))]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_LIGHTING",c.obj(&[(S("off"),c.list(&[D(0.0),D(0.0)])),
(S("reactive"),c.list(&[D(0.0),D(1.0)])),
(S("rainbow"),c.list(&[D(1.0),D(0.0)])),
(S("reactive-rainbow"),c.list(&[D(1.0),D(1.0)]))]));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_aerox3_wireless","BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_aerox3_wireless","BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_aerox3_wireless","BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_aerox3_wireless","BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_aerox3_wireless","BUTTON_MULTIMEDIA",D(97.0));
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_DEFAULT_BUTTONS",c.literal("{\"button1\":{\"type\":\"button\",\"target\":\"button1\"},\"button2\":{\"type\":\"button\",\"target\":\"button2\"},\"button3\":{\"type\":\"button\",\"target\":\"button3\"},\"button4\":{\"type\":\"button\",\"target\":\"button4\"},\"button5\":{\"type\":\"button\",\"target\":\"button5\"},\"button6\":{\"type\":\"dpiSwitch\"},\"scrollUp\":{\"type\":\"button\",\"target\":\"scrollUp\"},\"scrollDown\":{\"type\":\"button\",\"target\":\"scrollDown\"}}")?);
c.define("m_steelseries_aerox3_wireless","AEROX3_WIRELESS_MULTIMEDIA_KEYS",c.obj(&[(S("mute"),D(226.0)),
(S("next"),D(181.0)),
(S("playPause"),D(205.0)),
(S("previous"),D(182.0)),
(S("volumeUp"),D(233.0)),
(S("volumeDown"),D(234.0))]));
Ok(U)
}
// applyAerox3WirelessFlag @ 43
fn v_applyAerox3WirelessFlag_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_command_2.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("Cannot apply the wireless flag to an empty command.")])?);
}}
return Ok(c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D((c.int(c.get(v_command_2.get(),D(0.0))?)|c.int(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"WIRELESS_FLAG")?))as f64));v_v_3.extend(c.items(c.method(v_command_2.get(),S("slice"),&[D(1.0)])?)?);v_v_3}));
}
Ok(U)
}
// frame @ 49
fn v_frame_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_5=Cell::new(U);
let v_wireless_6=Cell::new(U);
store(&v_command_5,arg(args,0));
store(&v_wireless_6,arg(args,1));
{

return Ok({if c.truth(v_wireless_6.get()){c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"applyAerox3WirelessFlag")?,U,&[v_command_5.get()])?}else{c.list(&{let mut v_v_7=Vec::new();v_v_7.extend(c.items(v_command_5.get())?);v_v_7})}});
}
Ok(U)
}
// callback @ 76
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_10=Cell::new(U);
let v_b_11=Cell::new(U);
store(&v_a_10,arg(args,0));
store(&v_b_11,arg(args,1));
Ok(D(c.num(v_a_10.get())-c.num(v_b_11.get())))
}
// steelseriesAerox3WirelessDpiOptions @ 75
fn v_steelseriesAerox3WirelessDpiOptions_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_12}),S("sort"),&[c.func(v_callback_9,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 86
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_19=Cell::new(U);
store(&v_dpi_19,arg(args,0));
{
let v_byte_20=Cell::new(U);
store(&v_byte_20,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_19.get()])?);
if c.truth(B(c.eq(v_byte_20.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless DPI must be "),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_MIN")?,S(" to "),c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_20.get());
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeDpiPresets @ 79
fn v_steelseriesAerox3WirelessEncodeDpiPresets_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_14=Cell::new(U);
let v_selectedIndex_15=Cell::new(U);
let v_wireless_16=Cell::new(U);
store(&v_presets_14,arg(args,0));
store(&v_selectedIndex_15,arg(args,1));
store(&v_wireless_16,arg(args,2));
{
let v_encoded_17=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_14.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_14.get(),S("length"))?,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless supports 1 to "),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_15.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_15.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_15.get(),c.get(v_presets_14.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_14.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_17,c.method(v_presets_14.get(),S("map"),&[c.func(v_callback_18,false,Some(this),&[])])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("dpiPresets"))?,v_wireless_16.get()])?)?);v_v_21.push(c.get(v_presets_14.get(),S("length"))?);v_v_21.push(v_selectedIndex_15.get());v_v_21.extend(c.items(v_encoded_17.get())?);v_v_21})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessEncodePollingRate @ 96
fn v_steelseriesAerox3WirelessEncodePollingRate_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_23=Cell::new(U);
let v_wireless_24=Cell::new(U);
store(&v_pollingRateHz_23,arg(args,0));
store(&v_wireless_24,arg(args,1));
{
let v_byte_25=Cell::new(U);
store(&v_byte_25,c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_23.get()])?);
if c.truth(B(c.eq(v_byte_25.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("SteelSeries Aerox 3 Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_26=Vec::new();v_v_26.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("pollingRate"))?,v_wireless_24.get()])?)?);v_v_26.push(v_byte_25.get());v_v_26})])?);
}
Ok(U)
}
// encodeRgb @ 103
fn v_encodeRgb_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_28=Cell::new(U);
let v_g_29=Cell::new(U);
let v_b_30=Cell::new(U);
let v_v_31=arg(args,0);store(&v_r_28,c.get(v_v_31,S("r"))?);store(&v_g_29,c.get(v_v_31,S("g"))?);store(&v_b_30,c.get(v_v_31,S("b"))?);
{

{'v_loop_32: for elem in c.items(c.list(&[v_r_28.get(),v_g_29.get(),v_b_30.get()]))?{c.step()?;let v_channel_33=Cell::new(U);store(&v_channel_33,elem);'v_loop_32_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_33.get()])?));if !c.truth(left){B(c.cmp(v_channel_33.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_33.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("RGB channels must be integers from 0 to 255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_28.get(),v_g_29.get(),v_b_30.get()]));
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeZoneColor @ 119
fn v_steelseriesAerox3WirelessEncodeZoneColor_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_35=Cell::new(U);
let v_color_36=Cell::new(U);
let v_wireless_37=Cell::new(U);
store(&v_zone_35,arg(args,0));
store(&v_color_36,arg(args,1));
store(&v_wireless_37,arg(args,2));
{

if c.truth(B(!c.truth(c.method(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_ZONES")?,S("includes"),&[v_zone_35.get()])?))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("SteelSeries Aerox 3 Wireless has zones 1 (top), 2 (middle), and 3 (bottom) only.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("zoneColor"))?,v_wireless_37.get()])?)?);v_v_38.push(D(c.num(v_zone_35.get())-c.num(D(1.0))));v_v_38.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeRgb")?,U,&[v_color_36.get()])?)?);v_v_38})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeReactiveColor @ 126
fn v_steelseriesAerox3WirelessEncodeReactiveColor_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_40=Cell::new(U);
let v_wireless_41=Cell::new(U);
store(&v_color_40,arg(args,0));
store(&v_wireless_41,arg(args,1));
{
let v_command_42=Cell::new(U);
store(&v_command_42,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("reactiveColor"))?,v_wireless_41.get()])?);
if c.truth(B(c.eq(v_color_40.get(),Null))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(v_command_42.get())?);v_v_43.push(D(0.0));v_v_43.push(D(0.0));v_v_43.push(D(0.0));v_v_43.push(D(0.0));v_v_43.push(D(0.0));v_v_43})])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(v_command_42.get())?);v_v_44.push(D(1.0));v_v_44.push(D(0.0));v_v_44.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeRgb")?,U,&[v_color_40.get()])?)?);v_v_44})])?);
}
Ok(U)
}
// encodeMillisecondsLE24 @ 133
fn v_encodeMillisecondsLE24_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_46=Cell::new(U);
let v_max_47=Cell::new(U);
let v_unit_48=Cell::new(U);
let v_msPerUnit_49=Cell::new(U);
store(&v_value_46,arg(args,0));
store(&v_max_47,arg(args,1));
store(&v_unit_48,arg(args,2));
store(&v_msPerUnit_49,arg(args,3));
{
let v_ms_50=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_46.get()])?));if !c.truth(left){B(c.cmp(v_value_46.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_46.get(),v_max_47.get())>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless "),v_unit_48.get(),S(" must be an integer from 0 to "),v_max_47.get(),S(".")])])?);
}}
store(&v_ms_50,D(c.num(v_value_46.get())*c.num(v_msPerUnit_49.get())));
return Ok(c.list(&[D((c.int(v_ms_50.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_50.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_50.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeSleepTimer @ 141
fn v_steelseriesAerox3WirelessEncodeSleepTimer_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_52=Cell::new(U);
let v_wireless_53=Cell::new(U);
store(&v_minutes_52,arg(args,0));
store(&v_wireless_53,arg(args,1));
{
let v_bytes_54=Cell::new(U);
store(&v_bytes_54,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeMillisecondsLE24")?,U,&[v_minutes_52.get(),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_SLEEP_TIMER_MAX_MINUTES")?,S("sleep timer minutes"),D(60000.0)])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_55=Vec::new();v_v_55.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("sleepTimer"))?,v_wireless_53.get()])?)?);v_v_55.extend(c.items(v_bytes_54.get())?);v_v_55})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeDimTimer @ 146
fn v_steelseriesAerox3WirelessEncodeDimTimer_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_57=Cell::new(U);
let v_wireless_58=Cell::new(U);
store(&v_seconds_57,arg(args,0));
store(&v_wireless_58,arg(args,1));
{
let v_bytes_59=Cell::new(U);
store(&v_bytes_59,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeMillisecondsLE24")?,U,&[v_seconds_57.get(),c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DIM_TIMER_MAX_SECONDS")?,S("dim timer seconds"),D(1000.0)])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_60=Vec::new();v_v_60.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("dimTimer"))?,v_wireless_58.get()])?)?);v_v_60.extend(c.items(v_bytes_59.get())?);v_v_60})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeRainbowEffect @ 154
fn v_steelseriesAerox3WirelessEncodeRainbowEffect_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_62=Cell::new(U);
store(&v_wireless_62,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("rainbowEffect"))?,v_wireless_62.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeDefaultLighting @ 164
fn v_steelseriesAerox3WirelessEncodeDefaultLighting_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_64=Cell::new(U);
let v_wireless_65=Cell::new(U);
store(&v_mode_64,arg(args,0));
store(&v_wireless_65,arg(args,1));
{
let v_bytes_66=Cell::new(U);
store(&v_bytes_66,{if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_LIGHTING")?,v_mode_64.get()])?){c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_LIGHTING")?,v_mode_64.get())?}else{U}});
if c.truth(B(c.eq(v_bytes_66.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 3 Wireless default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_67=Vec::new();v_v_67.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("defaultLighting"))?,v_wireless_65.get()])?)?);v_v_67.extend(c.items(v_bytes_66.get())?);v_v_67})])?);
}
Ok(U)
}
// steelseriesAerox3WirelessSaveCommand @ 172
fn v_steelseriesAerox3WirelessSaveCommand_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_69=Cell::new(U);
store(&v_wireless_69,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_SAVE_COMMAND")?,v_wireless_69.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessBatteryQuery @ 176
fn v_steelseriesAerox3WirelessBatteryQuery_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_71=Cell::new(U);
store(&v_wireless_71,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("batteryLevel"))?,v_wireless_71.get()])?])?);
}
Ok(U)
}
// steelseriesAerox3WirelessDecodeBattery @ 180
fn v_steelseriesAerox3WirelessDecodeBattery_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_73=Cell::new(U);
store(&v_payload_73,arg(args,0));
{
let v_statusByte_74=Cell::new(U);
let v_raw_75=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_73.get(),S("length"))?,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("SteelSeries Aerox 3 Wireless battery response is shorter than two bytes.")])?);
}}
store(&v_statusByte_74,c.get(v_payload_73.get(),D(1.0))?);
store(&v_raw_75,D((c.int(v_statusByte_74.get())&c.int(D((!c.int(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64)))as f64));
return Ok(c.obj(&[(S("level"),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(D(c.num(v_raw_75.get())-c.num(D(1.0))))*c.num(D(5.0)))])?])?),
(S("isCharging"),B(!c.eq(D((c.int(v_statusByte_74.get())&c.int(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64),D(0.0))))]));
}
Ok(U)
}
// encodeKeyCode @ 228
fn v_encodeKeyCode_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_77=Cell::new(U);
let v_kind_78=Cell::new(U);
store(&v_code_77,arg(args,0));
store(&v_kind_78,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_77.get()])?));if !c.truth(left){B(c.cmp(v_code_77.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_77.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S(""),v_kind_78.get(),S(" codes must be integers from 0 to 255.")])])?);
}}
return Ok(v_code_77.get());
}
Ok(U)
}
// steelseriesAerox3WirelessEncodeButtonsMapping @ 239
fn v_steelseriesAerox3WirelessEncodeButtonsMapping_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_80=Cell::new(U);
let v_wireless_81=Cell::new(U);
store(&v_mapping_80,arg(args,0));
store(&v_wireless_81,arg(args,1));
{
let v_names_82=Cell::new(U);
let v_packet_83=Cell::new(U);
{'v_loop_84: for elem in c.items(c.method(c.global("Object"),S("keys"),&[v_mapping_80.get()])?)?{c.step()?;let v_name_85=Cell::new(U);store(&v_name_85,elem);'v_loop_84_next: {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BUTTONS")?,v_name_85.get()])?))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 3 Wireless button \""),v_name_85.get(),S("\".")])])?);
}}
}}}}
store(&v_names_82,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BUTTONS")?])?);
store(&v_packet_83,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_82.get(),S("length"))?)*c.num(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_86: for elem in c.items(v_names_82.get())?{c.step()?;let v_name_87=Cell::new(U);store(&v_name_87,elem);'v_loop_86_next: {{
let v_action_88=Cell::new(U);
let v_offset_89=Cell::new(U);
store(&v_action_88,{let left=c.get(v_mapping_80.get(),v_name_87.get())?;if left.nil(){c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_DEFAULT_BUTTONS")?,v_name_87.get())?}else{left}});
let v_v_90=c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BUTTONS")?,v_name_87.get())?;store(&v_offset_89,c.get(v_v_90,S("offset"))?);
'v_switch_91:{let disc=c.get(v_action_88.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BUTTONS")?,c.get(v_action_88.get(),S("target"))?])?))){{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 3 Wireless button \""),c.get(v_action_88.get(),S("target"))?,S("\".")])])?);
}}
let _={let obj=v_packet_83.get();let key=v_offset_89.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_BUTTONS")?,c.get(v_action_88.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_91;
}}
if start<=1 {{

let _={let obj=v_packet_83.get();let key=v_offset_89.get();c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BUTTON_DISABLE")?)?};
break 'v_switch_91;
}}
if start<=2 {{

let _={let obj=v_packet_83.get();let key=v_offset_89.get();c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BUTTON_DPI_SWITCH")?)?};
break 'v_switch_91;
}}
if start<=3 {{

let _={let obj=v_packet_83.get();let key=v_offset_89.get();c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_83.get();let key=c.add(v_offset_89.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeKeyCode")?,U,&[c.get(v_action_88.get(),S("code"))?,S("Keyboard scan")])?)?};
break 'v_switch_91;
}}
if start<=4 {{

let _={let obj=v_packet_83.get();let key=v_offset_89.get();c.set(obj,key,c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_83.get();let key=c.add(v_offset_89.get(),D(1.0));c.set(obj,key,c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"encodeKeyCode")?,U,&[c.get(v_action_88.get(),S("code"))?,S("Multimedia key")])?)?};
break 'v_switch_91;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"Aerox3WirelessProtocolError")?,&[S("Unsupported SteelSeries Aerox 3 Wireless button action.")])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_92=Vec::new();v_v_92.extend(c.items(c.call(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"frame")?,U,&[c.get(c.load("m_steelseries_aerox3_wireless",super::m_steelseries_aerox3_wireless::init,"AEROX3_WIRELESS_COMMAND")?,S("buttonsMapping"))?,v_wireless_81.get()])?)?);v_v_92.extend(c.items(v_packet_83.get())?);v_v_92})])?);
}
Ok(U)
}
