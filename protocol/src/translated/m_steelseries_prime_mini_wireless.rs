// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// steelseries/prime-mini-wireless.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_steelseries_prime_mini_wireless","applyPrimeMiniWirelessFlag",c.func(v_applyPrimeMiniWirelessFlag_1,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessDpiOptions",c.func(v_steelseriesPrimeMiniWirelessDpiOptions_4,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeDpiPresets",c.func(v_steelseriesPrimeMiniWirelessEncodeDpiPresets_9,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodePollingRate",c.func(v_steelseriesPrimeMiniWirelessEncodePollingRate_19,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeColor",c.func(v_steelseriesPrimeMiniWirelessEncodeColor_25,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","encodeRangeLE3",c.func(v_encodeRangeLE3_34,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeSleepTimer",c.func(v_steelseriesPrimeMiniWirelessEncodeSleepTimer_41,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeDimTimer",c.func(v_steelseriesPrimeMiniWirelessEncodeDimTimer_47,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeDefaultLighting",c.func(v_steelseriesPrimeMiniWirelessEncodeDefaultLighting_53,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessSaveCommand",c.func(v_steelseriesPrimeMiniWirelessSaveCommand_59,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessBatteryQuery",c.func(v_steelseriesPrimeMiniWirelessBatteryQuery_62,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessDecodeBattery",c.func(v_steelseriesPrimeMiniWirelessDecodeBattery_65,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","steelseriesPrimeMiniWirelessEncodeButtonsMapping",c.func(v_steelseriesPrimeMiniWirelessEncodeButtonsMapping_70,false,None,&[]));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_REPORT_ID",D(0.0));
c.define("m_steelseries_prime_mini_wireless","WIRELESS_FLAG",D(64.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_COMMAND",c.obj(&[(S("dpiPresets"),c.list(&[D(45.0)])),
(S("pollingRate"),c.list(&[D(43.0)])),
(S("color"),c.list(&[D(33.0),D(1.0),D(0.0)])),
(S("buttonsMapping"),c.list(&[D(42.0)])),
(S("sleepTimer"),c.list(&[D(41.0)])),
(S("dimTimer"),c.list(&[D(35.0),D(15.0),D(1.0),D(0.0),D(0.0)])),
(S("defaultLighting"),c.list(&[D(39.0)])),
(S("batteryLevel"),c.list(&[D(146.0)]))]));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_SAVE_COMMAND",c.list(&[D(17.0),D(0.0)]));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_steelseries_prime_mini_wireless","POLLING_RATE_TO_BYTE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1000.0),D(0.0)]),c.list(&[D(500.0),D(1.0)]),c.list(&[D(250.0),D(2.0)]),c.list(&[D(125.0),D(3.0)])])])?);
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_DPI_MIN",D(100.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_DPI_MAX",D(18000.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_DPI_STEP",D(100.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_MAX_DPI_PRESETS",D(5.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BATTERY_RESPONSE_LENGTH",D(2.0));
c.define("m_steelseries_prime_mini_wireless","BATTERY_CHARGING_FLAG",D(128.0));
c.define("m_steelseries_prime_mini_wireless","PrimeMiniWirelessProtocolError",{let class=c.class("PrimeMiniWirelessProtocolError",c.global("Error"),U,U,&[]);class});
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_DEFAULT_LIGHTING",c.obj(&[(S("off"),D(0.0)),
(S("rainbow"),D(1.0))]));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTONS",c.literal("{\"button1\":{\"id\":1,\"offset\":0},\"button2\":{\"id\":2,\"offset\":5},\"button3\":{\"id\":3,\"offset\":10},\"button4\":{\"id\":4,\"offset\":15},\"button5\":{\"id\":5,\"offset\":20},\"button6\":{\"id\":6,\"offset\":25},\"scrollUp\":{\"id\":49,\"offset\":30},\"scrollDown\":{\"id\":50,\"offset\":35}}")?);
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTON_FIELD_LENGTH",D(5.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTON_DISABLE",D(0.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTON_DPI_SWITCH",D(48.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTON_KEYBOARD",D(81.0));
c.define("m_steelseries_prime_mini_wireless","PRIME_MINI_WIRELESS_BUTTON_MULTIMEDIA",D(97.0));
Ok(U)
}
// applyPrimeMiniWirelessFlag @ 123
fn v_applyPrimeMiniWirelessFlag_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_command_2.get(),S("length"))?,D(0.0)))){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("Cannot apply the wireless flag to an empty command.")])?);
}}
return Ok(c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D((c.int(c.get(v_command_2.get(),D(0.0))?)|c.int(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"WIRELESS_FLAG")?))as f64));v_v_3.extend(c.items(c.method(v_command_2.get(),S("slice"),&[D(1.0)])?)?);v_v_3}));
}
Ok(U)
}
// callback @ 147
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_6=Cell::new(U);
let v_b_7=Cell::new(U);
store(&v_a_6,arg(args,0));
store(&v_b_7,arg(args,1));
Ok(D(c.num(v_a_6.get())-c.num(v_b_7.get())))
}
// steelseriesPrimeMiniWirelessDpiOptions @ 146
fn v_steelseriesPrimeMiniWirelessDpiOptions_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("keys"),&[])?)?);v_v_8}),S("sort"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 161
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_16=Cell::new(U);
store(&v_dpi_16,arg(args,0));
{
let v_byte_17=Cell::new(U);
store(&v_byte_17,c.method(c.load("m_steelseries_rival3_wireless",super::m_steelseries_rival3_wireless::init,"TRUEMOVE_AIR_DPI_TO_BYTE")?,S("get"),&[v_dpi_16.get()])?);
if c.truth(B(c.eq(v_byte_17.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini Wireless DPI must be "),c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_DPI_MIN")?,S("–"),c.method(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_DPI_STEP")?,S(" DPI steps.")])])?);
}}
return Ok(v_byte_17.get());
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeDpiPresets @ 154
fn v_steelseriesPrimeMiniWirelessEncodeDpiPresets_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_presets_10=Cell::new(U);
let v_selectedIndex_11=Cell::new(U);
let v_wireless_12=Cell::new(U);
store(&v_presets_10,arg(args,0));
store(&v_selectedIndex_11,arg(args,1));
store(&v_wireless_12,arg(args,2));
{
let v_encoded_13=Cell::new(U);
let v_command_14=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_presets_10.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_presets_10.get(),S("length"))?,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_MAX_DPI_PRESETS")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini Wireless supports 1–"),c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_MAX_DPI_PRESETS")?,S(" DPI presets.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_selectedIndex_11.get()])?));if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_selectedIndex_11.get(),c.get(v_presets_10.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("Selected DPI preset must be an index into the "),c.get(v_presets_10.get(),S("length"))?,S(" presets being written.")])])?);
}}
store(&v_encoded_13,c.method(v_presets_10.get(),S("map"),&[c.func(v_callback_15,false,Some(this),&[])])?);
store(&v_command_14,{if c.truth(v_wireless_12.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("dpiPresets"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("dpiPresets"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(v_command_14.get())?);v_v_18.push(c.get(v_presets_10.get(),S("length"))?);v_v_18.push(v_selectedIndex_11.get());v_v_18.extend(c.items(v_encoded_13.get())?);v_v_18})])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodePollingRate @ 174
fn v_steelseriesPrimeMiniWirelessEncodePollingRate_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_20=Cell::new(U);
let v_wireless_21=Cell::new(U);
store(&v_pollingRateHz_20,arg(args,0));
store(&v_wireless_21,arg(args,1));
{
let v_byte_22=Cell::new(U);
let v_command_23=Cell::new(U);
store(&v_byte_22,c.method(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"POLLING_RATE_TO_BYTE")?,S("get"),&[v_pollingRateHz_20.get()])?);
if c.truth(B(c.eq(v_byte_22.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("SteelSeries Prime Mini Wireless supports 125, 250, 500, or 1000 Hz polling.")])?);
}}
store(&v_command_23,{if c.truth(v_wireless_21.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("pollingRate"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("pollingRate"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(v_command_23.get())?);v_v_24.push(v_byte_22.get());v_v_24})])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeColor @ 189
fn v_steelseriesPrimeMiniWirelessEncodeColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_26=Cell::new(U);
let v_g_27=Cell::new(U);
let v_b_28=Cell::new(U);
let v_wireless_29=Cell::new(U);
store(&v_r_26,arg(args,0));
store(&v_g_27,arg(args,1));
store(&v_b_28,arg(args,2));
store(&v_wireless_29,arg(args,3));
{
let v_command_30=Cell::new(U);
{'v_loop_31: for elem in c.items(c.list(&[v_r_26.get(),v_g_27.get(),v_b_28.get()]))?{c.step()?;let v_channel_32=Cell::new(U);store(&v_channel_32,elem);'v_loop_31_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_channel_32.get()])?));if !c.truth(left){B(c.cmp(v_channel_32.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_channel_32.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("RGB channels must be integers 0–255.")])?);
}}
}}}}
store(&v_command_30,{if c.truth(v_wireless_29.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("color"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("color"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(v_command_30.get())?);v_v_33.push(v_r_26.get());v_v_33.push(v_g_27.get());v_v_33.push(v_b_28.get());v_v_33})])?);
}
Ok(U)
}
// encodeRangeLE3 @ 198
fn v_encodeRangeLE3_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_35=Cell::new(U);
let v_min_36=Cell::new(U);
let v_max_37=Cell::new(U);
let v_unit_38=Cell::new(U);
let v_msPerUnit_39=Cell::new(U);
store(&v_value_35,arg(args,0));
store(&v_min_36,arg(args,1));
store(&v_max_37,arg(args,2));
store(&v_unit_38,arg(args,3));
store(&v_msPerUnit_39,arg(args,4));
{
let v_ms_40=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_35.get()])?));if !c.truth(left){B(c.cmp(v_value_35.get(),v_min_36.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_35.get(),v_max_37.get())>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini Wireless "),v_unit_38.get(),S(" must be an integer "),v_min_36.get(),S("–"),v_max_37.get(),S(".")])])?);
}}
store(&v_ms_40,D(c.num(v_value_35.get())*c.num(v_msPerUnit_39.get())));
return Ok(c.list(&[D((c.int(v_ms_40.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_40.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_ms_40.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeSleepTimer @ 209
fn v_steelseriesPrimeMiniWirelessEncodeSleepTimer_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_42=Cell::new(U);
let v_wireless_43=Cell::new(U);
store(&v_minutes_42,arg(args,0));
store(&v_wireless_43,arg(args,1));
{
let v_bytes_44=Cell::new(U);
let v_command_45=Cell::new(U);
store(&v_bytes_44,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"encodeRangeLE3")?,U,&[v_minutes_42.get(),D(0.0),D(20.0),S("sleep timer minutes"),D(60000.0)])?);
store(&v_command_45,{if c.truth(v_wireless_43.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("sleepTimer"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("sleepTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_46=Vec::new();v_v_46.extend(c.items(v_command_45.get())?);v_v_46.extend(c.items(v_bytes_44.get())?);v_v_46})])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeDimTimer @ 221
fn v_steelseriesPrimeMiniWirelessEncodeDimTimer_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_48=Cell::new(U);
let v_wireless_49=Cell::new(U);
store(&v_seconds_48,arg(args,0));
store(&v_wireless_49,arg(args,1));
{
let v_bytes_50=Cell::new(U);
let v_command_51=Cell::new(U);
store(&v_bytes_50,c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"encodeRangeLE3")?,U,&[v_seconds_48.get(),D(0.0),D(1200.0),S("dim timer seconds"),D(1000.0)])?);
store(&v_command_51,{if c.truth(v_wireless_49.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("dimTimer"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("dimTimer"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_52=Vec::new();v_v_52.extend(c.items(v_command_51.get())?);v_v_52.extend(c.items(v_bytes_50.get())?);v_v_52})])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeDefaultLighting @ 234
fn v_steelseriesPrimeMiniWirelessEncodeDefaultLighting_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_54=Cell::new(U);
let v_wireless_55=Cell::new(U);
store(&v_mode_54,arg(args,0));
store(&v_wireless_55,arg(args,1));
{
let v_byte_56=Cell::new(U);
let v_command_57=Cell::new(U);
store(&v_byte_56,c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_DEFAULT_LIGHTING")?,v_mode_54.get())?);
if c.truth(B(c.eq(v_byte_56.get(),U))){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("SteelSeries Prime Mini Wireless default lighting must be one of: "),c.method(c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_DEFAULT_LIGHTING")?])?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_command_57,{if c.truth(v_wireless_55.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("defaultLighting"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("defaultLighting"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_58=Vec::new();v_v_58.extend(c.items(v_command_57.get())?);v_v_58.push(v_byte_56.get());v_v_58})])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessSaveCommand @ 245
fn v_steelseriesPrimeMiniWirelessSaveCommand_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_60=Cell::new(U);
store(&v_wireless_60,arg(args,0));
{
let v_command_61=Cell::new(U);
store(&v_command_61,{if c.truth(v_wireless_60.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_SAVE_COMMAND")?])?}else{c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_SAVE_COMMAND")?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_61.get()])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessBatteryQuery @ 250
fn v_steelseriesPrimeMiniWirelessBatteryQuery_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wireless_63=Cell::new(U);
store(&v_wireless_63,arg(args,0));
{
let v_command_64=Cell::new(U);
store(&v_command_64,{if c.truth(v_wireless_63.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("batteryLevel"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("batteryLevel"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[v_command_64.get()])?);
}
Ok(U)
}
// steelseriesPrimeMiniWirelessDecodeBattery @ 261
fn v_steelseriesPrimeMiniWirelessDecodeBattery_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_66=Cell::new(U);
store(&v_payload_66,arg(args,0));
{
let v_statusByte_67=Cell::new(U);
let v_isCharging_68=Cell::new(U);
let v_level_69=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_66.get(),S("length"))?,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BATTERY_RESPONSE_LENGTH")?)<0.0)){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("SteelSeries Prime Mini Wireless battery response is shorter than two bytes.")])?);
}}
store(&v_statusByte_67,c.get(v_payload_66.get(),D(1.0))?);
store(&v_isCharging_68,B(!c.eq(D((c.int(v_statusByte_67.get())&c.int(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64),D(0.0))));
store(&v_level_69,c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(D(c.num(D((c.int(v_statusByte_67.get())&c.int(D((!c.int(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"BATTERY_CHARGING_FLAG")?))as f64)))as f64))-c.num(D(1.0))))*c.num(D(5.0)))])?])?);
return Ok(c.obj(&[(S("level"),v_level_69.get()),
(S("isCharging"),v_isCharging_68.get())]));
}
Ok(U)
}
// steelseriesPrimeMiniWirelessEncodeButtonsMapping @ 298
fn v_steelseriesPrimeMiniWirelessEncodeButtonsMapping_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mapping_71=Cell::new(U);
let v_wireless_72=Cell::new(U);
store(&v_mapping_71,arg(args,0));
store(&v_wireless_72,arg(args,1));
{
let v_names_73=Cell::new(U);
let v_packet_74=Cell::new(U);
let v_command_75=Cell::new(U);
store(&v_names_73,c.method(c.global("Object"),S("keys"),&[c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTONS")?])?);
store(&v_packet_74,c.method(c.new_(c.global("Array"),&[D(c.num(c.get(v_names_73.get(),S("length"))?)*c.num(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTON_FIELD_LENGTH")?))])?,S("fill"),&[D(0.0)])?);
{'v_loop_76: for elem in c.items(c.method(c.global("Object"),S("entries"),&[v_mapping_71.get()])?)?{c.step()?;let v_name_77=Cell::new(U);
let v_action_78=Cell::new(U);let v_v_79=elem;store(&v_name_77,c.get(v_v_79,D(0.0))?);store(&v_action_78,c.get(v_v_79,D(1.0))?);'v_loop_76_next: {{
let v_slot_80=Cell::new(U);
let v_offset_81=Cell::new(U);
store(&v_slot_80,c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTONS")?,v_name_77.get())?);
if c.truth(B(!c.truth(v_slot_80.get()))){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[c.concat(&[S("Unknown SteelSeries Prime Mini Wireless button \""),v_name_77.get(),S("\".")])])?);
}}
let v_v_82=v_slot_80.get();store(&v_offset_81,c.get(v_v_82,S("offset"))?);
'v_switch_83:{let disc=c.get(v_action_78.get(),S("type"))?;let start=if c.eq(disc,S("button")){0}else if c.eq(disc,S("disabled")){1}else if c.eq(disc,S("dpiSwitch")){2}else if c.eq(disc,S("keyboard")){3}else if c.eq(disc,S("multimedia")){4}else {5};if start<=0 {{

let _={let obj=v_packet_74.get();let key=v_offset_81.get();c.set(obj,key,c.get(c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTONS")?,c.get(v_action_78.get(),S("target"))?)?,S("id"))?)?};
break 'v_switch_83;
}}
if start<=1 {{

let _={let obj=v_packet_74.get();let key=v_offset_81.get();c.set(obj,key,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTON_DISABLE")?)?};
break 'v_switch_83;
}}
if start<=2 {{

let _={let obj=v_packet_74.get();let key=v_offset_81.get();c.set(obj,key,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTON_DPI_SWITCH")?)?};
break 'v_switch_83;
}}
if start<=3 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_78.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_78.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_78.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("Keyboard scan codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_74.get();let key=v_offset_81.get();c.set(obj,key,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTON_KEYBOARD")?)?};
let _={let obj=v_packet_74.get();let key=c.add(v_offset_81.get(),D(1.0));c.set(obj,key,c.get(v_action_78.get(),S("code"))?)?};
break 'v_switch_83;
}}
if start<=4 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_78.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_78.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_78.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("Multimedia key codes must be integers 0–255.")])?);
}}
let _={let obj=v_packet_74.get();let key=v_offset_81.get();c.set(obj,key,c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_BUTTON_MULTIMEDIA")?)?};
let _={let obj=v_packet_74.get();let key=c.add(v_offset_81.get(),D(1.0));c.set(obj,key,c.get(v_action_78.get(),S("code"))?)?};
break 'v_switch_83;
}}
if start<=5 {{

return Err(c.new_(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PrimeMiniWirelessProtocolError")?,&[S("Unsupported SteelSeries Prime Mini Wireless button action.")])?);
}}}
}}}}
store(&v_command_75,{if c.truth(v_wireless_72.get()){c.call(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"applyPrimeMiniWirelessFlag")?,U,&[c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("buttonsMapping"))?])?}else{c.get(c.load("m_steelseries_prime_mini_wireless",super::m_steelseries_prime_mini_wireless::init,"PRIME_MINI_WIRELESS_COMMAND")?,S("buttonsMapping"))?}});
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_84=Vec::new();v_v_84.extend(c.items(v_command_75.get())?);v_v_84.extend(c.items(v_packet_74.get())?);v_v_84})])?);
}
Ok(U)
}
