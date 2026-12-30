// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/m690-pro.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_m690_pro","redragonM690ProEncodeCommand",c.func(v_redragonM690ProEncodeCommand_1,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProCheckCommandReply",c.func(v_redragonM690ProCheckCommandReply_4,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeIdentity",c.func(v_redragonM690ProDecodeIdentity_7,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeLink",c.func(v_redragonM690ProDecodeLink_10,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeStatus",c.func(v_redragonM690ProDecodeStatus_12,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProCheckBlock",c.func(v_redragonM690ProCheckBlock_17,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProIsModelBlock",c.func(v_redragonM690ProIsModelBlock_21,false,None,&[]));
c.define("m_redragon_m690_pro","rgbAt",c.func(v_rgbAt_23,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeConfig",c.func(v_redragonM690ProDecodeConfig_26,false,None,&[]));
c.define("m_redragon_m690_pro","editable",c.func(v_editable_53,false,None,&[]));
c.define("m_redragon_m690_pro","checkStage",c.func(v_checkStage_56,false,None,&[]));
c.define("m_redragon_m690_pro","checkNibble",c.func(v_checkNibble_58,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProNearestDpi",c.func(v_redragonM690ProNearestDpi_62,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithPollingRate",c.func(v_redragonM690ProWithPollingRate_69,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithStageDpi",c.func(v_redragonM690ProWithStageDpi_74,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithActiveStage",c.func(v_redragonM690ProWithActiveStage_82,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithStageColor",c.func(v_redragonM690ProWithStageColor_86,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithLighting",c.func(v_redragonM690ProWithLighting_91,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProEncodeBlockWrite",c.func(v_redragonM690ProEncodeBlockWrite_98,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProEncodeButtonAction",c.func(v_redragonM690ProEncodeButtonAction_103,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeButtonAction",c.func(v_redragonM690ProDecodeButtonAction_116,false,None,&[]));
c.define("m_redragon_m690_pro","slotOffset",c.func(v_slotOffset_136,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProDecodeButtons",c.func(v_redragonM690ProDecodeButtons_138,false,None,&[]));
c.define("m_redragon_m690_pro","redragonM690ProWithButtonAction",c.func(v_redragonM690ProWithButtonAction_144,false,None,&[]));
c.define("m_redragon_m690_pro","hex",c.func(v_hex_153,false,None,&[]));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_VENDOR_ID",D(9610.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_WIRED_PRODUCT_ID",D(46.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_RECEIVER_PRODUCT_ID",D(47.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_WIRED_PRODUCT_ID")?,c.obj(&[(S("name"),S("M690 PRO")),
(S("connection"),S("Wired")),
(S("configCommand"),D(17.0)),
(S("buttonsCommand"),D(18.0)),
(S("verified"),B(true))])]),c.list(&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_RECEIVER_PRODUCT_ID")?,c.obj(&[(S("name"),S("M690 PRO")),
(S("connection"),S("Wireless")),
(S("configCommand"),D(33.0)),
(S("buttonsCommand"),D(34.0)),
(S("verified"),B(true))])])])])?);
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_PRODUCT_IDS",c.list(&{let mut v_v_157=Vec::new();v_v_157.extend(c.items(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_PRODUCTS")?,S("keys"),&[])?)?);v_v_157}));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_USAGE_PAGE",D(65280.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_USAGE",D(1.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_COMMAND_REPORT_ID",D(5.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_COMMAND_LENGTH",D(8.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BLOCK_REPORT_ID",D(8.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BLOCK_LENGTH",D(520.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_EVENT_REPORT_ID",D(7.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_CMD_IDENTIFY",D(1.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_CMD_LINK",D(128.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_CMD_STATUS",D(144.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_DEVICE_ID",S("2945"));
c.define("m_redragon_m690_pro","REDRAGON_M910_KS_DEVICE_ID",S("2876"));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_MODEL_BYTE",D(19.0));
c.define("m_redragon_m690_pro","OFFSET_MODEL",D(9.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_CONFIG_LENGTH",D(154.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BUTTONS_LENGTH",D(88.0));
c.define("m_redragon_m690_pro","WRITE_LENGTH_OFFSET",D(3.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BUTTONS_TRAILER",D(165.0));
c.define("m_redragon_m690_pro","OFFSET_POLLING",D(10.0));
c.define("m_redragon_m690_pro","OFFSET_STAGES",D(11.0));
c.define("m_redragon_m690_pro","OFFSET_STAGE_DPI",D(13.0));
c.define("m_redragon_m690_pro","OFFSET_STAGE_COLORS",D(45.0));
c.define("m_redragon_m690_pro","OFFSET_EFFECT",D(69.0));
c.define("m_redragon_m690_pro","OFFSET_STREAMING",D(70.0));
c.define("m_redragon_m690_pro","OFFSET_STEADY",D(72.0));
c.define("m_redragon_m690_pro","OFFSET_BREATHING",D(76.0));
c.define("m_redragon_m690_pro","OFFSET_STEADY_COLORS",D(102.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_STAGE_COUNT",D(5.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_STEADY_COLOR_SLOTS",D(7.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_DPI_LABELS",c.list(&[D(250.0),D(500.0),D(800.0),D(1000.0),D(1200.0),D(1500.0),D(1750.0),D(2000.0),D(2250.0),D(2400.0),D(2750.0),D(3000.0),D(3200.0),D(3500.0),D(3750.0),D(4000.0),D(4500.0),D(5000.0),D(5500.0),D(6000.0),D(6500.0),D(7000.0),D(7500.0),D(8000.0)]));
c.define("m_redragon_m690_pro","REDRAGON_M910_KS_DPI_LABELS",c.list(&[D(250.0),D(500.0),D(750.0),D(1000.0),D(1200.0),D(1500.0),D(1750.0),D(2000.0),D(2250.0),D(2400.0),D(2750.0),D(3000.0),D(3250.0),D(3500.0),D(3750.0),D(4000.0),D(4500.0),D(5000.0),D(5500.0),D(6000.0),D(6500.0),D(7000.0),D(7500.0),D(8000.0)]));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_POLLING_CODES",c.obj(&[(S("125"),D(1.0)),
(S("250"),D(2.0)),
(S("500"),D(3.0)),
(S("1000"),D(4.0))]));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_EFFECTS",c.obj(&[(S("1"),S("Colorful Streaming")),
(S("2"),S("Steady")),
(S("3"),S("Breathing"))]));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_EFFECT_STREAMING",D(1.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_EFFECT_STEADY",D(2.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_EFFECT_BREATHING",D(3.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_MAX_BRIGHTNESS",D(4.0));
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BUTTONS",c.list(&[c.list(&[S("Left (1)"),D(1.0)]),c.list(&[S("Right (2)"),D(2.0)]),c.list(&[S("Wheel click (3)"),D(3.0)]),c.list(&[S("Forward (4)"),D(5.0)]),c.list(&[S("Back (5)"),D(4.0)]),c.list(&[S("DPI up (6)"),D(6.0)]),c.list(&[S("DPI down (7)"),D(7.0)]),c.list(&[S("Fire (8)"),D(8.0)])]));
c.define("m_redragon_m690_pro","MEDIA_KEYS",c.literal("[[\"Next track\",0,0],[\"Previous track\",0,1],[\"Stop\",0,2],[\"Play/Pause\",0,3],[\"Mute\",0,4],[\"Volume up\",0,6],[\"Volume down\",0,7],[\"Media player\",1,0],[\"File explorer\",1,1],[\"Email\",1,4],[\"Calculator\",1,5],[\"Web search\",2,0],[\"Web home\",2,1],[\"Web back\",2,2],[\"Web forward\",2,3],[\"Web stop\",2,4],[\"Web refresh\",2,5],[\"Web favorites\",2,6]]")?);
c.define("m_redragon_m690_pro","FIXED_ACTIONS",c.literal("[[\"Left click\",[17,1,0,0]],[\"Right click\",[17,2,0,0]],[\"Middle click\",[17,4,0,0]],[\"Back\",[17,8,0,0]],[\"Forward\",[17,16,0,0]],[\"DPI up\",[65,1,0,0]],[\"DPI down\",[65,2,0,0]],[\"Three click\",[49,1,50,3]],[\"Lighting on/off\",[80,2,0,0]],[\"Disabled\",[80,1,0,0]]]")?);
c.define("m_redragon_m690_pro","KEY_TYPE",D(33.0));
c.define("m_redragon_m690_pro","KEYS",c.list(&{let mut v_v_158=Vec::new();v_v_158.extend(c.items(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?)?);v_v_158.extend(c.items(c.load("m_redragon_keys",super::m_redragon_keys::init,"NUMPAD_USAGES")?)?);v_v_158}));
c.define("m_redragon_m690_pro","usageOf",c.func(v_callback_159,false,Some(this),&[]));
c.define("m_redragon_m690_pro","SHORTCUT_ACTIONS",c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"SHORTCUTS")?,S("map"),&[c.func(v_callback_164,false,Some(this),&[])])?);
c.define("m_redragon_m690_pro","KEY_ACTIONS",c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEYS")?,S("map"),&[c.func(v_callback_169,false,Some(this),&[])])?);
c.define("m_redragon_m690_pro","REDRAGON_M690_PRO_BUTTON_OPTIONS",c.list(&{let mut v_v_173=Vec::new();v_v_173.extend(c.items(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"FIXED_ACTIONS")?,S("map"),&[c.func(v_callback_174,false,Some(this),&[])])?)?);v_v_173.extend(c.items(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"MEDIA_KEYS")?,S("map"),&[c.func(v_callback_177,false,Some(this),&[])])?)?);v_v_173.extend(c.items(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"SHORTCUT_ACTIONS")?,S("map"),&[c.func(v_callback_180,false,Some(this),&[])])?)?);v_v_173.extend(c.items(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_ACTIONS")?,S("map"),&[c.func(v_callback_183,false,Some(this),&[])])?)?);v_v_173}));
Ok(U)
}
// redragonM690ProEncodeCommand @ 121
fn v_redragonM690ProEncodeCommand_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
store(&v_command_2,arg(args,0));
{
let v_frame_3=Cell::new(U);
store(&v_frame_3,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_LENGTH")?])?);
let _={let obj=v_frame_3.get();let key=D(0.0);c.set(obj,key,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?)?};
let _={let obj=v_frame_3.get();let key=D(1.0);c.set(obj,key,v_command_2.get())?};
return Ok(v_frame_3.get());
}
Ok(U)
}
// redragonM690ProCheckCommandReply @ 128
fn v_redragonM690ProCheckCommandReply_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_5=Cell::new(U);
let v_command_6=Cell::new(U);
store(&v_reply_5,arg(args,0));
store(&v_command_6,arg(args,1));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_reply_5.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_5.get(),D(0.0))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_5.get(),D(1.0))?,v_command_6.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO answered command 0x"),c.method(v_command_6.get(),S("toString"),&[D(16.0)])?,S(" with "),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"hex")?,U,&[c.method(v_reply_5.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
}
Ok(U)
}
// redragonM690ProDecodeIdentity @ 134
fn v_redragonM690ProDecodeIdentity_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_8=Cell::new(U);
store(&v_reply_8,arg(args,0));
{

let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProCheckCommandReply")?,U,&[v_reply_8.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_IDENTIFY")?])?;
return Ok(c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.method(v_reply_8.get(),S("subarray"),&[D(2.0),D(6.0)])?)?);v_v_9})?);
}
Ok(U)
}
// redragonM690ProDecodeLink @ 139
fn v_redragonM690ProDecodeLink_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_11=Cell::new(U);
store(&v_reply_11,arg(args,0));
{

let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProCheckCommandReply")?,U,&[v_reply_11.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_LINK")?])?;
return Ok(B(c.eq(c.get(v_reply_11.get(),D(2.0))?,D(1.0))));
}
Ok(U)
}
// redragonM690ProDecodeStatus @ 152
fn v_redragonM690ProDecodeStatus_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_13=Cell::new(U);
store(&v_reply_13,arg(args,0));
{
let v_wireless_14=Cell::new(U);
let v_raw_15=Cell::new(U);
let v_charge_16=Cell::new(U);
let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProCheckCommandReply")?,U,&[v_reply_13.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_STATUS")?])?;
store(&v_wireless_14,B(c.eq(D((c.int(c.get(v_reply_13.get(),D(2.0))?)&c.int(D(1.0)))as f64),D(1.0))));
store(&v_raw_15,c.get(v_reply_13.get(),D(3.0))?);
if c.truth(v_wireless_14.get()){return Ok(c.obj(&[(S("wireless"),v_wireless_14.get()),
(S("batteryPercent"),{if c.truth(B(c.cmp(v_raw_15.get(),D(100.0))<=0.0)){v_raw_15.get()}else{Null}}),
(S("charge"),Null),
(S("raw"),v_raw_15.get())]));}
store(&v_charge_16,{if c.truth(B(c.eq(v_raw_15.get(),D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(v_raw_15.get(),D(2.0)))){S("Full")}else{Null}}}});
return Ok(c.obj(&[(S("wireless"),v_wireless_14.get()),
(S("batteryPercent"),{if c.truth(B(c.eq(v_charge_16.get(),S("Full")))){D(100.0)}else{Null}}),
(S("charge"),v_charge_16.get()),
(S("raw"),v_raw_15.get())]));
}
Ok(U)
}
// redragonM690ProCheckBlock @ 165
fn v_redragonM690ProCheckBlock_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_18=Cell::new(U);
let v_command_19=Cell::new(U);
let v_length_20=Cell::new(U);
store(&v_block_18,arg(args,0));
store(&v_command_19,arg(args,1));
store(&v_length_20,arg(args,2));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_block_18.get(),S("length"))?,v_length_20.get())<0.0);if !c.truth(left){B(!c.eq(c.get(v_block_18.get(),D(0.0))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BLOCK_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_block_18.get(),D(1.0))?,v_command_19.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO answered block 0x"),c.method(v_command_19.get(),S("toString"),&[D(16.0)])?,S(" with "),c.get(v_block_18.get(),S("length"))?,S(" bytes starting "),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"hex")?,U,&[c.method(v_block_18.get(),S("subarray"),&[D(0.0),D(8.0)])?])?,S(".")])])?);
}}
if c.truth({let left=B(c.eq(v_length_20.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?));if c.truth(left){B(!c.eq(c.get(v_block_18.get(),D(c.num(v_length_20.get())-c.num(D(2.0))))?,D(165.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Redragon M690 PRO settings block lacks its a5 end marker; not using it.")])?);
}}
}
Ok(U)
}
// redragonM690ProIsModelBlock @ 180
fn v_redragonM690ProIsModelBlock_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_22=Cell::new(U);
store(&v_block_22,arg(args,0));
{

return Ok({let left=B(c.cmp(c.get(v_block_22.get(),S("length"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?)>=0.0);if c.truth(left){B(c.eq(c.get(v_block_22.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_MODEL")?)?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_MODEL_BYTE")?))}else{left}});
}
Ok(U)
}
// rgbAt @ 183
fn v_rgbAt_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_24=Cell::new(U);
let v_offset_25=Cell::new(U);
store(&v_block_24,arg(args,0));
store(&v_offset_25,arg(args,1));
{

return Ok(c.obj(&[(S("r"),c.get(v_block_24.get(),v_offset_25.get())?),
(S("g"),c.get(v_block_24.get(),c.add(v_offset_25.get(),D(1.0)))?),
(S("b"),c.get(v_block_24.get(),c.add(v_offset_25.get(),D(2.0)))?)]));
}
Ok(U)
}
// callback @ 189
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingCode_30=caps[0];
let v_hz_41=Cell::new(U);
store(&v_hz_41,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_POLLING_CODES")?,v_hz_41.get())?,c.val(v_pollingCode_30))))
}
// callback @ 192
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiLabels_28=caps[0];
let v_block_27=caps[1];
let v___43=Cell::new(U);
let v_stage_44=Cell::new(U);
store(&v___43,arg(args,0));
store(&v_stage_44,arg(args,1));
Ok({let left=c.get(c.val(v_dpiLabels_28),D(c.num(c.get(c.val(v_block_27),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGE_DPI")?,D(c.num(D(2.0))*c.num(v_stage_44.get()))))?)-c.num(D(1.0))))?;if left.nil(){Null}else{left}})
}
// callback @ 193
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_27=caps[0];
let v___46=Cell::new(U);
let v_stage_47=Cell::new(U);
store(&v___46,arg(args,0));
store(&v_stage_47,arg(args,1));
Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"rgbAt")?,U,&[c.val(v_block_27),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGE_COLORS")?,D(c.num(D(3.0))*c.num(v_stage_47.get())))])?)
}
// callback @ 194
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_49=Cell::new(U);
store(&v_byte_49,arg(args,0));
Ok(c.obj(&[(S("brightness"),D((c.int(v_byte_49.get())>>(c.int(D(4.0))&31))as f64)),
(S("low"),D((c.int(v_byte_49.get())&c.int(D(15.0)))as f64))]))
}
// callback @ 210
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_27=caps[0];
let v___51=Cell::new(U);
let v_slot_52=Cell::new(U);
store(&v___51,arg(args,0));
store(&v_slot_52,arg(args,1));
Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"rgbAt")?,U,&[c.val(v_block_27),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STEADY_COLORS")?,D(c.num(D(3.0))*c.num(v_slot_52.get())))])?)
}
// redragonM690ProDecodeConfig @ 187
fn v_redragonM690ProDecodeConfig_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_27=c.slot(U);
let v_dpiLabels_28=c.slot(U);
c.assign(v_block_27,arg(args,0));
let v_v_29=arg(args,1);c.assign(v_dpiLabels_28,if v_v_29.undef(){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_DPI_LABELS")?}else{v_v_29});
{
let v_pollingCode_30=c.slot(U);
let v_pollingHz_31=Cell::new(U);
let v_stageCount_32=Cell::new(U);
let v_activeStage_33=Cell::new(U);
let v_stages_34=Cell::new(U);
let v_stageColors_35=Cell::new(U);
let v_nibbles_36=Cell::new(U);
let v_streaming_37=Cell::new(U);
let v_steady_38=Cell::new(U);
let v_breathing_39=Cell::new(U);
c.assign(v_pollingCode_30,D((c.int(c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_POLLING")?)?)&c.int(D(15.0)))as f64));
store(&v_pollingHz_31,{let left=c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_POLLING_RATES")?,S("find"),&[c.func(v_callback_40,false,Some(this),&[v_pollingCode_30])])?;if left.nil(){Null}else{left}});
store(&v_stageCount_32,D((c.int(c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGES")?)?)&c.int(D(15.0)))as f64));
store(&v_activeStage_33,D(c.num(D((c.int(c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGES")?)?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0))));
store(&v_stages_34,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STAGE_COUNT")?)]),c.func(v_callback_42,false,Some(this),&[v_dpiLabels_28,v_block_27])])?);
store(&v_stageColors_35,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STAGE_COUNT")?)]),c.func(v_callback_45,false,Some(this),&[v_block_27])])?);
store(&v_nibbles_36,c.func(v_callback_48,false,Some(this),&[]));
store(&v_streaming_37,c.call(v_nibbles_36.get(),U,&[c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STREAMING")?)?])?);
store(&v_steady_38,c.call(v_nibbles_36.get(),U,&[c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STEADY")?)?])?);
store(&v_breathing_39,c.call(v_nibbles_36.get(),U,&[c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_BREATHING")?)?])?);
return Ok(c.obj(&[(S("pollingHz"),v_pollingHz_31.get()),
(S("stageCount"),v_stageCount_32.get()),
(S("activeStage"),v_activeStage_33.get()),
(S("disabledStages"),c.get(c.val(v_block_27),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGES")?,D(1.0)))?),
(S("stages"),v_stages_34.get()),
(S("stageColors"),v_stageColors_35.get()),
(S("lighting"),c.obj(&[(S("effect"),c.get(c.val(v_block_27),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_EFFECT")?)?),
(S("streaming"),c.obj(&[(S("brightness"),c.get(v_streaming_37.get(),S("brightness"))?),
(S("speed"),c.get(v_streaming_37.get(),S("low"))?)])),
(S("steady"),c.obj(&[(S("brightness"),c.get(v_steady_38.get(),S("brightness"))?),
(S("slot"),c.get(v_steady_38.get(),S("low"))?)])),
(S("breathing"),c.obj(&[(S("brightness"),c.get(v_breathing_39.get(),S("brightness"))?),
(S("speed"),c.get(v_breathing_39.get(),S("low"))?)])),
(S("steadyColors"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STEADY_COLOR_SLOTS")?)]),c.func(v_callback_50,false,Some(this),&[v_block_27])])?)]))]));
}
Ok(U)
}
// editable @ 214
fn v_editable_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_54=Cell::new(U);
let v_length_55=Cell::new(U);
store(&v_block_54,arg(args,0));
store(&v_length_55,arg(args,1));
{

return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(v_block_54.get(),S("subarray"),&[D(0.0),v_length_55.get()])?])?);
}
Ok(U)
}
// checkStage @ 217
fn v_checkStage_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_57=Cell::new(U);
store(&v_stage_57,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_57.get()])?));if !c.truth(left){B(c.cmp(v_stage_57.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_57.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO DPI stage "),v_stage_57.get(),S(" is outside 0-"),D(c.num(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// checkNibble @ 222
fn v_checkNibble_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_59=Cell::new(U);
let v_value_60=Cell::new(U);
let v_max_61=Cell::new(U);
store(&v_name_59,arg(args,0));
store(&v_value_60,arg(args,1));
store(&v_max_61,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_60.get()])?));if !c.truth(left){B(c.cmp(v_value_60.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_60.get(),v_max_61.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO "),v_name_59.get(),S(" "),v_value_60.get(),S(" is outside 0-"),v_max_61.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 231
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_63=caps[0];
let v_best_67=Cell::new(U);
let v_label_68=Cell::new(U);
store(&v_best_67,arg(args,0));
store(&v_label_68,arg(args,1));
Ok({if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_label_68.get())-c.num(c.val(v_dpi_63)))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_best_67.get())-c.num(c.val(v_dpi_63)))])?)<0.0)){v_label_68.get()}else{v_best_67.get()}})
}
// redragonM690ProNearestDpi @ 228
fn v_redragonM690ProNearestDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_63=c.slot(U);
let v_dpiLabels_64=Cell::new(U);
c.assign(v_dpi_63,arg(args,0));
let v_v_65=arg(args,1);store(&v_dpiLabels_64,if v_v_65.undef(){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_DPI_LABELS")?}else{v_v_65});
{

if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.val(v_dpi_63)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO DPI "),c.val(v_dpi_63),S(" is not a number.")])])?);}
return Ok(c.method(v_dpiLabels_64.get(),S("reduce"),&[c.func(v_callback_66,false,Some(this),&[v_dpi_63])])?);
}
Ok(U)
}
// redragonM690ProWithPollingRate @ 234
fn v_redragonM690ProWithPollingRate_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_70=Cell::new(U);
let v_hz_71=Cell::new(U);
store(&v_block_70,arg(args,0));
store(&v_hz_71,arg(args,1));
{
let v_code_72=Cell::new(U);
let v_next_73=Cell::new(U);
store(&v_code_72,c.get(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_POLLING_CODES")?,v_hz_71.get())?);
if c.truth(B(c.eq(v_code_72.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO polling rate "),v_hz_71.get(),S(" Hz is not one of "),c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_next_73,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_70.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?);
let _={let obj=v_next_73.get();let key=c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_POLLING")?;c.set(obj,key,D((c.int(D((c.int(c.get(v_next_73.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_POLLING")?)?)&c.int(D(240.0)))as f64))|c.int(v_code_72.get()))as f64))?};
return Ok(v_next_73.get());
}
Ok(U)
}
// redragonM690ProWithStageDpi @ 244
fn v_redragonM690ProWithStageDpi_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_75=Cell::new(U);
let v_stage_76=Cell::new(U);
let v_dpi_77=Cell::new(U);
let v_dpiLabels_78=Cell::new(U);
store(&v_block_75,arg(args,0));
store(&v_stage_76,arg(args,1));
store(&v_dpi_77,arg(args,2));
let v_v_79=arg(args,3);store(&v_dpiLabels_78,if v_v_79.undef(){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_DPI_LABELS")?}else{v_v_79});
{
let v_index_80=Cell::new(U);
let v_next_81=Cell::new(U);
let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"checkStage")?,U,&[v_stage_76.get()])?;
store(&v_index_80,c.method(v_dpiLabels_78.get(),S("indexOf"),&[v_dpi_77.get()])?);
if c.truth(B(c.cmp(v_index_80.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO DPI "),v_dpi_77.get(),S(" is not one of the vendor app's values.")])])?);}
store(&v_next_81,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_75.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?);
let _={let obj=v_next_81.get();let key=c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGE_DPI")?,D(c.num(D(2.0))*c.num(v_stage_76.get())));c.set(obj,key,c.add(v_index_80.get(),D(1.0)))?};
return Ok(v_next_81.get());
}
Ok(U)
}
// redragonM690ProWithActiveStage @ 254
fn v_redragonM690ProWithActiveStage_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_83=Cell::new(U);
let v_stage_84=Cell::new(U);
store(&v_block_83,arg(args,0));
store(&v_stage_84,arg(args,1));
{
let v_next_85=Cell::new(U);
let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"checkStage")?,U,&[v_stage_84.get()])?;
store(&v_next_85,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_83.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?);
let _={let obj=v_next_85.get();let key=c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGES")?;c.set(obj,key,D((c.int(D((c.int(c.add(v_stage_84.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_next_85.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGES")?)?)&c.int(D(15.0)))as f64)))as f64))?};
return Ok(v_next_85.get());
}
Ok(U)
}
// redragonM690ProWithStageColor @ 261
fn v_redragonM690ProWithStageColor_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_87=Cell::new(U);
let v_stage_88=Cell::new(U);
let v_rgb_89=Cell::new(U);
store(&v_block_87,arg(args,0));
store(&v_stage_88,arg(args,1));
store(&v_rgb_89,arg(args,2));
{
let v_next_90=Cell::new(U);
let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"checkStage")?,U,&[v_stage_88.get()])?;
store(&v_next_90,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_87.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?);
let _=c.method(v_next_90.get(),S("set"),&[c.list(&[c.get(v_rgb_89.get(),S("r"))?,c.get(v_rgb_89.get(),S("g"))?,c.get(v_rgb_89.get(),S("b"))?]),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STAGE_COLORS")?,D(c.num(D(3.0))*c.num(v_stage_88.get())))])?;
return Ok(v_next_90.get());
}
Ok(U)
}
// redragonM690ProWithLighting @ 271
fn v_redragonM690ProWithLighting_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_92=Cell::new(U);
let v_change_93=Cell::new(U);
store(&v_block_92,arg(args,0));
store(&v_change_93,arg(args,1));
{
let v_next_94=Cell::new(U);
let v_offset_95=Cell::new(U);
let v_brightness_96=Cell::new(U);
let v_low_97=Cell::new(U);
store(&v_next_94,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_92.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?);
store(&v_offset_95,{if c.truth(B(c.eq(c.get(v_change_93.get(),S("effect"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STREAMING")?))){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STREAMING")?}else{{if c.truth(B(c.eq(c.get(v_change_93.get(),S("effect"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?))){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STEADY")?}else{{if c.truth(B(c.eq(c.get(v_change_93.get(),S("effect"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_BREATHING")?))){c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_BREATHING")?}else{Null}}}}}});
if c.truth(B(c.eq(v_offset_95.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO lighting effect "),c.get(v_change_93.get(),S("effect"))?,S(" cannot be written.")])])?);}
store(&v_brightness_96,D((c.int(c.get(v_next_94.get(),v_offset_95.get())?)>>(c.int(D(4.0))&31))as f64));
store(&v_low_97,D((c.int(c.get(v_next_94.get(),v_offset_95.get())?)&c.int(D(15.0)))as f64));
if c.truth(B(!c.eq(c.get(v_change_93.get(),S("brightness"))?,U))){{

let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"checkNibble")?,U,&[S("brightness"),c.get(v_change_93.get(),S("brightness"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_MAX_BRIGHTNESS")?])?;
let _={store(&v_brightness_96,c.get(v_change_93.get(),S("brightness"))?)};
}}
if c.truth(B(!c.eq(c.get(v_change_93.get(),S("speed"))?,U))){{

if c.truth(B(c.eq(c.get(v_change_93.get(),S("effect"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?))){return Err(c.new_(c.global("Error"),&[S("Redragon M690 PRO Steady lighting has no speed.")])?);}
let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"checkNibble")?,U,&[S("lighting speed"),c.get(v_change_93.get(),S("speed"))?,D(15.0)])?;
let _={store(&v_low_97,c.get(v_change_93.get(),S("speed"))?)};
}}
if c.truth(B(!c.eq(c.get(v_change_93.get(),S("color"))?,U))){{

if c.truth(B(!c.eq(c.get(v_change_93.get(),S("effect"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?))){return Err(c.new_(c.global("Error"),&[S("Only Steady lighting takes a colour on the Redragon M690 PRO.")])?);}
if c.truth(B(c.cmp(v_low_97.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STEADY_COLOR_SLOTS")?)>=0.0)){let _={store(&v_low_97,D(0.0))};}
let _=c.method(v_next_94.get(),S("set"),&[c.list(&[c.get(c.get(v_change_93.get(),S("color"))?,S("r"))?,c.get(c.get(v_change_93.get(),S("color"))?,S("g"))?,c.get(c.get(v_change_93.get(),S("color"))?,S("b"))?]),c.add(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_STEADY_COLORS")?,D(c.num(D(3.0))*c.num(v_low_97.get())))])?;
}}
let _={let obj=v_next_94.get();let key=c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"OFFSET_EFFECT")?;c.set(obj,key,c.get(v_change_93.get(),S("effect"))?)?};
let _={let obj=v_next_94.get();let key=v_offset_95.get();c.set(obj,key,D((c.int(D((c.int(v_brightness_96.get())<<(c.int(D(4.0))&31))as f64))|c.int(v_low_97.get()))as f64))?};
return Ok(v_next_94.get());
}
Ok(U)
}
// redragonM690ProEncodeBlockWrite @ 307
fn v_redragonM690ProEncodeBlockWrite_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_99=Cell::new(U);
let v_length_100=Cell::new(U);
let v_trailer_101=Cell::new(U);
store(&v_block_99,arg(args,0));
store(&v_length_100,arg(args,1));
store(&v_trailer_101,arg(args,2));
{
let v_frame_102=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_block_99.get(),S("length"))?,v_length_100.get())<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO block is "),c.get(v_block_99.get(),S("length"))?,S(" bytes; expected "),v_length_100.get(),S(".")])])?);}
store(&v_frame_102,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BLOCK_LENGTH")?])?);
let _=c.method(v_frame_102.get(),S("set"),&[c.method(v_block_99.get(),S("subarray"),&[D(0.0),v_length_100.get()])?])?;
let _={let obj=v_frame_102.get();let key=c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"WRITE_LENGTH_OFFSET")?;c.set(obj,key,D(c.num(v_length_100.get())-c.num(D(8.0))))?};
if c.truth(B(!c.eq(v_trailer_101.get(),U))){let _={let obj=v_frame_102.get();let key=v_length_100.get();c.set(obj,key,v_trailer_101.get())?};}
return Ok(v_frame_102.get());
}
Ok(U)
}
// callback @ 376
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_104=caps[0];
let v_name_108=Cell::new(U);
let v_v_109=arg(args,0);store(&v_name_108,c.get(v_v_109,D(0.0))?);
Ok(B(c.eq(v_name_108.get(),c.val(v_action_104))))
}
// callback @ 379
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_104=caps[0];
let v_name_113=Cell::new(U);
let v_v_114=arg(args,0);store(&v_name_113,c.get(v_v_114,D(0.0))?);
Ok(B(c.eq(v_name_113.get(),c.val(v_action_104))))
}
// redragonM690ProEncodeButtonAction @ 375
fn v_redragonM690ProEncodeButtonAction_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_104=c.slot(U);
c.assign(v_action_104,arg(args,0));
{
let v_fixed_105=Cell::new(U);
let v_media_106=Cell::new(U);
store(&v_fixed_105,c.method(c.list(&{let mut v_v_110=Vec::new();v_v_110.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"FIXED_ACTIONS")?)?);v_v_110.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"SHORTCUT_ACTIONS")?)?);v_v_110.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_ACTIONS")?)?);v_v_110}),S("find"),&[c.func(v_callback_107,false,Some(this),&[v_action_104])])?);
if c.truth(v_fixed_105.get()){return Ok(c.list(&{let mut v_v_111=Vec::new();v_v_111.extend(c.items(c.get(v_fixed_105.get(),D(1.0))?)?);v_v_111}));}
store(&v_media_106,c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"MEDIA_KEYS")?,S("find"),&[c.func(v_callback_112,false,Some(this),&[v_action_104])])?);
if c.truth(v_media_106.get()){{
let v_bytes_115=Cell::new(U);
store(&v_bytes_115,c.list(&[D(34.0),D(0.0),D(0.0),D(0.0)]));
let _={let obj=v_bytes_115.get();let key=c.add(D(1.0),c.get(v_media_106.get(),D(1.0))?);c.set(obj,key,D((c.int(D(1.0))<<(c.int(c.get(v_media_106.get(),D(2.0))?)&31))as f64))?};
return Ok(v_bytes_115.get());
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO has no button action \""),c.val(v_action_104),S("\".")])])?);
}
Ok(U)
}
// callback @ 390
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_118=caps[0];
let v_byte_124=Cell::new(U);
let v_index_125=Cell::new(U);
store(&v_byte_124,arg(args,0));
store(&v_index_125,arg(args,1));
Ok(B(c.eq(v_byte_124.get(),c.get(c.val(v_bytes_118),v_index_125.get())?)))
}
// callback @ 390
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_118=caps[0];
let v_value_121=Cell::new(U);
let v_v_122=arg(args,0);store(&v_value_121,c.get(v_v_122,D(1.0))?);
Ok(c.method(v_value_121.get(),S("every"),&[c.func(v_callback_123,false,Some(this),&[v_bytes_118])])?)
}
// callback @ 399
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_byte_130=caps[0];
let v_bit_131=caps[1];
let v_value_134=Cell::new(U);
let v_index_135=Cell::new(U);
store(&v_value_134,arg(args,0));
store(&v_index_135,arg(args,1));
Ok(B(c.eq(v_value_134.get(),{if c.truth(B(c.eq(v_index_135.get(),c.val(v_byte_130)))){D((c.int(D(1.0))<<(c.int(c.val(v_bit_131))&31))as f64)}else{D(0.0)}})))
}
// callback @ 399
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_118=caps[0];
let v_byte_130=c.slot(U);
let v_bit_131=c.slot(U);
let v_v_132=arg(args,0);c.assign(v_byte_130,c.get(v_v_132,D(1.0))?);c.assign(v_bit_131,c.get(v_v_132,D(2.0))?);
Ok(c.method(c.method(c.val(v_bytes_118),S("slice"),&[D(1.0)])?,S("every"),&[c.func(v_callback_133,false,Some(this),&[v_byte_130,v_bit_131])])?)
}
// redragonM690ProDecodeButtonAction @ 388
fn v_redragonM690ProDecodeButtonAction_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_117=Cell::new(U);
store(&v_slot_117,arg(args,0));
{
let v_bytes_118=c.slot(U);
let v_fixed_119=Cell::new(U);
c.assign(v_bytes_118,c.method(c.method(c.global("Array"),S("from"),&[v_slot_117.get()])?,S("slice"),&[D(0.0),D(4.0)])?);
store(&v_fixed_119,c.method(c.list(&{let mut v_v_126=Vec::new();v_v_126.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"FIXED_ACTIONS")?)?);v_v_126.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"SHORTCUT_ACTIONS")?)?);v_v_126.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_ACTIONS")?)?);v_v_126}),S("find"),&[c.func(v_callback_120,false,Some(this),&[v_bytes_118])])?);
if c.truth(v_fixed_119.get()){return Ok(c.get(v_fixed_119.get(),D(0.0))?);}
if c.truth({let left=B(c.eq(c.get(c.val(v_bytes_118),D(0.0))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_TYPE")?));if c.truth(left){B(c.eq(c.get(c.val(v_bytes_118),D(3.0))?,D(0.0)))}else{left}}){{
let v_combination_127=Cell::new(U);
store(&v_combination_127,c.call(c.load("m_redragon_keys",super::m_redragon_keys::init,"keyName")?,U,&[c.get(c.val(v_bytes_118),D(1.0))?,c.get(c.val(v_bytes_118),D(2.0))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEYS")?])?);
if c.truth(v_combination_127.get()){return Ok(c.concat(&[S("Keys "),v_combination_127.get(),S("")]));}
}}
if c.truth(B(c.eq(c.get(c.val(v_bytes_118),D(0.0))?,D(34.0)))){{
let v_media_128=Cell::new(U);
store(&v_media_128,c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"MEDIA_KEYS")?,S("find"),&[c.func(v_callback_129,false,Some(this),&[v_bytes_118])])?);
if c.truth(v_media_128.get()){return Ok(c.get(v_media_128.get(),D(0.0))?);}
}}
if c.truth(B(c.eq(c.get(c.val(v_bytes_118),D(0.0))?,D(112.0)))){return Ok(c.concat(&[S("Macro "),c.get(c.val(v_bytes_118),D(1.0))?,S("")]));}
return Ok(c.concat(&[S("Custom ("),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"hex")?,U,&[c.val(v_bytes_118)])?,S(")")]));
}
Ok(U)
}
// slotOffset @ 407
fn v_slotOffset_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_137=Cell::new(U);
store(&v_slot_137,arg(args,0));
{

return Ok(c.add(D(8.0),D(c.num(D(4.0))*c.num(D(c.num(v_slot_137.get())-c.num(D(1.0)))))));
}
Ok(U)
}
// callback @ 412
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_139=caps[0];
let v_name_141=Cell::new(U);
let v_slot_142=Cell::new(U);
let v_v_143=arg(args,0);store(&v_name_141,c.get(v_v_143,D(0.0))?);store(&v_slot_142,c.get(v_v_143,D(1.0))?);
Ok(c.list(&[v_name_141.get(),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeButtonAction")?,U,&[c.method(c.val(v_block_139),S("subarray"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"slotOffset")?,U,&[v_slot_142.get()])?,c.add(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"slotOffset")?,U,&[v_slot_142.get()])?,D(4.0))])?])?]))
}
// redragonM690ProDecodeButtons @ 411
fn v_redragonM690ProDecodeButtons_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_139=c.slot(U);
c.assign(v_block_139,arg(args,0));
{

return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS")?,S("map"),&[c.func(v_callback_140,false,Some(this),&[v_block_139])])?])?);
}
Ok(U)
}
// callback @ 416
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_146=caps[0];
let v_name_151=Cell::new(U);
let v_v_152=arg(args,0);store(&v_name_151,c.get(v_v_152,D(0.0))?);
Ok(B(c.eq(v_name_151.get(),c.val(v_button_146))))
}
// redragonM690ProWithButtonAction @ 415
fn v_redragonM690ProWithButtonAction_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_145=Cell::new(U);
let v_button_146=c.slot(U);
let v_action_147=Cell::new(U);
store(&v_block_145,arg(args,0));
c.assign(v_button_146,arg(args,1));
store(&v_action_147,arg(args,2));
{
let v_entry_148=Cell::new(U);
let v_next_149=Cell::new(U);
store(&v_entry_148,c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS")?,S("find"),&[c.func(v_callback_150,false,Some(this),&[v_button_146])])?);
if c.truth(B(!c.truth(v_entry_148.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO has no button named \""),c.val(v_button_146),S("\".")])])?);}
store(&v_next_149,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"editable")?,U,&[v_block_145.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS_LENGTH")?])?);
let _=c.method(v_next_149.get(),S("set"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeButtonAction")?,U,&[v_action_147.get()])?,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"slotOffset")?,U,&[c.get(v_entry_148.get(),D(1.0))?])?])?;
return Ok(v_next_149.get());
}
Ok(U)
}
// callback @ 424
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_156=Cell::new(U);
store(&v_byte_156,arg(args,0));
Ok(c.method(c.method(v_byte_156.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// hex @ 423
fn v_hex_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_154=Cell::new(U);
store(&v_bytes_154,arg(args,0));
{

return Ok(c.method(c.method(c.global("Array"),S("from"),&[v_bytes_154.get(),c.func(v_callback_155,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
}
Ok(U)
}
// callback @ 365
fn v_callback_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_160=caps[0];
let v_name_162=Cell::new(U);
let v_v_163=arg(args,0);store(&v_name_162,c.get(v_v_163,D(0.0))?);
Ok(B(c.eq(v_name_162.get(),c.val(v_key_160))))
}
// callback @ 365
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_160=c.slot(U);
c.assign(v_key_160,arg(args,0));
Ok(c.get(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEYS")?,S("find"),&[c.func(v_callback_161,false,Some(this),&[v_key_160])])?,D(1.0))?)
}
// callback @ 366
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_165=Cell::new(U);
let v_modifiers_166=Cell::new(U);
let v_key_167=Cell::new(U);
let v_v_168=arg(args,0);store(&v_name_165,c.get(v_v_168,D(0.0))?);store(&v_modifiers_166,c.get(v_v_168,D(1.0))?);store(&v_key_167,c.get(v_v_168,D(2.0))?);
Ok(c.list(&[c.concat(&[S(""),v_name_165.get(),S(" ("),c.call(c.load("m_redragon_keys",super::m_redragon_keys::init,"keyName")?,U,&[v_modifiers_166.get(),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"usageOf")?,U,&[v_key_167.get()])?])?,S(")")]),c.list(&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_TYPE")?,v_modifiers_166.get(),c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"usageOf")?,U,&[v_key_167.get()])?,D(0.0)])]))
}
// callback @ 367
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_170=Cell::new(U);
let v_usage_171=Cell::new(U);
let v_v_172=arg(args,0);store(&v_name_170,c.get(v_v_172,D(0.0))?);store(&v_usage_171,c.get(v_v_172,D(1.0))?);
Ok(c.list(&[c.concat(&[S("Key "),v_name_170.get(),S("")]),c.list(&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"KEY_TYPE")?,D(0.0),v_usage_171.get(),D(0.0)])]))
}
// callback @ 370
fn v_callback_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_175=Cell::new(U);
let v_v_176=arg(args,0);store(&v_name_175,c.get(v_v_176,D(0.0))?);
Ok(v_name_175.get())
}
// callback @ 371
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_178=Cell::new(U);
let v_v_179=arg(args,0);store(&v_name_178,c.get(v_v_179,D(0.0))?);
Ok(v_name_178.get())
}
// callback @ 372
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_181=Cell::new(U);
let v_v_182=arg(args,0);store(&v_name_181,c.get(v_v_182,D(0.0))?);
Ok(v_name_181.get())
}
// callback @ 373
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_184=Cell::new(U);
let v_v_185=arg(args,0);store(&v_name_184,c.get(v_v_185,D(0.0))?);
Ok(v_name_184.get())
}
