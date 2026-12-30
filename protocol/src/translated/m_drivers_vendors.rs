// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/vendors.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_vendors","isFantechCompxReceiver",c.func(v_isFantechCompxReceiver_1,false,None,&[]));
c.define("m_drivers_vendors","VENDOR_ID",c.obj(&[(S("aulaSc590"),c.get(c.load("m_drivers_aula_sc590_pro_hid",super::m_drivers_aula_sc590_pro_hid::init,"SC590_PRO_WIRED_FILTER")?,S("vendorId"))?),
(S("ajazzAj200p"),c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_VENDOR_ID")?),
(S("redgear"),c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_VENDOR_ID")?),
(S("sades"),c.load("m_instant_protocol",super::m_instant_protocol::init,"INSTANT_VENDOR_ID")?),
(S("coolermaster"),c.load("m_coolermaster_index",super::m_coolermaster_index::init,"COOLERMASTER_VENDOR_ID")?),
(S("ajazz"),D(6700.0)),
(S("vaxee"),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_VENDOR_ID")?),
(S("kmart"),c.load("m_kmart_index",super::m_kmart_index::init,"KMART_VENDOR_ID")?),
(S("eightBitDo"),c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_VENDOR_ID")?),
(S("asus"),c.load("m_asus_index",super::m_asus_index::init,"ASUS_VENDOR_ID")?),
(S("ryunix"),c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_VENDOR_ID")?),
(S("amkette"),c.load("m_ryunix_kyu_pro_mx1",super::m_ryunix_kyu_pro_mx1::init,"RYUNIX_VENDOR_ID")?),
(S("amketteXsFlow"),c.load("m_amkette_xs_flow",super::m_amkette_xs_flow::init,"AMKETTE_XS_FLOW_VENDOR_ID")?),
(S("rapoo"),c.load("m_rapoo_index",super::m_rapoo_index::init,"RAPOO_VENDOR_ID")?),
(S("motospeed"),c.load("m_motospeed_index",super::m_motospeed_index::init,"MOTOSPEED_VENDOR_ID")?),
(S("pulsar"),D(14096.0)),
(S("endgameGear"),D(13159.0)),
(S("wlmouse"),D(13991.0)),
(S("lamzu"),D(14142.0)),
(S("lunafury"),D(14142.0)),
(S("vancer"),D(14142.0)),
(S("unius"),D(14142.0)),
(S("pwnage"),c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_VENDOR_ID")?),
(S("leobog"),c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_VENDOR_ID")?),
(S("bytech"),D(14126.0)),
(S("lamzuInca"),c.load("m_lamzu_index",super::m_lamzu_index::init,"LAMZU_INCA_VENDOR_ID")?),
(S("attackshark"),D(14142.0)),
(S("logitech"),D(1133.0)),
(S("orbital"),D(6421.0)),
(S("darmoshark"),c.load("m_darmoshark_index",super::m_darmoshark_index::init,"DARMOSHARK_VENDOR_ID")?),
(S("rawm"),c.load("m_rawm_index",super::m_rawm_index::init,"RAWM_VENDOR_ID")?),
(S("razer"),D(5426.0)),
(S("teevolution"),D(13652.0)),
(S("vgn"),D(13652.0)),
(S("atk"),D(14139.0)),
(S("finalmouse"),D(13853.0)),
(S("keychron"),D(13364.0)),
(S("moddo"),D(12259.0)),
(S("attackShark"),D(9639.0)),
(S("attackSharkX"),D(7511.0)),
(S("ninjutsoLegacy"),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_LEGACY_VENDOR_ID")?),
(S("ninjutso"),c.load("m_ninjutso_index",super::m_ninjutso_index::init,"NINJUTSO_VENDOR_ID")?),
(S("zaunkoenig"),c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_VENDOR_ID")?),
(S("corsair"),c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_VENDOR_ID")?),
(S("fantech"),D(12625.0)),
(S("wooting"),c.load("m_wooting_index",super::m_wooting_index::init,"WOOTING_VENDOR_ID")?),
(S("wallhack"),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_VENDOR_ID")?),
(S("wallhackKeyboardAlt"),c.load("m_wallhack_index",super::m_wallhack_index::init,"WALLHACK_KEYBOARD_ALT_VENDOR_ID")?),
(S("gwolves"),D(13284.0)),
(S("steelseries"),c.load("m_steelseries_devices",super::m_steelseries_devices::init,"STEELSERIES_VENDOR_ID")?),
(S("glorious"),D(2362.0)),
(S("gloriousClassic"),D(9610.0)),
(S("gloriousClassicI"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_VENDOR_ID")?),
(S("gloriousClassicIWired"),D(12815.0)),
(S("gloriousO3"),D(14228.0)),
(S("mchose"),D(14391.0)),
(S("mchoseRealtek"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_REALTEK_VENDOR_ID")?),
(S("mchoseA5Gen1"),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_VENDOR_ID")?),
(S("ksnakeUsb"),D(43172.0)),
(S("ksnakeDongle"),D(43173.0)),
(S("microsoft"),c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_VENDOR_ID")?),
(S("dareu"),c.load("m_dareu_index",super::m_dareu_index::init,"DAREU_VENDOR_ID")?),
(S("redragon"),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_VENDOR_ID")?),
(S("utechsmart"),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_VENDOR_ID")?),
(S("redragonM690Pro"),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_VENDOR_ID")?),
(S("redragonM719Pro"),c.load("m_redragon_m719_pro",super::m_redragon_m719_pro::init,"REDRAGON_M719_PRO_VENDOR_ID")?),
(S("fater"),c.load("m_fater_index",super::m_fater_index::init,"FATER_VENDOR_ID")?),
(S("incott"),c.load("m_incott_index",super::m_incott_index::init,"INCOTT_VENDOR_ID")?),
(S("hyperxKingston"),c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_VENDOR_ID_KINGSTON")?),
(S("hyperxHp"),c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_VENDOR_ID_HP")?),
(S("angryMiaoMediatek"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_VENDOR_ID")?),
(S("angryMiaoAlt"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_ALT_VENDOR_ID")?),
(S("hitscan"),c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_VENDOR_ID")?),
(S("bloody"),c.load("m_bloody_index",super::m_bloody_index::init,"BLOODY_VENDOR_ID")?),
(S("roccat"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_VENDOR_ID")?),
(S("thermaltake"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_VENDOR_ID")?),
(S("xiaomi"),D(10007.0)),
(S("huawei"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_VENDOR_ID")?),
(S("a4tech"),D(2522.0)),
(S("hecate"),c.load("m_hecate_index",super::m_hecate_index::init,"HECATE_VENDOR_ID")?)]));
c.define("m_drivers_vendors","GLORIOUS_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[33309,{\"name\":\"Model I 2 Wireless receiver\",\"wireless\":true}],[33307,{\"name\":\"Model I 2 Bluetooth\",\"wireless\":true}],[33322,{\"name\":\"Model O 2 Wireless\",\"wireless\":false}],[33323,{\"name\":\"Model O 2 Bluetooth\",\"wireless\":true}],[33325,{\"name\":\"Model O 2 Wireless receiver\",\"wireless\":true}],[33354,{\"name\":\"Model D 2 Wireless\",\"wireless\":false}],[33355,{\"name\":\"Model D 2 Bluetooth\",\"wireless\":true}],[33357,{\"name\":\"Model D 2 Wireless receiver\",\"wireless\":true}],[33370,{\"name\":\"Model D 2 Wired\",\"wireless\":false}],[33386,{\"name\":\"Model O 2 Mini Wireless\",\"wireless\":false}],[33387,{\"name\":\"Model O 2 Mini Bluetooth\",\"wireless\":true}],[33389,{\"name\":\"Model O 2 Mini Wireless receiver\",\"wireless\":true}],[33402,{\"name\":\"Model O 2 Mini Wired\",\"wireless\":false}],[33578,{\"name\":\"Model D- 2 Wired\",\"wireless\":false}]]")?])?);
c.define("m_drivers_vendors","GLORIOUS_CLASSIC_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[8209,{\"name\":\"Model O Wireless\",\"wireless\":false,\"generation\":\"core1\"}],[8226,{\"name\":\"Model O Wireless\",\"wireless\":true,\"generation\":\"core1\"}],[8210,{\"name\":\"Model D Wireless\",\"wireless\":false,\"generation\":\"core1\"}],[8227,{\"name\":\"Model D Wireless\",\"wireless\":true,\"generation\":\"core1\"}],[8211,{\"name\":\"Model O- Wireless\",\"wireless\":false,\"generation\":\"core1\"}],[8228,{\"name\":\"Model O- Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[8212,{\"name\":\"Model D- Wireless\",\"wireless\":false,\"generation\":\"core1\"}],[8229,{\"name\":\"Model D- Wireless\",\"wireless\":true,\"generation\":\"core1\"}],[8217,{\"name\":\"Model O 2 PRO\",\"wireless\":false,\"generation\":\"core1\"}],[8243,{\"name\":\"Model O 2 PRO Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[8221,{\"name\":\"Series 2 PRO\",\"wireless\":false,\"generation\":\"core1\"}],[8249,{\"name\":\"Series 2 PRO Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[33338,{\"name\":\"Model O V2 Wired\",\"wireless\":false,\"generation\":\"core1\"}],[8213,{\"name\":\"Model O Pro\",\"wireless\":false,\"generation\":\"core1\"}],[8231,{\"name\":\"Model O Pro Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[8216,{\"name\":\"Series One Pro\",\"wireless\":false,\"generation\":\"core1\"}],[8241,{\"name\":\"Series One Pro Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[8218,{\"name\":\"Model D 2 PRO\",\"wireless\":false,\"generation\":\"core1\"}],[8244,{\"name\":\"Model D 2 PRO Wireless receiver\",\"wireless\":true,\"generation\":\"core1\"}],[33306,{\"name\":\"Model I 2 Wireless\",\"wireless\":false,\"generation\":\"core1\"}],[33562,{\"name\":\"Model I 2 Wired\",\"wireless\":false,\"generation\":\"core1\"}],[33402,{\"name\":\"Model O 2 Mini Wired\",\"wireless\":false,\"generation\":\"core1\"}],[41746,{\"name\":\"Model O3 Wireless\",\"wireless\":true,\"generation\":\"core2\"}],[41728,{\"name\":\"Model O3 Wireless receiver\",\"wireless\":true,\"generation\":\"core2\"}]]")?])?);
c.define("m_drivers_vendors","GLORIOUS_MODEL_I_HID_FILTERS",c.list(&[c.obj(&[(S("vendorId"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_VENDOR_ID")?),
(S("productId"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_PRODUCT_ID")?),
(S("usagePage"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_USAGE_PAGE")?),
(S("usage"),c.load("m_glorious_model_i_index",super::m_glorious_model_i_index::init,"GLORIOUS_MODEL_I_USAGE")?)])]));
c.define("m_drivers_vendors","LOGITECH_RECEIVER_PRODUCT_IDS",c.list(&{let mut v_v_3=Vec::new();v_v_3.push(D(50509.0));v_v_3.push(D(50499.0));v_v_3.push(D(50489.0));v_v_3.push(D(49320.0));v_v_3.push(D(50503.0));v_v_3.push(D(16573.0));v_v_3.push(D(50511.0));v_v_3.push(D(50475.0));v_v_3.push(D(50482.0));v_v_3.push(D(50490.0));v_v_3.push(D(50493.0));v_v_3.push(D(50495.0));v_v_3.push(D(50497.0));v_v_3.push(D(50501.0));v_v_3.push(D(50456.0));v_v_3.push(D(50458.0));v_v_3.push(D(50459.0));v_v_3.push(D(50465.0));v_v_3.push(D(50469.0));v_v_3.push(D(50470.0));v_v_3.push(D(50478.0));v_v_3.push(D(50479.0));v_v_3.push(D(50481.0));v_v_3.push(D(50484.0));v_v_3.push(D(50487.0));v_v_3.extend(c.items(c.load("m_logitech_index",super::m_logitech_index::init,"LOGITECH_BOLT_PRODUCT_IDS")?)?);v_v_3}));
c.define("m_drivers_vendors","LOGITECH_RECEIVER_FILTERS",c.list(&[c.obj(&[(S("vendorId"),c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("logitech"))?),
(S("usagePage"),c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_USAGE_PAGE")?),
(S("usage"),D(1.0))]),c.obj(&[(S("vendorId"),c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("logitech"))?),
(S("usagePage"),c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_USAGE_PAGE")?),
(S("usage"),D(2.0))])]));
c.define("m_drivers_vendors","LOGITECH_BLUETOOTH_FILTERS",c.list(&[c.obj(&[(S("vendorId"),c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("logitech"))?),
(S("usagePage"),c.load("m_logitech_index",super::m_logitech_index::init,"HIDPP_BLUETOOTH_USAGE_PAGE")?)])]));
c.define("m_drivers_vendors","WLMOUSE_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[43094,{\"name\":\"Beast X V2\",\"wireless\":true}],[43095,{\"name\":\"Beast X V2\",\"wireless\":false}],[43104,{\"name\":\"Beast G\",\"wireless\":true}],[43105,{\"name\":\"Beast G\",\"wireless\":false}],[43107,{\"name\":\"Huan\",\"wireless\":true}],[43108,{\"name\":\"Huan\",\"wireless\":false}],[43110,{\"name\":\"Beast Miao\",\"wireless\":true}],[43111,{\"name\":\"Beast Miao\",\"wireless\":false}],[43112,{\"name\":\"Beast Mini Pro\",\"wireless\":true}],[43113,{\"name\":\"Beast Mini Pro\",\"wireless\":false}],[43120,{\"name\":\"Beast X Pro\",\"wireless\":true}],[43121,{\"name\":\"Beast X Pro\",\"wireless\":false}],[43122,{\"name\":\"Strider\",\"wireless\":true}],[43123,{\"name\":\"Strider\",\"wireless\":false}],[43124,{\"name\":\"Ying\",\"wireless\":true}],[43125,{\"name\":\"Ying\",\"wireless\":false}],[43128,{\"name\":\"Sword X\",\"wireless\":true}],[43129,{\"name\":\"Sword X\",\"wireless\":false}],[43136,{\"name\":\"Beast Max\",\"wireless\":true}],[43137,{\"name\":\"Beast Max\",\"wireless\":false}],[43138,{\"name\":\"WLmouse 1K receiver\",\"wireless\":true}],[43139,{\"name\":\"Beast X\",\"wireless\":true}],[43140,{\"name\":\"Beast X\",\"wireless\":false}],[43141,{\"name\":\"Beast Mini\",\"wireless\":true}],[43142,{\"name\":\"Beast Mini\",\"wireless\":false}]]")?])?);
c.define("m_drivers_vendors","WLMOUSE_MAX_POLLING_HZ",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(43138.0),D(1000.0)])])])?);
c.define("m_drivers_vendors","AJAZZ_AJ139_BLUETOOTH_PRODUCT_ID",D(12976.0));
Ok(U)
}
// isFantechCompxReceiver @ 580
fn v_isFantechCompxReceiver_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_2.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("teevolution"))?));if c.truth(left){B(c.eq(c.get(v_device_2.get(),S("productId"))?,D(62755.0)))}else{left}};if c.truth(left){c.method(c.pattern("^fantech\\b","i"),S("test"),&[{let left=c.get(v_device_2.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?}else{left}});
}
Ok(U)
}
