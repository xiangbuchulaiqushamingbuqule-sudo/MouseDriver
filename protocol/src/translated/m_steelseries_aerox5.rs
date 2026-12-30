// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/aerox5.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_aerox5","steelseriesAerox5DpiOptions",c.func(v_steelseriesAerox5DpiOptions_1,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeDpiPresets",c.func(v_steelseriesAerox5EncodeDpiPresets_6,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodePollingRate",c.func(v_steelseriesAerox5EncodePollingRate_14,false,None,&[]));
c.define("m_steelseries_aerox5","encodeRgb",c.func(v_encodeRgb_18,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeZoneColor",c.func(v_steelseriesAerox5EncodeZoneColor_24,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeReactiveColor",c.func(v_steelseriesAerox5EncodeReactiveColor_36,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeLedBrightness",c.func(v_steelseriesAerox5EncodeLedBrightness_44,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeRainbowEffect",c.func(v_steelseriesAerox5EncodeRainbowEffect_47,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeDefaultLighting",c.func(v_steelseriesAerox5EncodeDefaultLighting_51,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5SaveCommand",c.func(v_steelseriesAerox5SaveCommand_55,false,None,&[]));
c.define("m_steelseries_aerox5","steelseriesAerox5EncodeButtonsMapping",c.func(v_steelseriesAerox5EncodeButtonsMapping_56,false,None,&[]));
c.define("m_steelseries_aerox5","AEROX5_REPORT_ID",D(0.0));
c.define("m_steelseries_aerox5","AEROX5_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("reactiveColor"),c.list(&[D(38.0)])),
(S("ledBrightness"),c.list(&[D(35.0)])),
(S("rainbowEffect"),c.list(&[D(34.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)])),
(S("defaultLighting"),c.list(&[D(39.0)])),
(S("zoneColor"),c.list(&[D(33.0)]))]));
c.define("m_steelseries_aerox5","AEROX5_SAVE_COMMAND",c.list(&[D(17.0),D(0.0)]));
c.define("m_steelseries_aerox5","AEROX5_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_aerox5","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(3.0)]),c.list(&[D(125.0),D(4.0)])])])?);
c.define("m_steelseries_aerox5","AEROX5_DPI_MIN",D(100.0));
c.define("m_steelseries_aerox5","AEROX5_DPI_MAX",D(18000.0));
c.define("m_steelseries_aerox5","AEROX5_DPI_STEP",D(100.0));
c.define("m_steelseries_aerox5","AEROX5_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_aerox5","Aerox5ProtocolError",{let class=c.class("Aerox5ProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_aerox5","AEROX5_RAINBOW_ZONES",c.obj(&[(S("all"),D(7.0)),
(S("bottom"),D(4.0)),
(S("middle"),D(2.0)),
(S("top"),D(1.0)),
(S("bottom-middle"),D(6.0)),
(S("middle-top"),D(3.0)),
(S("bottom-top"),D(5.0))]));
c.define("m_steelseries_aerox5","AEROX5_DEFAULT_LIGHTING",c.obj(&[(S("off"),c.list(&[D(0.0),D(0.0)])),
(S("reactive"),c.list(&[D(0.0),D(1.0)])),
(S("rainbow"),c.list(&[D(1.0),D(0.0)])),
(S("reactive-rainbow"),c.list(&[D(1.0),D(1.0)]))]));
c.define("m_steelseries_aerox5","AEROX5_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"button7\":{\"id\":7,\"offset\":30},\"button8\":{\"id\":8,\"offset\":35},\"button9\":{\"id\":9,\"offset\":40},\"scrollUp\":{\"id\":49,\"offset\":45},\"scrollDown\":{\"id\":50,\"offset\":50}}")?);
c.define("m_steelseries_aerox5","AEROX5_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_aerox5","AEROX5_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_aerox5","AEROX5_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_aerox5","AEROX5_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_aerox5","AEROX5_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// callback @ 104
fn v_callback_2(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_3=Cell::new(U);
let v_b_4=Cell::new(U);
store(&v_a_3,arg(args,0));
store(&v_b_4,arg(args,1));
Ok(D(c.num(v_a_3.get())-c.num(v_b_4.get())))
}
// steelseriesAerox5DpiOptions @ 103
fn v_steelseriesAerox5DpiOptions_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_5=Vec::new();v_v_5.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_5}),S("sort"),&[c.func(v_callback_2,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 119
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_11=Cell::new(U);
store(&v_dpi_11,arg(args,0));
{
let v_byte_12=Cell::new(U);
store(&v_byte_12,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_11.get()])?);
if c.truth(B(c.eq(v_byte_12.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 DPI must be "),c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_12.get());
}
Ok(U)
}
// steelseriesAerox5EncodeDpiPresets @ 112
fn v_steelseriesAerox5EncodeDpiPresets_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_7=Cell::new(U);
let v_selectedIndex_8=Cell::new(U);
store(&v_presets_7,arg(args,0));
store(&v_selectedIndex_8,arg(args,1));
{
let v_encoded_9=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_7.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_7.get(),S("length"))?,c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 supports 1–"),c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_8.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_8.get(),c.get(v_presets_7.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_7.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_9,c.method(v_presets_7.get(),S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_13=Vec::new();v_v_13.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("dpiPresets"))?)?);v_v_13.push(c.get(v_presets_7.get(),S("length"))?);v_v_13.push(v_selectedIndex_8.get());v_v_13.extend(c.items(v_encoded_9.get())?);v_v_13})])?);
}
Ok(U)
}
// steelseriesAerox5EncodePollingRate @ 129
fn v_steelseriesAerox5EncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_15=Cell::new(U);
store(&v_pollingRateHz_15,arg(args,0));
{
let v_byte_16=Cell::new(U);
store(&v_byte_16,c.method(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_15.get()])?);
if c.truth(B(c.eq(v_byte_16.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("SteelSeries Aerox 5 supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_17=Vec::new();v_v_17.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("pollingRate"))?)?);v_v_17.push(v_byte_16.get());v_v_17})])?);
}
Ok(U)
}
// encodeRgb @ 136
fn v_encodeRgb_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_19=Cell::new(U);
let v_g_20=Cell::new(U);
let v_b_21=Cell::new(U);
store(&v_r_19,arg(args,0));
store(&v_g_20,arg(args,1));
store(&v_b_21,arg(args,2));
{

{'v_loop_22: for elem in c.items(c.list(&[v_r_19.get(),v_g_20.get(),v_b_21.get()]))?{c.step()?;let v_channel_23=Cell::new(U);store(&v_channel_23,elem);'v_loop_22_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_23.get()])?));if !c.truth(left){B(c.cmp(v_channel_23.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_23.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_19.get(),v_g_20.get(),v_b_21.get()]));
}
Ok(U)
}
// steelseriesAerox5EncodeZoneColor @ 149
fn v_steelseriesAerox5EncodeZoneColor_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_25=Cell::new(U);
let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
store(&v_zone_25,arg(args,0));
store(&v_r_26,arg(args,1));
store(&v_g_27,arg(args,2));
store(&v_b_28,arg(args,3));
{
let v_red_29=Cell::new(U);
let v_green_30=Cell::new(U);
let v_blue_31=Cell::new(U);
let v_v_32=c.call(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"encodeRgb")?,U,&[v_r_26.get(),v_g_27.get(),v_b_28.get()])?;store(&v_red_29,c.get(v_v_32,D(0.0))?);store(&v_green_30,c.get(v_v_32,D(1.0))?);store(&v_blue_31,c.get(v_v_32,D(2.0))?);
if c.truth(B(c.eq(v_zone_25.get(),D(1.0)))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("zoneColor"))?)?);v_v_33.push(D(1.0));v_v_33.push(v_red_29.get());v_v_33.push(v_green_30.get());v_v_33.push(v_blue_31.get());v_v_33})])?);
}}
if c.truth(B(c.eq(v_zone_25.get(),D(2.0)))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_34=Vec::new();v_v_34.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("zoneColor"))?)?);v_v_34.push(D(2.0));v_v_34.push(D(0.0));v_v_34.push(D(0.0));v_v_34.push(D(0.0));v_v_34.push(v_red_29.get());v_v_34.push(v_green_30.get());v_v_34.push(v_blue_31.get());v_v_34})])?);
}}
if c.truth(B(c.eq(v_zone_25.get(),D(3.0)))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_35=Vec::new();v_v_35.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("zoneColor"))?)?);v_v_35.push(D(4.0));v_v_35.push(D(0.0));v_v_35.push(D(0.0));v_v_35.push(D(0.0));v_v_35.push(D(0.0));v_v_35.push(D(0.0));v_v_35.push(D(0.0));v_v_35.push(v_red_29.get());v_v_35.push(v_green_30.get());v_v_35.push(v_blue_31.get());v_v_35})])?);
}}
return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("SteelSeries Aerox 5 has zones 1 (top), 2 (middle), and 3 (bottom) only.")])?);
}
Ok(U)
}
// steelseriesAerox5EncodeReactiveColor @ 168
fn v_steelseriesAerox5EncodeReactiveColor_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_37=Cell::new(U);
store(&v_color_37,arg(args,0));
{
let v_r_38=Cell::new(U);
let v_g_39=Cell::new(U);
let v_b_40=Cell::new(U);
if c.truth(B(c.eq(v_color_37.get(),Null))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_41=Vec::new();v_v_41.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("reactiveColor"))?)?);v_v_41.push(D(0.0));v_v_41.push(D(0.0));v_v_41.push(D(0.0));v_v_41.push(D(0.0));v_v_41.push(D(0.0));v_v_41})])?);
}}
let v_v_42=c.call(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"encodeRgb")?,U,&[c.get(v_color_37.get(),S("r"))?,c.get(v_color_37.get(),S("g"))?,c.get(v_color_37.get(),S("b"))?])?;store(&v_r_38,c.get(v_v_42,D(0.0))?);store(&v_g_39,c.get(v_v_42,D(1.0))?);store(&v_b_40,c.get(v_v_42,D(2.0))?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("reactiveColor"))?)?);v_v_43.push(D(1.0));v_v_43.push(D(0.0));v_v_43.push(v_r_38.get());v_v_43.push(v_g_39.get());v_v_43.push(v_b_40.get());v_v_43})])?);
}
Ok(U)
}
// steelseriesAerox5EncodeLedBrightness @ 176
fn v_steelseriesAerox5EncodeLedBrightness_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_percent_45=Cell::new(U);
store(&v_percent_45,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_percent_45.get()])?));if !c.truth(left){B(c.cmp(v_percent_45.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_45.get(),D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("SteelSeries Aerox 5 LED brightness must be an integer 0–100.")])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("ledBrightness"))?)?);v_v_46.push(v_percent_45.get());v_v_46})])?);
}
Ok(U)
}
// steelseriesAerox5EncodeRainbowEffect @ 193
fn v_steelseriesAerox5EncodeRainbowEffect_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zones_48=Cell::new(U);
store(&v_zones_48,arg(args,0));
{
let v_byte_49=Cell::new(U);
store(&v_byte_49,c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_RAINBOW_ZONES")?,v_zones_48.get())?);
if c.truth(B(c.eq(v_byte_49.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 rainbow zones must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_RAINBOW_ZONES")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_50=Vec::new();v_v_50.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("rainbowEffect"))?)?);v_v_50.push(v_byte_49.get());v_v_50})])?);
}
Ok(U)
}
// steelseriesAerox5EncodeDefaultLighting @ 208
fn v_steelseriesAerox5EncodeDefaultLighting_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_52=Cell::new(U);
store(&v_mode_52,arg(args,0));
{
let v_bytes_53=Cell::new(U);
store(&v_bytes_53,c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_DEFAULT_LIGHTING")?,v_mode_52.get())?);
if c.truth(B(c.eq(v_bytes_53.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 5 default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_54=Vec::new();v_v_54.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("defaultLighting"))?)?);v_v_54.extend(c.items(v_bytes_53.get())?);v_v_54})])?);
}
Ok(U)
}
// steelseriesAerox5SaveCommand @ 216
fn v_steelseriesAerox5SaveCommand_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_SAVE_COMMAND")?])?);
}
Ok(U)
}
// steelseriesAerox5EncodeButtonsMapping @ 249
fn v_steelseriesAerox5EncodeButtonsMapping_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_57=Cell::new(U);
store(&v_mapping_57,arg(args,0));
{
let v_names_58=Cell::new(U);
let v_packet_59=Cell::new(U);
store(&v_names_58,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTONS")?])?);
store(&v_packet_59,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_58.get(),S("length"))?)*c.num(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_60: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_57.get()])?)?{c.step()?;let v_name_61=Cell::new(U);
let v_action_62=Cell::new(U);let v_v_63=elem;store(&v_name_61,c.get(v_v_63,D(0.0))?);store(&v_action_62,c.get(v_v_63,D(1.0))?);'v_loop_60_next: {{
let v_slot_64=Cell::new(U);
let v_offset_65=Cell::new(U);
store(&v_slot_64,c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTONS")?,v_name_61.get())?);
if c.truth(B(!c.truth(v_slot_64.get()))){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Aerox 5 button \""),v_name_61.get(),S("\".")])])?);
}}
let v_v_66=v_slot_64.get();store(&v_offset_65,c.get(v_v_66,S("offset"))?);
'v_switch_67:{let disc=c.get(v_action_62.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

