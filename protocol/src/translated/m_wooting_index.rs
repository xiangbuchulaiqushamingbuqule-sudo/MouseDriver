// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// wooting/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_wooting_index","wootingAnalogMm",c.func(v_wootingAnalogMm_1,false,None,&[]));
c.define("m_wooting_index","readVarint",c.func(v_readVarint_3,false,None,&[]));
c.define("m_wooting_index","decodeProtobufFields",c.func(v_decodeProtobufFields_11,false,None,&[]));
c.define("m_wooting_index","decodeWootingProfileFields",c.func(v_decodeWootingProfileFields_29,false,None,&[]));
c.define("m_wooting_index","wootingActuationMm",c.func(v_wootingActuationMm_41,false,None,&[]));
c.define("m_wooting_index","decodeWootingGlobalSettings",c.func(v_decodeWootingGlobalSettings_43,false,None,&[]));
c.define("m_wooting_index","encodeWootingCommand",c.func(v_encodeWootingCommand_58,false,None,&[]));
c.define("m_wooting_index","wootingFeatureReport",c.func(v_wootingFeatureReport_73,false,None,&[]));
c.define("m_wooting_index","decodeWootingDeviceConfig",c.func(v_decodeWootingDeviceConfig_75,false,None,&[]));
c.define("m_wooting_index","isWootingReply",c.func(v_isWootingReply_80,false,None,&[]));
c.define("m_wooting_index","decodeWootingVersion",c.func(v_decodeWootingVersion_82,false,None,&[]));
c.define("m_wooting_index","decodeWootingAnalogReport",c.func(v_decodeWootingAnalogReport_89,false,None,&[]));
c.define("m_wooting_index","wootingProductName",c.func(v_wootingProductName_99,false,None,&[]));
c.define("m_wooting_index","WOOTING_VENDOR_ID",D(12771.0));
c.define("m_wooting_index","WOOTING_LEGACY_VENDOR_ID",D(1003.0));
c.define("m_wooting_index","WOOTING_CONFIG_USAGE_PAGE",D(65365.0));
c.define("m_wooting_index","WOOTING_CONFIG_USAGE_PAGE_LEGACY",D(65280.0));
c.define("m_wooting_index","WOOTING_ANALOG_USAGE_PAGE",D(65363.0));
c.define("m_wooting_index","WOOTING_CONFIG_USAGE",D(1.0));
c.define("m_wooting_index","WOOTING_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(4898.0),c.obj(&[(S("name"),S("Wooting 60HE+")),
(S("verified"),B(false))])])])])?);
c.define("m_wooting_index","WOOTING_PRODUCT_IDS",c.list(&{let mut v_v_102=Vec::new();v_v_102.extend(c.items(c.method(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_PRODUCTS")?,S("keys"),&[])?)?);v_v_102}));
c.define("m_wooting_index","WOOTING_COMMAND_SIZE",D(8.0));
c.define("m_wooting_index","WOOTING_MAGIC_SINGLE",D(208.0));
c.define("m_wooting_index","WOOTING_MAGIC_MULTI",D(209.0));
c.define("m_wooting_index","WOOTING_MAGIC_WORD_1",D(218.0));
c.define("m_wooting_index","WOOTING_COMMAND",c.literal("{\"getVersion\":1,\"getSerial\":3,\"getCurrentKeyboardProfileIndex\":11,\"getActuationProfile\":49,\"getKeyboardProfile\":39,\"getSettings\":51,\"getDeviceConfig\":19}")?);
c.define("m_wooting_index","WOOTING_TRAVEL_MM",D(4.0));
c.define("m_wooting_index","WOOTING_ACTUATION_ZERO",D(16384.0));
c.define("m_wooting_index","WOOTING_ACTUATION_UNITS_PER_MM",D(4096.0));
c.define("m_wooting_index","WOOTING_LAYOUTS",c.obj(&[(S("0"),S("ANSI")),
(S("1"),S("ISO")),
(S("2"),S("JIS")),
(S("3"),S("ANSI Split")),
(S("4"),S("ISO Split"))]));
c.define("m_wooting_index","WOOTING_DEVICE_CONFIG_LAYOUT_OFFSET",D(9.0));
c.define("m_wooting_index","WOOTING_VERSION_OFFSET",D(6.0));
Ok(U)
}
// wootingAnalogMm @ 76
fn v_wootingAnalogMm_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
store(&v_value_2,arg(args,0));
{

return Ok(D(c.num(D(c.num(v_value_2.get())/c.num(D(255.0))))*c.num(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_TRAVEL_MM")?)));
}
Ok(U)
}
// readVarint @ 79
fn v_readVarint_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_4=Cell::new(U);
let v_at_5=Cell::new(U);
store(&v_data_4,arg(args,0));
store(&v_at_5,arg(args,1));
{
let v_result_6=Cell::new(U);
let v_shift_7=Cell::new(U);
let v_i_8=Cell::new(U);
store(&v_result_6,D(0.0));
store(&v_shift_7,D(0.0));
store(&v_i_8,v_at_5.get());
{'v_loop_9: while c.truth(B(c.cmp(v_i_8.get(),c.get(v_data_4.get(),S("length"))?)<0.0)){c.step()?;'v_loop_9_next: {{
let v_byte_10=Cell::new(U);
store(&v_byte_10,c.get(v_data_4.get(),v_i_8.get())?);
let _={let old=v_result_6.get();let new=c.add(old,D(c.num(D((c.int(v_byte_10.get())&c.int(D(127.0)))as f64))*c.num(D(c.num(D(2.0)).powf(c.num(v_shift_7.get()))))));store(&v_result_6,new);new};
let _={let old=v_i_8.get();let new=c.add(old,D(1.0));store(&v_i_8,new);new};
if c.truth(B(c.eq(D((c.int(v_byte_10.get())&c.int(D(128.0)))as f64),D(0.0)))){break 'v_loop_9;}
let _={let old=v_shift_7.get();let new=c.add(old,D(7.0));store(&v_shift_7,new);new};
}}}}
return Ok(c.list(&[v_result_6.get(),v_i_8.get()]));
}
Ok(U)
}
// decodeProtobufFields @ 99
fn v_decodeProtobufFields_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_12=Cell::new(U);
store(&v_data_12,arg(args,0));
{
let v_fields_13=Cell::new(U);
let v_i_14=Cell::new(U);
store(&v_fields_13,c.list(&[]));
store(&v_i_14,D(0.0));
{'v_loop_15: while c.truth(B(c.cmp(v_i_14.get(),c.get(v_data_12.get(),S("length"))?)<0.0)){c.step()?;'v_loop_15_next: {{
let v_tag_16=Cell::new(U);
let v_afterTag_17=Cell::new(U);
let v_field_18=Cell::new(U);
let v_wire_19=Cell::new(U);
let v_v_20=c.call(c.load("m_wooting_index",super::m_wooting_index::init,"readVarint")?,U,&[v_data_12.get(),v_i_14.get()])?;store(&v_tag_16,c.get(v_v_20,D(0.0))?);store(&v_afterTag_17,c.get(v_v_20,D(1.0))?);
if c.truth(B(c.eq(v_tag_16.get(),D(0.0)))){break 'v_loop_15;}
let _={store(&v_i_14,v_afterTag_17.get())};
store(&v_field_18,c.method(c.global("Math"),S("floor"),&[D(c.num(v_tag_16.get())/c.num(D(8.0)))])?);
store(&v_wire_19,D((c.int(v_tag_16.get())&c.int(D(7.0)))as f64));
if c.truth(B(c.eq(v_wire_19.get(),D(0.0)))){{
let v_value_21=Cell::new(U);
let v_next_22=Cell::new(U);
let v_v_23=c.call(c.load("m_wooting_index",super::m_wooting_index::init,"readVarint")?,U,&[v_data_12.get(),v_i_14.get()])?;store(&v_value_21,c.get(v_v_23,D(0.0))?);store(&v_next_22,c.get(v_v_23,D(1.0))?);
let _=c.method(v_fields_13.get(),S("push"),&[c.obj(&[(S("field"),v_field_18.get()),
(S("wire"),v_wire_19.get()),
(S("int"),v_value_21.get())])])?;
let _={store(&v_i_14,v_next_22.get())};
}}else{if c.truth(B(c.eq(v_wire_19.get(),D(2.0)))){{
let v_len_24=Cell::new(U);
let v_next_25=Cell::new(U);
let v_v_26=c.call(c.load("m_wooting_index",super::m_wooting_index::init,"readVarint")?,U,&[v_data_12.get(),v_i_14.get()])?;store(&v_len_24,c.get(v_v_26,D(0.0))?);store(&v_next_25,c.get(v_v_26,D(1.0))?);
let _={store(&v_i_14,v_next_25.get())};
if c.truth(B(c.cmp(c.add(v_i_14.get(),v_len_24.get()),c.get(v_data_12.get(),S("length"))?)>0.0)){break 'v_loop_15;}
let _=c.method(v_fields_13.get(),S("push"),&[c.obj(&[(S("field"),v_field_18.get()),
(S("wire"),v_wire_19.get()),
(S("bytes"),c.method(v_data_12.get(),S("slice"),&[v_i_14.get(),c.add(v_i_14.get(),v_len_24.get())])?)])])?;
let _={let old=v_i_14.get();let new=c.add(old,v_len_24.get());store(&v_i_14,new);new};
}}else{if c.truth(B(c.eq(v_wire_19.get(),D(5.0)))){{
let v_view_27=Cell::new(U);
if c.truth(B(c.cmp(c.add(v_i_14.get(),D(4.0)),c.get(v_data_12.get(),S("length"))?)>0.0)){break 'v_loop_15;}
store(&v_view_27,c.new_(c.global("DataView"),&[c.get(v_data_12.get(),S("buffer"))?,c.add(c.get(v_data_12.get(),S("byteOffset"))?,v_i_14.get()),D(4.0)])?);
let _=c.method(v_fields_13.get(),S("push"),&[c.obj(&[(S("field"),v_field_18.get()),
(S("wire"),v_wire_19.get()),
(S("int"),c.method(v_view_27.get(),S("getUint32"),&[D(0.0),B(true)])?),
(S("float"),c.method(v_view_27.get(),S("getFloat32"),&[D(0.0),B(true)])?)])])?;
let _={let old=v_i_14.get();let new=c.add(old,D(4.0));store(&v_i_14,new);new};
}}else{if c.truth(B(c.eq(v_wire_19.get(),D(1.0)))){{
let v_view_28=Cell::new(U);
if c.truth(B(c.cmp(c.add(v_i_14.get(),D(8.0)),c.get(v_data_12.get(),S("length"))?)>0.0)){break 'v_loop_15;}
store(&v_view_28,c.new_(c.global("DataView"),&[c.get(v_data_12.get(),S("buffer"))?,c.add(c.get(v_data_12.get(),S("byteOffset"))?,v_i_14.get()),D(8.0)])?);
let _=c.method(v_fields_13.get(),S("push"),&[c.obj(&[(S("field"),v_field_18.get()),
(S("wire"),v_wire_19.get()),
(S("int"),c.call(c.global("Number"),U,&[c.method(v_view_28.get(),S("getBigUint64"),&[D(0.0),B(true)])?])?),
(S("float"),c.method(v_view_28.get(),S("getFloat64"),&[D(0.0),B(true)])?)])])?;
let _={let old=v_i_14.get();let new=c.add(old,D(8.0));store(&v_i_14,new);new};
}}else{{

break 'v_loop_15;
}}}}}
}}}}
return Ok(v_fields_13.get());
}
Ok(U)
}
// callback @ 160
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_35=Cell::new(U);
store(&v_field_35,arg(args,0));
Ok({let left=B(c.eq(c.get(v_field_35.get(),S("field"))?,D(1.0)));if c.truth(left){c.get(v_field_35.get(),S("bytes"))?}else{left}})
}
// callback @ 165
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_38=Cell::new(U);
store(&v_field_38,arg(args,0));
Ok(c.obj(&[(S("field"),c.get(v_field_38.get(),S("field"))?),
(S("value"),c.get(v_field_38.get(),S("int"))?)]))
}
// callback @ 164
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_40=Cell::new(U);
store(&v_field_40,arg(args,0));
Ok(B(!c.eq(c.get(v_field_40.get(),S("int"))?,U)))
}
// decodeWootingProfileFields @ 155
fn v_decodeWootingProfileFields_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_30=Cell::new(U);
store(&v_reply_30,arg(args,0));
{
let v_length_31=Cell::new(U);
let v_body_32=Cell::new(U);
let v_nested_33=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_reply_30.get(),S("length"))?,D(6.0))<0.0)){return Ok(c.list(&[]));}
store(&v_length_31,D((c.int(c.get(v_reply_30.get(),D(4.0))?)|c.int(D((c.int(c.get(v_reply_30.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_body_32,c.method(v_reply_30.get(),S("subarray"),&[D(6.0),c.add(D(6.0),v_length_31.get())])?);
store(&v_nested_33,c.method(c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeProtobufFields")?,U,&[v_body_32.get()])?,S("find"),&[c.func(v_callback_34,false,Some(this),&[])])?);
if c.truth(B(!c.truth('v_opt_36: {c.get({let optional=v_nested_33.get();if optional.nil(){break 'v_opt_36 U;}optional},S("bytes"))?}))){return Ok(c.list(&[]));}
return Ok(c.method(c.method(c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeProtobufFields")?,U,&[c.get(v_nested_33.get(),S("bytes"))?])?,S("filter"),&[c.func(v_callback_39,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_37,false,Some(this),&[])])?);
}
Ok(U)
}
// wootingActuationMm @ 174
fn v_wootingActuationMm_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_42=Cell::new(U);
store(&v_raw_42,arg(args,0));
{

return Ok(D(c.num(D(c.num(v_raw_42.get())-c.num(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_ACTUATION_ZERO")?)))/c.num(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_ACTUATION_UNITS_PER_MM")?)));
}
Ok(U)
}
// callback @ 182
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_field_51=Cell::new(U);
store(&v_field_51,arg(args,0));
Ok({let left=B(c.eq(c.get(v_field_51.get(),S("field"))?,D(1.0)));if c.truth(left){c.get(v_field_51.get(),S("bytes"))?}else{left}})
}
// callback @ 186
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_n_54=caps[0];
let v_field_57=Cell::new(U);
store(&v_field_57,arg(args,0));
Ok(B(c.eq(c.get(v_field_57.get(),S("field"))?,c.val(v_n_54))))
}
// callback @ 186
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sub_48=caps[0];
let v_n_54=c.slot(U);
c.assign(v_n_54,arg(args,0));
Ok({let left='v_opt_55: {c.get({let optional=c.method(c.val(v_sub_48),S("find"),&[c.func(v_callback_56,false,Some(this),&[v_n_54])])?;if optional.nil(){break 'v_opt_55 U;}optional},S("int"))?};if left.nil(){Null}else{left}})
}
// decodeWootingGlobalSettings @ 177
fn v_decodeWootingGlobalSettings_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_44=Cell::new(U);
store(&v_reply_44,arg(args,0));
{
let v_length_45=Cell::new(U);
let v_body_46=Cell::new(U);
let v_nested_47=Cell::new(U);
let v_sub_48=c.slot(U);
let v_at_49=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_44.get(),S("length"))?,D(6.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_44.get(),D(2.0))?,c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND")?,S("getSettings"))?))}else{left}}){return Ok(Null);}
store(&v_length_45,D((c.int(c.get(v_reply_44.get(),D(4.0))?)|c.int(D((c.int(c.get(v_reply_44.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_body_46,c.method(v_reply_44.get(),S("subarray"),&[D(6.0),c.add(D(6.0),v_length_45.get())])?);
store(&v_nested_47,c.method(c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeProtobufFields")?,U,&[v_body_46.get()])?,S("find"),&[c.func(v_callback_50,false,Some(this),&[])])?);
if c.truth(B(!c.truth('v_opt_52: {c.get({let optional=v_nested_47.get();if optional.nil(){break 'v_opt_52 U;}optional},S("bytes"))?}))){return Ok(c.obj(&[(S("actuationRaw"),Null),
(S("rapidTriggerSensitivityRaw"),Null)]));}
c.assign(v_sub_48,c.call(c.load("m_wooting_index",super::m_wooting_index::init,"decodeProtobufFields")?,U,&[c.get(v_nested_47.get(),S("bytes"))?])?);
store(&v_at_49,c.func(v_callback_53,false,Some(this),&[v_sub_48]));
return Ok(c.obj(&[(S("actuationRaw"),c.call(v_at_49.get(),U,&[D(1.0)])?),
(S("rapidTriggerSensitivityRaw"),c.call(v_at_49.get(),U,&[D(2.0)])?)]));
}
Ok(U)
}
// encodeWootingCommand @ 195
fn v_encodeWootingCommand_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandId_59=Cell::new(U);
let v_param0_60=Cell::new(U);
let v_param1_61=Cell::new(U);
let v_param2_62=Cell::new(U);
let v_param3_63=Cell::new(U);
let v_multiReport_64=Cell::new(U);
store(&v_commandId_59,arg(args,0));
let v_v_65=arg(args,1);store(&v_param0_60,if v_v_65.undef(){D(0.0)}else{v_v_65});
let v_v_66=arg(args,2);store(&v_param1_61,if v_v_66.undef(){D(0.0)}else{v_v_66});
let v_v_67=arg(args,3);store(&v_param2_62,if v_v_67.undef(){D(0.0)}else{v_v_67});
let v_v_68=arg(args,4);store(&v_param3_63,if v_v_68.undef(){D(0.0)}else{v_v_68});
let v_v_69=arg(args,5);let v_v_70=if v_v_69.undef(){c.obj(&[])}else{v_v_69};let v_v_71=c.get(v_v_70,S("multiReport"))?;store(&v_multiReport_64,if v_v_71.undef(){B(false)}else{v_v_71});
{
let v_buffer_72=Cell::new(U);
store(&v_buffer_72,c.new_(c.global("Uint8Array"),&[c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_COMMAND_SIZE")?])?);
let _={let obj=v_buffer_72.get();let key=D(0.0);c.set(obj,key,{if c.truth(v_multiReport_64.get()){D(1.0)}else{D(0.0)}})?};
let _={let obj=v_buffer_72.get();let key=D(1.0);c.set(obj,key,{if c.truth(v_multiReport_64.get()){c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_MULTI")?}else{c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_SINGLE")?}})?};
let _={let obj=v_buffer_72.get();let key=D(2.0);c.set(obj,key,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_WORD_1")?)?};
let _={let obj=v_buffer_72.get();let key=D(3.0);c.set(obj,key,D((c.int(v_commandId_59.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_72.get();let key=D(4.0);c.set(obj,key,D((c.int(v_param3_63.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_72.get();let key=D(5.0);c.set(obj,key,D((c.int(v_param2_62.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_72.get();let key=D(6.0);c.set(obj,key,D((c.int(v_param1_61.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_72.get();let key=D(7.0);c.set(obj,key,D((c.int(v_param0_60.get())&c.int(D(255.0)))as f64))?};
return Ok(v_buffer_72.get());
}
Ok(U)
}
// wootingFeatureReport @ 212
fn v_wootingFeatureReport_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_74=Cell::new(U);
store(&v_buffer_74,arg(args,0));
{

return Ok(c.obj(&[(S("reportId"),{let left=c.get(v_buffer_74.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}),
(S("data"),c.method(v_buffer_74.get(),S("slice"),&[D(1.0)])?)]));
}
Ok(U)
}
// decodeWootingDeviceConfig @ 236
fn v_decodeWootingDeviceConfig_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_76=Cell::new(U);
let v_offset_77=Cell::new(U);
store(&v_response_76,arg(args,0));
let v_v_78=arg(args,1);store(&v_offset_77,if v_v_78.undef(){c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_DEVICE_CONFIG_LAYOUT_OFFSET")?}else{v_v_78});
{
let v_layoutId_79=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_response_76.get(),S("length"))?,v_offset_77.get())<=0.0)){return Ok(Null);}
store(&v_layoutId_79,c.get(v_response_76.get(),v_offset_77.get())?);
return Ok(c.obj(&[(S("layout"),{let left=c.get(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_LAYOUTS")?,v_layoutId_79.get())?;if left.nil(){S("Unknown")}else{left}}),
(S("layoutId"),v_layoutId_79.get())]));
}
Ok(U)
}
// isWootingReply @ 248
fn v_isWootingReply_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_81=Cell::new(U);
store(&v_bytes_81,arg(args,0));
{

return Ok({let left={let left=B(c.cmp(c.get(v_bytes_81.get(),S("length"))?,D(4.0))>=0.0);if c.truth(left){{let left=B(c.eq(c.get(v_bytes_81.get(),D(0.0))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_SINGLE")?));if !c.truth(left){B(c.eq(c.get(v_bytes_81.get(),D(0.0))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_MULTI")?))}else{left}}}else{left}};if c.truth(left){B(c.eq(c.get(v_bytes_81.get(),D(1.0))?,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_MAGIC_WORD_1")?))}else{left}});
}
Ok(U)
}
// decodeWootingVersion @ 264
fn v_decodeWootingVersion_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_83=Cell::new(U);
store(&v_reply_83,arg(args,0));
{
let v_o_84=Cell::new(U);
let v_major_85=Cell::new(U);
let v_minor_86=Cell::new(U);
let v_patch_87=Cell::new(U);
store(&v_o_84,c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_VERSION_OFFSET")?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_wooting_index",super::m_wooting_index::init,"isWootingReply")?,U,&[v_reply_83.get()])?));if !c.truth(left){B(c.cmp(c.get(v_reply_83.get(),S("length"))?,c.add(v_o_84.get(),D(3.0)))<0.0)}else{left}}){return Ok(Null);}
let v_v_88=c.list(&[c.get(v_reply_83.get(),v_o_84.get())?,c.get(v_reply_83.get(),c.add(v_o_84.get(),D(1.0)))?,c.get(v_reply_83.get(),c.add(v_o_84.get(),D(2.0)))?]);store(&v_major_85,c.get(v_v_88,D(0.0))?);store(&v_minor_86,c.get(v_v_88,D(1.0))?);store(&v_patch_87,c.get(v_v_88,D(2.0))?);
if c.truth({let left={let left=B(c.eq(v_major_85.get(),D(0.0)));if c.truth(left){B(c.eq(v_minor_86.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_patch_87.get(),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S(""),v_major_85.get(),S("."),v_minor_86.get(),S("."),v_patch_87.get(),S("")]));
}
Ok(U)
}
// callback @ 290
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_97=Cell::new(U);
let v_b_98=Cell::new(U);
store(&v_a_97,arg(args,0));
store(&v_b_98,arg(args,1));
Ok(D(c.num(c.get(v_a_97.get(),S("usage"))?)-c.num(c.get(v_b_98.get(),S("usage"))?)))
}
// decodeWootingAnalogReport @ 282
fn v_decodeWootingAnalogReport_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_90=Cell::new(U);
store(&v_data_90,arg(args,0));
{
let v_keys_91=Cell::new(U);
store(&v_keys_91,c.list(&[]));
{let v_i_93=Cell::new(U);store(&v_i_93,D(0.0));'v_loop_92: while c.truth(B(c.cmp(c.add(v_i_93.get(),D(2.0)),c.get(v_data_90.get(),S("length"))?)<0.0)){c.step()?;'v_loop_92_next: {{
let v_usage_94=Cell::new(U);
let v_value_95=Cell::new(U);
store(&v_usage_94,c.get(v_data_90.get(),c.add(v_i_93.get(),D(1.0)))?);
store(&v_value_95,c.get(v_data_90.get(),c.add(v_i_93.get(),D(2.0)))?);
if c.truth({let left=B(!c.eq(v_usage_94.get(),D(0.0)));if c.truth(left){B(!c.eq(v_value_95.get(),D(0.0)))}else{left}}){let _=c.method(v_keys_91.get(),S("push"),&[c.obj(&[(S("usage"),v_usage_94.get()),
(S("value"),v_value_95.get())])])?;}
}}let _={let old=v_i_93.get();let new=c.add(old,D(3.0));store(&v_i_93,new);new};}}
return Ok(c.method(v_keys_91.get(),S("sort"),&[c.func(v_callback_96,false,Some(this),&[])])?);
}
Ok(U)
}
// wootingProductName @ 293
fn v_wootingProductName_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_100=Cell::new(U);
store(&v_productId_100,arg(args,0));
{

return Ok({let left='v_opt_101: {c.get({let optional=c.method(c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_PRODUCTS")?,S("get"),&[v_productId_100.get()])?;if optional.nil(){break 'v_opt_101 U;}optional},S("name"))?};if left.nil(){S("Wooting keyboard")}else{left}});
}
Ok(U)
}
