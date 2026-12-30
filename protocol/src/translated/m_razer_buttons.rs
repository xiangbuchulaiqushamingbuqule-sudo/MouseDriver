// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// razer/buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_razer_buttons","layoutEntry",c.func(v_layoutEntry_1,false,None,&[]));
c.define("m_razer_buttons","razerEncodeAction",c.func(v_razerEncodeAction_4,false,None,&[]));
c.define("m_razer_buttons","razerDecodeAction",c.func(v_razerDecodeAction_15,false,None,&[]));
c.define("m_razer_buttons","formatExtendedKeyChord",c.func(v_formatExtendedKeyChord_28,false,None,&[]));
c.define("m_razer_buttons","razerFormatAction",c.func(v_razerFormatAction_33,false,None,&[]));
c.define("m_razer_buttons","razerBuildButtonReadCommand",c.func(v_razerBuildButtonReadCommand_43,false,None,&[]));
c.define("m_razer_buttons","razerBuildButtonWriteCommand",c.func(v_razerBuildButtonWriteCommand_49,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollModeCommand",c.func(v_razerReadScrollModeCommand_59,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollModeCommand",c.func(v_razerSetScrollModeCommand_60,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollModeV2Command",c.func(v_razerReadScrollModeV2Command_63,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollModeV2Command",c.func(v_razerSetScrollModeV2Command_64,false,None,&[]));
c.define("m_razer_buttons","decodeRazerScrollMode",c.func(v_decodeRazerScrollMode_67,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollAccelerationCommand",c.func(v_razerReadScrollAccelerationCommand_70,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollAccelerationCommand",c.func(v_razerSetScrollAccelerationCommand_73,false,None,&[]));
c.define("m_razer_buttons","decodeRazerScrollAcceleration",c.func(v_decodeRazerScrollAcceleration_77,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollSmartReelCommand",c.func(v_razerReadScrollSmartReelCommand_79,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollSmartReelCommand",c.func(v_razerSetScrollSmartReelCommand_82,false,None,&[]));
c.define("m_razer_buttons","decodeRazerScrollSmartReel",c.func(v_decodeRazerScrollSmartReel_86,false,None,&[]));
c.define("m_razer_buttons","encodeRazerScrollLevel",c.func(v_encodeRazerScrollLevel_88,false,None,&[]));
c.define("m_razer_buttons","decodeRazerScrollLevel",c.func(v_decodeRazerScrollLevel_91,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollAccelerationLevelCommand",c.func(v_razerReadScrollAccelerationLevelCommand_94,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollAccelerationLevelCommand",c.func(v_razerSetScrollAccelerationLevelCommand_97,false,None,&[]));
c.define("m_razer_buttons","razerReadScrollSmartReelLevelCommand",c.func(v_razerReadScrollSmartReelLevelCommand_101,false,None,&[]));
c.define("m_razer_buttons","razerSetScrollSmartReelLevelCommand",c.func(v_razerSetScrollSmartReelLevelCommand_104,false,None,&[]));
c.define("m_razer_buttons","decodeRazerActiveProfile",c.func(v_decodeRazerActiveProfile_108,false,None,&[]));
c.define("m_razer_buttons","decodeRazerProfileList",c.func(v_decodeRazerProfileList_111,false,None,&[]));
c.define("m_razer_buttons","razerEncodeMacroOperations",c.func(v_razerEncodeMacroOperations_120,false,None,&[]));
c.define("m_razer_buttons","razerDecodeMacroOperations",c.func(v_razerDecodeMacroOperations_126,false,None,&[]));
c.define("m_razer_buttons","RAZER_PHYSICAL_BUTTON_ID",c.literal("{\"leftClick\":1,\"rightClick\":2,\"middleClick\":3,\"back\":4,\"forward\":5,\"wheelUp\":9,\"wheelDown\":10,\"topButton1\":11,\"topButton2\":12,\"profileButton\":14,\"sniperClutch\":15,\"tiltLeft\":52,\"tiltRight\":53,\"multiFunctionTrigger\":57,\"side1\":64,\"side2\":65,\"side3\":66,\"side4\":67,\"side5\":68,\"side6\":69,\"side7\":70,\"side8\":71,\"side9\":72,\"side10\":73,\"side11\":74,\"side12\":75,\"dpiLower\":96,\"dpiUpper\":106,\"sideButton3\":128}")?);
c.define("m_razer_buttons","RAZER_PHYSICAL_BUTTON_LABELS",c.literal("{\"1\":\"Left Click\",\"2\":\"Right Click\",\"3\":\"Middle Click\",\"4\":\"Back (Mouse 4)\",\"5\":\"Forward (Mouse 5)\",\"9\":\"Scroll Up\",\"10\":\"Scroll Down\",\"11\":\"Top Button 1\",\"12\":\"Top Button 2\",\"14\":\"Profile Button\",\"15\":\"Sniper / Clutch Button\",\"52\":\"Wheel Tilt Left\",\"53\":\"Wheel Tilt Right\",\"57\":\"Multi-Function Trigger (Thumb Clutch)\",\"64\":\"Side Button 1\",\"65\":\"Side Button 2\",\"66\":\"Side Button 3\",\"67\":\"Side Button 4\",\"68\":\"Side Button 5\",\"69\":\"Side Button 6\",\"70\":\"Side Button 7\",\"71\":\"Side Button 8\",\"72\":\"Side Button 9\",\"73\":\"Side Button 10\",\"74\":\"Side Button 11\",\"75\":\"Side Button 12\",\"96\":\"DPI Button\",\"106\":\"Scroll Mode / Upper DPI Button\",\"128\":\"Side Button 3 (AI Prompt)\"}")?);
c.define("m_razer_buttons","RAZER_BUTTON_LAYOUTS",c.obj(&[(S("standard5"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("back")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("forward")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiLower")])?])),
(S("standard6"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("back")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("forward")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiLower")])?])),
(S("basiliskV3"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("back")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("forward")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltLeft")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltRight")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("sniperClutch")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiLower")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiUpper")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("profileButton")])?])),
(S("basiliskV4Pro"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltLeft")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltRight")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("back")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("forward")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("sideButton3")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("multiFunctionTrigger")])?,c.obj(&[(S("id"),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_ID")?,S("profileButton"))?),
(S("key"),S("profileButton")),
(S("label"),S("M1 Edge Button"))]),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiLower")])?,c.obj(&[(S("id"),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_ID")?,S("dpiUpper"))?),
(S("key"),S("dpiUpper")),
(S("label"),S("Scroll Mode Button"))])])),
(S("basilisk"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("back")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("forward")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltLeft")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltRight")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("sniperClutch")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiLower")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("dpiUpper")])?])),
(S("naga12"),c.list(&[c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("leftClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("middleClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("rightClick")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelUp")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("wheelDown")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltLeft")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("tiltRight")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("topButton1")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("topButton2")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side1")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side2")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side3")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side4")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side5")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side6")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side7")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side8")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side9")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side10")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side11")])?,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"layoutEntry")?,U,&[S("side12")])?]))]));
c.define("m_razer_buttons","RAZER_ACTION_TYPE",c.literal("{\"disabled\":0,\"mouse\":1,\"keyboard\":2,\"macroFixed\":3,\"macroHold\":4,\"macroToggle\":5,\"dpi\":6,\"profile\":7,\"systemPower\":9,\"consumer\":10,\"mouseDoubleClick\":11,\"hypershift\":12,\"keyboardTurbo\":13,\"mouseTurbo\":14,\"macroSequence\":15,\"scrollModeSwitch\":18}")?);
c.define("m_razer_buttons","RAZER_MOUSE_ACTION_BUTTON",c.obj(&[(S("leftClick"),D(1.0)),
(S("rightClick"),D(2.0)),
(S("middleClick"),D(3.0)),
(S("back"),D(4.0)),
(S("forward"),D(5.0)),
(S("scrollUp"),D(9.0)),
(S("scrollDown"),D(10.0)),
(S("tiltLeft"),D(104.0)),
(S("tiltRight"),D(105.0))]));
c.define("m_razer_buttons","RAZER_MOUSE_ACTION_LABELS",c.obj(&[(S("1"),S("Left Click")),
(S("2"),S("Right Click")),
(S("3"),S("Middle Click")),
(S("4"),S("Mouse Button 4")),
(S("5"),S("Mouse Button 5")),
(S("9"),S("Scroll Up")),
(S("10"),S("Scroll Down")),
(S("104"),S("Tilt Left")),
(S("105"),S("Tilt Right"))]));
c.define("m_razer_buttons","RAZER_EXTENDED_KEY_MODIFIERS",c.obj(&[(S("leftCtrl"),D(1.0)),
(S("leftShift"),D(2.0)),
(S("leftAlt"),D(4.0)),
(S("leftMeta"),D(8.0)),
(S("rightCtrl"),D(16.0)),
(S("rightShift"),D(32.0)),
(S("rightAlt"),D(64.0)),
(S("rightMeta"),D(128.0))]));
c.define("m_razer_buttons","RAZER_SYSTEM_POWER_ACTION",c.obj(&[(S("powerDown"),D(1.0)),
(S("sleep"),D(2.0)),
(S("wakeUp"),D(4.0))]));
c.define("m_razer_buttons","RAZER_DPI_SUB_OP",c.obj(&[(S("up"),D(1.0)),
(S("down"),D(2.0)),
(S("stageOrClutch"),D(3.0)),
(S("cycleUp"),D(6.0)),
(S("cycleDown"),D(7.0))]));
c.define("m_razer_buttons","RAZER_PROFILE_SUB_OP",c.obj(&[(S("next"),D(1.0)),
(S("previous"),D(2.0)),
(S("specific"),D(3.0)),
(S("cycleNext"),D(4.0)),
(S("cyclePrevious"),D(5.0))]));
c.define("m_razer_buttons","RAZER_CONSUMER_LABELS",c.literal("{\"181\":\"Next Track\",\"182\":\"Previous Track\",\"183\":\"Stop\",\"205\":\"Play/Pause\",\"226\":\"Mute\",\"233\":\"Volume Up\",\"234\":\"Volume Down\",\"394\":\"Email\",\"402\":\"Calculator\",\"404\":\"File Browser\",\"406\":\"Web Browser\",\"545\":\"Search\",\"547\":\"Browser Home\",\"548\":\"Browser Back\",\"549\":\"Browser Forward\",\"551\":\"Browser Refresh\"}")?);
c.define("m_razer_buttons","BUTTON_RECORD_ACTION_LEN",D(7.0));
c.define("m_razer_buttons","RAZER_SCROLL_MODE",c.obj(&[(S("tactile"),D(0.0)),
(S("freespin"),D(1.0)),
(S("precisionTactile"),D(2.0))]));
c.define("m_razer_buttons","RAZER_SCROLL_LEVEL_MIN",D(1.0));
c.define("m_razer_buttons","RAZER_SCROLL_LEVEL_MAX",D(5.0));
c.define("m_razer_buttons","RAZER_PROFILE_READ",c.literal("{\"totalCount\":{\"commandClass\":5,\"commandId\":138,\"dataSize\":1},\"availableCount\":{\"commandClass\":5,\"commandId\":128,\"dataSize\":1},\"list\":{\"commandClass\":5,\"commandId\":129,\"dataSize\":6},\"activeProfile\":{\"commandClass\":5,\"commandId\":132,\"dataSize\":1}}")?);
c.define("m_razer_buttons","RAZER_MACRO_OP",c.obj(&[(S("keyDown"),D(1.0)),
(S("keyUp"),D(3.0)),
(S("systemPower"),D(4.0)),
(S("consumer"),D(5.0)),
(S("mouseButtons"),D(8.0)),
(S("mouseWheel"),D(10.0)),
(S("delayShort"),D(17.0)),
(S("delayLong"),D(18.0))]));
c.define("m_razer_buttons","RAZER_MACRO_COMMANDS",c.obj(&[(S("getCount"),c.func(v_callback_134,false,Some(this),&[])),
(S("getList"),c.func(v_callback_135,false,Some(this),&[])),
(S("deleteMacro"),c.func(v_callback_138,false,Some(this),&[])),
(S("getSize"),c.func(v_callback_140,false,Some(this),&[])),
(S("setSize"),c.func(v_callback_142,false,Some(this),&[])),
(S("readChunk"),c.func(v_callback_145,false,Some(this),&[])),
(S("writeChunk"),c.func(v_callback_149,false,Some(this),&[]))]));
Ok(U)
}
// layoutEntry @ 92
fn v_layoutEntry_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_2=Cell::new(U);
store(&v_key_2,arg(args,0));
{
let v_id_3=Cell::new(U);
store(&v_id_3,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_ID")?,v_key_2.get())?);
return Ok(c.obj(&[(S("id"),v_id_3.get()),
(S("key"),v_key_2.get()),
(S("label"),{let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_LABELS")?,v_id_3.get())?;if left.nil(){v_key_2.get()}else{left}})]));
}
Ok(U)
}
// callback @ 302
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_8=Cell::new(U);
store(&v_bytes_8,arg(args,0));
{
let v_out_9=Cell::new(U);
store(&v_out_9,c.list(&{let mut v_v_10=Vec::new();v_v_10.extend(c.items(v_bytes_8.get())?);v_v_10}));
{'v_loop_11: while c.truth(B(c.cmp(c.get(v_out_9.get(),S("length"))?,c.load("m_razer_buttons",super::m_razer_buttons::init,"BUTTON_RECORD_ACTION_LEN")?)<0.0)){c.step()?;'v_loop_11_next: {let _=c.method(v_out_9.get(),S("push"),&[D(0.0)])?;}}}
return Ok(c.method(v_out_9.get(),S("slice"),&[D(0.0),c.load("m_razer_buttons",super::m_razer_buttons::init,"BUTTON_RECORD_ACTION_LEN")?])?);
}
Ok(U)
}
// razerEncodeAction @ 301
fn v_razerEncodeAction_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_5=Cell::new(U);
store(&v_action_5,arg(args,0));
{
let v_pad_6=Cell::new(U);
store(&v_pad_6,c.func(v_callback_7,false,Some(this),&[]));
'v_switch_12:{let disc=c.get(v_action_5.get(),S("kind"))?;let start=if c.eq(disc,S("disabled")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("mouseDoubleClick")){2}else if c.eq(disc,S("mouseTurbo")){3}else if c.eq(disc,S("keyboard")){4}else if c.eq(disc,S("keyboardTurbo")){5}else if c.eq(disc,S("systemPower")){6}else if c.eq(disc,S("consumer")){7}else if c.eq(disc,S("dpiStep")){8}else if c.eq(disc,S("dpiStage")){9}else if c.eq(disc,S("dpiClutch")){10}else if c.eq(disc,S("profileStep")){11}else if c.eq(disc,S("profileSelect")){12}else if c.eq(disc,S("hypershift")){13}else if c.eq(disc,S("scrollModeSwitch")){14}else if c.eq(disc,S("macroFixed")){15}else if c.eq(disc,S("macroHold")){16}else if c.eq(disc,S("macroToggle")){17}else if c.eq(disc,S("macroSequence")){18}else if c.eq(disc,S("unknown")){19}else {20};if start<=0 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("disabled"))?,D(0.0)])])?);}
if start<=1 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouse"))?,D(1.0),D((c.int(c.get(v_action_5.get(),S("button"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=2 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouseDoubleClick"))?,D(1.0),D((c.int(c.get(v_action_5.get(),S("button"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=3 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("intervalMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("intervalMs"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("intervalMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Mouse turbo interval "),c.get(v_action_5.get(),S("intervalMs"))?,S(" ms must be 1..65535.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouseTurbo"))?,D(3.0),D((c.int(c.get(v_action_5.get(),S("button"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_action_5.get(),S("intervalMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("intervalMs"))?)&c.int(D(255.0)))as f64)])])?);
}}
if start<=4 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Key usage "),c.get(v_action_5.get(),S("usage"))?,S(" must be 1..255.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("mods"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("mods"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("mods"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Modifier mask "),c.get(v_action_5.get(),S("mods"))?,S(" must be 0..255.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("keyboard"))?,D(2.0),D((c.int(c.get(v_action_5.get(),S("mods"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("usage"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=5 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Key usage "),c.get(v_action_5.get(),S("usage"))?,S(" must be 1..255.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("intervalMs"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("intervalMs"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("intervalMs"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Keyboard turbo interval "),c.get(v_action_5.get(),S("intervalMs"))?,S(" ms must be 1..65535.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("keyboardTurbo"))?,D(4.0),D((c.int(c.get(v_action_5.get(),S("mods"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("usage"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_action_5.get(),S("intervalMs"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("intervalMs"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=6 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("systemPower"))?,D(1.0),D((c.int(c.get(v_action_5.get(),S("action"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=7 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("usage"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Consumer usage "),c.get(v_action_5.get(),S("usage"))?,S(" must be 0..65535.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("consumer"))?,D(2.0),D((c.int(D((c.int(c.get(v_action_5.get(),S("usage"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("usage"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=8 {{
let v_opByte_13=Cell::new(U);
store(&v_opByte_13,{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("up")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("up"))?}else{{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("down")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("down"))?}else{{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("cycleUp")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("cycleUp"))?}else{c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("cycleDown"))?}}}}}});
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("dpi"))?,D(1.0),v_opByte_13.get()])])?);
}}
if start<=9 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("stage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("stage"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("stage"))?,D(5.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("DPI stage "),c.get(v_action_5.get(),S("stage"))?,S(" must be 1..5.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("dpi"))?,D(2.0),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("stageOrClutch"))?,c.get(v_action_5.get(),S("stage"))?])])?);}
if start<=10 {if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("x"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("x"))?,D(100.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("x"))?,D(65535.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("y"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("y"))?,D(100.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("y"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("DPI clutch coordinates must be integers between 100 and 65535.")])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("dpi"))?,D(5.0),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("stageOrClutch"))?,D((c.int(D((c.int(c.get(v_action_5.get(),S("x"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("x"))?)&c.int(D(255.0)))as f64),D((c.int(D((c.int(c.get(v_action_5.get(),S("y"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("y"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=11 {{
let v_opByte_14=Cell::new(U);
store(&v_opByte_14,{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("next")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("next"))?}else{{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("previous")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("previous"))?}else{{if c.truth(B(c.eq(c.get(v_action_5.get(),S("op"))?,S("cycleNext")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("cycleNext"))?}else{c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("cyclePrevious"))?}}}}}});
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("profile"))?,D(1.0),v_opByte_14.get()])])?);
}}
if start<=12 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_action_5.get(),S("profile"))?])?));if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("profile"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_action_5.get(),S("profile"))?,D(5.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Profile "),c.get(v_action_5.get(),S("profile"))?,S(" must be 1..5.")])])?);
}}
return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("profile"))?,D(2.0),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("specific"))?,c.get(v_action_5.get(),S("profile"))?])])?);}
if start<=13 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("hypershift"))?,D(1.0),D(1.0)])])?);}
if start<=14 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("scrollModeSwitch"))?,D(1.0),D(1.0)])])?);}
if start<=15 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroFixed"))?,D(3.0),D((c.int(D((c.int(c.get(v_action_5.get(),S("macroId"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("macroId"))?)&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("repeats"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=16 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroHold"))?,D(2.0),D((c.int(D((c.int(c.get(v_action_5.get(),S("macroId"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("macroId"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=17 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroToggle"))?,D(2.0),D((c.int(D((c.int(c.get(v_action_5.get(),S("macroId"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("macroId"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=18 {return Ok(c.call(v_pad_6.get(),U,&[c.list(&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroSequence"))?,D(2.0),D((c.int(D((c.int(c.get(v_action_5.get(),S("macroId"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_action_5.get(),S("macroId"))?)&c.int(D(255.0)))as f64)])])?);}
if start<=19 {return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Refusing to encode an unrecognised Razer action.")])?);}}
}
Ok(U)
}
// razerDecodeAction @ 429
fn v_razerDecodeAction_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_16=Cell::new(U);
store(&v_args_16,arg(args,0));
{
let v_action_17=Cell::new(U);
let v_type_18=Cell::new(U);
let v_length_19=Cell::new(U);
let v_d0_20=Cell::new(U);
let v_d1_21=Cell::new(U);
let v_d2_22=Cell::new(U);
let v_d3_23=Cell::new(U);
let v_d4_24=Cell::new(U);
store(&v_action_17,c.method(c.global("Array"),S("from"),&[c.method(v_args_16.get(),S("slice"),&[D(3.0),c.add(D(3.0),c.load("m_razer_buttons",super::m_razer_buttons::init,"BUTTON_RECORD_ACTION_LEN")?)])?])?);
{'v_loop_25: while c.truth(B(c.cmp(c.get(v_action_17.get(),S("length"))?,c.load("m_razer_buttons",super::m_razer_buttons::init,"BUTTON_RECORD_ACTION_LEN")?)<0.0)){c.step()?;'v_loop_25_next: {let _=c.method(v_action_17.get(),S("push"),&[D(0.0)])?;}}}
let v_v_26=v_action_17.get();store(&v_type_18,c.get(v_v_26,D(0.0))?);store(&v_length_19,c.get(v_v_26,D(1.0))?);store(&v_d0_20,c.get(v_v_26,D(2.0))?);store(&v_d1_21,c.get(v_v_26,D(3.0))?);store(&v_d2_22,c.get(v_v_26,D(4.0))?);store(&v_d3_23,c.get(v_v_26,D(5.0))?);store(&v_d4_24,c.get(v_v_26,D(6.0))?);
'v_switch_27:{let disc=v_type_18.get();let start=if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("disabled"))?){0}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouse"))?){1}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouseDoubleClick"))?){2}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("mouseTurbo"))?){3}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("keyboard"))?){4}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("keyboardTurbo"))?){5}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("systemPower"))?){6}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("consumer"))?){7}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("dpi"))?){8}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("profile"))?){9}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("hypershift"))?){10}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("scrollModeSwitch"))?){11}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroFixed"))?){12}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroHold"))?){13}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroToggle"))?){14}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_ACTION_TYPE")?,S("macroSequence"))?){15}else {16};if start<=0 {return Ok(c.obj(&[(S("kind"),S("disabled"))]));}
if start<=1 {return Ok(c.obj(&[(S("kind"),S("mouse")),
(S("button"),v_d0_20.get())]));}
if start<=2 {return Ok(c.obj(&[(S("kind"),S("mouseDoubleClick")),
(S("button"),v_d0_20.get())]));}
if start<=3 {return Ok(c.obj(&[(S("kind"),S("mouseTurbo")),
(S("button"),v_d0_20.get()),
(S("intervalMs"),D((c.int(D((c.int(v_d1_21.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d2_22.get()))as f64))]));}
if start<=4 {if c.truth({let left={let left=B(c.eq(v_length_19.get(),D(1.0)));if c.truth(left){B(c.eq(v_d0_20.get(),D(0.0)))}else{left}};if c.truth(left){B(c.cmp(v_d1_21.get(),D(0.0))>0.0)}else{left}}){{

return Ok(c.obj(&[(S("kind"),S("keyboard")),
(S("mods"),D(0.0)),
(S("usage"),v_d1_21.get())]));
}}
return Ok(c.obj(&[(S("kind"),S("keyboard")),
(S("mods"),v_d0_20.get()),
(S("usage"),v_d1_21.get())]));}
if start<=5 {return Ok(c.obj(&[(S("kind"),S("keyboardTurbo")),
(S("mods"),v_d0_20.get()),
(S("usage"),v_d1_21.get()),
(S("intervalMs"),D((c.int(D((c.int(v_d2_22.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d3_23.get()))as f64))]));}
if start<=6 {return Ok(c.obj(&[(S("kind"),S("systemPower")),
(S("action"),v_d0_20.get())]));}
if start<=7 {return Ok(c.obj(&[(S("kind"),S("consumer")),
(S("usage"),D((c.int(D((c.int(v_d0_20.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d1_21.get()))as f64))]));}
if start<=8 {if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("up"))?))){return Ok(c.obj(&[(S("kind"),S("dpiStep")),
(S("op"),S("up"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("down"))?))){return Ok(c.obj(&[(S("kind"),S("dpiStep")),
(S("op"),S("down"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("cycleUp"))?))){return Ok(c.obj(&[(S("kind"),S("dpiStep")),
(S("op"),S("cycleUp"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("cycleDown"))?))){return Ok(c.obj(&[(S("kind"),S("dpiStep")),
(S("op"),S("cycleDown"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_DPI_SUB_OP")?,S("stageOrClutch"))?))){{

if c.truth(B(c.cmp(v_length_19.get(),D(5.0))>=0.0)){return Ok(c.obj(&[(S("kind"),S("dpiClutch")),
(S("x"),D((c.int(D((c.int(v_d1_21.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d2_22.get()))as f64)),
(S("y"),D((c.int(D((c.int(v_d3_23.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d4_24.get()))as f64))]));}
return Ok(c.obj(&[(S("kind"),S("dpiStage")),
(S("stage"),v_d1_21.get())]));
}}
return Ok(c.obj(&[(S("kind"),S("unknown")),
(S("raw"),v_action_17.get())]));}
if start<=9 {if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("next"))?))){return Ok(c.obj(&[(S("kind"),S("profileStep")),
(S("op"),S("next"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("previous"))?))){return Ok(c.obj(&[(S("kind"),S("profileStep")),
(S("op"),S("previous"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("cycleNext"))?))){return Ok(c.obj(&[(S("kind"),S("profileStep")),
(S("op"),S("cycleNext"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("cyclePrevious"))?))){return Ok(c.obj(&[(S("kind"),S("profileStep")),
(S("op"),S("cyclePrevious"))]));}
if c.truth(B(c.eq(v_d0_20.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PROFILE_SUB_OP")?,S("specific"))?))){return Ok(c.obj(&[(S("kind"),S("profileSelect")),
(S("profile"),v_d1_21.get())]));}
return Ok(c.obj(&[(S("kind"),S("unknown")),
(S("raw"),v_action_17.get())]));}
if start<=10 {return Ok(c.obj(&[(S("kind"),S("hypershift"))]));}
if start<=11 {return Ok(c.obj(&[(S("kind"),S("scrollModeSwitch"))]));}
if start<=12 {return Ok(c.obj(&[(S("kind"),S("macroFixed")),
(S("macroId"),D((c.int(D((c.int(v_d0_20.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d1_21.get()))as f64)),
(S("repeats"),v_d2_22.get())]));}
if start<=13 {return Ok(c.obj(&[(S("kind"),S("macroHold")),
(S("macroId"),D((c.int(D((c.int(v_d0_20.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d1_21.get()))as f64))]));}
if start<=14 {return Ok(c.obj(&[(S("kind"),S("macroToggle")),
(S("macroId"),D((c.int(D((c.int(v_d0_20.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d1_21.get()))as f64))]));}
if start<=15 {return Ok(c.obj(&[(S("kind"),S("macroSequence")),
(S("macroId"),D((c.int(D((c.int(v_d0_20.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_d1_21.get()))as f64))]));}
if start<=16 {return Ok(c.obj(&[(S("kind"),S("unknown")),
(S("raw"),v_action_17.get())]));}}
}
Ok(U)
}
// formatExtendedKeyChord @ 498
fn v_formatExtendedKeyChord_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mods_29=Cell::new(U);
let v_usage_30=Cell::new(U);
store(&v_mods_29,arg(args,0));
store(&v_usage_30,arg(args,1));
{
let v_rightParts_31=Cell::new(U);
let v_base_32=Cell::new(U);
store(&v_rightParts_31,c.list(&[]));
if c.truth(D((c.int(v_mods_29.get())&c.int(c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_EXTENDED_KEY_MODIFIERS")?,S("rightCtrl"))?))as f64)){let _=c.method(v_rightParts_31.get(),S("push"),&[S("RCtrl")])?;}
if c.truth(D((c.int(v_mods_29.get())&c.int(c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_EXTENDED_KEY_MODIFIERS")?,S("rightShift"))?))as f64)){let _=c.method(v_rightParts_31.get(),S("push"),&[S("RShift")])?;}
if c.truth(D((c.int(v_mods_29.get())&c.int(c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_EXTENDED_KEY_MODIFIERS")?,S("rightAlt"))?))as f64)){let _=c.method(v_rightParts_31.get(),S("push"),&[S("RAlt")])?;}
if c.truth(D((c.int(v_mods_29.get())&c.int(c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_EXTENDED_KEY_MODIFIERS")?,S("rightMeta"))?))as f64)){let _=c.method(v_rightParts_31.get(),S("push"),&[S("RMeta")])?;}
store(&v_base_32,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[c.obj(&[(S("mods"),D((c.int(v_mods_29.get())&c.int(D(15.0)))as f64)),
(S("usage"),v_usage_30.get())])])?);
return Ok({if c.truth(B(c.cmp(c.get(v_rightParts_31.get(),S("length"))?,D(0.0))>0.0)){c.concat(&[S(""),c.method(v_rightParts_31.get(),S("join"),&[S("+")])?,S("+"),v_base_32.get(),S("")])}else{v_base_32.get()}});
}
Ok(U)
}
// callback @ 581
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_b_42=Cell::new(U);
store(&v_b_42,arg(args,0));
Ok(c.method(c.method(v_b_42.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// razerFormatAction @ 512
fn v_razerFormatAction_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_34=Cell::new(U);
store(&v_action_34,arg(args,0));
{

'v_switch_35:{let disc=c.get(v_action_34.get(),S("kind"))?;let start=if c.eq(disc,S("disabled")){0}else if c.eq(disc,S("mouse")){1}else if c.eq(disc,S("mouseDoubleClick")){2}else if c.eq(disc,S("mouseTurbo")){3}else if c.eq(disc,S("keyboard")){4}else if c.eq(disc,S("keyboardTurbo")){5}else if c.eq(disc,S("systemPower")){6}else if c.eq(disc,S("consumer")){7}else if c.eq(disc,S("dpiStep")){8}else if c.eq(disc,S("dpiStage")){9}else if c.eq(disc,S("dpiClutch")){10}else if c.eq(disc,S("profileStep")){11}else if c.eq(disc,S("profileSelect")){12}else if c.eq(disc,S("hypershift")){13}else if c.eq(disc,S("scrollModeSwitch")){14}else if c.eq(disc,S("macroFixed")){15}else if c.eq(disc,S("macroHold")){16}else if c.eq(disc,S("macroToggle")){17}else if c.eq(disc,S("macroSequence")){18}else if c.eq(disc,S("unknown")){19}else {20};if start<=0 {return Ok(S("Disabled"));}
if start<=1 {return Ok({let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_LABELS")?,c.get(v_action_34.get(),S("button"))?)?;if left.nil(){c.concat(&[S("Mouse 0x"),c.method(c.method(c.get(v_action_34.get(),S("button"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")])}else{left}});}
if start<=2 {{
let v_name_36=Cell::new(U);
store(&v_name_36,{let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_LABELS")?,c.get(v_action_34.get(),S("button"))?)?;if left.nil(){c.concat(&[S("0x"),c.method(c.get(v_action_34.get(),S("button"))?,S("toString"),&[D(16.0)])?,S("")])}else{left}});
return Ok(c.concat(&[S("Double "),v_name_36.get(),S("")]));
}}
if start<=3 {{
let v_name_37=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(v_action_34.get(),S("button"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_BUTTON")?,S("tiltLeft"))?));if c.truth(left){B(c.eq(c.get(v_action_34.get(),S("intervalMs"))?,D(20.0)))}else{left}}){return Ok(S("Tilt Left"));}
if c.truth({let left=B(c.eq(c.get(v_action_34.get(),S("button"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_BUTTON")?,S("tiltRight"))?));if c.truth(left){B(c.eq(c.get(v_action_34.get(),S("intervalMs"))?,D(20.0)))}else{left}}){return Ok(S("Tilt Right"));}
store(&v_name_37,{let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_LABELS")?,c.get(v_action_34.get(),S("button"))?)?;if left.nil(){c.concat(&[S("0x"),c.method(c.get(v_action_34.get(),S("button"))?,S("toString"),&[D(16.0)])?,S("")])}else{left}});
return Ok(c.concat(&[S(""),v_name_37.get(),S(" Turbo ("),c.get(v_action_34.get(),S("intervalMs"))?,S(" ms)")]));
}}
if start<=4 {return Ok(c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"formatExtendedKeyChord")?,U,&[c.get(v_action_34.get(),S("mods"))?,c.get(v_action_34.get(),S("usage"))?])?);}
if start<=5 {return Ok(c.concat(&[S(""),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"formatExtendedKeyChord")?,U,&[c.get(v_action_34.get(),S("mods"))?,c.get(v_action_34.get(),S("usage"))?])?,S(" Turbo ("),c.get(v_action_34.get(),S("intervalMs"))?,S(" ms)")]));}
if start<=6 {if c.truth(B(c.eq(c.get(v_action_34.get(),S("action"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SYSTEM_POWER_ACTION")?,S("powerDown"))?))){return Ok(S("Power Down"));}
if c.truth(B(c.eq(c.get(v_action_34.get(),S("action"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SYSTEM_POWER_ACTION")?,S("sleep"))?))){return Ok(S("Sleep"));}
if c.truth(B(c.eq(c.get(v_action_34.get(),S("action"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SYSTEM_POWER_ACTION")?,S("wakeUp"))?))){return Ok(S("Wake Up"));}
return Ok(c.concat(&[S("System Power 0x"),c.method(c.method(c.get(v_action_34.get(),S("action"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));}
if start<=7 {return Ok({let left=c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_CONSUMER_LABELS")?,c.get(v_action_34.get(),S("usage"))?)?;if left.nil(){c.concat(&[S("Media 0x"),c.method(c.method(c.method(c.get(v_action_34.get(),S("usage"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S("toUpperCase"),&[])?,S("")])}else{left}});}
if start<=8 {'v_switch_38:{let disc=c.get(v_action_34.get(),S("op"))?;let start=if c.eq(disc,S("up")){0}else if c.eq(disc,S("down")){1}else if c.eq(disc,S("cycleUp")){2}else if c.eq(disc,S("cycleDown")){3}else {4};if start<=0 {return Ok(S("DPI Up"));}
if start<=1 {return Ok(S("DPI Down"));}
if start<=2 {return Ok(S("DPI Up Wrap"));}
if start<=3 {return Ok(S("DPI Down Wrap"));}}
break 'v_switch_35;}
if start<=9 {return Ok(c.concat(&[S("DPI Stage "),c.get(v_action_34.get(),S("stage"))?,S("")]));}
if start<=10 {return Ok({if c.truth(B(c.eq(c.get(v_action_34.get(),S("x"))?,c.get(v_action_34.get(),S("y"))?))){c.concat(&[S("DPI Clutch ("),c.get(v_action_34.get(),S("x"))?,S(")")])}else{c.concat(&[S("DPI Clutch ("),c.get(v_action_34.get(),S("x"))?,S("×"),c.get(v_action_34.get(),S("y"))?,S(")")])}});}
if start<=11 {'v_switch_39:{let disc=c.get(v_action_34.get(),S("op"))?;let start=if c.eq(disc,S("next")){0}else if c.eq(disc,S("previous")){1}else if c.eq(disc,S("cycleNext")){2}else if c.eq(disc,S("cyclePrevious")){3}else {4};if start<=0 {return Ok(S("Next Profile"));}
if start<=1 {return Ok(S("Previous Profile"));}
if start<=2 {return Ok(S("Cycle Profile Up"));}
if start<=3 {return Ok(S("Cycle Profile Down"));}}
break 'v_switch_35;}
if start<=12 {return Ok(c.concat(&[S("Profile "),c.get(v_action_34.get(),S("profile"))?,S("")]));}
if start<=13 {return Ok(S("Hypershift"));}
if start<=14 {return Ok(S("Scroll Mode Switch"));}
if start<=15 {return Ok(c.concat(&[S("Macro #"),c.get(v_action_34.get(),S("macroId"))?,S(" (×"),c.get(v_action_34.get(),S("repeats"))?,S(")")]));}
if start<=16 {return Ok(c.concat(&[S("Macro #"),c.get(v_action_34.get(),S("macroId"))?,S(" (hold)")]));}
if start<=17 {return Ok(c.concat(&[S("Macro #"),c.get(v_action_34.get(),S("macroId"))?,S(" (toggle)")]));}
if start<=18 {return Ok(c.concat(&[S("Macro #"),c.get(v_action_34.get(),S("macroId"))?,S(" (sequence)")]));}
if start<=19 {{
let v_hex_40=Cell::new(U);
store(&v_hex_40,c.method(c.method(c.get(v_action_34.get(),S("raw"))?,S("map"),&[c.func(v_callback_41,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
return Ok(c.concat(&[S("Unrecognised action ("),v_hex_40.get(),S(")")]));
}}}
}
Ok(U)
}
// razerBuildButtonReadCommand @ 587
fn v_razerBuildButtonReadCommand_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonId_44=Cell::new(U);
let v_options_45=Cell::new(U);
store(&v_buttonId_44,arg(args,0));
let v_v_46=arg(args,1);store(&v_options_45,if v_v_46.undef(){c.obj(&[])}else{v_v_46});
{
let v_profile_47=Cell::new(U);
let v_layer_48=Cell::new(U);
store(&v_profile_47,{let left=c.get(v_options_45.get(),S("profile"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{left}});
store(&v_layer_48,{let left=c.get(v_options_45.get(),S("layer"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{left}});
if c.truth({let left=B(!c.eq(v_layer_48.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?));if c.truth(left){B(!c.eq(v_layer_48.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Invalid Razer layer "),v_layer_48.get(),S("; expected 0 (Standard) or 1 (Hypershift).")])])?);
}}
return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(140.0)),
(S("dataSize"),D(10.0)),
(S("args"),c.list(&[D((c.int(v_profile_47.get())&c.int(D(255.0)))as f64),D((c.int(v_buttonId_44.get())&c.int(D(255.0)))as f64),D((c.int(v_layer_48.get())&c.int(D(255.0)))as f64)]))]));
}
Ok(U)
}
// razerBuildButtonWriteCommand @ 607
fn v_razerBuildButtonWriteCommand_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttonId_50=Cell::new(U);
let v_action_51=Cell::new(U);
let v_options_52=Cell::new(U);
store(&v_buttonId_50,arg(args,0));
store(&v_action_51,arg(args,1));
let v_v_53=arg(args,2);store(&v_options_52,if v_v_53.undef(){c.obj(&[])}else{v_v_53});
{
let v_profile_54=Cell::new(U);
let v_layer_55=Cell::new(U);
let v_isLeftDefault_56=Cell::new(U);
let v_encoded_57=Cell::new(U);
store(&v_profile_54,{let left=c.get(v_options_52.get(),S("profile"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{left}});
store(&v_layer_55,{let left=c.get(v_options_52.get(),S("layer"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{left}});
if c.truth({let left=B(!c.eq(v_layer_55.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?));if c.truth(left){B(!c.eq(v_layer_55.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Invalid Razer layer "),v_layer_55.get(),S("; expected 0 (Standard) or 1 (Hypershift).")])])?);
}}
store(&v_isLeftDefault_56,{let left=B(c.eq(c.get(v_action_51.get(),S("kind"))?,S("mouse")));if c.truth(left){B(c.eq(c.get(v_action_51.get(),S("button"))?,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MOUSE_ACTION_BUTTON")?,S("leftClick"))?))}else{left}});
if c.truth({let left={let left=B(c.eq(v_buttonId_50.get(),c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_PHYSICAL_BUTTON_ID")?,S("leftClick"))?));if c.truth(left){B(c.eq(v_layer_55.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?))}else{left}};if c.truth(left){B(!c.truth(v_isLeftDefault_56.get()))}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Left Click is fixed on the Standard layer and cannot be reassigned or disabled.")])?);
}}
store(&v_encoded_57,c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"razerEncodeAction")?,U,&[v_action_51.get()])?);
return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(12.0)),
(S("dataSize"),D(10.0)),
(S("transactionId"),{let left=c.get(v_options_52.get(),S("transactionId"))?;if left.nil(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_TRANSACTION_ID")?}else{left}}),
(S("args"),c.list(&{let mut v_v_58=Vec::new();v_v_58.push(D((c.int(v_profile_54.get())&c.int(D(255.0)))as f64));v_v_58.push(D((c.int(v_buttonId_50.get())&c.int(D(255.0)))as f64));v_v_58.push(D((c.int(v_layer_55.get())&c.int(D(255.0)))as f64));v_v_58.extend(c.items(v_encoded_57.get())?);v_v_58}))]));
}
Ok(U)
}
// razerReadScrollModeCommand @ 634
fn v_razerReadScrollModeCommand_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(148.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?]))]));
}
Ok(U)
}
// razerSetScrollModeCommand @ 637
fn v_razerSetScrollModeCommand_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_61=Cell::new(U);
store(&v_mode_61,arg(args,0));
{
let v_value_62=Cell::new(U);
store(&v_value_62,{if c.truth(B(c.eq(v_mode_61.get(),S("Tactile")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("tactile"))?}else{{if c.truth(B(c.eq(v_mode_61.get(),S("Free-spin")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("freespin"))?}else{c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("precisionTactile"))?}}}});
return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(20.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?,v_value_62.get()]))]));
}
Ok(U)
}
// razerReadScrollModeV2Command @ 649
fn v_razerReadScrollModeV2Command_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(176.0)),
(S("dataSize"),D(2.0))]));
}
Ok(U)
}
// razerSetScrollModeV2Command @ 653
fn v_razerSetScrollModeV2Command_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_65=Cell::new(U);
store(&v_mode_65,arg(args,0));
{
let v_value_66=Cell::new(U);
store(&v_value_66,{if c.truth(B(c.eq(v_mode_65.get(),S("Tactile")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("tactile"))?}else{{if c.truth(B(c.eq(v_mode_65.get(),S("Free-spin")))){c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("freespin"))?}else{c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("precisionTactile"))?}}}});
return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(48.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[D(0.0),v_value_66.get()]))]));
}
Ok(U)
}
// decodeRazerScrollMode @ 661
fn v_decodeRazerScrollMode_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_68=Cell::new(U);
store(&v_args_68,arg(args,0));
{

'v_switch_69:{let disc=c.get(v_args_68.get(),D(1.0))?;let start=if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("tactile"))?){0}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("freespin"))?){1}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_MODE")?,S("precisionTactile"))?){2}else {3};if start<=0 {return Ok(S("Tactile"));}
if start<=1 {return Ok(S("Free-spin"));}
if start<=2 {return Ok(S("Precision tactile"));}
if start<=3 {return Ok(Null);}}
}
Ok(U)
}
// razerReadScrollAccelerationCommand @ 669
fn v_razerReadScrollAccelerationCommand_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_71=Cell::new(U);
let v_v_72=arg(args,0);store(&v_storage_71,if v_v_72.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_72});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(150.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_71.get()]))]));
}
Ok(U)
}
// razerSetScrollAccelerationCommand @ 672
fn v_razerSetScrollAccelerationCommand_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_74=Cell::new(U);
let v_storage_75=Cell::new(U);
store(&v_enabled_74,arg(args,0));
let v_v_76=arg(args,1);store(&v_storage_75,if v_v_76.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_76});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(22.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_75.get(),{if c.truth(v_enabled_74.get()){D(1.0)}else{D(0.0)}}]))]));
}
Ok(U)
}
// decodeRazerScrollAcceleration @ 675
fn v_decodeRazerScrollAcceleration_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_78=Cell::new(U);
store(&v_args_78,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_args_78.get(),D(1.0))?,U))){return Ok(Null);}
return Ok(B(!c.eq(c.get(v_args_78.get(),D(1.0))?,D(0.0))));
}
Ok(U)
}
// razerReadScrollSmartReelCommand @ 680
fn v_razerReadScrollSmartReelCommand_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_80=Cell::new(U);
let v_v_81=arg(args,0);store(&v_storage_80,if v_v_81.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_81});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(151.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_80.get()]))]));
}
Ok(U)
}
// razerSetScrollSmartReelCommand @ 683
fn v_razerSetScrollSmartReelCommand_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_83=Cell::new(U);
let v_storage_84=Cell::new(U);
store(&v_enabled_83,arg(args,0));
let v_v_85=arg(args,1);store(&v_storage_84,if v_v_85.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_85});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(23.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_84.get(),{if c.truth(v_enabled_83.get()){D(1.0)}else{D(0.0)}}]))]));
}
Ok(U)
}
// decodeRazerScrollSmartReel @ 686
fn v_decodeRazerScrollSmartReel_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_87=Cell::new(U);
store(&v_args_87,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_args_87.get(),D(1.0))?,U))){return Ok(Null);}
return Ok(B(!c.eq(c.get(v_args_87.get(),D(1.0))?,D(0.0))));
}
Ok(U)
}
// encodeRazerScrollLevel @ 694
fn v_encodeRazerScrollLevel_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_89=Cell::new(U);
let v_label_90=Cell::new(U);
store(&v_level_89,arg(args,0));
store(&v_label_90,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_89.get()])?));if !c.truth(left){B(c.cmp(v_level_89.get(),c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_89.get(),c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S(""),v_label_90.get(),S(" must be a whole level from "),c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MIN")?,S(" to "),c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MAX")?,S(".")])])?);
}}
return Ok(D(c.num(v_level_89.get())-c.num(D(1.0))));
}
Ok(U)
}
// decodeRazerScrollLevel @ 700
fn v_decodeRazerScrollLevel_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_92=Cell::new(U);
store(&v_args_92,arg(args,0));
{
let v_raw_93=Cell::new(U);
store(&v_raw_93,c.get(v_args_92.get(),D(1.0))?);
if c.truth({let left={let left=B(c.eq(v_raw_93.get(),U));if !c.truth(left){B(c.cmp(v_raw_93.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_raw_93.get(),D(c.num(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MAX")?)-c.num(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_SCROLL_LEVEL_MIN")?)))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.add(v_raw_93.get(),D(1.0)));
}
Ok(U)
}
// razerReadScrollAccelerationLevelCommand @ 707
fn v_razerReadScrollAccelerationLevelCommand_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_95=Cell::new(U);
let v_v_96=arg(args,0);store(&v_storage_95,if v_v_96.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_96});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(162.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_95.get()]))]));
}
Ok(U)
}
// razerSetScrollAccelerationLevelCommand @ 711
fn v_razerSetScrollAccelerationLevelCommand_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_98=Cell::new(U);
let v_storage_99=Cell::new(U);
store(&v_level_98,arg(args,0));
let v_v_100=arg(args,1);store(&v_storage_99,if v_v_100.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_100});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(34.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_99.get(),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"encodeRazerScrollLevel")?,U,&[v_level_98.get(),S("Scroll acceleration level")])?]))]));
}
Ok(U)
}
// razerReadScrollSmartReelLevelCommand @ 723
fn v_razerReadScrollSmartReelLevelCommand_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_storage_102=Cell::new(U);
let v_v_103=arg(args,0);store(&v_storage_102,if v_v_103.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_103});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(163.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_102.get()]))]));
}
Ok(U)
}
// razerSetScrollSmartReelLevelCommand @ 727
fn v_razerSetScrollSmartReelLevelCommand_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_105=Cell::new(U);
let v_storage_106=Cell::new(U);
store(&v_level_105,arg(args,0));
let v_v_107=arg(args,1);store(&v_storage_106,if v_v_107.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?}else{v_v_107});
{

return Ok(c.obj(&[(S("commandClass"),D(2.0)),
(S("commandId"),D(35.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[v_storage_106.get(),c.call(c.load("m_razer_buttons",super::m_razer_buttons::init,"encodeRazerScrollLevel")?,U,&[v_level_105.get(),S("Smart-Reel sensitivity")])?]))]));
}
Ok(U)
}
// decodeRazerActiveProfile @ 748
fn v_decodeRazerActiveProfile_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_109=Cell::new(U);
store(&v_args_109,arg(args,0));
{
let v_profile_110=Cell::new(U);
store(&v_profile_110,c.get(v_args_109.get(),D(0.0))?);
if c.truth({let left={let left=B(c.eq(v_profile_110.get(),U));if !c.truth(left){B(c.cmp(v_profile_110.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_110.get(),D(5.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(v_profile_110.get());
}
Ok(U)
}
// decodeRazerProfileList @ 754
fn v_decodeRazerProfileList_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_112=Cell::new(U);
let v_availableCount_113=Cell::new(U);
store(&v_args_112,arg(args,0));
store(&v_availableCount_113,arg(args,1));
{
let v_totalSlots_114=Cell::new(U);
let v_maxEntries_115=Cell::new(U);
let v_enabledProfiles_116=Cell::new(U);
store(&v_totalSlots_114,c.get(v_args_112.get(),D(0.0))?);
if c.truth({let left=B(!c.truth(v_totalSlots_114.get()));if !c.truth(left){B(c.cmp(v_totalSlots_114.get(),D(16.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_maxEntries_115,{if c.truth(B(!c.eq(v_availableCount_113.get(),U))){c.method(c.global("Math"),S("min"),&[v_availableCount_113.get(),v_totalSlots_114.get()])?}else{v_totalSlots_114.get()}});
store(&v_enabledProfiles_116,c.list(&[]));
{let v_i_118=Cell::new(U);store(&v_i_118,D(0.0));'v_loop_117: while c.truth(B(c.cmp(v_i_118.get(),v_maxEntries_115.get())<0.0)){c.step()?;'v_loop_117_next: {{
let v_id_119=Cell::new(U);
store(&v_id_119,c.get(v_args_112.get(),c.add(D(1.0),v_i_118.get()))?);
if c.truth({let left=B(c.eq(v_id_119.get(),U));if !c.truth(left){B(c.eq(v_id_119.get(),D(0.0)))}else{left}}){break 'v_loop_117;}
let _=c.method(v_enabledProfiles_116.get(),S("push"),&[v_id_119.get()])?;
}}let _={let old=v_i_118.get();let new=c.add(old,D(1.0));store(&v_i_118,new);new};}}
return Ok(c.obj(&[(S("totalSlots"),v_totalSlots_114.get()),
(S("enabledProfiles"),v_enabledProfiles_116.get())]));
}
Ok(U)
}
// razerEncodeMacroOperations @ 849
fn v_razerEncodeMacroOperations_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operations_121=Cell::new(U);
store(&v_operations_121,arg(args,0));
{
let v_bytes_122=Cell::new(U);
store(&v_bytes_122,c.list(&[]));
{'v_loop_123: for elem in c.items(v_operations_121.get())?{c.step()?;let v_op_124=Cell::new(U);store(&v_op_124,elem);'v_loop_123_next: {{

'v_switch_125:{let disc=c.get(v_op_124.get(),S("kind"))?;let start=if c.eq(disc,S("keyDown")){0}else if c.eq(disc,S("keyUp")){1}else if c.eq(disc,S("mouseButtons")){2}else if c.eq(disc,S("mouseWheel")){3}else if c.eq(disc,S("consumer")){4}else if c.eq(disc,S("systemPower")){5}else if c.eq(disc,S("delay")){6}else {7};if start<=0 {let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("keyDown"))?,D((c.int(c.get(v_op_124.get(),S("usage"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;}
if start<=1 {let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("keyUp"))?,D((c.int(c.get(v_op_124.get(),S("usage"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;}
if start<=2 {let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("mouseButtons"))?,D((c.int(c.get(v_op_124.get(),S("mask"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;}
if start<=3 {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_op_124.get(),S("delta"))?])?));if !c.truth(left){B(c.cmp(c.get(v_op_124.get(),S("delta"))?,D(-c.num(D(128.0))))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_op_124.get(),S("delta"))?,D(127.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Mouse wheel delta "),c.get(v_op_124.get(),S("delta"))?,S(" must be -128..127.")])])?);
}}
let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("mouseWheel"))?,D((c.int(c.get(v_op_124.get(),S("delta"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;
}}
if start<=4 {let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("consumer"))?,D((c.int(D((c.int(c.get(v_op_124.get(),S("usage"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_op_124.get(),S("usage"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;}
if start<=5 {let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("systemPower"))?,D((c.int(c.get(v_op_124.get(),S("value"))?)&c.int(D(255.0)))as f64)])?;
break 'v_switch_125;}
if start<=6 {if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_op_124.get(),S("ms"))?])?));if !c.truth(left){B(c.cmp(c.get(v_op_124.get(),S("ms"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_op_124.get(),S("ms"))?,D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[c.concat(&[S("Macro delay "),c.get(v_op_124.get(),S("ms"))?,S(" ms must be 0..65535.")])])?);
}}
if c.truth(B(c.cmp(c.get(v_op_124.get(),S("ms"))?,D(255.0))<=0.0)){{

let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("delayShort"))?,D((c.int(c.get(v_op_124.get(),S("ms"))?)&c.int(D(255.0)))as f64)])?;
}}else{{

let _=c.method(v_bytes_122.get(),S("push"),&[c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("delayLong"))?,D((c.int(D((c.int(c.get(v_op_124.get(),S("ms"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(c.get(v_op_124.get(),S("ms"))?)&c.int(D(255.0)))as f64)])?;
}}
break 'v_switch_125;}}
}}}}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[v_bytes_122.get()])?);
}
Ok(U)
}
// razerDecodeMacroOperations @ 891
fn v_razerDecodeMacroOperations_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_127=Cell::new(U);
store(&v_bytes_127,arg(args,0));
{
let v_ops_128=Cell::new(U);
let v_i_129=Cell::new(U);
store(&v_ops_128,c.list(&[]));
store(&v_i_129,D(0.0));
{'v_loop_130: while c.truth(B(c.cmp(v_i_129.get(),c.get(v_bytes_127.get(),S("length"))?)<0.0)){c.step()?;'v_loop_130_next: {{
let v_code_131=Cell::new(U);
store(&v_code_131,c.get(v_bytes_127.get(),v_i_129.get())?);
'v_switch_132:{let disc=v_code_131.get();let start=if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("keyDown"))?){0}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("keyUp"))?){1}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("systemPower"))?){2}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("consumer"))?){3}else if c.eq(disc,D(6.0)){4}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("mouseButtons"))?){5}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("mouseWheel"))?){6}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("delayShort"))?){7}else if c.eq(disc,c.get(c.load("m_razer_buttons",super::m_razer_buttons::init,"RAZER_MACRO_OP")?,S("delayLong"))?){8}else {9};if start<=0 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("keyDown")),
(S("usage"),c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=1 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("keyUp")),
(S("usage"),c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=2 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("systemPower")),
(S("value"),c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=3 {}
if start<=4 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(2.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("consumer")),
(S("usage"),D((c.int(D((c.int(c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(2.0)))?))as f64))])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(3.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=5 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("mouseButtons")),
(S("mask"),c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=6 {{
let v_raw_133=Cell::new(U);
if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
store(&v_raw_133,c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?);
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("mouseWheel")),
(S("delta"),{if c.truth(B(c.cmp(v_raw_133.get(),D(128.0))>=0.0)){D(c.num(v_raw_133.get())-c.num(D(256.0)))}else{v_raw_133.get()}})])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;
}}
if start<=7 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(1.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("delay")),
(S("ms"),c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(2.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=8 {if c.truth(B(c.cmp(c.add(v_i_129.get(),D(2.0)),c.get(v_bytes_127.get(),S("length"))?)>=0.0)){return Ok(Null);}
let _=c.method(v_ops_128.get(),S("push"),&[c.obj(&[(S("kind"),S("delay")),
(S("ms"),D((c.int(D((c.int(c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_bytes_127.get(),c.add(v_i_129.get(),D(2.0)))?))as f64))])])?;
let _={let old=v_i_129.get();let new=c.add(old,D(3.0));store(&v_i_129,new);new};
break 'v_switch_132;}
if start<=9 {return Ok(Null);}}
}}}}
return Ok(v_ops_128.get());
}
Ok(U)
}
// callback @ 782
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(128.0)),
(S("dataSize"),D(2.0))]))
}
// callback @ 783
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_startIndex_136=Cell::new(U);
let v_v_137=arg(args,0);store(&v_startIndex_136,if v_v_137.undef(){D(0.0)}else{v_v_137});
Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(139.0)),
(S("dataSize"),D(66.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_startIndex_136.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_startIndex_136.get())&c.int(D(255.0)))as f64)]))]))
}
// callback @ 789
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_139=Cell::new(U);
store(&v_macroId_139,arg(args,0));
Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(3.0)),
(S("dataSize"),D(2.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_macroId_139.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_macroId_139.get())&c.int(D(255.0)))as f64)]))]))
}
// callback @ 795
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_141=Cell::new(U);
store(&v_macroId_141,arg(args,0));
Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(136.0)),
(S("dataSize"),D(6.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_macroId_141.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_macroId_141.get())&c.int(D(255.0)))as f64)]))]))
}
// callback @ 801
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_143=Cell::new(U);
let v_sizeBytes_144=Cell::new(U);
store(&v_macroId_143,arg(args,0));
store(&v_sizeBytes_144,arg(args,1));
Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(8.0)),
(S("dataSize"),D(6.0)),
(S("args"),c.list(&[D((c.int(D((c.int(v_macroId_143.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_macroId_143.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_sizeBytes_144.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_sizeBytes_144.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_sizeBytes_144.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_sizeBytes_144.get())&c.int(D(255.0)))as f64)]))]))
}
// callback @ 814
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_146=Cell::new(U);
let v_offset_147=Cell::new(U);
let v_length_148=Cell::new(U);
store(&v_macroId_146,arg(args,0));
store(&v_offset_147,arg(args,1));
store(&v_length_148,arg(args,2));
Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(137.0)),
(S("dataSize"),c.add(D(7.0),c.method(c.global("Math"),S("min"),&[D(64.0),v_length_148.get()])?)),
(S("args"),c.list(&[D((c.int(D((c.int(v_macroId_146.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_macroId_146.get())&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_offset_147.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_offset_147.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_offset_147.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_offset_147.get())&c.int(D(255.0)))as f64),D((c.int(c.method(c.global("Math"),S("min"),&[D(64.0),v_length_148.get()])?)&c.int(D(255.0)))as f64)]))]))
}
// callback @ 828
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macroId_150=Cell::new(U);
let v_offset_151=Cell::new(U);
let v_chunk_152=Cell::new(U);
store(&v_macroId_150,arg(args,0));
store(&v_offset_151,arg(args,1));
store(&v_chunk_152,arg(args,2));
{

if c.truth(B(c.cmp(c.get(v_chunk_152.get(),S("length"))?,D(64.0))>0.0)){return Err(c.new_(c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?,&[S("Macro write chunks are at most 64 bytes.")])?);}
return Ok(c.obj(&[(S("commandClass"),D(6.0)),
(S("commandId"),D(9.0)),
(S("dataSize"),c.add(D(7.0),c.get(v_chunk_152.get(),S("length"))?)),
(S("args"),c.list(&{let mut v_v_153=Vec::new();v_v_153.push(D((c.int(D((c.int(v_macroId_150.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(v_macroId_150.get())&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(D(((c.int(v_offset_151.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(D(((c.int(v_offset_151.get())as u32)>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(D(((c.int(v_offset_151.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(v_offset_151.get())&c.int(D(255.0)))as f64));v_v_153.push(D((c.int(c.get(v_chunk_152.get(),S("length"))?)&c.int(D(255.0)))as f64));v_v_153.extend(c.items(v_chunk_152.get())?);v_v_153}))]));
}
Ok(U)
}
