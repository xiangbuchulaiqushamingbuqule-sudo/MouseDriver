// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// a4tech/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_a4tech_index","a4techR36UltraPollingRate",c.func(v_a4techR36UltraPollingRate_1,false,None,&[]));
c.define("m_a4tech_index","a4techR36UltraPollingCode",c.func(v_a4techR36UltraPollingCode_3,false,None,&[]));
c.define("m_a4tech_index","a4techCpiCode",c.func(v_a4techCpiCode_9,false,None,&[]));
c.define("m_a4tech_index","a4techCpiFromCode",c.func(v_a4techCpiFromCode_12,false,None,&[]));
c.define("m_a4tech_index","a4techNominalCpi",c.func(v_a4techNominalCpi_14,false,None,&[]));
c.define("m_a4tech_index","a4techLinkedPreset",c.func(v_a4techLinkedPreset_16,false,None,&[]));
c.define("m_a4tech_index","a4techPresetCpi",c.func(v_a4techPresetCpi_18,false,None,&[]));
c.define("m_a4tech_index","a4techSensitivityRequest",c.func(v_a4techSensitivityRequest_21,false,None,&[]));
c.define("m_a4tech_index","a4techParseInfo",c.func(v_a4techParseInfo_27,false,None,&[]));
c.define("m_a4tech_index","a4techRequestLevel",c.func(v_a4techRequestLevel_29,false,None,&[]));
c.define("m_a4tech_index","a4techParseStatus",c.func(v_a4techParseStatus_32,false,None,&[]));
c.define("m_a4tech_index","a4techStatusRequest",c.func(v_a4techStatusRequest_36,false,None,&[]));
c.define("m_a4tech_index","a4techMemoryReadRequest",c.func(v_a4techMemoryReadRequest_38,false,None,&[]));
c.define("m_a4tech_index","a4techMemoryReadReply",c.func(v_a4techMemoryReadReply_41,false,None,&[]));
c.define("m_a4tech_index","a4techBlockChecksums",c.func(v_a4techBlockChecksums_46,false,None,&[]));
c.define("m_a4tech_index","A4TECH_VENDOR_ID",D(2522.0));
c.define("m_a4tech_index","A4TECH_USAGE_PAGE",D(65330.0));
c.define("m_a4tech_index","A4TECH_REPORT_ID",D(7.0));
c.define("m_a4tech_index","A4TECH_REPORT_LENGTH",D(64.0));
c.define("m_a4tech_index","A4TECH_PAYLOAD_LENGTH",D(c.num(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_LENGTH")?)-c.num(D(1.0))));
c.define("m_a4tech_index","A4TECH_PRODUCT_IDS",c.list(&[D(64056.0)]));
c.define("m_a4tech_index","A4TECH_R36_ULTRA_FAMILY",D(1080.0));
c.define("m_a4tech_index","A4TECH_COMMAND",c.obj(&[(S("info"),D(31.0)),
(S("memoryRead"),D(2.0)),
(S("unlock"),D(37.0)),
(S("sensitivity"),D(13.0)),
(S("status"),D(6.0)),
(S("statusReporting"),D(9.0)),
(S("brightness"),D(17.0)),
(S("configBlock"),D(47.0))]));
c.define("m_a4tech_index","A4TECH_UNLOCK_PAYLOAD",c.list(&[D(0.0),D(0.0),D(82.0),D(73.0),D(24.0),D(34.0),D(1.0)]));
c.define("m_a4tech_index","A4TECH_READ_WORDS",D(28.0));
c.define("m_a4tech_index","A4TECH_POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(2000.0),D(17.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(125.0),D(8.0)])])])?);
c.define("m_a4tech_index","A4TECH_R36_ULTRA_RATE_BY_CODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),D(1000.0)]),c.list(&[D(17.0),D(2000.0)])])])?);
c.define("m_a4tech_index","A4TECH_LINKED_SCALE",D(64.0));
c.define("m_a4tech_index","A4TECH_LINKED_MAX_CPI",D(12000.0));
c.define("m_a4tech_index","A4TECH_MIN_CPI",D(100.0));
Ok(U)
}
// a4techR36UltraPollingRate @ 80
fn v_a4techR36UltraPollingRate_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_2=Cell::new(U);
store(&v_code_2,arg(args,0));
{

return Ok({let left=c.method(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_R36_ULTRA_RATE_BY_CODE")?,S("get"),&[v_code_2.get()])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// a4techR36UltraPollingCode @ 84
fn v_a4techR36UltraPollingCode_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_4=Cell::new(U);
store(&v_rate_4,arg(args,0));
{

{'v_loop_5: for elem in c.items(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_R36_ULTRA_RATE_BY_CODE")?)?{c.step()?;let v_code_6=Cell::new(U);
let v_known_7=Cell::new(U);let v_v_8=elem;store(&v_code_6,c.get(v_v_8,D(0.0))?);store(&v_known_7,c.get(v_v_8,D(1.0))?);'v_loop_5_next: {if c.truth(B(c.eq(v_known_7.get(),v_rate_4.get()))){return Ok(v_code_6.get());}}}}
return Ok(Null);
}
Ok(U)
}
// a4techCpiCode @ 104
fn v_a4techCpiCode_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cpi_10=Cell::new(U);
store(&v_cpi_10,arg(args,0));
{
let v_code_11=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_cpi_10.get()])?));if !c.truth(left){B(c.cmp(v_cpi_10.get(),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_MIN_CPI")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_cpi_10.get(),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_MAX_CPI")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A4Tech CPI must be an integer in 100.."),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_MAX_CPI")?,S(".")])])?);
}}
store(&v_code_11,D(c.num(c.method(c.global("Math"),S("floor"),&[D(c.num(c.add(v_cpi_10.get(),D(22.0)))/c.num(D(44.0)))])?)-c.num(D(1.0))));
if c.truth(B(c.cmp(v_code_11.get(),D(255.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A4Tech linked CPI encoding has no byte code for "),v_cpi_10.get(),S(".")])])?);
}}
return Ok(v_code_11.get());
}
Ok(U)
}
// a4techCpiFromCode @ 126
fn v_a4techCpiFromCode_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_13=Cell::new(U);
store(&v_code_13,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_13.get()])?));if !c.truth(left){B(c.cmp(v_code_13.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_13.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Invalid A4Tech CPI code.")])?);}
return Ok(D(c.num(c.add(v_code_13.get(),D(1.0)))*c.num(D(44.0))));
}
Ok(U)
}
// a4techNominalCpi @ 135
fn v_a4techNominalCpi_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_15=Cell::new(U);
store(&v_code_15,arg(args,0));
{

return Ok(D(c.num(c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techCpiFromCode")?,U,&[v_code_15.get()])?)-c.num(D(22.0))));
}
Ok(U)
}
// a4techLinkedPreset @ 139
fn v_a4techLinkedPreset_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cpi_17=Cell::new(U);
store(&v_cpi_17,arg(args,0));
{

return Ok(c.obj(&[(S("scaleX"),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_SCALE")?),
(S("scaleY"),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_SCALE")?),
(S("code"),c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techCpiCode")?,U,&[v_cpi_17.get()])?)]));
}
Ok(U)
}
// a4techPresetCpi @ 143
fn v_a4techPresetCpi_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_preset_19=Cell::new(U);
store(&v_preset_19,arg(args,0));
{
let v_cpi_20=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(v_preset_19.get(),S("scaleX"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_SCALE")?));if !c.truth(left){B(!c.eq(c.get(v_preset_19.get(),S("scaleY"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_LINKED_SCALE")?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Scaled A4Tech presets need the sensor table; only linked presets decode here.")])?);
}}
store(&v_cpi_20,c.call(c.load("m_a4tech_index",super::m_a4tech_index::init,"a4techNominalCpi")?,U,&[c.get(v_preset_19.get(),S("code"))?])?);
return Ok(c.obj(&[(S("x"),v_cpi_20.get()),
(S("y"),v_cpi_20.get())]));
}
Ok(U)
}
// a4techSensitivityRequest @ 151
fn v_a4techSensitivityRequest_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_levelCount_22=Cell::new(U);
let v_level_23=Cell::new(U);
let v_preset_24=Cell::new(U);
let v_pollingCode_25=Cell::new(U);
store(&v_levelCount_22,arg(args,0));
store(&v_level_23,arg(args,1));
store(&v_preset_24,arg(args,2));
store(&v_pollingCode_25,arg(args,3));
{
let v_body_26=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_levelCount_22.get()])?));if !c.truth(left){B(c.cmp(v_levelCount_22.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_levelCount_22.get(),D(5.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A4Tech level count must be 1..5.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_level_23.get()])?));if !c.truth(left){B(c.cmp(v_level_23.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_level_23.get(),v_levelCount_22.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A4Tech level index is outside the level table.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_preset_24.get(),S("code"))?])?));if !c.truth(left){B(c.cmp(c.get(v_preset_24.get(),S("code"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_preset_24.get(),S("code"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid A4Tech CPI code.")])?);
}}
if c.truth({let left={let left={let left=B(c.cmp(c.get(v_preset_24.get(),S("scaleX"))?,D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_preset_24.get(),S("scaleX"))?,D(255.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_preset_24.get(),S("scaleY"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_preset_24.get(),S("scaleY"))?,D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid A4Tech axis scale.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_pollingCode_25.get()])?));if !c.truth(left){B(c.cmp(v_pollingCode_25.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_pollingCode_25.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Invalid A4Tech polling code.")])?);
}}
store(&v_body_26,c.new_(c.global("Uint8Array"),&[D(13.0)])?);
let _=c.method(v_body_26.get(),S("set"),&[c.list(&[D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),v_levelCount_22.get(),v_level_23.get(),c.get(v_preset_24.get(),S("scaleX"))?,c.get(v_preset_24.get(),S("scaleY"))?,c.get(v_preset_24.get(),S("code"))?,v_pollingCode_25.get()])])?;
return Ok(v_body_26.get());
}
Ok(U)
}
// a4techParseInfo @ 182
fn v_a4techParseInfo_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_28=Cell::new(U);
store(&v_reply_28,arg(args,0));
{

if c.truth({let left={let left=B(c.cmp(c.get(v_reply_28.get(),S("length"))?,D(16.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_28.get(),D(0.0))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_28.get(),D(1.0))?,c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("info"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected A4Tech identification reply.")])?);
}}
return Ok(c.obj(&[(S("family"),D((c.int(c.get(v_reply_28.get(),D(10.0))?)|c.int(D((c.int(c.get(v_reply_28.get(),D(11.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("firmware"),c.get(v_reply_28.get(),D(12.0))?),
(S("flags"),c.get(v_reply_28.get(),D(9.0))?)]));
}
Ok(U)
}
// a4techRequestLevel @ 200
fn v_a4techRequestLevel_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_30=Cell::new(U);
store(&v_status_30,arg(args,0));
{
let v_level_31=Cell::new(U);
store(&v_level_31,D(c.num(c.get(v_status_30.get(),S("level"))?)-c.num(D(1.0))));
if c.truth({let left=B(c.cmp(v_level_31.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_level_31.get(),c.get(v_status_30.get(),S("levelCount"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A4Tech status level "),c.get(v_status_30.get(),S("level"))?,S(" is outside "),c.get(v_status_30.get(),S("levelCount"))?,S(" levels.")])])?);
}}
return Ok(v_level_31.get());
}
Ok(U)
}
// a4techParseStatus @ 211
fn v_a4techParseStatus_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_33=Cell::new(U);
store(&v_report_33,arg(args,0));
{
let v_levelCount_34=Cell::new(U);
let v_level_35=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_report_33.get(),S("length"))?,D(16.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_report_33.get(),D(0.0))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_report_33.get(),D(1.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_levelCount_34,c.get(v_report_33.get(),D(8.0))?);
if c.truth({let left=B(c.cmp(v_levelCount_34.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_levelCount_34.get(),D(5.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_level_35,c.get(v_report_33.get(),D(9.0))?);
return Ok(c.obj(&[(S("levelCount"),v_levelCount_34.get()),
(S("level"),v_level_35.get()),
(S("scaleX"),c.get(v_report_33.get(),D(10.0))?),
(S("scaleY"),c.get(v_report_33.get(),D(11.0))?),
(S("code"),c.get(v_report_33.get(),D(12.0))?),
(S("pollingCode"),c.get(v_report_33.get(),D(13.0))?)]));
}
Ok(U)
}
// a4techStatusRequest @ 228
fn v_a4techStatusRequest_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_37=Cell::new(U);
store(&v_enabled_37,arg(args,0));
{

return Ok(c.method(c.global("Uint8Array"),S("of"),&[D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0),{if c.truth(v_enabled_37.get()){D(1.0)}else{D(0.0)}}])?);
}
Ok(U)
}
// a4techMemoryReadRequest @ 233
fn v_a4techMemoryReadRequest_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_39=Cell::new(U);
let v_words_40=Cell::new(U);
store(&v_address_39,arg(args,0));
store(&v_words_40,arg(args,1));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_39.get()])?));if !c.truth(left){B(c.cmp(v_address_39.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_39.get(),D(65535.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_address_39.get())%c.num(D(2.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("A4Tech memory address must be an even 16-bit word address.")])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_words_40.get()])?));if !c.truth(left){B(c.cmp(v_words_40.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_words_40.get(),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_READ_WORDS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("An A4Tech memory read carries 1.."),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_READ_WORDS")?,S(" words.")])])?);
}}
return Ok(c.method(c.global("Uint8Array"),S("of"),&[D(0.0),D((c.int(D((c.int(v_address_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_address_39.get())&c.int(D(255.0)))as f64),v_words_40.get()])?);
}
Ok(U)
}
// callback @ 252
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_45=Cell::new(U);
store(&v_byte_45,arg(args,0));
Ok(B(!c.eq(v_byte_45.get(),D(0.0))))
}
// a4techMemoryReadReply @ 247
fn v_a4techMemoryReadReply_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_42=Cell::new(U);
store(&v_reply_42,arg(args,0));
{
let v_data_43=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_reply_42.get(),S("length"))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_LENGTH")?)<0.0);if !c.truth(left){B(!c.eq(c.get(v_reply_42.get(),D(0.0))?,c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_42.get(),D(1.0))?,c.get(c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_COMMAND")?,S("memoryRead"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unexpected A4Tech memory reply.")])?);
}}
store(&v_data_43,c.method(v_reply_42.get(),S("slice"),&[D(8.0),c.load("m_a4tech_index",super::m_a4tech_index::init,"A4TECH_REPORT_LENGTH")?])?);
return Ok({if c.truth(c.method(v_data_43.get(),S("some"),&[c.func(v_callback_44,false,Some(this),&[])])?){v_data_43.get()}else{Null}});
}
Ok(U)
}
// a4techBlockChecksums @ 261
fn v_a4techBlockChecksums_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_words_47=Cell::new(U);
store(&v_words_47,arg(args,0));
{
let v_sum_48=Cell::new(U);
let v_weighted_49=Cell::new(U);
store(&v_sum_48,D(0.0));
store(&v_weighted_49,D(0.0));
{let v_index_51=Cell::new(U);store(&v_index_51,D(4.0));'v_loop_50: while c.truth(B(c.cmp(v_index_51.get(),c.get(v_words_47.get(),S("length"))?)<0.0)){c.step()?;'v_loop_50_next: {{
let v_word_52=Cell::new(U);
store(&v_word_52,D((c.int(c.get(v_words_47.get(),v_index_51.get())?)&c.int(D(65535.0)))as f64));
let _={store(&v_sum_48,D((c.int(c.add(v_sum_48.get(),v_word_52.get()))&c.int(D(65535.0)))as f64))};
let _={store(&v_weighted_49,D((c.int(c.add(v_weighted_49.get(),D(c.num(v_index_51.get())*c.num(v_word_52.get()))))&c.int(D(65535.0)))as f64))};
}}let _={let old=v_index_51.get();let new=c.add(old,D(1.0));store(&v_index_51,new);new};}}
return Ok(c.obj(&[(S("sum"),v_sum_48.get()),
(S("weighted"),v_weighted_49.get())]));
}
Ok(U)
}
