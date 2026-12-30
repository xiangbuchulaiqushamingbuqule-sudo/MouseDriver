// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// roccat/kone-xp.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_roccat_kone_xp","roccatKoneXpReportLength",c.func(v_roccatKoneXpReportLength_1,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpNormaliseFeature",c.func(v_roccatKoneXpNormaliseFeature_3,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpEncodeSelect",c.func(v_roccatKoneXpEncodeSelect_9,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDecodeAck",c.func(v_roccatKoneXpDecodeAck_12,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpChecksum",c.func(v_roccatKoneXpChecksum_14,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpChecksumOk",c.func(v_roccatKoneXpChecksumOk_19,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDecodeActiveProfile",c.func(v_roccatKoneXpDecodeActiveProfile_22,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDecodeFirmware",c.func(v_roccatKoneXpDecodeFirmware_26,false,None,&[]));
c.define("m_roccat_kone_xp","withChecksum",c.func(v_withChecksum_30,false,None,&[]));
c.define("m_roccat_kone_xp","readRecord",c.func(v_readRecord_34,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDecodeSettings",c.func(v_roccatKoneXpDecodeSettings_41,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpValidateDpi",c.func(v_roccatKoneXpValidateDpi_62,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpValidateStagePatch",c.func(v_roccatKoneXpValidateStagePatch_64,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpStagePatchIsNoop",c.func(v_roccatKoneXpStagePatchIsNoop_74,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpPatchSettings",c.func(v_roccatKoneXpPatchSettings_80,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpPollingCode",c.func(v_roccatKoneXpPollingCode_92,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpPatchPolling",c.func(v_roccatKoneXpPatchPolling_95,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDpiOptions",c.func(v_roccatKoneXpDpiOptions_100,false,None,&[]));
c.define("m_roccat_kone_xp","entryOffset",c.func(v_entryOffset_104,false,None,&[]));
c.define("m_roccat_kone_xp","readEntry",c.func(v_readEntry_106,false,None,&[]));
c.define("m_roccat_kone_xp","sameEntry",c.func(v_sameEntry_110,false,None,&[]));
c.define("m_roccat_kone_xp","writeEntry",c.func(v_writeEntry_113,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDescribeButton",c.func(v_roccatKoneXpDescribeButton_118,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpIsProfileCycle",c.func(v_roccatKoneXpIsProfileCycle_128,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpEncodeButtonAction",c.func(v_roccatKoneXpEncodeButtonAction_130,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpButtonOptions",c.func(v_roccatKoneXpButtonOptions_136,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpButtonIndex",c.func(v_roccatKoneXpButtonIndex_139,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpValidateButtonMapping",c.func(v_roccatKoneXpValidateButtonMapping_142,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpDecodeButtons",c.func(v_roccatKoneXpDecodeButtons_147,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpButtonMappings",c.func(v_roccatKoneXpButtonMappings_155,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpPatchButtons",c.func(v_roccatKoneXpPatchButtons_161,false,None,&[]));
c.define("m_roccat_kone_xp","roccatKoneXpPlanButtonMapping",c.func(v_roccatKoneXpPlanButtonMapping_169,false,None,&[]));
c.define("m_roccat_kone_xp","hex",c.func(v_hex_177,false,None,&[]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_PID",D(11403.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_NAME",S("ROCCAT Kone XP"));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_USAGE_PAGE",D(65281.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_USAGE",D(1.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_REPORT",c.literal("{\"select\":4,\"activeProfile\":5,\"settings\":6,\"buttons\":7,\"firmware\":9}")?);
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_REPORT_LENGTH",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("select"))?,D(4.0)]),c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("activeProfile"))?,D(4.0)]),c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,D(174.0)]),c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,D(125.0)]),c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("firmware"))?,D(9.0)])])])?);
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_SELECT",c.obj(&[(S("settings"),D(128.0)),
(S("buttons"),D(144.0))]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_ACK",c.obj(&[(S("ok"),D(1.0)),
(S("error"),D(2.0)),
(S("busy"),D(3.0))]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_ACK_DELAY_MS",D(150.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_PROFILE_COUNT",D(5.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_DPI_STAGE_COUNT",D(5.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_DPI_STEP",D(50.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_DPI_MIN",D(50.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_DPI_MAX",D(19000.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_SETTINGS_OFFSET",c.obj(&[(S("length"),D(1.0)),
(S("profile"),D(2.0)),
(S("stageMask"),D(5.0)),
(S("activeStage"),D(6.0)),
(S("dpiX"),D(7.0)),
(S("dpiY"),D(17.0)),
(S("angleSnapping"),D(27.0)),
(S("polling"),D(29.0)),
(S("checksum"),D(172.0))]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_FIRMWARE_OFFSET",D(2.0));
c.define("m_roccat_kone_xp","LENGTH_BYTE_REPORTS",c.new_(c.global("Set"),&[c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("activeProfile"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("firmware"))?])])?);
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BUTTONS_OFFSET",c.obj(&[(S("length"),D(1.0)),
(S("profile"),D(2.0)),
(S("entries"),D(3.0)),
(S("checksum"),D(123.0))]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BUTTON_COUNT",D(15.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BUTTON_SLOT_COUNT",D(30.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BEHIND_WHEEL_INDEX",D(14.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BEHIND_WHEEL_SHIFT_INDEX",D(29.0));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Wheel Click"),S("Tilt Left"),S("Tilt Right"),S("Wheel Up"),S("Wheel Down"),S("Front Side"),S("Rear Side"),S("Thumb 1"),S("Thumb 2"),S("Thumb 3"),S("Thumb 4"),S("Easy-Shift"),S("Behind Wheel")]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_BUTTON_ACTIONS",c.literal("[{\"label\":\"Left click\",\"typ\":1,\"b2\":1},{\"label\":\"Right click\",\"typ\":1,\"b2\":2},{\"label\":\"Middle click\",\"typ\":1,\"b2\":3},{\"label\":\"Double click\",\"typ\":1,\"b2\":4},{\"label\":\"Forward\",\"typ\":1,\"b2\":5},{\"label\":\"Backward\",\"typ\":1,\"b2\":6},{\"label\":\"Tilt left\",\"typ\":1,\"b2\":7},{\"label\":\"Tilt right\",\"typ\":1,\"b2\":8},{\"label\":\"Scroll up\",\"typ\":1,\"b2\":9},{\"label\":\"Scroll down\",\"typ\":1,\"b2\":10},{\"label\":\"DPI Cycle\",\"typ\":2,\"b2\":1},{\"label\":\"DPI Up\",\"typ\":2,\"b2\":2},{\"label\":\"DPI Down\",\"typ\":2,\"b2\":3},{\"label\":\"Profile Cycle\",\"typ\":8,\"b2\":1},{\"label\":\"Next profile\",\"typ\":8,\"b2\":2},{\"label\":\"Previous profile\",\"typ\":8,\"b2\":3},{\"label\":\"Easy-Shift\",\"typ\":10,\"b2\":1},{\"label\":\"Disabled\",\"typ\":0,\"b2\":0}]")?);
c.define("m_roccat_kone_xp","CUSTOM_ENTRY",c.pattern("^Custom \\(([0-9a-fA-F]{2}) ([0-9a-fA-F]{2}) ([0-9a-fA-F]{2}) ([0-9a-fA-F]{2})\\)$",""));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_DISABLED_ENTRY",c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)]));
c.define("m_roccat_kone_xp","ROCCAT_KONE_XP_PROFILE_CYCLE_ENTRY",c.list(&[D(0.0),D(0.0),D(1.0),D(8.0)]));
Ok(U)
}
// roccatKoneXpReportLength @ 111
fn v_roccatKoneXpReportLength_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_2=Cell::new(U);
store(&v_reportId_2,arg(args,0));
{

return Ok(c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT_LENGTH")?,S("get"),&[v_reportId_2.get()])?);
}
Ok(U)
}
// roccatKoneXpNormaliseFeature @ 144
fn v_roccatKoneXpNormaliseFeature_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_4=Cell::new(U);
let v_bytes_5=Cell::new(U);
store(&v_reportId_4,arg(args,0));
store(&v_bytes_5,arg(args,1));
{
let v_total_6=Cell::new(U);
store(&v_total_6,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpReportLength")?,U,&[v_reportId_4.get()])?);
if c.truth(B(c.eq(v_total_6.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: report 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_reportId_4.get()])?,S(" is not read by this driver")])])?);}
if c.truth(B(c.cmp(c.get(v_bytes_5.get(),S("length"))?,v_total_6.get())>=0.0)){{
let v_full_7=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_bytes_5.get(),D(0.0))?,v_reportId_4.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: report 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_reportId_4.get()])?,S(" came back as 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.get(v_bytes_5.get(),D(0.0))?])?,S("")])])?);
}}
store(&v_full_7,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_bytes_5.get(),S("subarray"),&[D(0.0),v_total_6.get()])?])?);
if c.truth({let left=B(c.cmp(c.get(v_bytes_5.get(),S("length"))?,v_total_6.get())>0.0);if c.truth(left){c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"LENGTH_BYTE_REPORTS")?,S("has"),&[v_reportId_4.get()])?}else{left}}){{

if c.truth({let left=B(!c.eq(c.get(v_full_7.get(),D(1.0))?,v_total_6.get()));if c.truth(left){B(!c.eq(c.get(v_full_7.get(),D(1.0))?,D((c.int(c.get(v_bytes_5.get(),S("length"))?)&c.int(D(255.0)))as f64)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: report 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_reportId_4.get()])?,S(" came back with length byte 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.get(v_full_7.get(),D(1.0))?])?,S("")])])?);
}}
let _={let obj=v_full_7.get();let key=D(1.0);c.set(obj,key,v_total_6.get())?};
}}
return Ok(v_full_7.get());
}}
if c.truth(B(c.eq(c.get(v_bytes_5.get(),S("length"))?,D(c.num(v_total_6.get())-c.num(D(1.0)))))){{
let v_full_8=Cell::new(U);
store(&v_full_8,c.new_(c.global("Uint8Array"),&[v_total_6.get()])?);
let _={let obj=v_full_8.get();let key=D(0.0);c.set(obj,key,v_reportId_4.get())?};
let _=c.method(v_full_8.get(),S("set"),&[v_bytes_5.get(),D(1.0)])?;
return Ok(v_full_8.get());
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: report 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_reportId_4.get()])?,S(" is "),c.get(v_bytes_5.get(),S("length"))?,S(" bytes, expected at least "),D(c.num(v_total_6.get())-c.num(D(1.0))),S("")])])?);
}
Ok(U)
}
// roccatKoneXpEncodeSelect @ 172
fn v_roccatKoneXpEncodeSelect_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_10=Cell::new(U);
let v_request_11=Cell::new(U);
store(&v_profile_10,arg(args,0));
store(&v_request_11,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_10.get()])?));if !c.truth(left){B(c.cmp(v_profile_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_10.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: profile "),v_profile_10.get(),S(" out of range 0.."),D(c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PROFILE_COUNT")?)-c.num(D(1.0))),S("")])])?);
}}
if c.truth({let left=B(!c.eq(v_request_11.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SELECT")?,S("settings"))?));if c.truth(left){B(!c.eq(v_request_11.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SELECT")?,S("buttons"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: select request 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_request_11.get()])?,S(" is not supported")])])?);
}}
return Ok(c.method(c.global("Uint8Array"),S("of"),&[v_profile_10.get(),v_request_11.get(),D(0.0)])?);
}
Ok(U)
}
// roccatKoneXpDecodeAck @ 182
fn v_roccatKoneXpDecodeAck_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_13=Cell::new(U);
store(&v_report_13,arg(args,0));
{

return Ok(c.get(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpNormaliseFeature")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("select"))?,v_report_13.get()])?,D(1.0))?);
}
Ok(U)
}
// roccatKoneXpChecksum @ 189
fn v_roccatKoneXpChecksum_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_15=Cell::new(U);
store(&v_report_15,arg(args,0));
{
let v_sum_16=Cell::new(U);
store(&v_sum_16,D(0.0));
{let v_index_18=Cell::new(U);store(&v_index_18,D(0.0));'v_loop_17: while c.truth(B(c.cmp(v_index_18.get(),D(c.num(c.get(v_report_15.get(),S("length"))?)-c.num(D(2.0))))<0.0)){c.step()?;'v_loop_17_next: {let _={let old=v_sum_16.get();let new=c.add(old,c.get(v_report_15.get(),v_index_18.get())?);store(&v_sum_16,new);new};}let _={let old=v_index_18.get();let new=c.add(old,D(1.0));store(&v_index_18,new);new};}}
return Ok(D((c.int(v_sum_16.get())&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// roccatKoneXpChecksumOk @ 196
fn v_roccatKoneXpChecksumOk_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_20=Cell::new(U);
store(&v_report_20,arg(args,0));
{
let v_stored_21=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_report_20.get(),S("length"))?,D(3.0))<0.0)){return Ok(B(false));}
store(&v_stored_21,D((c.int(c.get(v_report_20.get(),D(c.num(c.get(v_report_20.get(),S("length"))?)-c.num(D(2.0))))?)|c.int(D((c.int(c.get(v_report_20.get(),D(c.num(c.get(v_report_20.get(),S("length"))?)-c.num(D(1.0))))?)<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok(B(c.eq(v_stored_21.get(),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpChecksum")?,U,&[v_report_20.get()])?)));
}
Ok(U)
}
// roccatKoneXpDecodeActiveProfile @ 203
fn v_roccatKoneXpDecodeActiveProfile_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_23=Cell::new(U);
store(&v_report_23,arg(args,0));
{
let v_full_24=Cell::new(U);
let v_profile_25=Cell::new(U);
store(&v_full_24,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpNormaliseFeature")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("activeProfile"))?,v_report_23.get()])?);
if c.truth(B(!c.eq(c.get(v_full_24.get(),D(1.0))?,c.get(v_full_24.get(),S("length"))?))){return Ok(Null);}
store(&v_profile_25,c.get(v_full_24.get(),D(2.0))?);
return Ok({if c.truth(B(c.cmp(v_profile_25.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PROFILE_COUNT")?)<0.0)){v_profile_25.get()}else{Null}});
}
Ok(U)
}
// roccatKoneXpDecodeFirmware @ 211
fn v_roccatKoneXpDecodeFirmware_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_27=Cell::new(U);
store(&v_report_27,arg(args,0));
{
let v_full_28=Cell::new(U);
let v_value_29=Cell::new(U);
store(&v_full_28,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpNormaliseFeature")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("firmware"))?,v_report_27.get()])?);
if c.truth(B(!c.eq(c.get(v_full_28.get(),D(1.0))?,c.get(v_full_28.get(),S("length"))?))){return Ok(Null);}
store(&v_value_29,c.get(v_full_28.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_FIRMWARE_OFFSET")?)?);
if c.truth(B(c.eq(v_value_29.get(),D(0.0)))){return Ok(Null);}
return Ok(c.concat(&[S(""),c.method(c.global("Math"),S("floor"),&[D(c.num(v_value_29.get())/c.num(D(100.0)))])?,S("."),c.method(c.call(c.global("String"),U,&[D(c.num(v_value_29.get())%c.num(D(100.0)))])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// withChecksum @ 221
fn v_withChecksum_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_31=Cell::new(U);
store(&v_report_31,arg(args,0));
{
let v_next_32=Cell::new(U);
let v_sum_33=Cell::new(U);
store(&v_next_32,c.method(c.global("Uint8Array"),S("from"),&[v_report_31.get()])?);
store(&v_sum_33,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpChecksum")?,U,&[v_next_32.get()])?);
let _={let obj=v_next_32.get();let key=D(c.num(c.get(v_next_32.get(),S("length"))?)-c.num(D(2.0)));c.set(obj,key,D((c.int(v_sum_33.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_32.get();let key=D(c.num(c.get(v_next_32.get(),S("length"))?)-c.num(D(1.0)));c.set(obj,key,D((c.int(v_sum_33.get())>>(c.int(D(8.0))&31))as f64))?};
return Ok(v_next_32.get());
}
Ok(U)
}
// readRecord @ 234
fn v_readRecord_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_35=Cell::new(U);
let v_report_36=Cell::new(U);
let v_what_37=Cell::new(U);
let v_expectedProfile_38=Cell::new(U);
store(&v_reportId_35,arg(args,0));
store(&v_report_36,arg(args,1));
store(&v_what_37,arg(args,2));
store(&v_expectedProfile_38,arg(args,3));
{
let v_full_39=Cell::new(U);
let v_profile_40=Cell::new(U);
store(&v_full_39,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpNormaliseFeature")?,U,&[v_reportId_35.get(),v_report_36.get()])?);
if c.truth(B(!c.eq(c.get(v_full_39.get(),D(1.0))?,c.get(v_full_39.get(),S("length"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: "),v_what_37.get(),S(" length byte 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.get(v_full_39.get(),D(1.0))?])?,S(" does not match "),c.get(v_full_39.get(),S("length"))?,S("")])])?);
}}
if c.truth(B(!c.truth(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpChecksumOk")?,U,&[v_full_39.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: "),v_what_37.get(),S(" checksum mismatch")])])?);}
store(&v_profile_40,c.get(v_full_39.get(),D(2.0))?);
if c.truth(B(c.cmp(v_profile_40.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PROFILE_COUNT")?)>=0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: "),v_what_37.get(),S(" profile "),v_profile_40.get(),S(" out of range")])])?);}
if c.truth({let left=B(!c.eq(v_expectedProfile_38.get(),U));if c.truth(left){B(!c.eq(v_profile_40.get(),v_expectedProfile_38.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: selected profile "),v_expectedProfile_38.get(),S(" but read "),v_what_37.get(),S(" for profile "),v_profile_40.get(),S("")])])?);
}}
return Ok(v_full_39.get());
}
Ok(U)
}
// callback @ 261
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_full_44=caps[0];
let v_offset_54=Cell::new(U);
store(&v_offset_54,arg(args,0));
Ok(D((c.int(c.get(c.val(v_full_44),v_offset_54.get())?)|c.int(D((c.int(c.get(c.val(v_full_44),c.add(v_offset_54.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))
}
// callback @ 278
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stageMask_51=caps[0];
let v___60=Cell::new(U);
let v_stage_61=Cell::new(U);
store(&v___60,arg(args,0));
store(&v_stage_61,arg(args,1));
Ok(B(c.eq(D((c.int(D((c.int(c.val(v_stageMask_51))>>(c.int(v_stage_61.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0))))
}
// roccatKoneXpDecodeSettings @ 254
fn v_roccatKoneXpDecodeSettings_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_42=Cell::new(U);
let v_expectedProfile_43=Cell::new(U);
store(&v_report_42,arg(args,0));
store(&v_expectedProfile_43,arg(args,1));
{
let v_full_44=c.slot(U);
let v_at_45=Cell::new(U);
let v_profile_46=Cell::new(U);
let v_activeStage_47=Cell::new(U);
let v_word_48=Cell::new(U);
let v_dpiX_49=Cell::new(U);
let v_dpiY_50=Cell::new(U);
let v_stageMask_51=c.slot(U);
let v_pollingCode_52=Cell::new(U);
c.assign(v_full_44,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readRecord")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,v_report_42.get(),S("settings"),v_expectedProfile_43.get()])?);
store(&v_at_45,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SETTINGS_OFFSET")?);
store(&v_profile_46,c.get(c.val(v_full_44),c.get(v_at_45.get(),S("profile"))?)?);
store(&v_activeStage_47,c.get(c.val(v_full_44),c.get(v_at_45.get(),S("activeStage"))?)?);
if c.truth(B(c.cmp(v_activeStage_47.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)>=0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: active stage "),v_activeStage_47.get(),S(" out of range")])])?);}
store(&v_word_48,c.func(v_callback_53,false,Some(this),&[v_full_44]));
store(&v_dpiX_49,c.list(&[]));
store(&v_dpiY_50,c.list(&[]));
{let v_stage_56=Cell::new(U);store(&v_stage_56,D(0.0));'v_loop_55: while c.truth(B(c.cmp(v_stage_56.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_55_next: {{
let v_x_57=Cell::new(U);
let v_y_58=Cell::new(U);
store(&v_x_57,D(c.num(c.call(v_word_48.get(),U,&[c.add(c.get(v_at_45.get(),S("dpiX"))?,D(c.num(v_stage_56.get())*c.num(D(2.0))))])?)*c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?)));
store(&v_y_58,D(c.num(c.call(v_word_48.get(),U,&[c.add(c.get(v_at_45.get(),S("dpiY"))?,D(c.num(v_stage_56.get())*c.num(D(2.0))))])?)*c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?)));
if c.truth({let left=B(c.cmp(v_x_57.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?)>0.0);if !c.truth(left){B(c.cmp(v_y_58.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: stage "),v_stage_56.get(),S(" DPI out of range")])])?);
}}
let _=c.method(v_dpiX_49.get(),S("push"),&[v_x_57.get()])?;
let _=c.method(v_dpiY_50.get(),S("push"),&[{if c.truth(B(c.eq(v_y_58.get(),D(0.0)))){Null}else{v_y_58.get()}}])?;
}}let _={let old=v_stage_56.get();let new=c.add(old,D(1.0));store(&v_stage_56,new);new};}}
c.assign(v_stageMask_51,c.get(c.val(v_full_44),c.get(v_at_45.get(),S("stageMask"))?)?);
store(&v_pollingCode_52,c.get(c.val(v_full_44),c.get(v_at_45.get(),S("polling"))?)?);
return Ok(c.obj(&[(S("profile"),v_profile_46.get()),
(S("stageMask"),c.val(v_stageMask_51)),
(S("stageEnabled"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)]),c.func(v_callback_59,false,Some(this),&[v_stageMask_51])])?),
(S("activeStage"),v_activeStage_47.get()),
(S("dpiX"),v_dpiX_49.get()),
(S("dpiY"),v_dpiY_50.get()),
(S("pollingCode"),v_pollingCode_52.get()),
(S("pollingRateHz"),{let left=c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_POLLING_RATES")?,v_pollingCode_52.get())?;if left.nil(){Null}else{left}}),
(S("angleSnapping"),B(c.eq(D((c.int(c.get(c.val(v_full_44),c.get(v_at_45.get(),S("angleSnapping"))?)?)&c.int(D(1.0)))as f64),D(1.0))))]));
}
Ok(U)
}
// roccatKoneXpValidateDpi @ 288
fn v_roccatKoneXpValidateDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_63=Cell::new(U);
store(&v_dpi_63,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_63.get()])?));if !c.truth(left){B(c.cmp(v_dpi_63.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_63.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_63.get())%c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: "),v_dpi_63.get(),S(" DPI is not "),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MIN")?,S(".."),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?,S(" in steps of "),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?,S("")])])?);
}}
}
Ok(U)
}
// callback @ 308
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stageMask_66=caps[0];
let v_dpi_72=Cell::new(U);
let v_stage_73=Cell::new(U);
store(&v_dpi_72,arg(args,0));
store(&v_stage_73,arg(args,1));
{

if c.truth({let left=B(c.eq(D((c.int(D((c.int(c.val(v_stageMask_66))>>(c.int(v_stage_73.get())&31))as f64))&c.int(D(1.0)))as f64),D(0.0)));if c.truth(left){B(c.eq(v_dpi_72.get(),D(0.0)))}else{left}}){return Ok(U);}
let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpValidateDpi")?,U,&[v_dpi_72.get()])?;
}
Ok(U)
}
// roccatKoneXpValidateStagePatch @ 294
fn v_roccatKoneXpValidateStagePatch_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_patch_65=Cell::new(U);
store(&v_patch_65,arg(args,0));
{
let v_stageMask_66=c.slot(U);
let v_activeStage_67=Cell::new(U);
let v_dpiX_68=Cell::new(U);
let v_full_69=Cell::new(U);
let v_v_70=v_patch_65.get();c.assign(v_stageMask_66,c.get(v_v_70,S("stageMask"))?);store(&v_activeStage_67,c.get(v_v_70,S("activeStage"))?);store(&v_dpiX_68,c.get(v_v_70,S("dpiX"))?);
store(&v_full_69,D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stageMask_66)])?));if !c.truth(left){B(c.cmp(c.val(v_stageMask_66),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stageMask_66),v_full_69.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: stage mask 0x"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.val(v_stageMask_66)])?,S(" must enable 1 to "),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?,S(" stages")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeStage_67.get()])?));if !c.truth(left){B(c.cmp(v_activeStage_67.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeStage_67.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: active stage "),v_activeStage_67.get(),S(" out of range 0.."),D(c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S("")])])?);
}}
if c.truth(B(!c.eq(D((c.int(D((c.int(c.val(v_stageMask_66))>>(c.int(v_activeStage_67.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0)))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: active stage "),c.add(v_activeStage_67.get(),D(1.0)),S(" is not enabled")])])?);}
if c.truth(B(!c.eq(c.get(v_dpiX_68.get(),S("length"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: expected "),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?,S(" stage values, got "),c.get(v_dpiX_68.get(),S("length"))?,S("")])])?);
}}
let _=c.method(v_dpiX_68.get(),S("forEach"),&[c.func(v_callback_71,false,Some(this),&[v_stageMask_66])])?;
}
Ok(U)
}
// callback @ 318
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_76=caps[0];
let v_dpi_78=Cell::new(U);
let v_stage_79=Cell::new(U);
store(&v_dpi_78,arg(args,0));
store(&v_stage_79,arg(args,1));
Ok(B(c.eq(v_dpi_78.get(),c.get(c.get(c.val(v_patch_76),S("dpiX"))?,v_stage_79.get())?)))
}
// roccatKoneXpStagePatchIsNoop @ 315
fn v_roccatKoneXpStagePatchIsNoop_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_75=Cell::new(U);
let v_patch_76=c.slot(U);
store(&v_settings_75,arg(args,0));
c.assign(v_patch_76,arg(args,1));
{

return Ok({let left={let left=B(c.eq(c.get(v_settings_75.get(),S("stageMask"))?,c.get(c.val(v_patch_76),S("stageMask"))?));if c.truth(left){B(c.eq(c.get(v_settings_75.get(),S("activeStage"))?,c.get(c.val(v_patch_76),S("activeStage"))?))}else{left}};if c.truth(left){c.method(c.get(v_settings_75.get(),S("dpiX"))?,S("every"),&[c.func(v_callback_77,false,Some(this),&[v_patch_76])])?}else{left}});
}
Ok(U)
}
// callback @ 335
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_83=caps[0];
let v_at_84=caps[1];
let v_dpi_86=Cell::new(U);
let v_stage_87=Cell::new(U);
store(&v_dpi_86,arg(args,0));
store(&v_stage_87,arg(args,1));
{
let v_word_88=Cell::new(U);
let v_stored_89=Cell::new(U);
store(&v_word_88,D(c.num(v_dpi_86.get())/c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?)));
store(&v_stored_89,D((c.int(c.get(c.val(v_next_83),c.add(c.get(c.val(v_at_84),S("dpiX"))?,D(c.num(v_stage_87.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(c.val(v_next_83),c.add(c.add(c.get(c.val(v_at_84),S("dpiX"))?,D(c.num(v_stage_87.get())*c.num(D(2.0)))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.eq(v_stored_89.get(),v_word_88.get()))){return Ok(U);}
{'v_loop_90: for elem in c.items(c.list(&[c.get(c.val(v_at_84),S("dpiX"))?,c.get(c.val(v_at_84),S("dpiY"))?]))?{c.step()?;let v_base_91=Cell::new(U);store(&v_base_91,elem);'v_loop_90_next: {{

let _={let obj=c.val(v_next_83);let key=c.add(v_base_91.get(),D(c.num(v_stage_87.get())*c.num(D(2.0))));c.set(obj,key,D((c.int(v_word_88.get())&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_next_83);let key=c.add(c.add(v_base_91.get(),D(c.num(v_stage_87.get())*c.num(D(2.0)))),D(1.0));c.set(obj,key,D((c.int(v_word_88.get())>>(c.int(D(8.0))&31))as f64))?};
}}}}
}
Ok(U)
}
// roccatKoneXpPatchSettings @ 329
fn v_roccatKoneXpPatchSettings_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_81=Cell::new(U);
let v_patch_82=Cell::new(U);
store(&v_current_81,arg(args,0));
store(&v_patch_82,arg(args,1));
{
let v_next_83=c.slot(U);
let v_at_84=c.slot(U);
let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpValidateStagePatch")?,U,&[v_patch_82.get()])?;
c.assign(v_next_83,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readRecord")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,v_current_81.get(),S("settings")])?);
c.assign(v_at_84,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SETTINGS_OFFSET")?);
let _={let obj=c.val(v_next_83);let key=c.get(c.val(v_at_84),S("stageMask"))?;c.set(obj,key,c.get(v_patch_82.get(),S("stageMask"))?)?};
let _={let obj=c.val(v_next_83);let key=c.get(c.val(v_at_84),S("activeStage"))?;c.set(obj,key,c.get(v_patch_82.get(),S("activeStage"))?)?};
let _=c.method(c.get(v_patch_82.get(),S("dpiX"))?,S("forEach"),&[c.func(v_callback_85,false,Some(this),&[v_next_83,v_at_84])])?;
return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"withChecksum")?,U,&[c.val(v_next_83)])?);
}
Ok(U)
}
// roccatKoneXpPollingCode @ 348
fn v_roccatKoneXpPollingCode_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_93=Cell::new(U);
store(&v_hz_93,arg(args,0));
{
let v_code_94=Cell::new(U);
store(&v_code_94,c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_POLLING_RATES")?,S("indexOf"),&[v_hz_93.get()])?);
if c.truth(B(c.cmp(v_code_94.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: "),v_hz_93.get(),S(" Hz is not one of "),c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz")])])?);}
return Ok(v_code_94.get());
}
Ok(U)
}
// roccatKoneXpPatchPolling @ 359
fn v_roccatKoneXpPatchPolling_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_96=Cell::new(U);
let v_hz_97=Cell::new(U);
store(&v_current_96,arg(args,0));
store(&v_hz_97,arg(args,1));
{
let v_code_98=Cell::new(U);
let v_next_99=Cell::new(U);
store(&v_code_98,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPollingCode")?,U,&[v_hz_97.get()])?);
store(&v_next_99,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readRecord")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,v_current_96.get(),S("settings")])?);
let _={let obj=v_next_99.get();let key=c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SETTINGS_OFFSET")?,S("polling"))?;c.set(obj,key,v_code_98.get())?};
return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"withChecksum")?,U,&[v_next_99.get()])?);
}
Ok(U)
}
// roccatKoneXpDpiOptions @ 366
fn v_roccatKoneXpDpiOptions_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_101=Cell::new(U);
store(&v_options_101,c.list(&[]));
{let v_dpi_103=Cell::new(U);store(&v_dpi_103,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MIN")?);'v_loop_102: while c.truth(B(c.cmp(v_dpi_103.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_102_next: {let _=c.method(v_options_101.get(),S("push"),&[v_dpi_103.get()])?;}let _={let old=v_dpi_103.get();let new=c.add(old,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?);store(&v_dpi_103,new);new};}}
return Ok(v_options_101.get());
}
Ok(U)
}
// entryOffset @ 434
fn v_entryOffset_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_105=Cell::new(U);
store(&v_index_105,arg(args,0));
{

return Ok(c.add(c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTONS_OFFSET")?,S("entries"))?,D(c.num(v_index_105.get())*c.num(D(4.0)))));
}
Ok(U)
}
// readEntry @ 437
fn v_readEntry_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_107=Cell::new(U);
let v_index_108=Cell::new(U);
store(&v_report_107,arg(args,0));
store(&v_index_108,arg(args,1));
{
let v_at_109=Cell::new(U);
store(&v_at_109,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"entryOffset")?,U,&[v_index_108.get()])?);
return Ok(c.list(&[c.get(v_report_107.get(),v_at_109.get())?,c.get(v_report_107.get(),c.add(v_at_109.get(),D(1.0)))?,c.get(v_report_107.get(),c.add(v_at_109.get(),D(2.0)))?,c.get(v_report_107.get(),c.add(v_at_109.get(),D(3.0)))?]));
}
Ok(U)
}
// sameEntry @ 441
fn v_sameEntry_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_111=Cell::new(U);
let v_b_112=Cell::new(U);
store(&v_a_111,arg(args,0));
store(&v_b_112,arg(args,1));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_a_111.get(),D(0.0))?,c.get(v_b_112.get(),D(0.0))?));if c.truth(left){B(c.eq(c.get(v_a_111.get(),D(1.0))?,c.get(v_b_112.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_111.get(),D(2.0))?,c.get(v_b_112.get(),D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_111.get(),D(3.0))?,c.get(v_b_112.get(),D(3.0))?))}else{left}});
}
Ok(U)
}
// writeEntry @ 444
fn v_writeEntry_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_114=Cell::new(U);
let v_index_115=Cell::new(U);
let v_entry_116=Cell::new(U);
store(&v_report_114,arg(args,0));
store(&v_index_115,arg(args,1));
store(&v_entry_116,arg(args,2));
{
let v_at_117=Cell::new(U);
store(&v_at_117,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"entryOffset")?,U,&[v_index_115.get()])?);
let _={let obj=v_report_114.get();let key=v_at_117.get();c.set(obj,key,c.get(v_entry_116.get(),D(0.0))?)?};
let _={let obj=v_report_114.get();let key=c.add(v_at_117.get(),D(1.0));c.set(obj,key,c.get(v_entry_116.get(),D(1.0))?)?};
let _={let obj=v_report_114.get();let key=c.add(v_at_117.get(),D(2.0));c.set(obj,key,c.get(v_entry_116.get(),D(2.0))?)?};
let _={let obj=v_report_114.get();let key=c.add(v_at_117.get(),D(3.0));c.set(obj,key,c.get(v_entry_116.get(),D(3.0))?)?};
}
Ok(U)
}
// callback @ 459
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_typ_123=caps[0];
let v_b2_122=caps[1];
let v_action_127=Cell::new(U);
store(&v_action_127,arg(args,0));
Ok({let left=B(c.eq(c.get(v_action_127.get(),S("typ"))?,c.val(v_typ_123)));if c.truth(left){B(c.eq(c.get(v_action_127.get(),S("b2"))?,c.val(v_b2_122)))}else{left}})
}
// roccatKoneXpDescribeButton @ 456
fn v_roccatKoneXpDescribeButton_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_119=Cell::new(U);
store(&v_entry_119,arg(args,0));
{
let v_b0_120=Cell::new(U);
let v_b1_121=Cell::new(U);
let v_b2_122=c.slot(U);
let v_typ_123=c.slot(U);
let v_v_124=v_entry_119.get();store(&v_b0_120,c.get(v_v_124,D(0.0))?);store(&v_b1_121,c.get(v_v_124,D(1.0))?);c.assign(v_b2_122,c.get(v_v_124,D(2.0))?);c.assign(v_typ_123,c.get(v_v_124,D(3.0))?);
if c.truth({let left=B(c.eq(v_b0_120.get(),D(0.0)));if c.truth(left){B(c.eq(v_b1_121.get(),D(0.0)))}else{left}}){{
let v_known_125=Cell::new(U);
store(&v_known_125,c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_126,false,Some(this),&[v_typ_123,v_b2_122])])?);
if c.truth(v_known_125.get()){return Ok(c.get(v_known_125.get(),S("label"))?);}
}}
return Ok(c.concat(&[S("Custom ("),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_b0_120.get()])?,S(" "),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[v_b1_121.get()])?,S(" "),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.val(v_b2_122)])?,S(" "),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"hex")?,U,&[c.val(v_typ_123)])?,S(")")]));
}
Ok(U)
}
// roccatKoneXpIsProfileCycle @ 465
fn v_roccatKoneXpIsProfileCycle_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_129=Cell::new(U);
store(&v_entry_129,arg(args,0));
{

return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"sameEntry")?,U,&[v_entry_129.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PROFILE_CYCLE_ENTRY")?])?);
}
Ok(U)
}
// callback @ 470
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_131=caps[0];
let v_entry_135=Cell::new(U);
store(&v_entry_135,arg(args,0));
Ok(B(c.eq(c.get(v_entry_135.get(),S("label"))?,c.val(v_action_131))))
}
// roccatKoneXpEncodeButtonAction @ 469
fn v_roccatKoneXpEncodeButtonAction_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_131=c.slot(U);
c.assign(v_action_131,arg(args,0));
{
let v_known_132=Cell::new(U);
let v_custom_133=Cell::new(U);
store(&v_known_132,c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_134,false,Some(this),&[v_action_131])])?);
if c.truth(v_known_132.get()){return Ok(c.list(&[D(0.0),D(0.0),c.get(v_known_132.get(),S("b2"))?,c.get(v_known_132.get(),S("typ"))?]));}
store(&v_custom_133,c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"CUSTOM_ENTRY")?,S("exec"),&[c.val(v_action_131)])?);
if c.truth(v_custom_133.get()){{

return Ok(c.list(&[c.call(c.global("parseInt"),U,&[c.get(v_custom_133.get(),D(1.0))?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.get(v_custom_133.get(),D(2.0))?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.get(v_custom_133.get(),D(3.0))?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.get(v_custom_133.get(),D(4.0))?,D(16.0)])?]));
}}
return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: unknown button action \""),c.val(v_action_131),S("\"")])])?);
}
Ok(U)
}
// callback @ 481
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_138=Cell::new(U);
store(&v_action_138,arg(args,0));
Ok(c.get(v_action_138.get(),S("label"))?)
}
// roccatKoneXpButtonOptions @ 480
fn v_roccatKoneXpButtonOptions_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_137,false,Some(this),&[])])?);
}
Ok(U)
}
// roccatKoneXpButtonIndex @ 483
fn v_roccatKoneXpButtonIndex_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_140=Cell::new(U);
store(&v_name_140,arg(args,0));
{
let v_index_141=Cell::new(U);
store(&v_index_141,c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_NAMES")?,S("indexOf"),&[v_name_140.get()])?);
if c.truth(B(c.cmp(v_index_141.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: no \""),v_name_140.get(),S("\" button")])])?);}
return Ok(v_index_141.get());
}
Ok(U)
}
// roccatKoneXpValidateButtonMapping @ 494
fn v_roccatKoneXpValidateButtonMapping_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_143=Cell::new(U);
let v_action_144=Cell::new(U);
store(&v_button_143,arg(args,0));
store(&v_action_144,arg(args,1));
{
let v_index_145=Cell::new(U);
let v_entry_146=Cell::new(U);
store(&v_index_145,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpButtonIndex")?,U,&[v_button_143.get()])?);
store(&v_entry_146,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpEncodeButtonAction")?,U,&[v_action_144.get()])?);
if c.truth({let left=B(c.eq(v_index_145.get(),D(0.0)));if c.truth(left){B(!c.eq(v_action_144.get(),S("Left click")))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: the Left button stays \"Left click\" (asked for \""),v_action_144.get(),S("\")")])])?);
}}
return Ok(c.obj(&[(S("index"),v_index_145.get()),
(S("entry"),v_entry_146.get())]));
}
Ok(U)
}
// roccatKoneXpDecodeButtons @ 507
fn v_roccatKoneXpDecodeButtons_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_148=Cell::new(U);
let v_expectedProfile_149=Cell::new(U);
store(&v_report_148,arg(args,0));
store(&v_expectedProfile_149,arg(args,1));
{
let v_full_150=Cell::new(U);
let v_profile_151=Cell::new(U);
let v_entries_152=Cell::new(U);
store(&v_full_150,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readRecord")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,v_report_148.get(),S("buttons"),v_expectedProfile_149.get()])?);
store(&v_profile_151,c.get(v_full_150.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTONS_OFFSET")?,S("profile"))?)?);
store(&v_entries_152,c.list(&[]));
{let v_index_154=Cell::new(U);store(&v_index_154,D(0.0));'v_loop_153: while c.truth(B(c.cmp(v_index_154.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_SLOT_COUNT")?)<0.0)){c.step()?;'v_loop_153_next: {let _=c.method(v_entries_152.get(),S("push"),&[c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readEntry")?,U,&[v_full_150.get(),v_index_154.get()])?])?;}let _={let old=v_index_154.get();let new=c.add(old,D(1.0));store(&v_index_154,new);new};}}
return Ok(c.obj(&[(S("profile"),v_profile_151.get()),
(S("entries"),v_entries_152.get())]));
}
Ok(U)
}
// callback @ 518
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_156=caps[0];
let v_mappings_157=caps[1];
let v_name_159=Cell::new(U);
let v_index_160=Cell::new(U);
store(&v_name_159,arg(args,0));
store(&v_index_160,arg(args,1));
{

let _={let obj=c.val(v_mappings_157);let key=v_name_159.get();c.set(obj,key,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDescribeButton")?,U,&[c.get(c.get(c.val(v_buttons_156),S("entries"))?,v_index_160.get())?])?)?};
}
Ok(U)
}
// roccatKoneXpButtonMappings @ 516
fn v_roccatKoneXpButtonMappings_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_156=c.slot(U);
c.assign(v_buttons_156,arg(args,0));
{
let v_mappings_157=c.slot(U);
c.assign(v_mappings_157,c.obj(&[]));
let _=c.method(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_NAMES")?,S("forEach"),&[c.func(v_callback_158,false,Some(this),&[v_buttons_156,v_mappings_157])])?;
return Ok(c.val(v_mappings_157));
}
Ok(U)
}
// callback @ 533
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_168=Cell::new(U);
store(&v_value_168,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_168.get()])?));if !c.truth(left){B(c.cmp(v_value_168.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_168.get(),D(255.0))>0.0)}else{left}})
}
// roccatKoneXpPatchButtons @ 527
fn v_roccatKoneXpPatchButtons_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_162=Cell::new(U);
let v_patches_163=Cell::new(U);
store(&v_current_162,arg(args,0));
store(&v_patches_163,arg(args,1));
{
let v_next_164=Cell::new(U);
store(&v_next_164,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"readRecord")?,U,&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,v_current_162.get(),S("buttons")])?);
{'v_loop_165: for elem in c.items(v_patches_163.get())?{c.step()?;let v_patch_166=Cell::new(U);store(&v_patch_166,elem);'v_loop_165_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_patch_166.get(),S("index"))?])?));if !c.truth(left){B(c.cmp(c.get(v_patch_166.get(),S("index"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_patch_166.get(),S("index"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_SLOT_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: button index "),c.get(v_patch_166.get(),S("index"))?,S(" out of range 0.."),D(c.num(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BUTTON_SLOT_COUNT")?)-c.num(D(1.0))),S("")])])?);
}}
if c.truth({let left=B(!c.eq(c.get(c.get(v_patch_166.get(),S("entry"))?,S("length"))?,D(4.0)));if !c.truth(left){c.method(c.get(v_patch_166.get(),S("entry"))?,S("some"),&[c.func(v_callback_167,false,Some(this),&[])])?}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Kone XP: a button entry is four bytes 0..255")])?);
}}
let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"writeEntry")?,U,&[v_next_164.get(),c.get(v_patch_166.get(),S("index"))?,c.get(v_patch_166.get(),S("entry"))?])?;
}}}}
return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"withChecksum")?,U,&[v_next_164.get()])?);
}
Ok(U)
}
// roccatKoneXpPlanButtonMapping @ 546
fn v_roccatKoneXpPlanButtonMapping_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_170=Cell::new(U);
let v_button_171=Cell::new(U);
let v_action_172=Cell::new(U);
store(&v_buttons_170,arg(args,0));
store(&v_button_171,arg(args,1));
store(&v_action_172,arg(args,2));
{
let v_index_173=Cell::new(U);
let v_entry_174=Cell::new(U);
let v_patches_175=Cell::new(U);
let v_v_176=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpValidateButtonMapping")?,U,&[v_button_171.get(),v_action_172.get()])?;store(&v_index_173,c.get(v_v_176,S("index"))?);store(&v_entry_174,c.get(v_v_176,S("entry"))?);
store(&v_patches_175,c.list(&[c.obj(&[(S("index"),v_index_173.get()),
(S("entry"),v_entry_174.get())])]));
if c.truth({let left={let left=B(c.eq(v_index_173.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BEHIND_WHEEL_INDEX")?));if c.truth(left){c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"sameEntry")?,U,&[v_entry_174.get(),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DISABLED_ENTRY")?])?}else{left}};if c.truth(left){c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpIsProfileCycle")?,U,&[c.get(c.get(v_buttons_170.get(),S("entries"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BEHIND_WHEEL_SHIFT_INDEX")?)?])?}else{left}}){{

let _=c.method(v_patches_175.get(),S("push"),&[c.obj(&[(S("index"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_BEHIND_WHEEL_SHIFT_INDEX")?),
(S("entry"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DISABLED_ENTRY")?)])])?;
}}
return Ok(v_patches_175.get());
}
Ok(U)
}
// hex @ 556
fn v_hex_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_178=Cell::new(U);
store(&v_value_178,arg(args,0));
{

return Ok(c.method(c.method(v_value_178.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?);
}
Ok(U)
}
