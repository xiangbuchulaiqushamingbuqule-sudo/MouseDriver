// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// motospeed/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_motospeed_index","validateInRange",c.func(v_validateInRange_1,false,None,&[]));
c.define("m_motospeed_index","report",c.func(v_report_6,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildSettingsRequest",c.func(v_motospeedBuildSettingsRequest_10,false,None,&[]));
c.define("m_motospeed_index","motospeedDecodeSettings",c.func(v_motospeedDecodeSettings_11,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildDpiCommand",c.func(v_motospeedBuildDpiCommand_25,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildPollingCommand",c.func(v_motospeedBuildPollingCommand_33,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildDebounceCommand",c.func(v_motospeedBuildDebounceCommand_41,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildSleepCommand",c.func(v_motospeedBuildSleepCommand_43,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildGeneralCommand",c.func(v_motospeedBuildGeneralCommand_45,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildLightingCommand",c.func(v_motospeedBuildLightingCommand_47,false,None,&[]));
c.define("m_motospeed_index","motospeedBuildButtonCommand",c.func(v_motospeedBuildButtonCommand_55,false,None,&[]));
c.define("m_motospeed_index","MOTOSPEED_VENDOR_ID",D(3034.0));
c.define("m_motospeed_index","MOTOSPEED_USAGE_PAGE",D(65473.0));
c.define("m_motospeed_index","MOTOSPEED_SETTINGS_REPORT_ID",D(179.0));
c.define("m_motospeed_index","MOTOSPEED_INPUT_REPORT_ID",D(180.0));
c.define("m_motospeed_index","MOTOSPEED_COMMAND_REPORT_ID",D(181.0));
c.define("m_motospeed_index","MOTOSPEED_PRODUCTS",c.list(&[c.obj(&[(S("productId"),D(65504.0)),
(S("name"),S("Motospeed X6 8K receiver")),
(S("wireless"),B(true)),
(S("verified"),B(false))]),c.obj(&[(S("productId"),D(65521.0)),
(S("name"),S("Motospeed X6")),
(S("wireless"),B(false)),
(S("verified"),B(false))])]));
c.define("m_motospeed_index","MOTOSPEED_POLLING_RATES",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
Ok(U)
}
// validateInRange @ 23
fn v_validateInRange_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_label_5.get(),S(" must be in the range("),v_min_3.get(),S(", "),v_max_4.get(),S(")")])])?);
}}
}
Ok(U)
}
// report @ 28
fn v_report_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_7=Cell::new(U);
let v_values_8=Cell::new(U);
store(&v_reportId_7,arg(args,0));
store(&v_values_8,arg(args,1));
{
let v_data_9=Cell::new(U);
store(&v_data_9,c.new_(c.global("Uint8Array"),&[{if c.truth(B(c.eq(v_reportId_7.get(),c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_SETTINGS_REPORT_ID")?))){D(63.0)}else{D(20.0)}}])?);
let _=c.method(v_data_9.get(),S("set"),&[v_values_8.get()])?;
return Ok(c.obj(&[(S("reportId"),v_reportId_7.get()),
(S("data"),v_data_9.get())]));
}
Ok(U)
}
// motospeedBuildSettingsRequest @ 41
fn v_motospeedBuildSettingsRequest_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_SETTINGS_REPORT_ID")?,c.list(&[D(6.0)])])?);
}
Ok(U)
}
// motospeedDecodeSettings @ 55
fn v_motospeedDecodeSettings_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_12=Cell::new(U);
let v_wireless_13=Cell::new(U);
store(&v_data_12,arg(args,0));
store(&v_wireless_13,arg(args,1));
{
let v_bytes_14=Cell::new(U);
let v_packetView_15=Cell::new(U);
let v_dpiStages_16=Cell::new(U);
let v_activeDpiStage_17=Cell::new(U);
let v_dpiStageCount_18=Cell::new(U);
let v_pollingRateHz_19=Cell::new(U);
let v_settingsByte_20=Cell::new(U);
let v_batteryPercentage_21=Cell::new(U);
let v_validBattery_22=Cell::new(U);
store(&v_bytes_14,c.new_(c.global("Uint8Array"),&[c.get(v_data_12.get(),S("buffer"))?,c.get(v_data_12.get(),S("byteOffset"))?,c.get(v_data_12.get(),S("byteLength"))?])?);
if c.truth({let left=B(c.cmp(c.get(v_bytes_14.get(),S("length"))?,D(20.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_bytes_14.get(),D(0.0))?,D(6.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid Motospeed settings reply.")])?);
}}
store(&v_packetView_15,c.new_(c.global("DataView"),&[c.get(v_bytes_14.get(),S("buffer"))?,c.get(v_bytes_14.get(),S("byteOffset"))?,c.get(v_bytes_14.get(),S("byteLength"))?])?);
store(&v_dpiStages_16,c.list(&[c.method(v_packetView_15.get(),S("getUint16"),&[D(5.0),B(true)])?,c.method(v_packetView_15.get(),S("getUint16"),&[D(7.0),B(true)])?,c.method(v_packetView_15.get(),S("getUint16"),&[D(9.0),B(true)])?,c.method(v_packetView_15.get(),S("getUint16"),&[D(11.0),B(true)])?,c.method(v_packetView_15.get(),S("getUint16"),&[D(13.0),B(true)])?]));
store(&v_activeDpiStage_17,c.get(v_bytes_14.get(),D(4.0))?);
store(&v_dpiStageCount_18,c.get(v_bytes_14.get(),D(16.0))?);
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_dpiStageCount_18.get(),D(1.0),D(5.0),S("DPI Stage Count")])?;
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_activeDpiStage_17.get(),D(0.0),D(c.num(v_dpiStageCount_18.get())-c.num(D(1.0))),S("Active DPI stage")])?;
store(&v_pollingRateHz_19,c.get(c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_POLLING_RATES")?,D((c.int(c.get(v_bytes_14.get(),D(2.0))?)>>(c.int(D(4.0))&31))as f64))?);
if c.truth(B(c.eq(v_pollingRateHz_19.get(),U))){{

return Err(c.new_(c.global("Error"),&[S("Unknown Motospeed polling rate in reply.")])?);
}}
{'v_loop_23: for elem in c.items(c.method(v_dpiStages_16.get(),S("slice"),&[D(0.0),v_dpiStageCount_18.get()])?)?{c.step()?;let v_dpi_24=Cell::new(U);store(&v_dpi_24,elem);'v_loop_23_next: {{

let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_dpi_24.get(),D(100.0),D(26000.0),S("DPI")])?;
}}}}
store(&v_settingsByte_20,c.get(v_bytes_14.get(),D(15.0))?);
store(&v_batteryPercentage_21,D((c.int(c.get(v_bytes_14.get(),D(19.0))?)&c.int(D(127.0)))as f64));
store(&v_validBattery_22,{let left=v_wireless_13.get();if c.truth(left){B(c.cmp(v_batteryPercentage_21.get(),D(100.0))<=0.0)}else{left}});
return Ok(c.obj(&[(S("dpiStages"),v_dpiStages_16.get()),
(S("activeDpiStage"),v_activeDpiStage_17.get()),
(S("dpiStageCount"),v_dpiStageCount_18.get()),
(S("pollingRateHz"),v_pollingRateHz_19.get()),
(S("settingsByte"),v_settingsByte_20.get()),
(S("liftOffDistanceCode"),D((c.int(v_settingsByte_20.get())&c.int(D(3.0)))as f64)),
(S("liftOffDistance"),{if c.truth(B(c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(3.0)))as f64),D(1.0)))){S("Low")}else{{if c.truth(B(c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(3.0)))as f64),D(2.0)))){S("High")}else{Null}}}}),
(S("motionSync"),B(!c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(4.0)))as f64),D(0.0)))),
(S("angleSnapping"),B(!c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(8.0)))as f64),D(0.0)))),
(S("rippleControl"),B(!c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(16.0)))as f64),D(0.0)))),
(S("invertScroll"),B(!c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(64.0)))as f64),D(0.0)))),
(S("esportsMode"),B(!c.eq(D((c.int(v_settingsByte_20.get())&c.int(D(128.0)))as f64),D(0.0)))),
(S("debounceMs"),c.get(v_bytes_14.get(),D(17.0))?),
(S("sleepMinutes"),c.get(v_bytes_14.get(),D(18.0))?),
(S("batteryPercent"),{if c.truth(v_validBattery_22.get()){v_batteryPercentage_21.get()}else{Null}}),
(S("charging"),{if c.truth(v_validBattery_22.get()){B(!c.eq(D((c.int(c.get(v_bytes_14.get(),D(19.0))?)&c.int(D(128.0)))as f64),D(0.0)))}else{Null}})]));
}
Ok(U)
}
// callback @ 130
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packetView_29=caps[0];
let v_dpi_31=Cell::new(U);
let v_index_32=Cell::new(U);
store(&v_dpi_31,arg(args,0));
store(&v_index_32,arg(args,1));
{

let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_dpi_31.get(),D(100.0),D(26000.0),S("DPI")])?;
if c.truth(B(!c.eq(D(c.num(v_dpi_31.get())%c.num(D(100.0))),D(0.0)))){return Err(c.new_(c.global("RangeError"),&[S("DPI be divisible by 100")])?);}
let _=c.method(c.val(v_packetView_29),S("setUint16"),&[c.add(D(4.0),D(c.num(v_index_32.get())*c.num(D(2.0)))),v_dpi_31.get(),B(true)])?;
}
Ok(U)
}
// motospeedBuildDpiCommand @ 116
fn v_motospeedBuildDpiCommand_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_options_26=Cell::new(U);
store(&v_options_26,arg(args,0));
{
let v_dpiCount_27=Cell::new(U);
let v_packet_28=Cell::new(U);
let v_packetView_29=c.slot(U);
if c.truth(B(!c.eq(c.get(c.get(v_options_26.get(),S("dpiStages"))?,S("length"))?,D(5.0)))){{

return Err(c.new_(c.global("RangeError"),&[S("Motospeed requires five DPI slot values.")])?);
}}
store(&v_dpiCount_27,{let left=c.get(v_options_26.get(),S("dpiStageCount"))?;if left.nil(){D(0.0)}else{left}});
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_dpiCount_27.get(),D(0.0),D(5.0),S("DPI stage count")])?;
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[c.get(v_options_26.get(),S("activeDpiStage"))?,D(0.0),D(c.num({let left=v_dpiCount_27.get();if !c.truth(left){D(5.0)}else{left}})-c.num(D(1.0))),S("Active DPI stage")])?;
store(&v_packet_28,c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(64.0),D(255.0),c.get(v_options_26.get(),S("activeDpiStage"))?,D(255.0)])])?);
c.assign(v_packetView_29,c.new_(c.global("DataView"),&[c.get(c.get(v_packet_28.get(),S("data"))?,S("buffer"))?])?);
let _=c.method(c.get(v_options_26.get(),S("dpiStages"))?,S("forEach"),&[c.func(v_callback_30,false,Some(this),&[v_packetView_29])])?;
let _={let obj=c.get(v_packet_28.get(),S("data"))?;let key=D(14.0);c.set(obj,key,v_dpiCount_27.get())?};
return Ok(v_packet_28.get());
}
Ok(U)
}
// callback @ 156
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_packetView_37=caps[0];
let v_rate_39=Cell::new(U);
let v_slot_40=Cell::new(U);
store(&v_rate_39,arg(args,0));
store(&v_slot_40,arg(args,1));
Ok(c.method(c.val(v_packetView_37),S("setUint16"),&[c.add(D(4.0),D(c.num(v_slot_40.get())*c.num(D(2.0)))),v_rate_39.get(),B(true)])?)
}
// motospeedBuildPollingCommand @ 149
fn v_motospeedBuildPollingCommand_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_34=Cell::new(U);
store(&v_hz_34,arg(args,0));
{
let v_index_35=Cell::new(U);
let v_packet_36=Cell::new(U);
let v_packetView_37=c.slot(U);
store(&v_index_35,c.method(c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_POLLING_RATES")?,S("indexOf"),&[v_hz_34.get()])?);
if c.truth(B(c.cmp(v_index_35.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[S("Motospeed polling rate out of range.")])?);
}}
store(&v_packet_36,c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(65.0),D(255.0),v_index_35.get(),D(255.0)])])?);
c.assign(v_packetView_37,c.new_(c.global("DataView"),&[c.get(c.get(v_packet_36.get(),S("data"))?,S("buffer"))?])?);
let _=c.method(c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_POLLING_RATES")?,S("forEach"),&[c.func(v_callback_38,false,Some(this),&[v_packetView_37])])?;
return Ok(v_packet_36.get());
}
Ok(U)
}
// motospeedBuildDebounceCommand @ 168
fn v_motospeedBuildDebounceCommand_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_42=Cell::new(U);
store(&v_ms_42,arg(args,0));
{

let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_ms_42.get(),D(0.0),D(20.0),S("Debounce time")])?;
return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(67.0),v_ms_42.get()])])?);
}
Ok(U)
}
// motospeedBuildSleepCommand @ 181
fn v_motospeedBuildSleepCommand_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_minutes_44=Cell::new(U);
store(&v_minutes_44,arg(args,0));
{

let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_minutes_44.get(),D(1.0),D(60.0),S("Sleep time in minutes")])?;
return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(10.0),D(1.0),v_minutes_44.get()])])?);
}
Ok(U)
}
// motospeedBuildGeneralCommand @ 200
fn v_motospeedBuildGeneralCommand_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_46=Cell::new(U);
store(&v_settings_46,arg(args,0));
{

if c.truth(B(c.eq(c.method(c.list(&[S("Low"),S("High")]),S("includes"),&[c.get(v_settings_46.get(),S("liftOffDistance"))?])?,B(false)))){{

return Err(c.new_(c.global("RangeError"),&[S("Motospeed lift-off distance must be Low or High.")])?);
}}
return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(66.0),{if c.truth(B(c.eq(c.get(v_settings_46.get(),S("liftOffDistance"))?,S("Low")))){D(1.0)}else{D(2.0)}},{if c.truth(c.get(v_settings_46.get(),S("motionSync"))?){D(1.0)}else{D(2.0)}},{if c.truth(c.get(v_settings_46.get(),S("angleSnapping"))?){D(1.0)}else{D(2.0)}},{if c.truth(c.get(v_settings_46.get(),S("rippleControl"))?){D(1.0)}else{D(2.0)}},D(0.0),{if c.truth(c.get(v_settings_46.get(),S("invertScroll"))?){D(2.0)}else{D(1.0)}},{if c.truth(c.get(v_settings_46.get(),S("esportsMode"))?){D(2.0)}else{D(1.0)}}])])?);
}
Ok(U)
}
// callback @ 251
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_53=Cell::new(U);
store(&v_value_53,arg(args,0));
Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_value_53.get(),D(0.0),D(255.0),S("RGB component")])?)
}
// motospeedBuildLightingCommand @ 226
fn v_motospeedBuildLightingCommand_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_48=Cell::new(U);
store(&v_lighting_48,arg(args,0));
{
let v_color_49=Cell::new(U);
let v_mode_50=Cell::new(U);
if c.truth(B(c.eq(c.get(v_lighting_48.get(),S("mode"))?,S("off")))){{

return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&[D(36.0)])])?);
}}
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[c.get(v_lighting_48.get(),S("brightness"))?,D(0.0),D(255.0),S("Brightness")])?;
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[c.get(v_lighting_48.get(),S("speed"))?,D(0.0),D(255.0),S("Lighting speed")])?;
store(&v_color_49,U);
store(&v_mode_50,U);
'v_switch_51:{let disc=c.get(v_lighting_48.get(),S("mode"))?;let start=if c.eq(disc,S("rainbow")){0}else if c.eq(disc,S("static")){1}else if c.eq(disc,S("breathing")){2}else {3};if start<=0 {let _={store(&v_color_49,c.list(&[D(255.0),D(0.0),D(0.0)]))};
let _={store(&v_mode_50,D(3.0))};
break 'v_switch_51;}
if start<=1 {let _={store(&v_color_49,c.get(v_lighting_48.get(),S("color"))?)};
let _={store(&v_mode_50,D(1.0))};
break 'v_switch_51;}
if start<=2 {let _={store(&v_color_49,c.get(v_lighting_48.get(),S("color"))?)};
let _={store(&v_mode_50,D(2.0))};
break 'v_switch_51;}
if start<=3 {let _={store(&v_color_49,c.list(&[D(255.0),D(0.0),D(0.0)]))};
let _={store(&v_mode_50,D(3.0))};}}
let _=c.method(v_color_49.get(),S("forEach"),&[c.func(v_callback_52,false,Some(this),&[])])?;
return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_COMMAND_REPORT_ID")?,c.list(&{let mut v_v_54=Vec::new();v_v_54.push(D(36.0));v_v_54.push(v_mode_50.get());v_v_54.push(c.get(v_lighting_48.get(),S("brightness"))?);v_v_54.push(c.get(v_lighting_48.get(),S("speed"))?);v_v_54.extend(c.items(v_color_49.get())?);v_v_54})])?);
}
Ok(U)
}
// motospeedBuildButtonCommand @ 260
fn v_motospeedBuildButtonCommand_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_56=Cell::new(U);
let v_mapping_57=Cell::new(U);
store(&v_button_56,arg(args,0));
store(&v_mapping_57,arg(args,1));
{
let v_features_58=Cell::new(U);
let v_code_59=Cell::new(U);
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_button_56.get(),D(0.0),D(4.0),S("Button index")])?;
store(&v_features_58,c.obj(&[(S("mouse"),D(1.0)),
(S("multimedia"),D(3.0)),
(S("dpi"),D(5.0)),
(S("lighting"),D(6.0)),
(S("shortcut"),D(8.0)),
(S("disabled"),D(9.0))]));
store(&v_code_59,{if c.truth(B(c.eq(c.get(v_mapping_57.get(),S("kind"))?,S("disabled")))){D(0.0)}else{c.get(v_mapping_57.get(),S("code"))?}});
let _=c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"validateInRange")?,U,&[v_code_59.get(),D(0.0),D(16777215.0),S("Button mapping code")])?;
return Ok(c.call(c.load("m_motospeed_index",super::m_motospeed_index::init,"report")?,U,&[c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_SETTINGS_REPORT_ID")?,c.list(&[D(82.0),v_button_56.get(),D(0.0),c.get(v_features_58.get(),c.get(v_mapping_57.get(),S("kind"))?)?,D(((c.int(v_code_59.get())as u32)>>(c.int(D(16.0))&31))as f64),D((c.int(D(((c.int(v_code_59.get())as u32)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_code_59.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
