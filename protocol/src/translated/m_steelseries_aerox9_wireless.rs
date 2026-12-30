// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/aerox9-wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_aerox9_wireless","applyAerox9WirelessFlag",c.func(v_applyAerox9WirelessFlag_1,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessDpiOptions",c.func(v_steelseriesAerox9WirelessDpiOptions_4,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeDpiPresets",c.func(v_steelseriesAerox9WirelessEncodeDpiPresets_9,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodePollingRate",c.func(v_steelseriesAerox9WirelessEncodePollingRate_19,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","encodeRgb",c.func(v_encodeRgb_25,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeZoneColor",c.func(v_steelseriesAerox9WirelessEncodeZoneColor_31,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeReactiveColor",c.func(v_steelseriesAerox9WirelessEncodeReactiveColor_44,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","encodeRangeLE3",c.func(v_encodeRangeLE3_54,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeSleepTimer",c.func(v_steelseriesAerox9WirelessEncodeSleepTimer_61,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeDimTimer",c.func(v_steelseriesAerox9WirelessEncodeDimTimer_67,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeRainbowEffect",c.func(v_steelseriesAerox9WirelessEncodeRainbowEffect_73,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessEncodeDefaultLighting",c.func(v_steelseriesAerox9WirelessEncodeDefaultLighting_76,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessSaveCommand",c.func(v_steelseriesAerox9WirelessSaveCommand_82,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessBatteryQuery",c.func(v_steelseriesAerox9WirelessBatteryQuery_85,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","steelseriesAerox9WirelessDecodeBattery",c.func(v_steelseriesAerox9WirelessDecodeBattery_88,false,None,&[]));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_REPORT_ID",D(0.0));
c.define("m_steelseries_aerox9_wireless","WIRELESS_FLAG",D(64.0));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("zoneColor"),c.list(&[D(33.0),D(1.0)])),
(S("reactiveColor"),c.list(&[D(38.0)])),
(S("sleepTimer"),c.list(&[D(41.0)])),
(S("dimTimer"),c.list(&[D(35.0),D(15.0),D(1.0),D(0.0),D(0.0)])),
(S("rainbowEffect"),c.list(&[D(34.0),D(255.0)])),
(S("defaultLighting"),c.list(&[D(39.0)])),
(S("batteryLevel"),c.list(&[D(146.0)]))]));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_SAVE_COMMAND",c.list(&[D(17.0),D(0.0)]));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_aerox9_wireless","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_DPI_MIN",D(100.0));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_DPI_MAX",D(18000.0));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_DPI_STEP",D(100.0));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_aerox9_wireless","BATTERY_CHARGING_FLAG",D(128.0));
c.define("m_steelseries_aerox9_wireless","Aerox9WirelessProtocolError",{let class=c.class("Aerox9WirelessProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_aerox9_wireless","ZONE_INDEX",c.obj(&[(S("1"),D(0.0)),
(S("2"),D(1.0)),
(S("3"),D(2.0))]));
c.define("m_steelseries_aerox9_wireless","AEROX9_WIRELESS_DEFAULT_LIGHTING",c.obj(&[(S("off"),c.list(&[D(0.0),D(0.0)])),
(S("reactive"),c.list(&[D(0.0),D(1.0)])),
(S("rainbow"),c.list(&[D(1.0),D(0.0)])),
(S("reactive-rainbow"),c.list(&[D(1.0),D(1.0)]))]));
Ok(U)
}
// applyAerox9WirelessFlag @ 142
fn v_applyAerox9WirelessFlag_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_command_2.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[S("Cannot apply the wireless flag to an empty command.")])?);
}}
return Ok(c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D((c.int(c.get(v_command_2.get(),D(0.0))?)|c.int(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"WIRELESS_FLAG")?))as f64));v_v_3.extend(c.items(c.method(v_command_2.get(),S("slice"),&[D(1.0)])?)?);v_v_3}));
}
Ok(U)
}
// callback @ 166
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_6=Cell::new(U);
let v_b_7=Cell::new(U);
store(&v_a_6,arg(args,0));
store(&v_b_7,arg(args,1));
Ok(D(c.num(v_a_6.get())-c.num(v_b_7.get())))
}
// steelseriesAerox9WirelessDpiOptions @ 165
fn v_steelseriesAerox9WirelessDpiOptions_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_8}),S("sort"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 180
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_16=Cell::new(U);
store(&v_dpi_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 9 Wireless DPI must be "),c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_17.get());
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeDpiPresets @ 173
fn v_steelseriesAerox9WirelessEncodeDpiPresets_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_10=Cell::new(U);
let v_selectedIndex_11=Cell::new(U);
let v_wireless_12=Cell::new(U);
store(&v_presets_10,arg(args,0));
store(&v_selectedIndex_11,arg(args,1));
store(&v_wireless_12,arg(args,2));
{
let v_encoded_13=Cell::new(U);
let v_command_14=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_10.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_10.get(),S("length"))?,c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 9 Wireless supports 1–"),c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_11.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),c.get(v_presets_10.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_10.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_13,c.method(v_presets_10.get(),S("map"),&[c.func(v_callback_15,false,Some(this),&[])])?);
store(&v_command_14,{if c.truth(v_wireless_12.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("dpiPresets"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("dpiPresets"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(v_command_14.get())?);v_v_18.push(c.get(v_presets_10.get(),S("length"))?);v_v_18.push(v_selectedIndex_11.get());v_v_18.extend(c.items(v_encoded_13.get())?);v_v_18})])?);
}
Ok(U)
}
// steelseriesAerox9WirelessEncodePollingRate @ 191
fn v_steelseriesAerox9WirelessEncodePollingRate_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_20=Cell::new(U);
let v_wireless_21=Cell::new(U);
store(&v_pollingRateHz_20,arg(args,0));
store(&v_wireless_21,arg(args,1));
{
let v_byte_22=Cell::new(U);
let v_command_23=Cell::new(U);
store(&v_byte_22,c.method(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_20.get()])?);
if c.truth(B(c.eq(v_byte_22.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[S("SteelSeries Aerox 9 Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
store(&v_command_23,{if c.truth(v_wireless_21.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("pollingRate"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("pollingRate"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(v_command_23.get())?);v_v_24.push(v_byte_22.get());v_v_24})])?);
}
Ok(U)
}
// encodeRgb @ 199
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

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
return Ok(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]));
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeZoneColor @ 213
fn v_steelseriesAerox9WirelessEncodeZoneColor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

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
store(&v_zoneIndex_37,c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"ZONE_INDEX")?,v_zone_32.get())?);
if c.truth(B(c.eq(v_zoneIndex_37.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[S("SteelSeries Aerox 9 Wireless has zones 1 (top), 2 (middle), and 3 (bottom) only.")])?);
}}
let v_v_42=c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"encodeRgb")?,U,&[v_r_33.get(),v_g_34.get(),v_b_35.get()])?;store(&v_red_38,c.get(v_v_42,D(0.0))?);store(&v_green_39,c.get(v_v_42,D(1.0))?);store(&v_blue_40,c.get(v_v_42,D(2.0))?);
store(&v_command_41,{if c.truth(v_wireless_36.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("zoneColor"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("zoneColor"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(v_command_41.get())?);v_v_43.push(v_zoneIndex_37.get());v_v_43.push(v_red_38.get());v_v_43.push(v_green_39.get());v_v_43.push(v_blue_40.get());v_v_43})])?);
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeReactiveColor @ 226
fn v_steelseriesAerox9WirelessEncodeReactiveColor_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_45=Cell::new(U);
let v_wireless_46=Cell::new(U);
store(&v_color_45,arg(args,0));
store(&v_wireless_46,arg(args,1));
{
let v_command_47=Cell::new(U);
let v_r_48=Cell::new(U);
let v_g_49=Cell::new(U);
let v_b_50=Cell::new(U);
store(&v_command_47,{if c.truth(v_wireless_46.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("reactiveColor"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("reactiveColor"))?}});
if c.truth(B(c.eq(v_color_45.get(),Null))){{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_51=Vec::new();v_v_51.extend(c.items(v_command_47.get())?);v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51.push(D(0.0));v_v_51})])?);
}}
let v_v_52=c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"encodeRgb")?,U,&[c.get(v_color_45.get(),S("r"))?,c.get(v_color_45.get(),S("g"))?,c.get(v_color_45.get(),S("b"))?])?;store(&v_r_48,c.get(v_v_52,D(0.0))?);store(&v_g_49,c.get(v_v_52,D(1.0))?);store(&v_b_50,c.get(v_v_52,D(2.0))?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_53=Vec::new();v_v_53.extend(c.items(v_command_47.get())?);v_v_53.push(D(1.0));v_v_53.push(D(0.0));v_v_53.push(v_r_48.get());v_v_53.push(v_g_49.get());v_v_53.push(v_b_50.get());v_v_53})])?);
}
Ok(U)
}
// encodeRangeLE3 @ 234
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

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 9 Wireless "),v_unit_58.get(),S(" must be an integer "),v_min_56.get(),S("–"),v_max_57.get(),S(".")])])?);
}}
store(&v_ms_60,D(c.num(v_value_55.get())*c.num(v_msPerUnit_59.get())));
return Ok(c.list(&[D((c.int(v_ms_60.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_60.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_60.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeSleepTimer @ 245
fn v_steelseriesAerox9WirelessEncodeSleepTimer_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_62=Cell::new(U);
let v_wireless_63=Cell::new(U);
store(&v_minutes_62,arg(args,0));
store(&v_wireless_63,arg(args,1));
{
let v_bytes_64=Cell::new(U);
let v_command_65=Cell::new(U);
store(&v_bytes_64,c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"encodeRangeLE3")?,U,&[v_minutes_62.get(),D(0.0),D(20.0),S("sleep timer minutes"),D(60000.0)])?);
store(&v_command_65,{if c.truth(v_wireless_63.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("sleepTimer"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("sleepTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_66=Vec::new();v_v_66.extend(c.items(v_command_65.get())?);v_v_66.extend(c.items(v_bytes_64.get())?);v_v_66})])?);
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeDimTimer @ 255
fn v_steelseriesAerox9WirelessEncodeDimTimer_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_68=Cell::new(U);
let v_wireless_69=Cell::new(U);
store(&v_seconds_68,arg(args,0));
store(&v_wireless_69,arg(args,1));
{
let v_bytes_70=Cell::new(U);
let v_command_71=Cell::new(U);
store(&v_bytes_70,c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"encodeRangeLE3")?,U,&[v_seconds_68.get(),D(0.0),D(1200.0),S("dim timer seconds"),D(1000.0)])?);
store(&v_command_71,{if c.truth(v_wireless_69.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("dimTimer"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("dimTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_72=Vec::new();v_v_72.extend(c.items(v_command_71.get())?);v_v_72.extend(c.items(v_bytes_70.get())?);v_v_72})])?);
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeRainbowEffect @ 261
fn v_steelseriesAerox9WirelessEncodeRainbowEffect_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_74=Cell::new(U);
store(&v_wireless_74,arg(args,0));
{
let v_command_75=Cell::new(U);
store(&v_command_75,{if c.truth(v_wireless_74.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("rainbowEffect"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("rainbowEffect"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_75.get()])?);
}
Ok(U)
}
// steelseriesAerox9WirelessEncodeDefaultLighting @ 273
fn v_steelseriesAerox9WirelessEncodeDefaultLighting_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_77=Cell::new(U);
let v_wireless_78=Cell::new(U);
store(&v_mode_77,arg(args,0));
store(&v_wireless_78,arg(args,1));
{
let v_bytes_79=Cell::new(U);
let v_command_80=Cell::new(U);
store(&v_bytes_79,c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_DEFAULT_LIGHTING")?,v_mode_77.get())?);
if c.truth(B(c.eq(v_bytes_79.get(),U))){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[c.concat(&[S("SteelSeries Aerox 9 Wireless default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_command_80,{if c.truth(v_wireless_78.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("defaultLighting"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("defaultLighting"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_81=Vec::new();v_v_81.extend(c.items(v_command_80.get())?);v_v_81.extend(c.items(v_bytes_79.get())?);v_v_81})])?);
}
Ok(U)
}
// steelseriesAerox9WirelessSaveCommand @ 282
fn v_steelseriesAerox9WirelessSaveCommand_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_83=Cell::new(U);
store(&v_wireless_83,arg(args,0));
{
let v_command_84=Cell::new(U);
store(&v_command_84,{if c.truth(v_wireless_83.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_SAVE_COMMAND")?])?}else{c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_SAVE_COMMAND")?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_84.get()])?);
}
Ok(U)
}
// steelseriesAerox9WirelessBatteryQuery @ 287
fn v_steelseriesAerox9WirelessBatteryQuery_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_86=Cell::new(U);
store(&v_wireless_86,arg(args,0));
{
let v_command_87=Cell::new(U);
store(&v_command_87,{if c.truth(v_wireless_86.get()){c.call(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"applyAerox9WirelessFlag")?,U,&[c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("batteryLevel"))?])?}else{c.get(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_COMMAND")?,S("batteryLevel"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_87.get()])?);
}
Ok(U)
}
// steelseriesAerox9WirelessDecodeBattery @ 296
fn v_steelseriesAerox9WirelessDecodeBattery_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_89=Cell::new(U);
store(&v_payload_89,arg(args,0));
{
let v_statusByte_90=Cell::new(U);
let v_isCharging_91=Cell::new(U);
let v_level_92=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_89.get(),S("length"))?,c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"AEROX9_WIRELESS_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"Aerox9WirelessProtocolError")?,&[S("SteelSeries Aerox 9 Wireless battery response is shorter than two bytes.")])?);
}}
store(&v_statusByte_90,c.get(v_payload_89.get(),D(1.0))?);
store(&v_isCharging_91,B(!c.eq(D((c.int(v_statusByte_90.get())&c.int(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64),D(0.0))));
store(&v_level_92,c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(D(c.num(D((c.int(v_statusByte_90.get())&c.int(D((!c.int(c.load("m_steelseries_aerox9_wireless",super::m_steelseries_aerox9_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64)))as f64))-c.num(D(1.0))))*c.num(D(5.0)))])?])?);
return Ok(c.obj(&[(S("level"),v_level_92.get()),
(S("isCharging"),v_isCharging_91.get())]));
}
Ok(U)
}
