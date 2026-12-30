// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// compx/x11-config.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_compx_x11_config","x11PowerChecksum",c.func(v_x11PowerChecksum_1,false,None,&[]));
c.define("m_compx_x11_config","decodeX11PowerReport",c.func(v_decodeX11PowerReport_6,false,None,&[]));
c.define("m_compx_x11_config","buildX11PowerReport",c.func(v_buildX11PowerReport_17,false,None,&[]));
c.define("m_compx_x11_config","decodeX11ButtonReport",c.func(v_decodeX11ButtonReport_29,false,None,&[]));
c.define("m_compx_x11_config","buildX11ButtonReport",c.func(v_buildX11ButtonReport_42,false,None,&[]));
c.define("m_compx_x11_config","buildX11MacroReports",c.func(v_buildX11MacroReports_52,false,None,&[]));
c.define("m_compx_x11_config","buildX11QueryRequest",c.func(v_buildX11QueryRequest_80,false,None,&[]));
c.define("m_compx_x11_config","x11QueryReady",c.func(v_x11QueryReady_85,false,None,&[]));
c.define("m_compx_x11_config","normalizeX11Report",c.func(v_normalizeX11Report_87,false,None,&[]));
c.define("m_compx_x11_config","decodeX11PollingReport",c.func(v_decodeX11PollingReport_92,false,None,&[]));
c.define("m_compx_x11_config","decodeX11FirmwareVersion",c.func(v_decodeX11FirmwareVersion_96,false,None,&[]));
c.define("m_compx_x11_config","X11_QUERY_REPORT_ID",D(160.0));
c.define("m_compx_x11_config","X11_POWER_REPORT_ID",D(5.0));
c.define("m_compx_x11_config","X11_POLLING_REPORT_ID",D(6.0));
c.define("m_compx_x11_config","X11_BUTTON_REPORT_ID",D(8.0));
c.define("m_compx_x11_config","X11_MACRO_REPORT_ID",D(9.0));
c.define("m_compx_x11_config","X11_VERSION_REPORT_ID",D(11.0));
c.define("m_compx_x11_config","X11_REPORT_LENGTHS",c.obj(&[(S("4"),D(56.0)),
(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,D(15.0)),
(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,D(9.0)),
(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,D(59.0)),
(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,D(8.0))]));
c.define("m_compx_x11_config","X11_SLEEP_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(60.0))]),c.func(v_callback_99,false,Some(this),&[])])?);
c.define("m_compx_x11_config","X11_DEBOUNCE_OPTIONS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(24.0))]),c.func(v_callback_102,false,Some(this),&[])])?);
c.define("m_compx_x11_config","X11_LIGHT_MODES",c.list(&[S("Off"),S("Static"),S("Breathing single"),S("Neon"),S("Breathing random"),S("Static DPI"),S("Breathing DPI")]));
c.define("m_compx_x11_config","X11_LIGHT_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_compx_x11_config","X11_LIGHT_BRIGHTNESS",c.list(&[D(13.0),D(25.0),D(38.0),D(50.0),D(63.0),D(75.0),D(88.0),D(100.0)]));
c.define("m_compx_x11_config","X11_BUTTON_SLOTS",c.obj(&[(S("Left"),D(0.0)),
(S("Right"),D(1.0)),
(S("Middle"),D(2.0)),
(S("Forward"),D(6.0)),
(S("Back"),D(7.0))]));
c.define("m_compx_x11_config","X11_BUTTON_READ_ORDER",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(-c.num(D(1.0))),D(7.0),D(4.0),D(5.0),D(8.0),D(9.0),D(10.0),D(11.0),D(12.0),D(13.0),D(14.0),D(15.0),D(17.0),D(16.0)]));
c.define("m_compx_x11_config","POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)])])])?);
Ok(U)
}
// callback @ 36
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_4=Cell::new(U);
let v_byte_5=Cell::new(U);
store(&v_sum_4,arg(args,0));
store(&v_byte_5,arg(args,1));
Ok(c.add(v_sum_4.get(),v_byte_5.get()))
}
// x11PowerChecksum @ 35
fn v_x11PowerChecksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_2=Cell::new(U);
store(&v_report_2,arg(args,0));
{

return Ok(c.method(c.method(v_report_2.get(),S("subarray"),&[D(3.0),D(11.0)])?,S("reduce"),&[c.func(v_callback_3,false,Some(this),&[]),D(0.0)])?);
}
Ok(U)
}
// callback @ 51
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_16=Cell::new(U);
store(&v_byte_16,arg(args,0));
Ok(c.method(c.method(v_byte_16.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// decodeX11PowerReport @ 38
fn v_decodeX11PowerReport_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_7=Cell::new(U);
store(&v_data_7,arg(args,0));
{
let v_report_8=Cell::new(U);
let v_sleepSeconds_9=Cell::new(U);
let v_debounceMs_10=Cell::new(U);
let v_brightness_11=Cell::new(U);
let v_lightSpeed_12=Cell::new(U);
let v_deepSleepMinutes_13=Cell::new(U);
let v_color_14=Cell::new(U);
store(&v_report_8,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?,v_data_7.get()])?);
if c.truth({let left={let left=B(!c.truth(v_report_8.get()));if !c.truth(left){B(c.cmp(c.get(v_report_8.get(),S("length"))?,D(13.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(v_report_8.get(),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
if c.truth(B(!c.eq(c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"x11PowerChecksum")?,U,&[v_report_8.get()])?,D((c.int(D((c.int(c.get(v_report_8.get(),D(11.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_report_8.get(),D(12.0))?))as f64)))){return Ok(Null);}
store(&v_sleepSeconds_9,D(c.num(c.get(v_report_8.get(),D(9.0))?)*c.num(D(30.0))));
store(&v_debounceMs_10,D(c.num(c.get(v_report_8.get(),D(10.0))?)*c.num(D(2.0))));
if c.truth({let left=B(!c.truth(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_SLEEP_OPTIONS")?,S("includes"),&[v_sleepSeconds_9.get()])?));if !c.truth(left){B(!c.truth(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_DEBOUNCE_OPTIONS")?,S("includes"),&[v_debounceMs_10.get()])?))}else{left}}){return Ok(Null);}
store(&v_brightness_11,D((c.int(c.get(v_report_8.get(),D(5.0))?)&c.int(D(15.0)))as f64));
store(&v_lightSpeed_12,D(c.num(D(6.0))-c.num(D((c.int(c.get(v_report_8.get(),D(4.0))?)&c.int(D(15.0)))as f64))));
store(&v_deepSleepMinutes_13,D((c.int(D((c.int(c.get(v_report_8.get(),D(4.0))?)&c.int(D(240.0)))as f64))|c.int(D((c.int(c.get(v_report_8.get(),D(5.0))?)>>(c.int(D(4.0))&31))as f64)))as f64));
store(&v_color_14,c.concat(&[S("#"),c.method(c.method(c.global("Array"),S("from"),&[c.method(v_report_8.get(),S("subarray"),&[D(6.0),D(9.0)])?,c.func(v_callback_15,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
return Ok(c.obj(&[(S("sleepSeconds"),v_sleepSeconds_9.get()),
(S("debounceMs"),v_debounceMs_10.get()),
(S("deepSleepMinutes"),v_deepSleepMinutes_13.get()),
(S("lightMode"),D((c.int(c.get(v_report_8.get(),D(3.0))?)>>(c.int(D(4.0))&31))as f64)),
(S("lightSpeed"),v_lightSpeed_12.get()),
(S("brightness"),v_brightness_11.get()),
(S("color"),v_color_14.get()),
(S("base"),c.method(v_report_8.get(),S("slice"),&[D(0.0),c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_REPORT_LENGTHS")?,c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?)?])?)]));
}
Ok(U)
}
// callback @ 94
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changes_19=caps[0];
let v_offset_28=Cell::new(U);
store(&v_offset_28,arg(args,0));
Ok(c.call(c.global("parseInt"),U,&[c.method(c.get(c.val(v_changes_19),S("color"))?,S("slice"),&[v_offset_28.get(),c.add(v_offset_28.get(),D(2.0))])?,D(16.0)])?)
}
// buildX11PowerReport @ 55
fn v_buildX11PowerReport_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_base_18=Cell::new(U);
let v_changes_19=c.slot(U);
let v_wired_20=Cell::new(U);
store(&v_base_18,arg(args,0));
c.assign(v_changes_19,arg(args,1));
let v_v_21=arg(args,2);store(&v_wired_20,if v_v_21.undef(){B(false)}else{v_v_21});
{
let v_power_22=Cell::new(U);
let v_sleepSeconds_23=Cell::new(U);
let v_debounceMs_24=Cell::new(U);
let v_report_25=Cell::new(U);
store(&v_power_22,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"decodeX11PowerReport")?,U,&[v_base_18.get()])?);
if c.truth(B(!c.truth(v_power_22.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return a valid power settings report.")])?);}
store(&v_sleepSeconds_23,{let left=c.get(c.val(v_changes_19),S("sleepSeconds"))?;if left.nil(){c.get(v_power_22.get(),S("sleepSeconds"))?}else{left}});
store(&v_debounceMs_24,{let left=c.get(c.val(v_changes_19),S("debounceMs"))?;if left.nil(){c.get(v_power_22.get(),S("debounceMs"))?}else{left}});
if c.truth(B(!c.truth(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_SLEEP_OPTIONS")?,S("includes"),&[v_sleepSeconds_23.get()])?))){return Err(c.new_(c.global("RangeError"),&[S("Sleep time must be 30 to 1800 seconds, in 30-second steps.")])?);}
if c.truth(B(!c.truth(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_DEBOUNCE_OPTIONS")?,S("includes"),&[v_debounceMs_24.get()])?))){return Err(c.new_(c.global("RangeError"),&[S("Debounce time must be an even 4 to 50 ms.")])?);}
store(&v_report_25,c.new_(c.global("Uint8Array"),&[c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_REPORT_LENGTHS")?,c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POWER_REPORT_ID")?)?])?);
let _=c.method(v_report_25.get(),S("set"),&[c.get(v_power_22.get(),S("base"))?])?;
if c.truth(B(!c.eq(c.get(c.val(v_changes_19),S("lightMode"))?,U))){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_changes_19),S("lightMode"))?])?));if !c.truth(left){B(c.cmp(c.get(c.val(v_changes_19),S("lightMode"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_changes_19),S("lightMode"))?,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_MODES")?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Unsupported X11 lighting mode.")])?);
}}
let _={let obj=v_report_25.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.get(c.val(v_changes_19),S("lightMode"))?)<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_report_25.get(),D(3.0))?)&c.int(D(15.0)))as f64)))as f64))?};
}}
if c.truth(B(!c.eq(c.get(c.val(v_changes_19),S("deepSleepMinutes"))?,U))){{
let v_minutes_26=Cell::new(U);
store(&v_minutes_26,c.get(c.val(v_changes_19),S("deepSleepMinutes"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_26.get()])?));if !c.truth(left){B(c.cmp(v_minutes_26.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_26.get(),D(60.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Deep sleep must be 1 to 60 minutes.")])?);}
let _={let obj=v_report_25.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int(v_minutes_26.get())&c.int(D(240.0)))as f64))|c.int(D((c.int(c.get(v_report_25.get(),D(4.0))?)&c.int(D(15.0)))as f64)))as f64))?};
let _={let obj=v_report_25.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(v_minutes_26.get())&c.int(D(15.0)))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_report_25.get(),D(5.0))?)&c.int(D(15.0)))as f64)))as f64))?};
}}
if c.truth(B(!c.eq(c.get(c.val(v_changes_19),S("lightSpeed"))?,U))){{

if c.truth(B(!c.truth(c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_LIGHT_SPEEDS")?,S("includes"),&[c.get(c.val(v_changes_19),S("lightSpeed"))?])?))){return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 lighting speed.")])?);}
let _={let obj=v_report_25.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_report_25.get(),D(4.0))?)&c.int(D(240.0)))as f64))|c.int(D(c.num(D(6.0))-c.num(c.get(c.val(v_changes_19),S("lightSpeed"))?))))as f64))?};
}}
if c.truth(B(!c.eq(c.get(c.val(v_changes_19),S("brightness"))?,U))){{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(c.val(v_changes_19),S("brightness"))?])?));if !c.truth(left){B(c.cmp(c.get(c.val(v_changes_19),S("brightness"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(c.val(v_changes_19),S("brightness"))?,D(8.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 brightness.")])?);
}}
let _={let obj=v_report_25.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_report_25.get(),D(5.0))?)&c.int(D(240.0)))as f64))|c.int(c.get(c.val(v_changes_19),S("brightness"))?))as f64))?};
}}
if c.truth(B(!c.eq(c.get(c.val(v_changes_19),S("color"))?,U))){{

if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[c.get(c.val(v_changes_19),S("color"))?])?))){return Err(c.new_(c.global("TypeError"),&[S("X11 lighting color must be #rrggbb.")])?);}
let _=c.method(v_report_25.get(),S("set"),&[c.method(c.list(&[D(1.0),D(3.0),D(5.0)]),S("map"),&[c.func(v_callback_27,false,Some(this),&[v_changes_19])])?,D(6.0)])?;
}}
let _={let obj=v_report_25.get();let key=D(9.0);c.set(obj,key,D(c.num(v_sleepSeconds_23.get())/c.num(D(30.0))))?};
let _={let obj=v_report_25.get();let key=D(10.0);c.set(obj,key,D(c.num(v_debounceMs_24.get())/c.num(D(2.0))))?};
let _=c.method(c.new_(c.global("DataView"),&[c.get(v_report_25.get(),S("buffer"))?])?,S("setUint16"),&[D(11.0),c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"x11PowerChecksum")?,U,&[v_report_25.get()])?])?;
return Ok({if c.truth(v_wired_20.get()){c.method(v_report_25.get(),S("subarray"),&[D(0.0),D(13.0)])?}else{v_report_25.get()}});
}
Ok(U)
}
// callback @ 109
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_35=Cell::new(U);
let v_byte_36=Cell::new(U);
store(&v_total_35,arg(args,0));
store(&v_byte_36,arg(args,1));
Ok(c.add(v_total_35.get(),v_byte_36.get()))
}
// callback @ 115
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reordered_33=caps[0];
let v_report_31=caps[1];
let v___38=Cell::new(U);
let v_index_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_index_39,arg(args,1));
{
let v_slot_40=Cell::new(U);
let v_offset_41=Cell::new(U);
store(&v_slot_40,{if c.truth(c.val(v_reordered_33)){c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_READ_ORDER")?,v_index_39.get())?}else{v_index_39.get()}});
if c.truth(B(c.cmp(v_slot_40.get(),D(0.0))<0.0)){return Ok(c.list(&[D(1.0),D(0.0),D(0.0)]));}
store(&v_offset_41,c.add(D(3.0),D(c.num(v_slot_40.get())*c.num(D(3.0)))));
return Ok(c.list(&[c.get(c.val(v_report_31),v_offset_41.get())?,c.get(c.val(v_report_31),c.add(v_offset_41.get(),D(1.0)))?,c.get(c.val(v_report_31),c.add(v_offset_41.get(),D(2.0)))?]));
}
Ok(U)
}
// decodeX11ButtonReport @ 105
fn v_decodeX11ButtonReport_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_30=Cell::new(U);
store(&v_data_30,arg(args,0));
{
let v_report_31=c.slot(U);
let v_sum_32=Cell::new(U);
let v_reordered_33=c.slot(U);
c.assign(v_report_31,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,v_data_30.get()])?);
if c.truth({let left={let left=B(!c.truth(c.val(v_report_31)));if !c.truth(left){B(c.cmp(c.get(c.val(v_report_31),S("length"))?,D(59.0))<0.0)}else{left}};if !c.truth(left){B(!c.eq(c.get(c.val(v_report_31),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_sum_32,c.method(c.method(c.val(v_report_31),S("subarray"),&[D(3.0),D(57.0)])?,S("reduce"),&[c.func(v_callback_34,false,Some(this),&[]),D(0.0)])?);
if c.truth(B(!c.eq(v_sum_32.get(),D((c.int(D((c.int(c.get(c.val(v_report_31),D(57.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_report_31),D(58.0))?))as f64)))){return Ok(Null);}
c.assign(v_reordered_33,B(c.eq(c.get(c.val(v_report_31),D(21.0))?,D(60.0))));
if c.truth({let left=B(!c.truth(c.val(v_reordered_33)));if c.truth(left){B(!c.eq(c.get(c.val(v_report_31),D(18.0))?,D(13.0)))}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(18.0))]),c.func(v_callback_37,false,Some(this),&[v_reordered_33,v_report_31])])?);
}
Ok(U)
}
// callback @ 128
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_44=caps[0];
let v_action_47=Cell::new(U);
let v_slot_48=Cell::new(U);
store(&v_action_47,arg(args,0));
store(&v_slot_48,arg(args,1));
Ok(c.method(c.val(v_report_44),S("set"),&[v_action_47.get(),c.add(D(3.0),D(c.num(v_slot_48.get())*c.num(D(3.0))))])?)
}
// callback @ 129
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_50=Cell::new(U);
let v_byte_51=Cell::new(U);
store(&v_total_50,arg(args,0));
store(&v_byte_51,arg(args,1));
Ok(c.add(v_total_50.get(),v_byte_51.get()))
}
// buildX11ButtonReport @ 123
fn v_buildX11ButtonReport_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_actions_43=Cell::new(U);
store(&v_actions_43,arg(args,0));
{
let v_report_44=c.slot(U);
let v_sum_45=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_actions_43.get(),S("length"))?,D(18.0)))){return Err(c.new_(c.global("RangeError"),&[S("The X11 button report requires 18 slots.")])?);}
c.assign(v_report_44,c.new_(c.global("Uint8Array"),&[D(59.0)])?);
let _=c.method(c.val(v_report_44),S("set"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_BUTTON_REPORT_ID")?,c.get(c.val(v_report_44),S("length"))?,D(1.0)])])?;
let _=c.method(v_actions_43.get(),S("forEach"),&[c.func(v_callback_46,false,Some(this),&[v_report_44])])?;
store(&v_sum_45,c.method(c.method(c.val(v_report_44),S("subarray"),&[D(3.0),D(57.0)])?,S("reduce"),&[c.func(v_callback_49,false,Some(this),&[]),D(0.0)])?);
let _=c.method(c.new_(c.global("DataView"),&[c.get(c.val(v_report_44),S("buffer"))?])?,S("setUint16"),&[D(57.0),v_sum_45.get()])?;
return Ok(c.val(v_report_44));
}
Ok(U)
}
// callback @ 154
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_53=caps[0];
let v_index_69=Cell::new(U);
store(&v_index_69,arg(args,0));
{
let v_page_70=Cell::new(U);
store(&v_page_70,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _=c.method(v_page_70.get(),S("set"),&[c.list(&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_MACRO_REPORT_ID")?,{if c.truth(B(c.eq(v_index_69.get(),D(2.0)))){D(12.0)}else{D(64.0)}},c.val(v_slot_53),v_index_69.get()])])?;
return Ok(v_page_70.get());
}
Ok(U)
}
// callback @ 166
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_72=Cell::new(U);
let v_byte_73=Cell::new(U);
store(&v_total_72,arg(args,0));
store(&v_byte_73,arg(args,1));
Ok(c.add(v_total_72.get(),v_byte_73.get()))
}
// callback @ 167
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_75=Cell::new(U);
let v_byte_76=Cell::new(U);
store(&v_total_75,arg(args,0));
store(&v_byte_76,arg(args,1));
Ok(c.add(v_total_75.get(),v_byte_76.get()))
}
// callback @ 168
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_78=Cell::new(U);
let v_byte_79=Cell::new(U);
store(&v_total_78,arg(args,0));
store(&v_byte_79,arg(args,1));
Ok(c.add(v_total_78.get(),v_byte_79.get()))
}
// buildX11MacroReports @ 133
fn v_buildX11MacroReports_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_53=c.slot(U);
let v_events_54=Cell::new(U);
let v_playback_55=Cell::new(U);
let v_repeats_56=Cell::new(U);
let v_name_57=Cell::new(U);
c.assign(v_slot_53,arg(args,0));
store(&v_events_54,arg(args,1));
let v_v_58=arg(args,2);store(&v_playback_55,if v_v_58.undef(){D(0.0)}else{v_v_58});
let v_v_59=arg(args,3);store(&v_repeats_56,if v_v_59.undef(){D(1.0)}else{v_v_59});
let v_v_60=arg(args,4);store(&v_name_57,if v_v_60.undef(){S("")}else{v_v_60});
{
let v_actions_61=Cell::new(U);
let v_pages_62=Cell::new(U);
let v_sum_63=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_slot_53)])?));if !c.truth(left){B(c.cmp(c.val(v_slot_53),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_slot_53),D(18.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 macro slot.")])?);}
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("includes"),&[v_playback_55.get()])?));if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_repeats_56.get()])?))}else{left}};if !c.truth(left){B(c.cmp(v_repeats_56.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_repeats_56.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 macro playback settings.")])?);
}}
store(&v_actions_61,c.list(&[]));
{'v_loop_64: for elem in c.items(v_events_54.get())?{c.step()?;let v_event_65=Cell::new(U);store(&v_event_65,elem);'v_loop_64_next: {{
let v_direction_66=Cell::new(U);
let v_delay_67=Cell::new(U);
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_event_65.get(),S("usage"))?])?));if !c.truth(left){B(c.cmp(c.get(v_event_65.get(),S("usage"))?,D(4.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_65.get(),S("usage"))?,D(245.0))>0.0)}else{left}};if !c.truth(left){B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[c.get(v_event_65.get(),S("delayMs"))?])?))}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_65.get(),S("delayMs"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_event_65.get(),S("delayMs"))?,D(50000.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid X11 macro event.")])?);
}}
store(&v_direction_66,{if c.truth(c.get(v_event_65.get(),S("down"))?){D(0.0)}else{D(128.0)}});
store(&v_delay_67,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("floor"),&[D(c.num(c.get(v_event_65.get(),S("delayMs"))?)/c.num(D(10.0)))])?])?);
if c.truth(B(c.cmp(v_delay_67.get(),D(127.0))<=0.0)){let _=c.method(v_actions_61.get(),S("push"),&[D((c.int(v_direction_66.get())|c.int(v_delay_67.get()))as f64),c.get(v_event_65.get(),S("usage"))?])?;}else{let _=c.method(v_actions_61.get(),S("push"),&[D((c.int(v_direction_66.get())|c.int(D(c.num(v_delay_67.get())%c.num(D(20.0)))))as f64),c.get(v_event_65.get(),S("usage"))?,c.method(c.global("Math"),S("floor"),&[D(c.num(v_delay_67.get())/c.num(D(20.0)))])?,D(3.0)])?;}
}}}}
if c.truth({let left=B(c.eq(c.get(v_actions_61.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_actions_61.get(),S("length"))?,D(100.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("An X11 macro takes 1 to 50 action units.")])?);}
store(&v_pages_62,c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("map"),&[c.func(v_callback_68,false,Some(this),&[v_slot_53])])?);
let _={let obj=c.get(v_pages_62.get(),D(0.0))?;let key=D(4.0);c.set(obj,key,v_playback_55.get())?};
let _={let obj=c.get(v_pages_62.get(),D(0.0))?;let key=D(8.0);c.set(obj,key,v_repeats_56.get())?};
let _=c.method(c.new_(c.global("TextEncoder"),&[])?,S("encodeInto"),&[v_name_57.get(),c.method(c.get(v_pages_62.get(),D(0.0))?,S("subarray"),&[D(9.0),D(29.0)])?])?;
let _={let obj=c.get(v_pages_62.get(),D(0.0))?;let key=D(29.0);c.set(obj,key,D(c.num(c.get(v_actions_61.get(),S("length"))?)/c.num(D(2.0))))?};
let _=c.method(c.get(v_pages_62.get(),D(0.0))?,S("set"),&[c.method(v_actions_61.get(),S("slice"),&[D(0.0),D(34.0)])?,D(30.0)])?;
let _=c.method(c.get(v_pages_62.get(),D(1.0))?,S("set"),&[c.method(v_actions_61.get(),S("slice"),&[D(34.0),D(94.0)])?,D(4.0)])?;
let _=c.method(c.get(v_pages_62.get(),D(2.0))?,S("set"),&[c.method(v_actions_61.get(),S("slice"),&[D(94.0)])?,D(4.0)])?;
store(&v_sum_63,c.add(c.add(c.method(c.method(c.get(v_pages_62.get(),D(0.0))?,S("subarray"),&[D(4.0)])?,S("reduce"),&[c.func(v_callback_71,false,Some(this),&[]),D(0.0)])?,c.method(c.method(c.get(v_pages_62.get(),D(1.0))?,S("subarray"),&[D(4.0)])?,S("reduce"),&[c.func(v_callback_74,false,Some(this),&[]),D(0.0)])?),c.method(c.method(c.get(v_pages_62.get(),D(2.0))?,S("subarray"),&[D(4.0),D(10.0)])?,S("reduce"),&[c.func(v_callback_77,false,Some(this),&[]),D(0.0)])?));
let _=c.method(c.new_(c.global("DataView"),&[c.get(c.get(v_pages_62.get(),D(2.0))?,S("buffer"))?])?,S("setUint16"),&[D(10.0),v_sum_63.get()])?;
return Ok(v_pages_62.get());
}
Ok(U)
}
// buildX11QueryRequest @ 182
fn v_buildX11QueryRequest_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_81=Cell::new(U);
let v_flag_82=Cell::new(U);
store(&v_reportId_81,arg(args,0));
let v_v_83=arg(args,1);store(&v_flag_82,if v_v_83.undef(){D(1.0)}else{v_v_83});
{
let v_length_84=Cell::new(U);
store(&v_length_84,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_REPORT_LENGTHS")?,v_reportId_81.get())?);
if c.truth(B(c.eq(v_length_84.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("No read-back for report 0x"),c.method(v_reportId_81.get(),S("toString"),&[D(16.0)])?,S("")])])?);}
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_reportId_81.get(),v_length_84.get(),D(0.0),v_flag_82.get(),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// x11QueryReady @ 193
fn v_x11QueryReady_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_86=Cell::new(U);
store(&v_reply_86,arg(args,0));
{

return Ok(B(c.eq({if c.truth(B(c.eq(c.get(v_reply_86.get(),D(0.0))?,c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_QUERY_REPORT_ID")?))){c.get(v_reply_86.get(),D(1.0))?}else{c.get(v_reply_86.get(),D(0.0))?}},D(1.0))));
}
Ok(U)
}
// normalizeX11Report @ 200
fn v_normalizeX11Report_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_88=Cell::new(U);
let v_data_89=Cell::new(U);
store(&v_reportId_88,arg(args,0));
store(&v_data_89,arg(args,1));
{
let v_length_90=Cell::new(U);
store(&v_length_90,c.get(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_REPORT_LENGTHS")?,v_reportId_88.get())?);
if c.truth(B(c.eq(v_length_90.get(),U))){return Ok(Null);}
if c.truth({let left=B(c.eq(c.get(v_data_89.get(),D(0.0))?,v_reportId_88.get()));if c.truth(left){B(c.eq(c.get(v_data_89.get(),D(1.0))?,v_length_90.get()))}else{left}}){return Ok(v_data_89.get());}
if c.truth(B(c.eq(c.get(v_data_89.get(),D(0.0))?,v_length_90.get()))){{
let v_full_91=Cell::new(U);
store(&v_full_91,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_data_89.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_full_91.get();let key=D(0.0);c.set(obj,key,v_reportId_88.get())?};
let _=c.method(v_full_91.get(),S("set"),&[v_data_89.get(),D(1.0)])?;
return Ok(v_full_91.get());
}}
return Ok(Null);
}
Ok(U)
}
// decodeX11PollingReport @ 215
fn v_decodeX11PollingReport_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_93=Cell::new(U);
store(&v_data_93,arg(args,0));
{
let v_report_94=Cell::new(U);
let v_code_95=Cell::new(U);
store(&v_report_94,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_POLLING_REPORT_ID")?,v_data_93.get()])?);
if c.truth({let left=B(!c.truth(v_report_94.get()));if !c.truth(left){B(c.cmp(c.get(v_report_94.get(),S("length"))?,D(5.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_code_95,c.get(v_report_94.get(),D(3.0))?);
if c.truth(B(!c.eq(D((c.int(D((c.int(v_code_95.get())^c.int(c.get(v_report_94.get(),D(4.0))?))as f64))&c.int(D(255.0)))as f64),D(255.0)))){return Ok(Null);}
return Ok({let left=c.method(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"POLLING_CODES")?,S("get"),&[v_code_95.get()])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// decodeX11FirmwareVersion @ 225
fn v_decodeX11FirmwareVersion_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_97=Cell::new(U);
store(&v_data_97,arg(args,0));
{
let v_report_98=Cell::new(U);
store(&v_report_98,c.call(c.load("m_compx_x11_config",super::m_compx_x11_config::init,"normalizeX11Report")?,U,&[c.load("m_compx_x11_config",super::m_compx_x11_config::init,"X11_VERSION_REPORT_ID")?,v_data_97.get()])?);
if c.truth({let left=B(!c.truth(v_report_98.get()));if !c.truth(left){B(c.cmp(c.get(v_report_98.get(),S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_report_98.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_report_98.get(),D(3.0))?))as f64));
}
Ok(U)
}
// callback @ 30
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___100=Cell::new(U);
let v_i_101=Cell::new(U);
store(&v___100,arg(args,0));
store(&v_i_101,arg(args,1));
Ok(D(c.num(c.add(v_i_101.get(),D(1.0)))*c.num(D(30.0))))
}
// callback @ 31
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___103=Cell::new(U);
let v_i_104=Cell::new(U);
store(&v___103,arg(args,0));
store(&v_i_104,arg(args,1));
Ok(c.add(D(4.0),D(c.num(v_i_104.get())*c.num(D(2.0)))))
}
