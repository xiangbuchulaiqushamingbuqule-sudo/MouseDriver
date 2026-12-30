// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/aerox5-wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_aerox5_wireless","applyWirelessFlag",c.func(v_applyWirelessFlag_1,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessDpiOptions",c.func(v_steelseriesAerox5WirelessDpiOptions_4,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeDpiPresets",c.func(v_steelseriesAerox5WirelessEncodeDpiPresets_9,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodePollingRate",c.func(v_steelseriesAerox5WirelessEncodePollingRate_19,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","encodeRgb",c.func(v_encodeRgb_25,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeZoneColor",c.func(v_steelseriesAerox5WirelessEncodeZoneColor_31,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeReactiveColor",c.func(v_steelseriesAerox5WirelessEncodeReactiveColor_44,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","encodeRangeLE3",c.func(v_encodeRangeLE3_54,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeSleepTimer",c.func(v_steelseriesAerox5WirelessEncodeSleepTimer_61,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeDimTimer",c.func(v_steelseriesAerox5WirelessEncodeDimTimer_67,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeRainbowEffect",c.func(v_steelseriesAerox5WirelessEncodeRainbowEffect_73,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeDefaultLighting",c.func(v_steelseriesAerox5WirelessEncodeDefaultLighting_76,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessSaveCommand",c.func(v_steelseriesAerox5WirelessSaveCommand_82,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessBatteryQuery",c.func(v_steelseriesAerox5WirelessBatteryQuery_85,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessDecodeBattery",c.func(v_steelseriesAerox5WirelessDecodeBattery_88,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","steelseriesAerox5WirelessEncodeButtonsMapping",c.func(v_steelseriesAerox5WirelessEncodeButtonsMapping_93,false,None,&[]));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_REPORT_ID",D(0.0));
c.define("m_steelseries_aerox5_wireless","WIRELESS_FLAG",D(64.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_COMMAND",c.literal("{\"dpiPresets\":[45],\"pollingRate\":[43],\"zoneColor\":[33,1],\"reactiveColor\":[38],\"sleepTimer\":[41],\"dimTimer\":[35,15,1,0,0],\"buttonsMapping\":[42],\"rainbowEffect\":[34,255],\"defaultLighting\":[39],\"batteryLevel\":[146]}")?);
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_SAVE_COMMAND",c.list(&[D(17.0),D(0.0)]));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_aerox5_wireless","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_DPI_MIN",D(100.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_DPI_MAX",D(18000.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_DPI_STEP",D(100.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_aerox5_wireless","BATTERY_CHARGING_FLAG",D(128.0));
c.define("m_steelseries_aerox5_wireless","Aerox5WirelessProtocolError",{let class=c.class("Aerox5WirelessProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_aerox5_wireless","ZONE_INDEX",c.obj(&[(S("1"),D(0.0)),
(S("2"),D(1.0)),
(S("3"),D(2.0))]));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_DEFAULT_LIGHTING",c.obj(&[(S("off"),c.list(&[D(0.0),D(0.0)])),
(S("reactive"),c.list(&[D(0.0),D(1.0)])),
(S("rainbow"),c.list(&[D(1.0),D(0.0)])),
(S("reactive-rainbow"),c.list(&[D(1.0),D(1.0)]))]));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30},\"button8\":{\"id\":8,\"offset\":35},\"button9\":{\"id\":9,\"offset\":40},\"scrollUp\":{\"id\":49,\"offset\":45},\"scrollDown\":{\"id\":50,\"offset\":50}}")?);
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_aerox5_wireless","AEROX5_WIRELESS_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// applyWirelessFlag @ 147
fn v_applyWirelessFlag_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_command_2.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("Cannot apply the wireless flag to an empty command.")])?);
}}
return Ok(c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D((c.int(c.get(v_command_2.get(),D(0.0))?)|c.int(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"WIRELESS_FLAG")?))as f64));v_v_3.extend(c.items(c.method(v_command_2.get(),S("slice"),&[D(1.0)])?)?);v_v_3}));
}
Ok(U)
}
// callback @ 171
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_6=Cell::new(U);
let v_b_7=Cell::new(U);
store(&v_a_6,arg(args,0));
store(&v_b_7,arg(args,1));
Ok(D(c.num(v_a_6.get())-c.num(v_b_7.get())))
}
// steelseriesAerox5WirelessDpiOptions @ 170
fn v_steelseriesAerox5WirelessDpiOptions_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_8}),S("sort"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 185
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_16=Cell::new(U);
store(&v_dpi_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 Wireless DPI must be "),c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_17.get());
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeDpiPresets @ 178
fn v_steelseriesAerox5WirelessEncodeDpiPresets_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_10=Cell::new(U);
let v_selectedIndex_11=Cell::new(U);
let v_wireless_12=Cell::new(U);
store(&v_presets_10,arg(args,0));
store(&v_selectedIndex_11,arg(args,1));
store(&v_wireless_12,arg(args,2));
{
let v_encoded_13=Cell::new(U);
let v_command_14=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_10.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_10.get(),S("length"))?,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 Wireless supports 1–"),c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_11.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),c.get(v_presets_10.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_10.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_13,c.method(v_presets_10.get(),S("map"),&[c.func(v_callback_15,false,Some(this),&[])])?);
store(&v_command_14,{if c.truth(v_wireless_12.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("dpiPresets"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("dpiPresets"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(v_command_14.get())?);v_v_18.push(c.get(v_presets_10.get(),S("length"))?);v_v_18.push(v_selectedIndex_11.get());v_v_18.extend(c.items(v_encoded_13.get())?);v_v_18})])?);
}
Ok(U)
}
// steelseriesAerox5WirelessEncodePollingRate @ 196
fn v_steelseriesAerox5WirelessEncodePollingRate_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_20=Cell::new(U);
let v_wireless_21=Cell::new(U);
store(&v_pollingRateHz_20,arg(args,0));
store(&v_wireless_21,arg(args,1));
{
let v_byte_22=Cell::new(U);
let v_command_23=Cell::new(U);
store(&v_byte_22,c.method(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_20.get()])?);
if c.truth(B(c.eq(v_byte_22.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("SteelSeries Aerox 5 Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
store(&v_command_23,{if c.truth(v_wireless_21.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("pollingRate"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("pollingRate"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(v_command_23.get())?);v_v_24.push(v_byte_22.get());v_v_24})])?);
}
Ok(U)
}
// encodeRgb @ 204
fn v_encodeRgb_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
{

{'v_loop_29: for elem in c.items(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]))?{c.step()?;let v_channel_30=Cell::new(U);store(&v_channel_30,elem);'v_loop_29_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_30.get()])?));if !c.truth(left){B(c.cmp(v_channel_30.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_30.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]));
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeZoneColor @ 219
fn v_steelseriesAerox5WirelessEncodeZoneColor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_32=Cell::new(U);
let v_r_33=Cell::new(U);
let v_g_34=Cell::new(U);
let v_b_35=Cell::new(U);
let v_wireless_36=Cell::new(U);
store(&v_zone_32,arg(args,0));
store(&v_r_33,arg(args,1));
store(&v_g_34,arg(args,2));
store(&v_b_35,arg(args,3));
store(&v_wireless_36,arg(args,4));
{
let v_zoneIndex_37=Cell::new(U);
let v_red_38=Cell::new(U);
let v_green_39=Cell::new(U);
let v_blue_40=Cell::new(U);
let v_command_41=Cell::new(U);
store(&v_zoneIndex_37,c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"ZONE_INDEX")?,v_zone_32.get())?);
if c.truth(B(c.eq(v_zoneIndex_37.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("SteelSeries Aerox 5 Wireless has zones 1 (top), 2 (middle), and 3 (bottom) only.")])?);
}}
let v_v_42=c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"encodeRgb")?,U,&[v_r_33.get(),v_g_34.get(),v_b_35.get()])?;store(&v_red_38,c.get(v_v_42,D(0.0))?);store(&v_green_39,c.get(v_v_42,D(1.0))?);store(&v_blue_40,c.get(v_v_42,D(2.0))?);
store(&v_command_41,{if c.truth(v_wireless_36.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("zoneColor"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("zoneColor"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(v_command_41.get())?);v_v_43.push(v_zoneIndex_37.get());v_v_43.push(v_red_38.get());v_v_43.push(v_green_39.get());v_v_43.push(v_blue_40.get());v_v_43})])?);
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeReactiveColor @ 232
fn v_steelseriesAerox5WirelessEncodeReactiveColor_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_45=Cell::new(U);
let v_wireless_46=Cell::new(U);
store(&v_color_45,arg(args,0));
store(&v_wireless_46,arg(args,1));
{
let v_command_47=Cell::new(U);
let v_r_48=Cell::new(U);
let v_g_49=Cell::new(U);
let v_b_50=Cell::new(U);
store(&v_command_47,{if c.truth(v_wireless_46.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("reactiveColor"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("reactiveColor"))?}});
if c.truth(B(c.eq(v_color_45.get(),Null))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(v_command_47.get())?);v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51})])?);
}}
let v_v_52=c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"encodeRgb")?,U,&[c.get(v_color_45.get(),S("r"))?,c.get(v_color_45.get(),S("g"))?,c.get(v_color_45.get(),S("b"))?])?;store(&v_r_48,c.get(v_v_52,D(0.0))?);store(&v_g_49,c.get(v_v_52,D(1.0))?);store(&v_b_50,c.get(v_v_52,D(2.0))?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_53=Vec::new();v_v_53.extend(c.items(v_command_47.get())?);v_v_53.push(D(1.0));v_v_53.push(D(0.0));v_v_53.push(v_r_48.get());v_v_53.push(v_g_49.get());v_v_53.push(v_b_50.get());v_v_53})])?);
}
Ok(U)
}
// encodeRangeLE3 @ 240
fn v_encodeRangeLE3_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_55=Cell::new(U);
let v_min_56=Cell::new(U);
let v_max_57=Cell::new(U);
let v_unit_58=Cell::new(U);
let v_msPerUnit_59=Cell::new(U);
store(&v_value_55,arg(args,0));
store(&v_min_56,arg(args,1));
store(&v_max_57,arg(args,2));
store(&v_unit_58,arg(args,3));
store(&v_msPerUnit_59,arg(args,4));
{
let v_ms_60=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_55.get()])?));if !c.truth(left){B(c.cmp(v_value_55.get(),v_min_56.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_55.get(),v_max_57.get())>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 Wireless "),v_unit_58.get(),S(" must be an integer "),v_min_56.get(),S("–"),v_max_57.get(),S(".")])])?);
}}
store(&v_ms_60,D(c.num(v_value_55.get())*c.num(v_msPerUnit_59.get())));
return Ok(c.list(&[D((c.int(v_ms_60.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_60.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_60.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeSleepTimer @ 252
fn v_steelseriesAerox5WirelessEncodeSleepTimer_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_62=Cell::new(U);
let v_wireless_63=Cell::new(U);
store(&v_minutes_62,arg(args,0));
store(&v_wireless_63,arg(args,1));
{
let v_bytes_64=Cell::new(U);
let v_command_65=Cell::new(U);
store(&v_bytes_64,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"encodeRangeLE3")?,U,&[v_minutes_62.get(),D(0.0),D(20.0),S("sleep timer minutes"),D(60000.0)])?);
store(&v_command_65,{if c.truth(v_wireless_63.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("sleepTimer"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("sleepTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_66=Vec::new();v_v_66.extend(c.items(v_command_65.get())?);v_v_66.extend(c.items(v_bytes_64.get())?);v_v_66})])?);
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeDimTimer @ 262
fn v_steelseriesAerox5WirelessEncodeDimTimer_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_68=Cell::new(U);
let v_wireless_69=Cell::new(U);
store(&v_seconds_68,arg(args,0));
store(&v_wireless_69,arg(args,1));
{
let v_bytes_70=Cell::new(U);
let v_command_71=Cell::new(U);
store(&v_bytes_70,c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"encodeRangeLE3")?,U,&[v_seconds_68.get(),D(0.0),D(1200.0),S("dim timer seconds"),D(1000.0)])?);
store(&v_command_71,{if c.truth(v_wireless_69.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("dimTimer"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("dimTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_72=Vec::new();v_v_72.extend(c.items(v_command_71.get())?);v_v_72.extend(c.items(v_bytes_70.get())?);v_v_72})])?);
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeRainbowEffect @ 268
fn v_steelseriesAerox5WirelessEncodeRainbowEffect_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_74=Cell::new(U);
store(&v_wireless_74,arg(args,0));
{
let v_command_75=Cell::new(U);
store(&v_command_75,{if c.truth(v_wireless_74.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("rainbowEffect"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("rainbowEffect"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_75.get()])?);
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeDefaultLighting @ 280
fn v_steelseriesAerox5WirelessEncodeDefaultLighting_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_77=Cell::new(U);
let v_wireless_78=Cell::new(U);
store(&v_mode_77,arg(args,0));
store(&v_wireless_78,arg(args,1));
{
let v_bytes_79=Cell::new(U);
let v_command_80=Cell::new(U);
store(&v_bytes_79,c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_DEFAULT_LIGHTING")?,v_mode_77.get())?);
if c.truth(B(c.eq(v_bytes_79.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 Wireless default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_command_80,{if c.truth(v_wireless_78.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("defaultLighting"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("defaultLighting"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_81=Vec::new();v_v_81.extend(c.items(v_command_80.get())?);v_v_81.extend(c.items(v_bytes_79.get())?);v_v_81})])?);
}
Ok(U)
}
// steelseriesAerox5WirelessSaveCommand @ 289
fn v_steelseriesAerox5WirelessSaveCommand_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_83=Cell::new(U);
store(&v_wireless_83,arg(args,0));
{
let v_command_84=Cell::new(U);
store(&v_command_84,{if c.truth(v_wireless_83.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_SAVE_COMMAND")?])?}else{c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_SAVE_COMMAND")?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_84.get()])?);
}
Ok(U)
}
// steelseriesAerox5WirelessBatteryQuery @ 294
fn v_steelseriesAerox5WirelessBatteryQuery_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_86=Cell::new(U);
store(&v_wireless_86,arg(args,0));
{
let v_command_87=Cell::new(U);
store(&v_command_87,{if c.truth(v_wireless_86.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("batteryLevel"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("batteryLevel"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_87.get()])?);
}
Ok(U)
}
// steelseriesAerox5WirelessDecodeBattery @ 303
fn v_steelseriesAerox5WirelessDecodeBattery_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_89=Cell::new(U);
store(&v_payload_89,arg(args,0));
{
let v_statusByte_90=Cell::new(U);
let v_isCharging_91=Cell::new(U);
let v_level_92=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_89.get(),S("length"))?,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("SteelSeries Aerox 5 Wireless battery response is shorter than two bytes.")])?);
}}
store(&v_statusByte_90,c.get(v_payload_89.get(),D(1.0))?);
store(&v_isCharging_91,B(!c.eq(D((c.int(v_statusByte_90.get())&c.int(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64),D(0.0))));
store(&v_level_92,c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(D(c.num(D((c.int(v_statusByte_90.get())&c.int(D((!c.int(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64)))as f64))-c.num(D(1.0))))*c.num(D(5.0)))])?])?);
return Ok(c.obj(&[(S("level"),v_level_92.get()),
(S("isCharging"),v_isCharging_91.get())]));
}
Ok(U)
}
// steelseriesAerox5WirelessEncodeButtonsMapping @ 345
fn v_steelseriesAerox5WirelessEncodeButtonsMapping_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_94=Cell::new(U);
let v_wireless_95=Cell::new(U);
store(&v_mapping_94,arg(args,0));
store(&v_wireless_95,arg(args,1));
{
let v_names_96=Cell::new(U);
let v_packet_97=Cell::new(U);
let v_command_98=Cell::new(U);
store(&v_names_96,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTONS")?])?);
store(&v_packet_97,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_96.get(),S("length"))?)*c.num(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_99: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_94.get()])?)?{c.step()?;let v_name_100=Cell::new(U);
let v_action_101=Cell::new(U);let v_v_102=elem;store(&v_name_100,c.get(v_v_102,D(0.0))?);store(&v_action_101,c.get(v_v_102,D(1.0))?);'v_loop_99_next: {{
let v_slot_103=Cell::new(U);
let v_offset_104=Cell::new(U);
store(&v_slot_103,c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTONS")?,v_name_100.get())?);
if c.truth(B(!c.truth(v_slot_103.get()))){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 5 Wireless button \""),v_name_100.get(),S("\".")])])?);
}}
let v_v_105=v_slot_103.get();store(&v_offset_104,c.get(v_v_105,S("offset"))?);
'v_switch_106:{let disc=c.get(v_action_101.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

let _={let obj=v_packet_97.get();let key=v_offset_104.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTONS")?,c.get(v_action_101.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_106;
}}
if start<=1 {{

let _={let obj=v_packet_97.get();let key=v_offset_104.get();c.set(obj,key,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTON_DISABLE")?)?};
break 'v_switch_106;
}}
if start<=2 {{

let _={let obj=v_packet_97.get();let key=v_offset_104.get();c.set(obj,key,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_106;
}}
if start<=3 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_101.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_101.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_101.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_97.get();let key=v_offset_104.get();c.set(obj,key,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_97.get();let key=c.add(v_offset_104.get(),D(1.0));c.set(obj,key,c.get(v_action_101.get(),S("code"))?)?};
break 'v_switch_106;
}}
if start<=4 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_101.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_101.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_101.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_97.get();let key=v_offset_104.get();c.set(obj,key,c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_97.get();let key=c.add(v_offset_104.get(),D(1.0));c.set(obj,key,c.get(v_action_101.get(),S("code"))?)?};
break 'v_switch_106;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"Aerox5WirelessProtocolError")?,&[S("Unsupported SteelSeries Aerox 5 Wireless button action.")])?);
}}}
}}}}
store(&v_command_98,{if c.truth(v_wireless_95.get()){c.call(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"applyWirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("buttonsMapping"))?])?}else{c.get(c.load("m_steelseries_aerox5_wireless",super::m_steelseries_aerox5_wireless::init,"AEROX5_WIRELESS_COMMAND")?,S("buttonsMapping"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_107=Vec::new();v_v_107.extend(c.items(v_command_98.get())?);v_v_107.extend(c.items(v_packet_97.get())?);v_v_107})])?);
}
Ok(U)
}