let _={let obj=v_packet_59.get();let key=v_offset_65.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTONS")?,c.get(v_action_62.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_67;
}}
if start<=1 {{

let _={let obj=v_packet_59.get();let key=v_offset_65.get();c.set(obj,key,c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTON_DISABLE")?)?};
break 'v_switch_67;
}}
if start<=2 {{

let _={let obj=v_packet_59.get();let key=v_offset_65.get();c.set(obj,key,c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_67;
}}
if start<=3 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_62.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_62.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_62.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_59.get();let key=v_offset_65.get();c.set(obj,key,c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_59.get();let key=c.add(v_offset_65.get(),D(1.0));c.set(obj,key,c.get(v_action_62.get(),S("code"))?)?};
break 'v_switch_67;
}}
if start<=4 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_62.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_62.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_62.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_59.get();let key=v_offset_65.get();c.set(obj,key,c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_59.get();let key=c.add(v_offset_65.get(),D(1.0));c.set(obj,key,c.get(v_action_62.get(),S("code"))?)?};
break 'v_switch_67;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"Aerox5ProtocolError")?,&[c.concat(&[S("Unsupported SteelSeries Aerox 5 button action.")])])?);
}}}
}}}}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_68=Vec::new();v_v_68.extend(c.items(c.get(c.load("m_steelseries_aerox5",super::m_steelseries_aerox5::init,"AEROX5_COMMAND")?,S("buttonsMapping"))?)?);v_v_68.extend(c.items(v_packet_59.get())?);v_v_68})])?);
}
Ok(U)
}
