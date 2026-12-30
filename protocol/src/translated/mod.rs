// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.

#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_braces, while_true, clippy::all)]
use crate::*;
mod m_8bitdo_index;
mod m_a4tech_index;
mod m_ajazz_aj200p;
mod m_ajazz_aj200p_products;
mod m_ajazz_ak820;
mod m_ajazz_index;
mod m_amkette_index;
mod m_amkette_xs;
mod m_amkette_xs_flow;
mod m_angry_miao_am30;
mod m_angry_miao_am35;
mod m_angry_miao_index;
mod m_angry_miao_shared;
mod m_asus_devices;
mod m_asus_index;
mod m_asus_omni;
mod m_atk_index;
mod m_aula_index;
mod m_aula_sc590_pro;
mod m_bitmouse_index;
mod m_bloody_index;
mod m_bytech_index;
mod m_compx_codec;
mod m_compx_paw3395_config;
mod m_compx_x11_config;
mod m_compx_x11_dpi;
mod m_compx_x3_config;
mod m_coolermaster_index;
mod m_coolermaster_mm712;
mod m_corsair_bragi;
mod m_corsair_index;
mod m_dareu_index;
mod m_darmoshark_index;
mod m_delux_index;
mod m_drivers_8bitdo_hid;
mod m_drivers_a4tech_a4tech_hid;
mod m_drivers_ajazz_aj139_bluetooth_hid;
mod m_drivers_ajazz_aj200p_hid;
mod m_drivers_ajazz_ak820_hid;
mod m_drivers_ajazz_hid;
mod m_drivers_amkette_xs_flow_hid;
mod m_drivers_amkette_xs_hid;
mod m_drivers_angry_miao_am30_hid;
mod m_drivers_angry_miao_am35_hid;
mod m_drivers_angry_miao_base;
mod m_drivers_asus_hid;
mod m_drivers_atk_bitmouse_hid;
mod m_drivers_atk_device_catalog_generated;
mod m_drivers_atk_hid;
mod m_drivers_atk_products;
mod m_drivers_attackshark_compx_hid;
mod m_drivers_attackshark_hid;
mod m_drivers_aula_hid;
mod m_drivers_aula_sc590_pro_hid;
mod m_drivers_bloody_hid;
mod m_drivers_bytech_hid;
mod m_drivers_coolermaster_hid;
mod m_drivers_coolermaster_mm712_hid;
mod m_drivers_corsair_bragi_hid;
mod m_drivers_corsair_hid;
mod m_drivers_dareu_hid;
mod m_drivers_darmoshark_hid;
mod m_drivers_delux_hid;
mod m_drivers_endgame_egg_op1_hid;
mod m_drivers_endgame_egg_ot_hid;
mod m_drivers_endgame_egg_we_control;
mod m_drivers_endgame_egg_we_hid;
mod m_drivers_endgame_stale_handle;
mod m_drivers_fantech_compx_hid;
mod m_drivers_fantech_hid;
mod m_drivers_fater_hid;
mod m_drivers_finalmouse_hid;
mod m_drivers_gearhub_hid;
mod m_drivers_gearhub_ry6601_hid;
mod m_drivers_glorious_classic_hid;
mod m_drivers_glorious_core2_hid;
mod m_drivers_glorious_hid;
mod m_drivers_glorious_model_i_hid;
mod m_drivers_glorious_sinowealth_hid;
mod m_drivers_gravastar_hid;
mod m_drivers_gravastar_products;
mod m_drivers_gwolves_hid;
mod m_drivers_gwolves_products;
mod m_drivers_gwolves_xvi_hid;
mod m_drivers_gwolves_xvi_new_hid;
mod m_drivers_hecate_g3m_pro_hid;
mod m_drivers_hitscan_hid;
mod m_drivers_hitscan_xvi_hid;
mod m_drivers_huawei_hid;
mod m_drivers_hyperx_hid;
mod m_drivers_hyperx_universal_hid;
mod m_drivers_incott_hid;
mod m_drivers_instant_a825_hid;
mod m_drivers_keychron_launcher_mouse;
mod m_drivers_keychron_mouse_1k_hid;
mod m_drivers_keychron_mouse_4k_hid;
mod m_drivers_keychron_mouse_8k_hid;
mod m_drivers_keychron_mouse_8k_nordic_hid;
mod m_drivers_keychron_nape_hid;
mod m_drivers_keychron_receiver_hid;
mod m_drivers_kmart_hid;
mod m_drivers_ksnake_hid;
mod m_drivers_lamzu_atlantis_hid;
mod m_drivers_lamzu_hid;
mod m_drivers_leobog_hid;
mod m_drivers_logitech_bolt;
mod m_drivers_logitech_hidpp;
mod m_drivers_logitech_mode_status;
mod m_drivers_logitech_onboard_profiles;
mod m_drivers_logitech_rgb_effects;
mod m_drivers_logitech_shared_receiver;
mod m_drivers_mchose_a5_gen1_hid;
mod m_drivers_mchose_dock_hid;
mod m_drivers_mchose_hid;
mod m_drivers_mchose_v3_hid;
mod m_drivers_microsoft_hid;
mod m_drivers_moddo_hid;
mod m_drivers_motospeed_hid;
mod m_drivers_ninjutso_hid;
mod m_drivers_noir_m1_nex_hid;
mod m_drivers_orbital_hid;
mod m_drivers_orbital_host_protocol;
mod m_drivers_pulsar_model_names;
mod m_drivers_pulsar_pulsar_areson_hid;
mod m_drivers_pulsar_pulsar_hid;
mod m_drivers_pulsar_pulsar_pro_hid;
mod m_drivers_pulsar_pulsar_xs1_hid;
mod m_drivers_pwnage_hid;
mod m_drivers_rapoo_hid;
mod m_drivers_rapoo_vt2_hid;
mod m_drivers_rawm_hid;
mod m_drivers_razer_cobra_hid;
mod m_drivers_razer_hid;
mod m_drivers_razer_hid_open;
mod m_drivers_razer_naga_hid;
mod m_drivers_razer_viper_hid;
mod m_drivers_razer_viper_mini_hid;
mod m_drivers_razer_viper_v4_pro_hid;
mod m_drivers_redgear_hid;
mod m_drivers_redragon_hid;
mod m_drivers_redragon_m690_pro_hid;
mod m_drivers_redragon_m719_pro_hid;
mod m_drivers_redragon_m933_ult_hid;
mod m_drivers_registry;
mod m_drivers_roccat_hid;
mod m_drivers_roccat_kone_xp_hid;
mod m_drivers_royal_kludge_m30_hid;
mod m_drivers_ryunix_kyu_pro_mx1_hid;
mod m_drivers_scyrox_hid;
mod m_drivers_sinowealth_520_hid;
mod m_drivers_steelseries_aerox_3_wireless_gen2_hid;
mod m_drivers_steelseries_aerox3_hid;
mod m_drivers_steelseries_aerox3_wireless_hid;
mod m_drivers_steelseries_aerox5_hid;
mod m_drivers_steelseries_aerox5_wireless_hid;
mod m_drivers_steelseries_aerox9_wireless_hid;
mod m_drivers_steelseries_hid;
mod m_drivers_steelseries_prime_mini_hid;
mod m_drivers_steelseries_prime_mini_wireless_hid;
mod m_drivers_steelseries_prime_plus_hid;
mod m_drivers_steelseries_rival_100_hid;
mod m_drivers_steelseries_rival_110_hid;
mod m_drivers_steelseries_rival_3_v2_hid;
mod m_drivers_steelseries_rival_3_wireless_v2_hid;
mod m_drivers_steelseries_rival_300_hid;
mod m_drivers_steelseries_rival_5_hid;
mod m_drivers_steelseries_rival_600_hid;
mod m_drivers_steelseries_rival3_wireless_hid;
mod m_drivers_steelseries_rival310_hid;
mod m_drivers_steelseries_rival650_hid;
mod m_drivers_steelseries_sensei_310_hid;
mod m_drivers_steelseries_sensei_raw_hid;
mod m_drivers_steelseries_sensei_rival_pro_hid;
mod m_drivers_steelseries_sensei_ten_hid;
mod m_drivers_teevolution_hid;
mod m_drivers_thermaltake_hid;
mod m_drivers_utechsmart_hid;
mod m_drivers_vaxee_hid;
mod m_drivers_vendors;
mod m_drivers_vgn_hid;
mod m_drivers_vortexseries_hid;
mod m_drivers_wallhack_keyboard_hid;
mod m_drivers_wallhack_mouse_hid;
mod m_drivers_wlmouse_beast_x_4k_hid;
mod m_drivers_wlmouse_hid;
mod m_drivers_wooting_hid;
mod m_drivers_xiaomi_hid;
mod m_drivers_zaopin_hid;
mod m_drivers_zaunkoenig_hid;
mod m_endgame_gear_op1;
mod m_endgame_gear_ot;
mod m_endgame_gear_wireless;
mod m_fallen_index;
mod m_fantech_index;
mod m_fater_index;
mod m_finalmouse_index;
mod m_gearhub_index;
mod m_gearhub_ry6601;
mod m_glorious_classic_index;
mod m_glorious_core2_index;
mod m_glorious_index;
mod m_glorious_model_i_index;
mod m_glorious_sinowealth_index;
mod m_gwolves_index;
mod m_hecate_index;
mod m_hitscan_buttons;
mod m_hitscan_index;
mod m_hitscan_settings;
mod m_hitscan_xvi;
mod m_hitscan_xvi_inputs;
mod m_huawei_index;
mod m_hyperx_index;
mod m_hyperx_universal;
mod m_incott_index;
mod m_instant_index;
mod m_instant_protocol;
mod m_keychron_index;
mod m_keychron_receiver_keys;
mod m_kmart_index;
mod m_ksnake_index;
mod m_lamzu_atlantis;
mod m_lamzu_index;
mod m_lamzu_lunafury;
mod m_lamzu_lunafury_buttons;
mod m_lamzu_lunafury_onboard;
mod m_lamzu_lunafury_power;
mod m_lamzu_magnetic;
mod m_leobog_buttons;
mod m_leobog_index;
mod m_leobog_macros;
mod m_leobog_onboard;
mod m_logitech_controls;
mod m_logitech_dpi;
mod m_logitech_friendly_name;
mod m_logitech_haptics;
mod m_logitech_hosts;
mod m_logitech_index;
mod m_logitech_options;
mod m_logitech_persistent_remapping;
mod m_logitech_wheel;
mod m_mchose_a5_gen1;
mod m_mchose_buttons;
mod m_mchose_dock;
mod m_mchose_index;
mod m_mchose_v3;
mod m_mchose_v3_buttons;
mod m_microsoft_index;
mod m_moddo_index;
mod m_motospeed_index;
mod m_ninjutso_index;
mod m_orbital_index;
mod m_pulsar_index;
mod m_pwnage_index;
mod m_rapoo_index;
mod m_rapoo_vt2;
mod m_rawm_index;
mod m_razer_buttons;
mod m_razer_codec;
mod m_razer_devices;
mod m_razer_index;
mod m_razer_v4;
mod m_redgear_buttons;
mod m_redgear_index;
mod m_redragon_deprecated;
mod m_redragon_holtek;
mod m_redragon_index;
mod m_redragon_keys;
mod m_redragon_m612;
mod m_redragon_m690_pro;
mod m_redragon_m719_pro;
mod m_redragon_m724;
mod m_redragon_m808;
mod m_redragon_m901;
mod m_redragon_m908;
mod m_redragon_m913_macros;
mod m_redragon_m933_ult;
mod m_redragon_m991;
mod m_redragon_polaris;
mod m_roccat_index;
mod m_roccat_kone_xp;
mod m_ryunix_index;
mod m_ryunix_kyu_pro_mx1;
mod m_ryunix_protocol;
mod m_scyrox_index;
mod m_sinowealth_index;
mod m_steelseries_aerox_3_wireless_gen2;
mod m_steelseries_aerox3;
mod m_steelseries_aerox3_wireless;
mod m_steelseries_aerox5;
mod m_steelseries_aerox5_wireless;
mod m_steelseries_aerox9_wireless;
mod m_steelseries_devices;
mod m_steelseries_index;
mod m_steelseries_prime_mini;
mod m_steelseries_prime_mini_wireless;
mod m_steelseries_prime_plus;
mod m_steelseries_rival_100;
mod m_steelseries_rival_110;
mod m_steelseries_rival_3_v2;
mod m_steelseries_rival_3_wireless_v2;
mod m_steelseries_rival_300;
mod m_steelseries_rival_5;
mod m_steelseries_rival_600;
mod m_steelseries_rival3;
mod m_steelseries_rival3_wireless;
mod m_steelseries_rival310;
mod m_steelseries_rival650;
mod m_steelseries_sensei_310;
mod m_steelseries_sensei_raw;
mod m_steelseries_sensei_rival_pro;
mod m_steelseries_sensei_ten;
mod m_teevolution_index;
mod m_thermaltake_index;
mod m_utechsmart_index;
mod m_utechsmart_venus;
mod m_vaxee_index;
mod m_vgn_index;
mod m_vortexseries_index;
mod m_wallhack_index;
mod m_wlmouse_beast_x_4k;
mod m_wlmouse_beast_x_v2;
mod m_wlmouse_index;
mod m_wooting_index;
mod m_xiaomi_index;
mod m_zaopin_index;
mod m_zaunkoenig_index;
pub(crate) fn registry(c:&Ctx)->R{Ok(c.load("m_drivers_registry",m_drivers_registry::init,"DEVICE_DRIVERS")?)}
pub const VENDORS:&[u16]=&[0x0,0x3f0,0x45e,0x46d,0x483,0x4d9,0x4f3,0x93a,0x951,0x9da,0xb05,0xbda,0xe8d,0x1038,0x12d1,0x1532,0x1915,0x1a2c,0x1b1c,0x1b80,0x1caa,0x1d57,0x1e7d,0x2023,0x22d4,0x248a,0x24ae,0x2516,0x258a,0x25a7,0x260d,0x264a,0x2717,0x2dc8,0x2fe3,0x3057,0x30fa,0x3151,0x31e3,0x320f,0x32c2,0x3367,0x33e4,0x3434,0x3554,0x35a1,0x361d,0x363c,0x3662,0x36a7,0x3710,0x372e,0x373b,0x373e,0x3770,0x3794,0x37b0,0x3837,0x3879,0x5253,0xa8a4,0xa8a5,0xb6a4];
pub(crate) const BY_VENDOR:&[&[usize]]=&[
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,128],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,111,112],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,109],
&[31,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[13,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[7,8,11,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,113,114],
&[36,38,39,40,42,46,51,54,55,62,63,64,96,99,105,106,110],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,111],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,130,131],
&[5,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[12,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,128],
&[36,38,39,40,46,47,48,49,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,42,43,44,45,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,120],
&[14,15,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[3,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,68,99,105,106],
&[36,37,38,39,40,46,51,52,53,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,123,124],
&[36,38,39,40,46,51,54,55,62,63,64,99,101,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,100,105,106],
&[29,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,116,117],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,118,119],
&[2,9,36,38,39,40,46,51,54,55,62,63,64,97,98,99,105,106],
&[10,22,36,37,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[6,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,125],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,108,127],
&[30,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,41,46,51,54,55,62,63,64,99,105,106],
&[28,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,126],
&[36,38,39,40,46,51,54,55,60,61,62,63,64,65,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,66,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,97,99,105,106,129],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,115],
&[17,18,19,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,69,70,71,99,105,106],
&[36,38,39,40,46,51,54,55,56,57,58,59,62,63,64,99,105,106],
&[23,24,25,26,27,35,36,37,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[16,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,107],
&[0,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[32,33,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[20,21,25,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[4,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,50,51,54,55,62,63,64,99,105,106],
&[34,36,37,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106,121,122],
&[36,38,39,40,46,51,54,55,62,63,64,97,99,105,106],
&[34,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,102,103,104,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,67,68,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,102,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[36,38,39,40,46,51,54,55,62,63,64,99,105,106],
&[1,36,38,39,40,46,51,54,55,62,63,64,99,105,106],
];
pub const ENTRIES:&[(&str,&str,&str)]=&[("Pwnage","PwnageHidClient","drivers/pwnage/hid.js"),
("AULA","AulaSc590ProHidClient","drivers/aula/sc590-pro-hid.js"),
("SinoWealth","Sinowealth520HidClient","drivers/sinowealth-520/hid.js"),
("Redgear","RedgearX13HidClient","drivers/redgear/hid.js"),
("IPI","BytechHidClient","drivers/bytech/hid.js"),
("ASUS","AsusHidClient","drivers/asus/hid.js"),
("Dareu","DareuHidClient","drivers/dareu/hid.js"),
("Redragon","RedragonHidClient","drivers/redragon/hid.js"),
("UtechSmart","UtechsmartVenusHidClient","drivers/utechsmart/hid.js"),
("Redragon","RedragonM690ProHidClient","drivers/redragon/m690-pro-hid.js"),
("Redragon","RedragonM719ProHidClient","drivers/redragon/m719-pro-hid.js"),
("Fater","FaterHidClient","drivers/fater/hid.js"),
("Motospeed","MotospeedHidClient","drivers/motospeed/hid.js"),
("Zaunkoenig","ZaunkoenigHidClient","drivers/zaunkoenig/hid.js"),
("Corsair","CorsairHidClient","drivers/corsair/hid.js"),
("Corsair","CorsairBragiHidClient","drivers/corsair/bragi-hid.js"),
("Finalmouse","FinalmouseHidClient","drivers/finalmouse/hid.js"),
("Endgame Gear","EggOp1HidClient","drivers/endgame/egg-op1-hid.js"),
("Endgame Gear","EggOtHidClient","drivers/endgame/egg-ot-hid.js"),
("Endgame Gear","eggWeCreate","drivers/endgame/egg-we-control.js"),
("Pulsar","PulsarXs1HidClient","drivers/pulsar/pulsar-xs1-hid.js"),
("Pulsar","PulsarProHidClient","drivers/pulsar/pulsar-pro-hid.js"),
("Pulsar","PulsarAresonHidClient","drivers/pulsar/pulsar-areson-hid.js"),
("GravaStar","GravaStarHidClient","drivers/gravastar/hid.js"),
("Fantech","FantechCompxHidClient","drivers/fantech/compx-hid.js"),
("Pulsar","PulsarHidClient","drivers/pulsar/pulsar-hid.js"),
("Teevolution","TeevolutionHidClient","drivers/teevolution/hid.js"),
("VGN","VgnF2HidClient","drivers/vgn/hid.js"),
("VAXEE","VaxeeHidClient","drivers/vaxee/hid.js"),
("Kmart","KmartHidClient","drivers/kmart/hid.js"),
("8BitDo","EightBitDoHidClient","drivers/8bitdo/hid.js"),
("Logitech","LogitechHidppClient","drivers/logitech/hidpp.js"),
("WLMouse","WLMouseBeastX4kHidClient","drivers/wlmouse/beast-x-4k-hid.js"),
("WLMouse","WLMouseHidClient","drivers/wlmouse/hid.js"),
("Lamzu","LamzuHidClient","drivers/lamzu/hid.js"),
("Noir Gear","NoirM1NexHidClient","drivers/noir/m1-nex-hid.js"),
("Lamzu","LamzuAtlantisHidClient","drivers/lamzu-atlantis/hid.js"),
("Attack Shark","AttackSharkHidClient","drivers/attackshark/hid.js"),
("Scyrox","ScyroxHidClient","drivers/scyrox/hid.js"),
("Zaopin","ZaopinHidClient","drivers/zaopin/hid.js"),
("Redragon","RedragonCompxHidClient","drivers/redragon/m933-ult-hid.js"),
("moddoMOUSE","ModdoHidClient","drivers/moddo/hid.js"),
("Ninjutso","NinjutsoHidClient","drivers/ninjutso/hid.js"),
("Orbital","OrbitalHidClient","drivers/orbital/hid.js"),
("Darmoshark","DarmosharkHidClient","drivers/darmoshark/hid.js"),
("RAWM","RawmHidClient","drivers/rawm/hid.js"),
("Razer","RazerHidClient","drivers/razer/hid.js"),
("Razer","RazerCobraHidClient","drivers/razer/cobra-hid.js"),
("Razer","RazerViperMiniHidClient","drivers/razer/viper-mini-hid.js"),
("Razer","RazerViperHidClient","drivers/razer/viper-hid.js"),
("ATK","AtkBitmouseHidClient","drivers/atk/bitmouse-hid.js"),
("ATK","AtkHidClient","drivers/atk/hid.js"),
("Delux","DeluxHidClient","drivers/delux/hid.js"),
("VortexSeries","VortexSeriesHidClient","drivers/vortexseries/hid.js"),
("Razer","RazerViperV4ProHidClient","drivers/razer/viper-v4-pro-hid.js"),
("Keychron","Keychron8kHidClient","drivers/keychron/mouse-8k-hid.js"),
("Keychron","Keychron1kHidClient","drivers/keychron/mouse-1k-hid.js"),
("Keychron","Keychron4kHidClient","drivers/keychron/mouse-4k-hid.js"),
("Keychron","Keychron8kNordicHidClient","drivers/keychron/mouse-8k-nordic-hid.js"),
("Keychron","KeychronNapeHidClient","drivers/keychron/nape-hid.js"),
("Lingbao","GearHubHidClient","drivers/gearhub/hid.js"),
("XINMENG","GearHubRy6601HidClient","drivers/gearhub/ry6601-hid.js"),
("Angry Miao","AngryMiaoAm30HidClient","drivers/angry-miao/am30-hid.js"),
("Angry Miao","AngryMiaoAm35HidClient","drivers/angry-miao/am35-hid.js"),
("Angry Miao","AngryMiaoAm30R2HidClient","drivers/angry-miao/am35-hid.js"),
("Fantech","FantechHidClient","drivers/fantech/hid.js"),
("Wooting","WootingHidClient","drivers/wooting/hid.js"),
("WALLHACK","WallhackMouseHidClient","drivers/wallhack/mouse-hid.js"),
("WALLHACK","WallhackKeyboardHidClient","drivers/wallhack/keyboard-hid.js"),
("G-Wolves","GWolvesHidClient","drivers/gwolves/hid.js"),
("G-Wolves","GWolvesXviHidClient","drivers/gwolves/xvi-hid.js"),
("G-Wolves","GWolvesXviNewHidClient","drivers/gwolves/xvi-new-hid.js"),
("SteelSeries","SteelSeriesRival3HidClient","drivers/steelseries/hid.js"),
("SteelSeries","SteelSeriesRival100HidClient","drivers/steelseries/rival-100-hid.js"),
("SteelSeries","SteelSeriesRival110HidClient","drivers/steelseries/rival-110-hid.js"),
("SteelSeries","SteelSeriesRival300HidClient","drivers/steelseries/rival-300-hid.js"),
("SteelSeries","SteelSeriesAerox3HidClient","drivers/steelseries/aerox3-hid.js"),
("SteelSeries","SteelSeriesAerox3WirelessHidClient","drivers/steelseries/aerox3-wireless-hid.js"),
("SteelSeries","SteelSeriesRival3WirelessHidClient","drivers/steelseries/rival3-wireless-hid.js"),
("SteelSeries","SteelSeriesAerox5HidClient","drivers/steelseries/aerox5-hid.js"),
("SteelSeries","SteelSeriesAerox5WirelessHidClient","drivers/steelseries/aerox5-wireless-hid.js"),
("SteelSeries","SteelSeriesRival650HidClient","drivers/steelseries/rival650-hid.js"),
("SteelSeries","SteelSeriesRival600HidClient","drivers/steelseries/rival-600-hid.js"),
("SteelSeries","SteelSeriesAerox9WirelessHidClient","drivers/steelseries/aerox9-wireless-hid.js"),
("SteelSeries","SteelSeriesRival310HidClient","drivers/steelseries/rival310-hid.js"),
("SteelSeries","SteelSeriesPrimePlusHidClient","drivers/steelseries/prime-plus-hid.js"),
("SteelSeries","SteelSeriesPrimeMiniWirelessHidClient","drivers/steelseries/prime-mini-wireless-hid.js"),
("SteelSeries","SteelSeriesPrimeMiniHidClient","drivers/steelseries/prime-mini-hid.js"),
("SteelSeries","SteelSeriesSenseiTenHidClient","drivers/steelseries/sensei-ten-hid.js"),
("SteelSeries","SteelSeriesSenseiRivalProHidClient","drivers/steelseries/sensei-rival-pro-hid.js"),
("SteelSeries","SteelSeriesSensei310HidClient","drivers/steelseries/sensei-310-hid.js"),
("SteelSeries","SteelSeriesRival5HidClient","drivers/steelseries/rival-5-hid.js"),
("SteelSeries","SteelSeriesRival3Gen2HidClient","drivers/steelseries/rival-3-v2-hid.js"),
("SteelSeries","SteelSeriesRival3WirelessV2HidClient","drivers/steelseries/rival-3-wireless-v2-hid.js"),
("SteelSeries","SteelSeriesAerox3WirelessGen2HidClient","drivers/steelseries/aerox-3-wireless-gen2-hid.js"),
("SteelSeries","SteelSeriesSenseiRawHidClient","drivers/steelseries/sensei-raw-hid.js"),
("Glorious","GloriousHidClient","drivers/glorious/hid.js"),
("Glorious","GloriousClassicHidClient","drivers/glorious/classic-hid.js"),
("Glorious","GloriousCore2HidClient","drivers/glorious/core2-hid.js"),
("Glorious","GloriousSinowealthHidClient","drivers/glorious/sinowealth-hid.js"),
("Glorious","GloriousModelIHidClient","drivers/glorious/model-i-hid.js"),
("MCHOSE","MchoseA5ProMaxHidClient","drivers/mchose/a5-gen1-hid.js"),
("MCHOSE","MchoseHidClient","drivers/mchose/hid.js"),
("MCHOSE","MchoseDockHidClient","drivers/mchose/dock-hid.js"),
("MCHOSE","MchoseV3HidClient","drivers/mchose/v3-hid.js"),
("K-snake","KsnakeHidClient","drivers/ksnake/hid.js"),
("AJAZZ","AjazzHidClient","drivers/ajazz/hid.js"),
("AJAZZ","AjazzAj200pHidClient","drivers/ajazz/aj200p-hid.js"),
("AJAZZ","AjazzAj139BluetoothHidClient","drivers/ajazz/aj139-bluetooth-hid.js"),
("Microsoft","MicrosoftHidClient","drivers/microsoft/hid.js"),
("Incott","IncottHidClient","drivers/incott/hid.js"),
("HyperX","HyperXHidClient","drivers/hyperx/hid.js"),
("HyperX","HyperXUniversalHidClient","drivers/hyperx/universal-hid.js"),
("Ryunix","KyuProMx1Client","drivers/ryunix/kyu-pro-mx1-hid.js"),
("Amkette","AmketteXsHidClient","drivers/amkette/xs-hid.js"),
("Amkette","AmketteXsFlowHidClient","drivers/amkette/xs-flow-hid.js"),
("Rapoo","RapooVt2HidClient","drivers/rapoo/vt2-hid.js"),
("Rapoo","RapooHidClient","drivers/rapoo/hid.js"),
("Cooler Master","CoolerMasterHidClient","drivers/coolermaster/hid.js"),
("Cooler Master","CoolerMasterMm712HidClient","drivers/coolermaster/mm712-hid.js"),
("AJAZZ","AjazzAk820HidClient","drivers/ajazz/ak820-hid.js"),
("Hitscan","HitscanXviHidClient","drivers/hitscan/xvi-hid.js"),
("Hitscan","HitscanHidClient","drivers/hitscan/hid.js"),
("ROCCAT","RoccatHidClient","drivers/roccat/hid.js"),
("ROCCAT","RoccatKoneXpHidClient","drivers/roccat/kone-xp-hid.js"),
("Thermaltake","ThermaltakeHidClient","drivers/thermaltake/hid.js"),
("Sades","InstantA825HidClient","drivers/instant/a825-hid.js"),
("Xiaomi","XiaomiHidClient","drivers/xiaomi/hid.js"),
("HUAWEI","HuaweiHidClient","drivers/huawei/hid.js"),
("HECATE","HecateG3mProHidClient","drivers/hecate/g3m-pro-hid.js"),
("A4Tech","A4techHidClient","drivers/a4tech/a4tech-hid.js"),
("Bloody","BloodyHidClient","drivers/bloody/hid.js")];
