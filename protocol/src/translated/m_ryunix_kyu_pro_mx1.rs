// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ryunix/kyu-pro-mx1.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ryunix_kyu_pro_mx1","decodeKyuProMx1Telemetry",c.func(v_decodeKyuProMx1Telemetry_1,false,None,&[]));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_VENDOR_ID",D(1267.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_WIRED_PRODUCT_ID",D(622.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_WIRELESS_PRODUCT_ID",D(623.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRED_PRODUCT_ID")?,c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_WIRELESS_PRODUCT_ID")?])])?);
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_USAGE_PAGE",D(10.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_USAGE",D(199.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_TELEMETRY_REPORT_ID",D(4.0));
c.define("m_ryunix_kyu_pro_mx1","RYUNIX_CONFIG_REPORT_ID",D(5.0));
c.define("m_ryunix_kyu_pro_mx1","LED_MODES",c.obj(&[(S("0"),S("Off")),
(S("1"),S("Spectrum")),
(S("2"),S("Breathing single")),
(S("3"),S("Static")),
(S("4"),S("Wave")),
(S("5"),S("Reactive")),
(S("6"),S("Cycling")),
(S("7"),S("Wave"))]));
Ok(U)
}
// decodeKyuProMx1Telemetry @ 24
fn v_decodeKyuProMx1Telemetry_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_2=Cell::new(U);
let v_reportId_3=Cell::new(U);
store(&v_data_2,arg(args,0));
store(&v_reportId_3,arg(args,1));
{
let v_activeByte_4=Cell::new(U);
let v_pollingRateHz_5=Cell::new(U);
let v_batteryPercent_6=Cell::new(U);
let v_batteryStatusCode_7=Cell::new(U);
if c.truth({let left=B(!c.eq(v_reportId_3.get(),c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_TELEMETRY_REPORT_ID")?));if !c.truth(left){B(c.cmp(c.get(v_data_2.get(),S("length"))?,D(6.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_activeByte_4,c.get(v_data_2.get(),D(0.0))?);
store(&v_pollingRateHz_5,c.call(c.load("m_ryunix_protocol",super::m_ryunix_protocol::init,"ryunixPollingHz")?,U,&[c.get(v_data_2.get(),D(2.0))?])?);
store(&v_batteryPercent_6,c.get(v_data_2.get(),D(3.0))?);
store(&v_batteryStatusCode_7,c.get(v_data_2.get(),D(4.0))?);
if c.truth({let left={let left={let left={let left=B(!c.eq(v_activeByte_4.get(),D(0.0)));if c.truth(left){B(!c.eq(v_activeByte_4.get(),D(1.0)))}else{left}};if !c.truth(left){B(c.eq(v_pollingRateHz_5.get(),Null))}else{left}};if !c.truth(left){B(c.cmp(v_batteryPercent_6.get(),D(100.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_batteryStatusCode_7.get(),D(2.0))>0.0)}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("active"),B(c.eq(v_activeByte_4.get(),D(1.0)))),
(S("dpiStage"),c.get(v_data_2.get(),D(1.0))?),
(S("pollingRateHz"),v_pollingRateHz_5.get()),
(S("batteryPercent"),v_batteryPercent_6.get()),
(S("charging"),B(c.eq(v_batteryStatusCode_7.get(),D(1.0)))),
(S("batteryStatusCode"),v_batteryStatusCode_7.get()),
(S("ledMode"),{let left=c.get(c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"LED_MODES")?,c.get(v_data_2.get(),D(5.0))?)?;if left.nil(){Null}else{left}}),
(S("ledModeCode"),c.get(v_data_2.get(),D(5.0))?),
(S("maxPollingCode"),{if c.truth(B(c.cmp(c.get(v_data_2.get(),S("length"))?,D(7.0))>0.0)){c.get(v_data_2.get(),D(7.0))?}else{Null}}),
(S("sensorType"),{if c.truth({let left=B(c.cmp(c.get(v_data_2.get(),S("length"))?,D(8.0))>0.0);if c.truth(left){B(!c.eq(c.get(v_data_2.get(),D(8.0))?,D(0.0)))}else{left}}){c.get(v_data_2.get(),D(8.0))?}else{Null}})]));
}
Ok(U)
}
