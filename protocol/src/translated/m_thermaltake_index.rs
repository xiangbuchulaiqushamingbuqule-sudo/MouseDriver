// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// thermaltake/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_thermaltake_index","thermaltakeEncodeCommand",c.func(v_thermaltakeEncodeCommand_1,false,None,&[]));
c.define("m_thermaltake_index","checkProfileIndex",c.func(v_checkProfileIndex_7,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeNormalizeReply",c.func(v_thermaltakeNormalizeReply_9,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeShortCommand",c.func(v_thermaltakeShortCommand_13,false,None,&[]));
c.define("m_thermaltake_index","commandFrame",c.func(v_commandFrame_17,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeDecodeFirmware",c.func(v_thermaltakeDecodeFirmware_22,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeDecodeActiveProfile",c.func(v_thermaltakeDecodeActiveProfile_27,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeChecksum",c.func(v_thermaltakeChecksum_34,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeDecodeProfile",c.func(v_thermaltakeDecodeProfile_39,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeEncodeProfileWrite",c.func(v_thermaltakeEncodeProfileWrite_44,false,None,&[]));
c.define("m_thermaltake_index","thermaltakePollingCodeToHz",c.func(v_thermaltakePollingCodeToHz_48,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeHzToPollingCode",c.func(v_thermaltakeHzToPollingCode_54,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeNearestDpi",c.func(v_thermaltakeNearestDpi_60,false,None,&[]));
c.define("m_thermaltake_index","stageCount",c.func(v_stageCount_63,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeDecodeSettings",c.func(v_thermaltakeDecodeSettings_66,false,None,&[]));
c.define("m_thermaltake_index","thermaltakeApplySettings",c.func(v_thermaltakeApplySettings_75,false,None,&[]));
c.define("m_thermaltake_index","THERMALTAKE_VENDOR_ID",D(9802.0));
c.define("m_thermaltake_index","THERMALTAKE_IRIS_PRODUCT_ID",D(4121.0));
c.define("m_thermaltake_index","THERMALTAKE_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_IRIS_PRODUCT_ID")?,S("Tt eSPORTS Iris Optical RGB")])])])?);
c.define("m_thermaltake_index","THERMALTAKE_PRODUCT_IDS",c.list(&{let mut v_v_88=Vec::new();v_v_88.extend(c.items(c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PRODUCT_NAMES")?,S("keys"),&[])?)?);v_v_88}));
c.define("m_thermaltake_index","THERMALTAKE_CONFIG_USAGE_PAGE",D(8.0));
c.define("m_thermaltake_index","THERMALTAKE_CONFIG_USAGE",D(75.0));
c.define("m_thermaltake_index","THERMALTAKE_REPORT_ID",c.obj(&[(S("command"),D(12.0)),
(S("profile"),D(5.0))]));
c.define("m_thermaltake_index","THERMALTAKE_REPORT_SIZE",D(2052.0));
c.define("m_thermaltake_index","THERMALTAKE_STATUS_OK",D(176.0));
c.define("m_thermaltake_index","THERMALTAKE_PROFILE_COUNT",D(5.0));
c.define("m_thermaltake_index","THERMALTAKE_PROFILE_SIZE",D(2048.0));
c.define("m_thermaltake_index","THERMALTAKE_PROFILE_OFFSET",c.obj(&[(S("polling"),D(0.0)),
(S("angleSnapping"),D(2.0)),
(S("debounce"),D(4.0)),
(S("dpiLevels"),D(8.0)),
(S("dpiTable"),D(9.0))]));
c.define("m_thermaltake_index","THERMALTAKE_DPI_MIN",D(100.0));
c.define("m_thermaltake_index","THERMALTAKE_DPI_MAX",D(5000.0));
c.define("m_thermaltake_index","THERMALTAKE_DPI_STEP",D(100.0));
c.define("m_thermaltake_index","THERMALTAKE_DPI_MAX_STAGES",D(4.0));
c.define("m_thermaltake_index","THERMALTAKE_DEBOUNCE_MIN_MS",D(8.0));
c.define("m_thermaltake_index","THERMALTAKE_DEBOUNCE_MAX_MS",D(32.0));
c.define("m_thermaltake_index","THERMALTAKE_POLLING_CODES",c.list(&[c.list(&[D(8.0),D(125.0)]),c.list(&[D(4.0),D(250.0)]),c.list(&[D(2.0),D(500.0)]),c.list(&[D(1.0),D(1000.0)]),c.list(&[D(16.0),D(1500.0)]),c.list(&[D(0.0),D(2000.0)])]));
c.define("m_thermaltake_index","THERMALTAKE_POLLING_RATES",c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_POLLING_CODES")?,S("map"),&[c.func(v_callback_89,false,Some(this),&[])])?);
c.define("m_thermaltake_index","REGISTER_PROFILE",D(13.0));
c.define("m_thermaltake_index","PROFILE_REGISTER_BASE",D((c.int(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_COUNT")?)<<(c.int(D(4.0))&31))as f64));
c.define("m_thermaltake_index","thermaltakeCommands",c.obj(&[(S("readFirmware"),c.func(v_callback_92,false,Some(this),&[])),
(S("readProfile"),c.func(v_callback_93,false,Some(this),&[])),
(S("beginWrite"),c.func(v_callback_95,false,Some(this),&[])),
(S("endWrite"),c.func(v_callback_96,false,Some(this),&[])),
(S("readActiveProfile"),c.func(v_callback_97,false,Some(this),&[])),
(S("writeActiveProfile"),c.func(v_callback_98,false,Some(this),&[]))]));
c.define("m_thermaltake_index","THERMALTAKE_SHORT_REPORT_ID",D(0.0));
c.define("m_thermaltake_index","THERMALTAKE_SHORT_REPORT_SIZE",D(8.0));
c.define("m_thermaltake_index","THERMALTAKE_SHORT_USAGE_PAGE",D(65280.0));
c.define("m_thermaltake_index","THERMALTAKE_SHORT_USAGE",D(128.0));
Ok(U)
}
// callback @ 84
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_3=caps[0];
let v_value_5=Cell::new(U);
let v_i_6=Cell::new(U);
store(&v_value_5,arg(args,0));
store(&v_i_6,arg(args,1));
{

let _={let obj=c.val(v_payload_3);let key=v_i_6.get();c.set(obj,key,D((c.int(v_value_5.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// thermaltakeEncodeCommand @ 80
fn v_thermaltakeEncodeCommand_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
store(&v_bytes_2,arg(args,0));
{
let v_payload_3=c.slot(U);
if c.truth(B(c.cmp(c.get(v_bytes_2.get(),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Thermaltake command is longer than the report.")])?);}
c.assign(v_payload_3,c.new_(c.global("Uint8Array"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?])?);
let _=c.method(v_bytes_2.get(),S("forEach"),&[c.func(v_callback_4,false,Some(this),&[v_payload_3])])?;
return Ok(c.val(v_payload_3));
}
Ok(U)
}
// checkProfileIndex @ 87
fn v_checkProfileIndex_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_8=Cell::new(U);
store(&v_profile_8,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_8.get()])?));if !c.truth(left){B(c.cmp(v_profile_8.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_8.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Thermaltake profile "),v_profile_8.get(),S(" is out of range.")])])?);
}}
}
Ok(U)
}
// thermaltakeNormalizeReply @ 115
fn v_thermaltakeNormalizeReply_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_10=Cell::new(U);
let v_reply_11=Cell::new(U);
store(&v_reportId_10,arg(args,0));
store(&v_reply_11,arg(args,1));
{
let v_full_12=Cell::new(U);
if c.truth(B(c.eq(c.get(v_reply_11.get(),S("length"))?,c.add(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?,D(1.0))))){return Ok(v_reply_11.get());}
if c.truth({let left=B(c.eq(c.get(v_reply_11.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_reply_11.get(),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?)>0.0)}else{left}}){return Ok(Null);}
store(&v_full_12,c.new_(c.global("Uint8Array"),&[c.add(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?,D(1.0))])?);
let _={let obj=v_full_12.get();let key=D(0.0);c.set(obj,key,v_reportId_10.get())?};
let _=c.method(v_full_12.get(),S("set"),&[v_reply_11.get(),D(1.0)])?;
return Ok(v_full_12.get());
}
Ok(U)
}
// callback @ 139
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_16=Cell::new(U);
store(&v_byte_16,arg(args,0));
Ok(B(!c.eq(v_byte_16.get(),D(0.0))))
}
// thermaltakeShortCommand @ 138
fn v_thermaltakeShortCommand_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_14=Cell::new(U);
store(&v_payload_14,arg(args,0));
{

if c.truth(c.method(c.method(v_payload_14.get(),S("subarray"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_SIZE")?])?,S("some"),&[c.func(v_callback_15,false,Some(this),&[])])?){{

return Err(c.new_(c.global("RangeError"),&[S("Thermaltake command does not fit the 8-byte report.")])?);
}}
return Ok(c.method(v_payload_14.get(),S("slice"),&[D(0.0),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_SIZE")?])?);
}
Ok(U)
}
// commandFrame @ 149
fn v_commandFrame_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_18=Cell::new(U);
let v_channel_19=Cell::new(U);
store(&v_reply_18,arg(args,0));
store(&v_channel_19,arg(args,1));
{
let v_frame_20=Cell::new(U);
let v_statusDropped_21=Cell::new(U);
store(&v_frame_20,{if c.truth(B(c.eq(v_channel_19.get(),S("config")))){c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeNormalizeReply")?,U,&[c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("command"))?,v_reply_18.get()])?}else{{if c.truth(B(c.eq(c.get(v_reply_18.get(),S("length"))?,c.add(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_SIZE")?,D(1.0))))){c.method(v_reply_18.get(),S("subarray"),&[D(1.0)])?}else{{if c.truth(B(c.eq(c.get(v_reply_18.get(),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_SIZE")?))){v_reply_18.get()}else{Null}}}}}});
if c.truth(B(!c.truth(v_frame_20.get()))){return Ok(Null);}
store(&v_statusDropped_21,{let left=B(c.eq(v_channel_19.get(),S("config")));if c.truth(left){B(c.eq(c.get(v_frame_20.get(),D(0.0))?,c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("command"))?))}else{left}});
return Ok({if c.truth({let left=B(c.eq(c.get(v_frame_20.get(),D(0.0))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_STATUS_OK")?));if !c.truth(left){v_statusDropped_21.get()}else{left}}){v_frame_20.get()}else{Null}});
}
Ok(U)
}
// thermaltakeDecodeFirmware @ 163
fn v_thermaltakeDecodeFirmware_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_23=Cell::new(U);
let v_channel_24=Cell::new(U);
store(&v_reply_23,arg(args,0));
let v_v_25=arg(args,1);store(&v_channel_24,if v_v_25.undef(){S("config")}else{v_v_25});
{
let v_full_26=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_23.get(),S("length"))?,D(3.0))<0.0)){return Ok(Null);}
store(&v_full_26,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"commandFrame")?,U,&[v_reply_23.get(),v_channel_24.get()])?);
if c.truth({let left={let left=B(!c.truth(v_full_26.get()));if !c.truth(left){B(!c.eq(c.get(v_full_26.get(),D(1.0))?,D(85.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_full_26.get(),D(2.0))?,D(170.0)))}else{left}}){return Ok(Null);}
return Ok(c.get(v_full_26.get(),D(3.0))?);
}
Ok(U)
}
// thermaltakeDecodeActiveProfile @ 172
fn v_thermaltakeDecodeActiveProfile_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_28=Cell::new(U);
let v_channel_29=Cell::new(U);
store(&v_reply_28,arg(args,0));
let v_v_30=arg(args,1);store(&v_channel_29,if v_v_30.undef(){S("config")}else{v_v_30});
{
let v_full_31=Cell::new(U);
let v_count_32=Cell::new(U);
let v_active_33=Cell::new(U);
store(&v_full_31,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"commandFrame")?,U,&[v_reply_28.get(),v_channel_29.get()])?);
if c.truth({let left=B(!c.truth(v_full_31.get()));if !c.truth(left){B(!c.eq(c.get(v_full_31.get(),D(2.0))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"REGISTER_PROFILE")?))}else{left}}){return Ok(Null);}
store(&v_count_32,D((c.int(c.get(v_full_31.get(),D(5.0))?)>>(c.int(D(4.0))&31))as f64));
store(&v_active_33,D((c.int(c.get(v_full_31.get(),D(5.0))?)&c.int(D(15.0)))as f64));
return Ok({if c.truth({let left=B(c.eq(v_count_32.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_COUNT")?));if c.truth(left){B(c.cmp(v_active_33.get(),v_count_32.get())<0.0)}else{left}}){v_active_33.get()}else{Null}});
}
Ok(U)
}
// thermaltakeChecksum @ 181
fn v_thermaltakeChecksum_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_35=Cell::new(U);
store(&v_data_35,arg(args,0));
{
let v_sum_36=Cell::new(U);
store(&v_sum_36,D(0.0));
{'v_loop_37: for elem in c.items(v_data_35.get())?{c.step()?;let v_byte_38=Cell::new(U);store(&v_byte_38,elem);'v_loop_37_next: {let _={let old=v_sum_36.get();let new=c.add(old,v_byte_38.get());store(&v_sum_36,new);new};}}}
return Ok(D((c.int(D(c.num(D(256.0))-c.num(D((c.int(v_sum_36.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// thermaltakeDecodeProfile @ 191
fn v_thermaltakeDecodeProfile_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_40=Cell::new(U);
let v_profile_41=Cell::new(U);
store(&v_reply_40,arg(args,0));
store(&v_profile_41,arg(args,1));
{
let v_full_42=Cell::new(U);
let v_data_43=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_40.get(),S("length"))?,c.add(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_SIZE")?,D(3.0)))<0.0)){return Ok(Null);}
store(&v_full_42,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeNormalizeReply")?,U,&[c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("profile"))?,v_reply_40.get()])?);
if c.truth({let left={let left=B(!c.truth(v_full_42.get()));if !c.truth(left){B(!c.eq(c.get(v_full_42.get(),D(1.0))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_STATUS_OK")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_full_42.get(),D(2.0))?,v_profile_41.get()))}else{left}}){return Ok(Null);}
store(&v_data_43,c.method(v_full_42.get(),S("slice"),&[D(4.0),c.add(D(4.0),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_SIZE")?)])?);
return Ok({if c.truth(B(c.eq(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeChecksum")?,U,&[v_data_43.get()])?,c.get(v_full_42.get(),D(3.0))?))){v_data_43.get()}else{Null}});
}
Ok(U)
}
// thermaltakeEncodeProfileWrite @ 201
fn v_thermaltakeEncodeProfileWrite_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_45=Cell::new(U);
let v_data_46=Cell::new(U);
store(&v_profile_45,arg(args,0));
store(&v_data_46,arg(args,1));
{
let v_payload_47=Cell::new(U);
let _=c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"checkProfileIndex")?,U,&[v_profile_45.get()])?;
if c.truth(B(!c.eq(c.get(v_data_46.get(),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_SIZE")?))){return Err(c.new_(c.global("RangeError"),&[S("Thermaltake profiles are 2048 bytes.")])?);}
store(&v_payload_47,c.new_(c.global("Uint8Array"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_SIZE")?])?);
let _={let obj=v_payload_47.get();let key=D(1.0);c.set(obj,key,v_profile_45.get())?};
let _={let obj=v_payload_47.get();let key=D(2.0);c.set(obj,key,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeChecksum")?,U,&[v_data_46.get()])?)?};
let _=c.method(v_payload_47.get(),S("set"),&[v_data_46.get(),D(3.0)])?;
return Ok(v_payload_47.get());
}
Ok(U)
}
// callback @ 212
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_49=caps[0];
let v_value_52=Cell::new(U);
let v_v_53=arg(args,0);store(&v_value_52,c.get(v_v_53,D(0.0))?);
Ok(B(c.eq(v_value_52.get(),c.val(v_code_49))))
}
// thermaltakePollingCodeToHz @ 211
fn v_thermaltakePollingCodeToHz_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_49=c.slot(U);
c.assign(v_code_49,arg(args,0));
{

return Ok({let left='v_opt_50: {c.get({let optional=c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_POLLING_CODES")?,S("find"),&[c.func(v_callback_51,false,Some(this),&[v_code_49])])?;if optional.nil(){break 'v_opt_50 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 215
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_55=caps[0];
let v_rate_58=Cell::new(U);
let v_v_59=arg(args,0);store(&v_rate_58,c.get(v_v_59,D(1.0))?);
Ok(B(c.eq(v_rate_58.get(),c.val(v_hz_55))))
}
// thermaltakeHzToPollingCode @ 214
fn v_thermaltakeHzToPollingCode_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_55=c.slot(U);
c.assign(v_hz_55,arg(args,0));
{
let v_entry_56=Cell::new(U);
store(&v_entry_56,c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_POLLING_CODES")?,S("find"),&[c.func(v_callback_57,false,Some(this),&[v_hz_55])])?);
if c.truth(B(!c.truth(v_entry_56.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Thermaltake mice cannot poll at "),c.val(v_hz_55),S(" Hz.")])])?);}
return Ok(c.get(v_entry_56.get(),D(0.0))?);
}
Ok(U)
}
// thermaltakeNearestDpi @ 221
fn v_thermaltakeNearestDpi_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_61=Cell::new(U);
store(&v_dpi_61,arg(args,0));
{
let v_clamped_62=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_61.get()])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI "),v_dpi_61.get(),S(".")])])?);}
store(&v_clamped_62,c.method(c.global("Math"),S("min"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX")?,c.method(c.global("Math"),S("max"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MIN")?,v_dpi_61.get()])?])?);
return Ok(D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_clamped_62.get())/c.num(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?))])?)*c.num(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?)));
}
Ok(U)
}
// stageCount @ 228
fn v_stageCount_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levels_64=Cell::new(U);
store(&v_levels_64,arg(args,0));
{
let v_count_65=Cell::new(U);
store(&v_count_65,D((c.int(v_levels_64.get())>>(c.int(D(4.0))&31))as f64));
return Ok({if c.truth({let left=B(c.cmp(v_count_65.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_count_65.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?)<=0.0)}else{left}}){v_count_65.get()}else{c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?}});
}
Ok(U)
}
// callback @ 237
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_67=caps[0];
let v_o_68=caps[1];
let v___73=Cell::new(U);
let v_i_74=Cell::new(U);
store(&v___73,arg(args,0));
store(&v_i_74,arg(args,1));
Ok(D(c.num(c.get(c.val(v_data_67),c.add(c.get(c.val(v_o_68),S("dpiTable"))?,v_i_74.get()))?)*c.num(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?)))
}
// thermaltakeDecodeSettings @ 232
fn v_thermaltakeDecodeSettings_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_67=c.slot(U);
c.assign(v_data_67,arg(args,0));
{
let v_o_68=c.slot(U);
let v_count_69=Cell::new(U);
let v_dpiTable_70=Cell::new(U);
let v_debounce_71=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_data_67),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_SIZE")?)<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Thermaltake profiles are 2048 bytes.")])?);}
c.assign(v_o_68,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_OFFSET")?);
store(&v_count_69,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"stageCount")?,U,&[c.get(c.val(v_data_67),c.get(c.val(v_o_68),S("dpiLevels"))?)?])?);
store(&v_dpiTable_70,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?)]),c.func(v_callback_72,false,Some(this),&[v_data_67,v_o_68])])?);
store(&v_debounce_71,c.get(c.val(v_data_67),c.get(c.val(v_o_68),S("debounce"))?)?);
return Ok(c.obj(&[(S("pollingRateHz"),c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakePollingCodeToHz")?,U,&[c.get(c.val(v_data_67),c.get(c.val(v_o_68),S("polling"))?)?])?),
(S("dpiStages"),c.method(v_dpiTable_70.get(),S("slice"),&[D(0.0),v_count_69.get()])?),
(S("dpiTable"),v_dpiTable_70.get()),
(S("activeDpiStage"),c.method(c.global("Math"),S("min"),&[D((c.int(c.get(c.val(v_data_67),c.get(c.val(v_o_68),S("dpiLevels"))?)?)&c.int(D(15.0)))as f64),D(c.num(v_count_69.get())-c.num(D(1.0)))])?),
(S("angleSnapping"),B(!c.eq(D((c.int(c.get(c.val(v_data_67),c.get(c.val(v_o_68),S("angleSnapping"))?)?)&c.int(D(128.0)))as f64),D(0.0)))),
(S("debounceMs"),{if c.truth({let left=B(c.cmp(v_debounce_71.get(),D(1.0))>=0.0);if c.truth(left){B(c.cmp(v_debounce_71.get(),D(25.0))<=0.0)}else{left}}){c.add(v_debounce_71.get(),D(7.0))}else{Null}})]));
}
Ok(U)
}
// callback @ 264
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_79=caps[0];
let v_o_80=caps[1];
let v_dpi_83=Cell::new(U);
let v_i_84=Cell::new(U);
store(&v_dpi_83,arg(args,0));
store(&v_i_84,arg(args,1));
{

let _={let obj=c.val(v_next_79);let key=c.add(c.get(c.val(v_o_80),S("dpiTable"))?,v_i_84.get());c.set(obj,key,D(c.num(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeNearestDpi")?,U,&[v_dpi_83.get()])?)/c.num(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?)))?};
}
Ok(U)
}
// thermaltakeApplySettings @ 252
fn v_thermaltakeApplySettings_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_76=Cell::new(U);
let v_patch_77=Cell::new(U);
store(&v_data_76,arg(args,0));
store(&v_patch_77,arg(args,1));
{
let v_current_78=Cell::new(U);
let v_next_79=c.slot(U);
let v_o_80=c.slot(U);
let v_stages_81=Cell::new(U);
store(&v_current_78,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeSettings")?,U,&[v_data_76.get()])?);
c.assign(v_next_79,c.new_(c.global("Uint8Array"),&[c.get(v_data_76.get(),S("length"))?])?);
let _=c.method(c.val(v_next_79),S("set"),&[v_data_76.get()])?;
c.assign(v_o_80,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_OFFSET")?);
if c.truth(B(!c.eq(c.get(v_patch_77.get(),S("pollingRateHz"))?,U))){let _={let obj=c.val(v_next_79);let key=c.get(c.val(v_o_80),S("polling"))?;c.set(obj,key,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeHzToPollingCode")?,U,&[c.get(v_patch_77.get(),S("pollingRateHz"))?])?)?};}
store(&v_stages_81,{let left=c.get(v_patch_77.get(),S("dpiStages"))?;if left.nil(){c.get(v_current_78.get(),S("dpiStages"))?}else{left}});
if c.truth({let left=B(c.cmp(c.get(v_stages_81.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_stages_81.get(),S("length"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Thermaltake mice store 1 to "),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?,S(" DPI stages.")])])?);
}}
if c.truth(B(!c.eq(c.get(v_patch_77.get(),S("dpiStages"))?,U))){{

let _=c.method(c.get(v_patch_77.get(),S("dpiStages"))?,S("forEach"),&[c.func(v_callback_82,false,Some(this),&[v_next_79,v_o_80])])?;
}}
if c.truth({let left=B(!c.eq(c.get(v_patch_77.get(),S("dpiStages"))?,U));if !c.truth(left){B(!c.eq(c.get(v_patch_77.get(),S("activeDpiStage"))?,U))}else{left}}){{
let v_active_85=Cell::new(U);
store(&v_active_85,{let left=c.get(v_patch_77.get(),S("activeDpiStage"))?;if left.nil(){c.method(c.global("Math"),S("min"),&[c.get(v_current_78.get(),S("activeDpiStage"))?,D(c.num(c.get(v_stages_81.get(),S("length"))?)-c.num(D(1.0)))])?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_active_85.get()])?));if !c.truth(left){B(c.cmp(v_active_85.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_active_85.get(),c.get(v_stages_81.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(v_active_85.get(),D(1.0)),S(".")])])?);
}}
let _={let obj=c.val(v_next_79);let key=c.get(c.val(v_o_80),S("dpiLevels"))?;c.set(obj,key,D((c.int(D((c.int(c.get(v_stages_81.get(),S("length"))?)<<(c.int(D(4.0))&31))as f64))|c.int(v_active_85.get()))as f64))?};
}}
if c.truth(B(!c.eq(c.get(v_patch_77.get(),S("angleSnapping"))?,U))){{
let v_byte_86=Cell::new(U);
store(&v_byte_86,c.get(c.val(v_next_79),c.get(c.val(v_o_80),S("angleSnapping"))?)?);
if c.truth(c.get(v_patch_77.get(),S("angleSnapping"))?){let _={let obj=c.val(v_next_79);let key=c.get(c.val(v_o_80),S("angleSnapping"))?;c.set(obj,key,D(128.0))?};}else{if c.truth(D((c.int(v_byte_86.get())&c.int(D(128.0)))as f64)){let _={let obj=c.val(v_next_79);let key=c.get(c.val(v_o_80),S("angleSnapping"))?;c.set(obj,key,D(0.0))?};}}
}}
if c.truth(B(!c.eq(c.get(v_patch_77.get(),S("debounceMs"))?,U))){{
let v_ms_87=Cell::new(U);
store(&v_ms_87,c.get(v_patch_77.get(),S("debounceMs"))?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_ms_87.get()])?));if !c.truth(left){B(c.cmp(v_ms_87.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MIN_MS")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_ms_87.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Debounce must be "),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MIN_MS")?,S(" to "),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
let _={let obj=c.val(v_next_79);let key=c.get(c.val(v_o_80),S("debounce"))?;c.set(obj,key,D(c.num(v_ms_87.get())-c.num(D(7.0))))?};
}}
return Ok(c.val(v_next_79));
}
Ok(U)
}
// callback @ 75
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_90=Cell::new(U);
let v_v_91=arg(args,0);store(&v_hz_90,c.get(v_v_91,D(1.0))?);
Ok(v_hz_90.get())
}
// callback @ 93
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(196.0),D(8.0),D(0.0),D(0.0)])])?)
}
// callback @ 95
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_94=Cell::new(U);
store(&v_profile_94,arg(args,0));
{

let _=c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"checkProfileIndex")?,U,&[v_profile_94.get()])?;
return Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(196.0),D(12.0),v_profile_94.get(),D(0.0)])])?);
}
Ok(U)
}
// callback @ 99
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(196.0),D(16.0),D(0.0),D(0.0),D(0.0)])])?)
}
// callback @ 100
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(196.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?)
}
// callback @ 101
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(223.0),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"REGISTER_PROFILE")?,D(0.0),D(0.0),D(0.0)])])?)
}
// callback @ 102
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_99=Cell::new(U);
store(&v_profile_99,arg(args,0));
{

let _=c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"checkProfileIndex")?,U,&[v_profile_99.get()])?;
return Ok(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeCommand")?,U,&[c.list(&[D(222.0),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"REGISTER_PROFILE")?,D(0.0),D(0.0),c.add(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"PROFILE_REGISTER_BASE")?,v_profile_99.get())])])?);
}
Ok(U)
}
