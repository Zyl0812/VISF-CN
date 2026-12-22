//! **Pester** — 100% Native in-game Canon Dating App (`app_dating` / `UiDatingApp`) for VISF.
//!
//! Coexists cleanly alongside **Fappages** (`app_news`) and **Mandy Bootycall** (`WhatUp!`):
//! - Injects a native `"Pester"` app tile onto Jason's smartphone home screen
//!   (`UiHomeScreenApp._homeScreenDynamicAppList` -> `app_tile`, `_cellphoneAppId = CI_JOAAT("PESTER")`,
//!   custom Tinder-style flame icon `0x59F8_0CD8_5776_D231` packed into unused `APP_ICON_CRYPTO`
//!   slot in `ttdb_ui.ttpf`).
//! - Uses the game's actual canon `app_dating` (`to_app_dating = 0xC1B3_C5BE`) flow:
//!   - `SCRN_App_Dating_Main` (`UiDatingApp`): full-screen vertical swipe card with custom AI-generated
//!     Vice City `512×1024` profile photo (`_profileTiledTextureId`), name/age (`_profileNameText`),
//!     gym/beach occupation (`_occupationText`), bio (`_bioText`), and native **Like** (`LIKE`) /
//!     **Dislike** (`DISLIKE`) / **Back** (`EXIT`) hotkeys across KB+M & Controller.
//!   - Pressing **Dislike** cycles smoothly through all 20 curated Vice City Gym & Beach women.
//!   - Pressing **Like** transitions via `to_dating_app_match` (`0x2540_5B31`) into the game's native
//!     **"IT'S A MATCH!"** screen (`SCRN_App_Dating_Match`) displaying Jason's avatar (`CONTACT_JASON`)
//!     alongside her matched profile photo, with a native **`CUiPrompt`** (`"Message <Name> on WhatUp!"`)
//!     that hops straight into VISF's live-verified **WhatUp!** chatroom (`rate_usd = 0`, free meetup!)
//!     and dispatches her real in-game 3D ped (`model_key` + `outfit_id`) at her real the Xbox title Vice City gym
//!     or Ocean Beach pickup spot (or straight up to Jason's crib if nearby), complete with exact
//!     skin-tone-matched nipples, areolas, and whitelisted `FEM_GENITALS`!

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, Ordering};

use crate::bootycall::CompanionSpec;
use crate::math::Vec3;
use crate::rva::{
    ActiveProtagonist, RVA_CREATE_PAR_DATAMODEL_NODE, RVA_PAR_ATTR_BINDING_RW, RVA_PAR_ATTR_BINDING_RW_VTABLE,
    RVA_PAR_DATAMODEL_BIND, RVA_PAR_MANAGER_PTR, RVA_PAR_REGISTER_STATIC, RVA_UI_DATAMODEL_BUILD_PATH,
    RVA_UI_DATAMODEL_MGR_PTR, RVA_UI_DATAMODEL_NOTIFY_PROP, RVA_UI_DATAMODEL_REGISTER_ROOT,
    RVA_UI_ITEM_CREATOR_CREATE_ITEM, RVA_UI_PATH_DATA_CONTEXT_VTABLE, active_protagonist, base, is_cellphone_active,
    is_on_mission, is_ped_live, is_valid_ptr, local_player_ped, rd, request_cellphone_transition,
};
use crate::undress::{
    FemaleNudeProfile, ITEM_GENITALS_DEEP_BROWN, ITEM_GENITALS_FAIR_ASIAN, ITEM_GENITALS_LIGHT_CAU,
    ITEM_GENITALS_OLIVE_LATINA, ITEM_GENITALS_VICKI_TAN, MaleNudeProfile,
};

// =================================================================================================
// Verified the Xbox title Vice City Gym & Ocean Beach Coordinates (`common.rpf/7a4b597030b89851.xml`)
// =================================================================================================

/// Ajax Gym (North Vice Beach) — `LOCATION_AJAX_NAME` (`NB24_GYM_2_GFA_BESPOKE`).
pub const GYM_AJAX_POS: Vec3 = Vec3::new(1407.91, 1776.23, 7.40);
/// Venus Fitness (South Beach / Ocean Beach) — `LOCATION_VENUSFITNESS_NAME` (`SB21_GYM_1_GFA`).
pub const GYM_VENUS_POS: Vec3 = Vec3::new(1599.93, 365.84, 4.30);
/// Zenith Gym (Downtown South) — `LOCATION_ZENITH_NAME` (`DN32C_GYM_1_GFA`).
pub const GYM_ZENITH_POS: Vec3 = Vec3::new(-817.72, -566.52, 4.92);
/// Dynamix Fitness (Crosstown North) — `LOCATION_DYNAMIX_FITNESS_NAME` (`NM09_GYM_1_GFA`).
pub const GYM_DYNAMIX_POS: Vec3 = Vec3::new(-367.27, 1510.53, 5.42);
/// Ocean Beach Sixth & Harper Promenade — `LOCATION_OCEAN_BEACH_SIXTH_HARPER_NAME`.
pub const SPOT_OCEAN_BEACH_POS: Vec3 = Vec3::new(1564.53, 216.90, 3.10);
/// Rico Huxley Hotel (Day Release `bil_fun`) — `LOCATION_RICO_HUXLEY_HOTELS_NAME`.
pub const SPOT_RICO_HUXLEY_POS: Vec3 = Vec3::new(-569.27, -608.78, 3.10);
/// The Vault Nightclub (Downtown Vice City) — `LOCATION_THE_VAULT_NAME`.
pub const CLUB_THE_VAULT_POS: Vec3 = Vec3::new(-785.20, 489.36, 3.00);
/// Doigt d'Or / VYB Club (Vice Beach) — `LOCATION_DOIGT_DOR_NAME`.
pub const CLUB_DOIGT_DOR_POS: Vec3 = Vec3::new(1969.84, 1121.94, 7.20);

// =================================================================================================
// Verified Native TiledTextureId Hashes (`ttdb_ui.ttpf`, MurmurHash3_x64 seed=0)
// =================================================================================================

/// Custom 128×128 Pester Tinder-style coral/pink flame icon packed into unused `APP_ICON_CRYPTO`
/// slot (`0x59F8_0CD8_5776_D231`) in `ttdb_ui.ttpf`.
const TEX_APP_ICON_DATING: u64 = 0x59F8_0CD8_5776_D231;
/// Jason's contact avatar (`CONTACT_JASON`, 128×128) for Match screen rear avatar.
const TEX_CONTACT_JASON: u64 = 0x5D6B_EE33_AE68_1F21;
/// Lucia's contact avatar (`CONTACT_LUCIA`, 128×128, chunk 2559 in stock `ttdb_ui.ttpf`) for Match screen rear avatar.
const TEX_CONTACT_LUCIA: u64 = 0x36EE_9397_EF89_C669;

// 20 dedicated 512×1024 BC1_64K slots patched with our AI-generated Vice City Pester portraits
// (`GRID_SML_P_CARD_ANTH_S1_C01_BACK` .. `GRID_SML_P_CARD_BASEB_T1_C08_V01_BACK`).
const PHOTO_VALERIA: u64 = 0xD89C_EA28_CDE7_8996;
const PHOTO_IMANI: u64 = 0xE420_B45D_ECA6_6029;
const PHOTO_KIRA: u64 = 0x5808_51F8_DC99_DBC6;
const PHOTO_CHLOE: u64 = 0x7B4B_5D72_D4B7_AABB;
const PHOTO_BRIANNA: u64 = 0x6C67_3BEB_519B_2C94;
const PHOTO_CAMILA: u64 = 0x5529_89EC_0CD7_B4E1;
const PHOTO_BAILEY: u64 = 0x8EDB_D76D_D2D8_E9B1;
const PHOTO_KAT: u64 = 0x7C89_B210_A118_526F;
const PHOTO_ANDY: u64 = 0x344C_26D6_0C4D_D8C4;
const PHOTO_PRIYA: u64 = 0x6154_01C9_5FF4_1D95;
const PHOTO_MEI: u64 = 0xB069_D4A0_4439_FDCC;
const PHOTO_ELENA: u64 = 0xA948_5BBC_AA19_490C;
const PHOTO_NIA: u64 = 0xB34B_5315_DA67_8F4F;
const PHOTO_SOFIA: u64 = 0xCA24_6EE9_29D8_9486;
const PHOTO_GABRIELA: u64 = 0x1561_9556_266A_4D66;
const PHOTO_SKYLAR: u64 = 0x2E04_10DC_39D4_3C86;
const PHOTO_TASHA: u64 = 0x53DB_CCF2_E741_743B;
const PHOTO_ZOE: u64 = 0x39EF_4D2F_DFF9_80E8;
const PHOTO_MONIQUE: u64 = 0x18CA_296F_941C_DE1A;
const PHOTO_AANYA: u64 = 0x2BAA_4EE4_A7F5_D3AA;

// 30 additional dedicated 512×1024 BC1_64K slots patched with Day Release & Club AI Pester portraits
// (`GRID_SML_P_CARD_BASEB_T1_C09_BACK` .. `GRID_SML_P_CARD_FOOTB_T1_C04_BACK`).
const PHOTO_NICKY: u64 = 0xA5C5_7DDB_6B93_653A; // grid_sml_p_card_baseb_t1_c09_back
const PHOTO_TESSA: u64 = 0xFE23_0230_39B2_87AF; // grid_sml_p_card_baseb_t1_c10_back
const PHOTO_MARISOL: u64 = 0x864E_55B3_63A2_1B40; // grid_sml_p_card_baseb_t1_c11_back
const PHOTO_LOLA: u64 = 0x4B9F_1525_99F6_C578; // grid_sml_p_card_baseb_t1_c12_back
const PHOTO_SIENNA: u64 = 0x492C_D223_C8B9_14B4; // grid_sml_p_card_baseb_t2_c01_back
const PHOTO_AMARA: u64 = 0x183C_6E1B_9941_2E0E; // grid_sml_p_card_baseb_t2_c02_back
const PHOTO_HAILEY: u64 = 0x9C7B_08E8_1A42_4BC8; // grid_sml_p_card_baseb_t2_c03_back
const PHOTO_NAOMI: u64 = 0xDFDB_E0B3_4ED8_2619; // grid_sml_p_card_baseb_t2_c04_back
const PHOTO_YUKI: u64 = 0xA078_6BB7_95BE_096F; // grid_sml_p_card_baseb_t2_c05_back
const PHOTO_CARMEN: u64 = 0xCC95_4C68_C41C_4573; // grid_sml_p_card_baseb_t2_c06_back
const PHOTO_ISABELLA: u64 = 0x4492_873F_90DF_2AD7; // grid_sml_p_card_baseb_t2_c07_back
const PHOTO_HANNAH: u64 = 0x22EE_5F01_355D_6A04; // grid_sml_p_card_baseb_t2_c08_back
const PHOTO_HANA: u64 = 0x3AD0_CA8C_C3AD_8758; // grid_sml_p_card_baseb_t2_c09_back
const PHOTO_MINA: u64 = 0x0DC7_813B_3F12_36F5; // grid_sml_p_card_baseb_t2_c10_back
const PHOTO_ROXY: u64 = 0x9458_C059_98BA_23C1; // grid_sml_p_card_baseb_t2_c11_back
const PHOTO_BAE_LUXE: u64 = 0xE363_13D0_B55D_918E; // grid_sml_p_card_baseb_t2_c12_back
const PHOTO_CERISE: u64 = 0x5D8D_3658_6AED_D93F; // grid_sml_p_card_baseb_t3_c02_back
const PHOTO_GISELLE: u64 = 0xDC31_6F1A_0A3E_2764; // grid_sml_p_card_baseb_t3_c04_back
const PHOTO_SORA: u64 = 0x2171_8CEE_7B3D_A135; // grid_sml_p_card_baseb_t3_c05_back
const PHOTO_BIANCA: u64 = 0x15BF_35EE_B355_5009; // grid_sml_p_card_baseb_t3_c06_back
const PHOTO_AMBER: u64 = 0xCEC4_215B_E84D_A143; // grid_sml_p_card_baseb_t3_c07_back
const PHOTO_SIMONE: u64 = 0xD3A4_05A9_FEC7_11E7; // grid_sml_p_card_baseb_t3_c08_back
const PHOTO_RAVEN: u64 = 0xB235_3DC9_9CB7_8C43; // grid_sml_p_card_baseb_t3_c09_back
const PHOTO_JADE: u64 = 0xB39F_FA78_96C6_49F2; // grid_sml_p_card_baseb_t3_c10_back
const PHOTO_KENDRA: u64 = 0x5AB1_6AA8_654E_D423; // grid_sml_p_card_baseb_t3_c11_back
const PHOTO_NYLA: u64 = 0xAC61_F672_2B2E_4959; // grid_sml_p_card_baseb_t3_c12_back
const PHOTO_PALOMA: u64 = 0x400F_5BD8_7E4B_FD1F; // grid_sml_p_card_footb_t1_c01_back
const PHOTO_CELESTE: u64 = 0x5D22_FC3D_1621_2FF3; // grid_sml_p_card_footb_t1_c02_back
const PHOTO_CHANEL: u64 = 0x8CE8_ECB8_3589_EF2F; // grid_sml_p_card_footb_t1_c03_back
const PHOTO_AUDREY: u64 = 0x9E1C_A69D_BE12_7EC8; // grid_sml_p_card_footb_t1_c04_back

// Verified `BODYNIPPLES` / `AREOLAS` / `STAGE_SKIN` item hashes from `packs.rpf`:
const NIP_LIGHT_CAU: u32 = 0x768F_20FB;
const NIP_VICKI: u32 = 0xC4F3_ABEA;
const NIP_DEEP_BROWN: u32 = 0x42D6_759A;
const NIP_OLIVE_LATINA: u32 = 0xC132_81A0;
const NIP_FAIR_ASIAN: u32 = 0x1E03_60B1;

const AREO_LIGHT: u32 = 0x5B0D_65BE;
const AREO_TAN: u32 = 0xB6EB_5CA8;
const AREO_DEEP_A: u32 = 0xB3AC_D627;
const AREO_DEEP_B: u32 = 0xB333_9615;
const AREO_WARM: u32 = 0x7998_A2D4;

// =================================================================================================
// Curated 50-Woman Vice City Gym, Beach, Day Release & Club Pester Roster (Zero Duplicates)
// =================================================================================================

pub const PROFILE_COUNT: usize = 50;

#[derive(Clone, Copy)]
pub struct PesterProfile {
    pub display_name: &'static str,
    pub display_name_cstr: &'static CStr,
    pub card_name_cstr: &'static CStr,
    pub occupation_cstr: &'static CStr,
    pub bio_cstr: &'static CStr,
    pub matched_cstr: &'static CStr,
    pub model_key: u64,
    pub outfit_id: Option<u32>,
    pub portrait_tex_id: u64,
    pub pickup_pos: Vec3,
    pub pickup_area_name: &'static str,
    pub nude_profile: FemaleNudeProfile,
    pub chat_opening_cstr: &'static CStr,
    pub chat_resp_cstr: &'static CStr,
    pub chat_reply_crib_cstr: &'static CStr,
    pub chat_reply_spot_cstr: &'static CStr,
}

impl PesterProfile {
    /// Row in the label tables. Saved strangers have rows of their own, by photo slot, so a name on
    /// screen never changes when the app list does.
    fn label_row(&self, idx: usize) -> u32 {
        crate::strangers::slot_of_tex(self.portrait_tex_id).map_or(idx as u32, |s| STRANGER_LABEL_ROW + s as u32)
    }

    pub fn name_label_hash(&self, idx: usize) -> u32 {
        TXT_PESTER_NAME_BASE + self.label_row(idx)
    }

    pub fn to_companion_spec(&self, idx: usize) -> CompanionSpec {
        CompanionSpec {
            display_name: self.display_name,
            model_key: self.model_key,
            outfit_id: self.outfit_id,
            prompt_name_hash: self.name_label_hash(idx),
            pickup_pos: self.pickup_pos,
            pickup_area_name: self.pickup_area_name,
            requires_pipework: false,
            is_mandy_bootycall: false,
            rate_usd: 0, // Free Pester dating match!
            nude_profile: self.nude_profile,
            male_nude_profile: None,
            is_paying_client: false,
            client_request_kind: None,
        }
    }
}

pub const PESTER_PROFILES: [PesterProfile; PROFILE_COUNT] = [
    // [0] Valeria — Latina, Ajax Gym (blue sports bra + turquoise leggings + visor)
    PesterProfile {
        display_name: "瓦莱丽亚",
        display_name_cstr: c"瓦莱丽亚",
        card_name_cstr: c"瓦莱丽亚, 24",
        occupation_cstr: c"健身教练  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"练腿日绝不偷懒。想找个强壮的罪恶都市型男，白天帮我保护深蹲，天黑后陪我做有氧。",
        matched_cstr: c"你和瓦莱丽亚在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x34AC_974D_6DDD_663E,
        outfit_id: Some(0x4727_7F21),
        portrait_tex_id: PHOTO_VALERIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 看到咱俩在 Pester 配对啦！我刚在阿贾克斯健身房练完腿，你来接我，还是我直接去你家？",
        chat_resp_cstr: c"和瓦莱丽亚见面！",
        chat_reply_crib_cstr: c"没问题宝贝 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"成交 ;) 我就在罪恶海滩阿贾克斯健身房门口，快来接我！",
    },
    // [1] Imani — Black, Venus Fitness (grey halter sports bra + glossy black leggings + glasses)
    PesterProfile {
        display_name: "伊玛尼",
        display_name_cstr: c"伊玛尼",
        card_name_cstr: c"伊玛尼, 25",
        occupation_cstr: c"普拉提与蜜桃臀教练  |  维纳斯健身房",
        bio_cstr: c"眼镜不摘，烦恼全甩。会飙车又懂疼火辣微胖辣妹的直接右滑。",
        matched_cstr: c"你和伊玛尼在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xD02D_DECB_51E0_265D,
        outfit_id: Some(0x3E27_7AEC),
        portrait_tex_id: PHOTO_IMANI,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) 我是 Pester 上的伊玛尼！刚在维纳斯健身房收工，今晚有空出来玩吗？",
        chat_resp_cstr: c"和伊玛尼见面！",
        chat_reply_crib_cstr: c"噢懂的都懂，我马上就到你那儿 ;)",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身房门口接我，我已经准备好了！",
    },
    // [2] Kira — Asian, Zenith Gym (pink/purple tie-dye set + glasses)
    PesterProfile {
        display_name: "琪拉",
        display_name_cstr: c"琪拉",
        card_name_cstr: c"琪拉, 23",
        occupation_cstr: c"私人教练  |  巅峰健身房",
        bio_cstr: c"扎染运动服、冰抹茶，不爱闲聊。跳过尴尬的喝咖啡环节，直接进入正题吧。",
        matched_cstr: c"你和琪拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x8EAA_AB96),
        portrait_tex_id: PHOTO_KIRA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小帅哥 ;) Pester 上的琪拉来啦！刚从巅峰健身房下班，现在有空吗？",
        chat_resp_cstr: c"和琪拉见面！",
        chat_reply_crib_cstr: c"耶！我现在就去你家找你 ;)",
        chat_reply_spot_cstr: c"车开到市中心巅峰健身房门口，我直接上车！",
    },
    // [3] Chloe — Caucasian, Ocean Beach (hot-pink cross-strap bikini)
    PesterProfile {
        display_name: "克洛伊",
        display_name_cstr: c"克洛伊",
        card_name_cstr: c"克洛伊, 22",
        occupation_cstr: c"泳装模特  |  海洋海滩",
        bio_cstr: c"阳光、海水，还有在罪恶都市做点疯狂决定。如果你家空调够凉、手劲够大，就右滑吧。",
        matched_cstr: c"你和克洛伊在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xAC4B_AF73_C30F_4990,
        outfit_id: Some(0x2656_DF1A),
        portrait_tex_id: PHOTO_CHLOE,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩木栈道",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 的克洛伊！还穿着比基尼在海洋海滩呢，想一起玩吗？",
        chat_resp_cstr: c"和克洛伊见面！",
        chat_reply_crib_cstr: c"嗯好呀！我现在就往你家赶 ;)",
        chat_reply_spot_cstr: c"来海洋海滩六街与哈珀大道接我，一会儿见！",
    },
    // [4] Brianna — Black, Ocean Beach (cream bikini + gold body chain)
    PesterProfile {
        display_name: "布丽安娜",
        display_name_cstr: c"布丽安娜",
        card_name_cstr: c"布丽安娜, 25",
        occupation_cstr: c"泳池派对推广  |  罪恶海滩",
        bio_cstr: c"金色身体链配海边日落。该丰满的地方一点不少，别找我当网恋笔友。",
        matched_cstr: c"你和布丽安娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0x327B_71AD),
        portrait_tex_id: PHOTO_BRIANNA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "罪恶海滩海洋海滩",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"近来可好帅哥 ;) Pester 的布丽安娜。刚离开泳池派对，要不要出来聚聚？",
        chat_resp_cstr: c"和布丽安娜见面！",
        chat_reply_crib_cstr: c"宝贝我已经在去你家的路上了，门别锁哦 ;)",
        chat_reply_spot_cstr: c"在海洋海滩六街与哈珀大道碰头，我就在前头！",
    },
    // [5] Camila — Latina, Ocean Beach (ivory cutout bikini + floral thigh tattoo)
    PesterProfile {
        display_name: "卡米拉",
        display_name_cstr: c"卡米拉",
        card_name_cstr: c"卡米拉, 26",
        occupation_cstr: c"游艇派对女郎  |  罪恶码头",
        bio_cstr: c"提前下船找点乐子。曲线、纹身、直来直去——招架得住就给我发消息。",
        matched_cstr: c"你和卡米拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x21B7_0666_A251_1C22,
        outfit_id: Some(0xCA18_20E8),
        portrait_tex_id: PHOTO_CAMILA,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"你好呀帅哥 ;) Pester 的卡米拉！准备好今晚带我嗨一场了吗？",
        chat_resp_cstr: c"和卡米拉见面！",
        chat_reply_crib_cstr: c"好嘞亲爱的 ;) 这就直接去你家！",
        chat_reply_spot_cstr: c"来海洋海滩接我，我等着你呢！",
    },
    // [6] Bailey — Caucasian, Venus Fitness (`cs_bailey`, white halter + teal marble leggings)
    PesterProfile {
        display_name: "贝莉",
        display_name_cstr: c"贝莉",
        card_name_cstr: c"贝莉, 24",
        occupation_cstr: c"瑜伽与塑形  |  维纳斯健身房",
        bio_cstr: c"正能量、身体超柔软，心里却没安好心。随时欢迎练完去你家“放松”一下。",
        matched_cstr: c"你和贝莉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x34E7_08A2_3009_DDB6,
        outfit_id: Some(0x3D54_1106),
        portrait_tex_id: PHOTO_BAILEY,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨！我是 Pester 的贝莉 ;) 刚在维纳斯健身房上完瑜伽课，出来玩吗？",
        chat_resp_cstr: c"和贝莉见面！",
        chat_reply_crib_cstr: c"太棒了，我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来维纳斯健身房门口接我，我正在外面拉伸呢！",
    },
    // [7] Kat — Caucasian, Zenith Gym (`cs_kat`, retro white glasses + hot-pink leggings)
    PesterProfile {
        display_name: "凯特",
        display_name_cstr: c"凯特",
        card_name_cstr: c"凯特, 25",
        occupation_cstr: c"动感单车教练  |  巅峰健身房",
        bio_cstr: c"高踏频、炸裂歌单，最烦无聊的男人。喜欢有点小脾气的辣妹就右滑。",
        matched_cstr: c"你和凯特在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xC109_B0FC_FA93_4AE2,
        outfit_id: Some(0x93AA_80BD),
        portrait_tex_id: PHOTO_KAT,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"嗨小坏蛋 ;) Pester 的凯特！刚在巅峰教完动感单车，有空吗？",
        chat_resp_cstr: c"和凯特见面！",
        chat_reply_crib_cstr: c"爽快，我现在就杀去你家 ;)",
        chat_reply_spot_cstr: c"到市中心巅峰健身房门口接我，别让我等太久！",
    },
    // [8] Andy — Asian, Dynamix Fitness (`cs_andy`, tattooed bob + white halter + sage leggings)
    PesterProfile {
        display_name: "安迪",
        display_name_cstr: c"安迪",
        card_name_cstr: c"安迪, 23",
        occupation_cstr: c"综合体能训练  |  活力健身房",
        bio_cstr: c"纹身、大重量撸铁，还有深夜在罪恶都市兜风。来比比看你举铁赢不赢得了我。",
        matched_cstr: c"你和安迪在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF2E1_4BD4_FCEB_B54F,
        outfit_id: Some(0x052B_863A),
        portrait_tex_id: PHOTO_ANDY,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"哟 ;) Pester 的安迪！刚在活力健身房练完，出来晃晃吗？",
        chat_resp_cstr: c"和安迪见面！",
        chat_reply_crib_cstr: c"行，我现在直接去你那儿！",
        chat_reply_spot_cstr: c"我在跨城区活力健身房外面，过来吧！",
    },
    // [9] Priya — South Asian, Dynamix Fitness (thick curves + plunging black halter + leopard leggings)
    PesterProfile {
        display_name: "普丽娅",
        display_name_cstr: c"普丽娅",
        card_name_cstr: c"普丽娅, 27",
        occupation_cstr: c"燃脂热舞教练  |  活力健身房",
        bio_cstr: c"豹纹、丰满曲线，还有罪恶都市夜生活的火热气息。寻找懂得欣赏性感曲线的真男人。",
        matched_cstr: c"你和普丽娅在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x2916_A0D4_8994_052D,
        outfit_id: Some(0x5B3B_9255),
        portrait_tex_id: PHOTO_PRIYA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 的普丽娅！准备好在罪恶都市度过狂野一夜了吗？",
        chat_resp_cstr: c"和普丽娅见面！",
        chat_reply_crib_cstr: c"嗯宝贝，我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来跨城区活力健身房外面接我吧！",
    },
    // [10] Mei — Asian, Zenith Gym (burgundy visor + AirPods + grey bra + black leggings)
    PesterProfile {
        display_name: "小梅",
        display_name_cstr: c"小梅",
        card_name_cstr: c"小梅, 24",
        occupation_cstr: c"力量教练  |  巅峰健身房",
        bio_cstr: c"健身房里很安静，关上门可就不一定了。不喜欢磨磨蹭蹭的话就右滑吧。",
        matched_cstr: c"你和小梅在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xAEBB_37D0),
        portrait_tex_id: PHOTO_MEI,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨 ;) 我是 Pester 上的小梅！刚在巅峰健身房练完，要见个面吗？",
        chat_resp_cstr: c"和小梅见面！",
        chat_reply_crib_cstr: c"我现在直接去你家 ;)",
        chat_reply_spot_cstr: c"来市中心巅峰健身房门口接我吧！",
    },
    // [11] Elena — Latina, Ajax Gym (turquoise matching gym set + gold chain + neon nails)
    PesterProfile {
        display_name: "艾琳娜",
        display_name_cstr: c"艾琳娜",
        card_name_cstr: c"艾琳娜, 24",
        occupation_cstr: c"HIIT 教练  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"土生土长的罪恶海滩女孩。运动套装配金耳环，体力好到能把你榨干两次。",
        matched_cstr: c"你和艾琳娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x9958_2C97_4D63_C7FF,
        outfit_id: Some(0x6A27_3432),
        portrait_tex_id: PHOTO_ELENA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨宝贝 ;) Pester 的艾琳娜！刚在阿贾克斯健身房忙完，出来玩吗？",
        chat_resp_cstr: c"和艾琳娜见面！",
        chat_reply_crib_cstr: c"话不多说！我这就过去找你 ;)",
        chat_reply_spot_cstr: c"开到罪恶海滩阿贾克斯健身房门口，我就在外头！",
    },
    // [12] Nia — Black, Venus Fitness (long braids + baby-blue matching gym set)
    PesterProfile {
        display_name: "妮娅",
        display_name_cstr: c"妮娅",
        card_name_cstr: c"妮娅, 23",
        occupation_cstr: c"运动模特  |  维纳斯健身房",
        bio_cstr: c"蜜桃大腿拯救世界。刚从维纳斯健身房出来，想找个懂怎么好好放松的帅哥。",
        matched_cstr: c"你和妮娅在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0xDF92_C984),
        portrait_tex_id: PHOTO_NIA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的妮娅！还穿着健身服在维纳斯呢，想一起待会儿吗？",
        chat_resp_cstr: c"和妮娅见面！",
        chat_reply_crib_cstr: c"噢好嘞 ;) 我现在就去你那儿！",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身房门口接我吧！",
    },
    // [13] Sofia — Latina, Ajax Gym (white cap + glasses + white sports bra + burgundy leggings)
    PesterProfile {
        display_name: "索菲亚",
        display_name_cstr: c"索菲亚",
        card_name_cstr: c"索菲亚, 25",
        occupation_cstr: c"练腿常客  |  阿贾克斯健身房（罪恶海滩）",
        bio_cstr: c"汗后好气色，绝不作妖。如果你家有冰饮和舒服的大床，赶紧发消息吧。",
        matched_cstr: c"你和索菲亚在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x7145_8D0B_04B4_3BE6,
        outfit_id: Some(0x776B_7E8C),
        portrait_tex_id: PHOTO_SOFIA,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) 我是 Pester 的索菲亚！刚在阿贾克斯健身房练完，有空吗？",
        chat_resp_cstr: c"和索菲亚见面！",
        chat_reply_crib_cstr: c"宝贝我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"在罪恶海滩阿贾克斯健身房外见，我随时都能出发！",
    },
    // [14] Gabriela — Latina, Venus Fitness (curly brunette + hot-pink cross-strap matching set)
    PesterProfile {
        display_name: "加布里埃拉",
        display_name_cstr: c"加布里埃拉",
        card_name_cstr: c"加布里埃拉, 24",
        occupation_cstr: c"尊巴与塑形  |  维纳斯健身房",
        bio_cstr: c"火辣、前凸后翘，最爱穿霓虹粉。回你家再来一场加练怎么样？",
        matched_cstr: c"你和加布里埃拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x4693_EC1A_4F1D_EA29,
        outfit_id: Some(0x01DC_9805),
        portrait_tex_id: PHOTO_GABRIELA,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "海洋海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨呀 ;) Pester 的加布里埃拉！准备好来一场私人有氧课了吗？",
        chat_resp_cstr: c"和加布里埃拉见面！",
        chat_reply_crib_cstr: c"太棒了！！我马上就到你家门口 ;)",
        chat_reply_spot_cstr: c"来海洋海滩维纳斯健身房门口接我吧！",
    },
    // [15] Skylar — Caucasian, Ocean Beach (pastel pink hair + boho yoga leggings)
    PesterProfile {
        display_name: "斯凯拉",
        display_name_cstr: c"斯凯拉",
        card_name_cstr: c"斯凯拉, 23",
        occupation_cstr: c"沙滩瑜伽  |  海洋海滩",
        bio_cstr: c"粉色长发、习习海风，还有惊人的柔韧度。今晚想找个说走就走的伴儿。",
        matched_cstr: c"你和斯凯拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x5D79_8C88),
        portrait_tex_id: PHOTO_SKYLAR,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩木栈道",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨呀 ;) Pester 的斯凯拉！刚结束沙滩瑜伽，要不要一起玩？",
        chat_resp_cstr: c"和斯凯拉见面！",
        chat_reply_crib_cstr: c"噢好呀！我现在就去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩六街与哈珀大道接我吧！",
    },
    // [16] Tasha — Black, Dynamix Fitness (honey curls + coral frames + hot-pink gym set)
    PesterProfile {
        display_name: "塔莎",
        display_name_cstr: c"塔莎",
        card_name_cstr: c"塔莎, 24",
        occupation_cstr: c"体能特训教练  |  活力健身房",
        bio_cstr: c"蓬松卷发、珍珠项圈，外加魔鬼曲线。跟得上真正罪恶都市辣妹节奏的就右滑。",
        matched_cstr: c"你和塔莎在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x2018_23EA_D37C_AABA,
        outfit_id: Some(0x4A27_24E1),
        portrait_tex_id: PHOTO_TASHA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的塔莎！刚在活力健身房带完课，约不约？",
        chat_resp_cstr: c"和塔莎见面！",
        chat_reply_crib_cstr: c"明白啦宝贝，我现在就在去你家的路上 ;)",
        chat_reply_spot_cstr: c"开到跨城区活力健身房外面，我就在门口等你！",
    },
    // [17] Zoe — Black, Ajax Gym (red curls + septum ring + black sports bra + streetwear cargos)
    PesterProfile {
        display_name: "佐伊",
        display_name_cstr: c"佐伊",
        card_name_cstr: c"佐伊, 23",
        occupation_cstr: c"潮牌与健身  |  阿贾克斯健身房",
        bio_cstr: c"红卷发、大金耳环，脾气火爆直接。在罪恶都市兜风还是直接回你家我都行。",
        matched_cstr: c"你和佐伊在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x3E2B_31C1_5C7B_D04D,
        outfit_id: Some(0x8003_9B09),
        portrait_tex_id: PHOTO_ZOE,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"哟帅哥 ;) Pester 的佐伊。正在阿贾克斯健身房外头闲逛，怎么安排？",
        chat_resp_cstr: c"和佐伊见面！",
        chat_reply_crib_cstr: c"行 ;) 我这就直接去你那儿！",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房门口接我，咱们出发！",
    },
    // [18] Monique — Black, Dynamix Fitness (thick curvy + purple cropped tank + black leggings)
    PesterProfile {
        display_name: "莫妮克",
        display_name_cstr: c"莫妮克",
        card_name_cstr: c"莫妮克, 26",
        occupation_cstr: c"力量举爱好者  |  活力健身房",
        bio_cstr: c"大重量深蹲、丰腴蜜桃臀，笑容超甜。想找个热爱丰满身材和深夜缠绵的实在人。",
        matched_cstr: c"你和莫妮克在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x5813_0CFE_9073_CD8A,
        outfit_id: Some(0x79B9_6817),
        portrait_tex_id: PHOTO_MONIQUE,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_B, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨宝贝 ;) Pester 的莫妮克！刚在活力健身房撸完铁，出来放松下吗？",
        chat_resp_cstr: c"和莫妮克见面！",
        chat_reply_crib_cstr: c"嗯我现在就往你家赶 ;)",
        chat_reply_spot_cstr: c"来跨城区活力健身房门口接我吧！",
    },
    // [19] Aanya — South Asian, Zenith Gym (long dark hair + electric royal-blue matching set)
    PesterProfile {
        display_name: "阿妮娅",
        display_name_cstr: c"阿妮娅",
        card_name_cstr: c"阿妮娅, 24",
        occupation_cstr: c"理疗与普拉提  |  巅峰健身房",
        bio_cstr: c"手法一流，下班后的陪伴更是绝佳。需要好好释放一下压力的话就右滑吧。",
        matched_cstr: c"你和阿妮娅在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x5398_651F_C7A6_673A,
        outfit_id: Some(0xD214_FE83),
        portrait_tex_id: PHOTO_AANYA,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的阿妮娅！刚在巅峰健身房收工，想出来见个面吗？",
        chat_resp_cstr: c"和阿妮娅见面！",
        chat_reply_crib_cstr: c"我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来市中心巅峰健身房门口接我，待会儿见！",
    },
    // [20] Nicky — Asian, Rico Huxley Hotel (`cs_nicole`, pants cargo, tanktop casual)
    PesterProfile {
        display_name: "妮基",
        display_name_cstr: c"妮基",
        card_name_cstr: c"妮基, 25",
        occupation_cstr: c"贵宾接待主管  |  里科·赫胥黎酒店",
        bio_cstr: c"整天在里科·赫胥黎酒店管宾客名单，想找个值得我翘班溜出去的罪恶都市帅哥。",
        matched_cstr: c"你和妮基在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x2D01_873C_887F_0976,
        outfit_id: Some(0x91FC_CFA0),
        portrait_tex_id: PHOTO_NICKY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨 ;) Pester 的妮基！刚从里科·赫胥黎的贵宾班下来，要不要带我溜出去？",
        chat_resp_cstr: c"和妮基见面！",
        chat_reply_crib_cstr: c"没问题 ;) 我这就从后门溜出来直接去你家！",
        chat_reply_spot_cstr: c"车开到里科·赫胥黎酒店外头，我直接上车！",
    },
    // [21] Tessa — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring)
    PesterProfile {
        display_name: "苔丝",
        display_name_cstr: c"苔丝",
        card_name_cstr: c"苔丝, 26",
        occupation_cstr: c"贵宾女主人  |  里科·赫胥黎酒店顶层套房",
        bio_cstr: c"过膝长靴、香槟配派对，最讨厌没营养的客套话。跟得上节奏就右滑吧。",
        matched_cstr: c"你和苔丝在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2DF7_A80A),
        portrait_tex_id: PHOTO_TESSA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的苔丝！刚结束里科·赫胥黎的顶层派对，还没睡吧？",
        chat_resp_cstr: c"和苔丝见面！",
        chat_reply_crib_cstr: c"嗯好呀 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"在里科·赫胥黎酒店正门见，我已经踩着高跟鞋在等了！",
    },
    // [22] Marisol — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "玛丽索尔",
        display_name_cstr: c"玛丽索尔",
        card_name_cstr: c"玛丽索尔, 24",
        occupation_cstr: c"泳池模特  |  里科·赫胥黎酒店",
        bio_cstr: c"遮阳帽戴上，顾虑全放飞。想找个强壮的罪恶都市本地型男今晚带我逃离泳池凉亭。",
        matched_cstr: c"你和玛丽索尔在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xEF76_E397),
        portrait_tex_id: PHOTO_MARISOL,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"你好呀帅哥 ;) Pester 的玛丽索尔！还在里科·赫胥黎泳池边躺着呢，来接我吗？",
        chat_resp_cstr: c"和玛丽索尔见面！",
        chat_reply_crib_cstr: c"好嘞亲爱的 ;) 拿上包这就去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我，我就在代客泊车处！",
    },
    // [23] Lola — Latina, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "萝拉",
        display_name_cstr: c"萝拉",
        card_name_cstr: c"萝拉, 23",
        occupation_cstr: c"池畔调酒师  |  里科·赫胥黎酒店",
        bio_cstr: c"明黄比基尼、俏皮眼镜，加上罪恶都市烈性朗姆酒。想要贵宾级待遇就给我发消息。",
        matched_cstr: c"你和萝拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x2C67_EBB2),
        portrait_tex_id: PHOTO_LOLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨呀 ;) Pester 的萝拉！刚从里科·赫胥黎泳池酒吧下班，今晚有空吗？",
        chat_resp_cstr: c"和萝拉见面！",
        chat_reply_crib_cstr: c"说定了 ;) 我这就去你家，门别锁哦！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店外面，我在正门等你！",
    },
    // [24] Sienna — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies swimming, dress mini)
    PesterProfile {
        display_name: "西耶娜",
        display_name_cstr: c"西耶娜",
        card_name_cstr: c"西耶娜, 25",
        occupation_cstr: c"天台派对推广  |  里科·赫胥黎酒店",
        bio_cstr: c"金色波浪卷、薄纱短裙，配罪恶都市的深夜飙车。晚饭免了，直接来接我吧。",
        matched_cstr: c"你和西耶娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xEF8E_1690),
        portrait_tex_id: PHOTO_SIENNA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_VICKI, AREO_TAN, 0, ITEM_GENITALS_VICKI_TAN),
        chat_opening_cstr: c"嗨坏小子 ;) Pester 的西耶娜！刚忙完里科·赫胥黎天台场，出来玩吗？",
        chat_resp_cstr: c"和西耶娜见面！",
        chat_reply_crib_cstr: c"噢话不多说 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我，马上见！",
    },
    // [25] Amara — Black, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "阿玛拉",
        display_name_cstr: c"阿玛拉",
        card_name_cstr: c"阿玛拉, 24",
        occupation_cstr: c"日间派对 DJ  |  里科·赫胥黎泳池",
        bio_cstr: c"一下午都在无边泳池边打碟。演出结束，想找个帅气的消遣陪我放松放松。",
        matched_cstr: c"你和阿玛拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0xDEDF_59D1),
        portrait_tex_id: PHOTO_AMARA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的阿玛拉！刚在里科·赫胥黎泳池收碟，有空吗？",
        chat_resp_cstr: c"和阿玛拉见面！",
        chat_reply_crib_cstr: c"没问题宝贝 ;) 我这就往你家去！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我，我已经好了！",
    },
    // [26] Hailey — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, undies gstring, bra bikini)
    PesterProfile {
        display_name: "海莉",
        display_name_cstr: c"海莉",
        card_name_cstr: c"海莉, 22",
        occupation_cstr: c"游艇船员  |  里科·赫胥黎码头",
        bio_cstr: c"霓虹色泳衣、海风微卷发，说话直爽不装。懂怎么带金发辣妹疯玩一夜的就右滑。",
        matched_cstr: c"你和海莉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0x2063_70EE),
        portrait_tex_id: PHOTO_HAILEY,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨呀 ;) Pester 的海莉！刚在里科·赫胥黎这边下游艇，要出来聚聚吗？",
        chat_resp_cstr: c"和海莉见面！",
        chat_reply_crib_cstr: c"必须的 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店门口，我就在前头！",
    },
    // [27] Naomi — Black, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "娜奥米",
        display_name_cstr: c"娜奥米",
        card_name_cstr: c"娜奥米, 26",
        occupation_cstr: c"贵宾开瓶女郎  |  里科·赫胥黎酒店",
        bio_cstr: c"金色饰品、古铜色肌肤配纯白比基尼。就喜欢自信果断、不浪费时间的男人。",
        matched_cstr: c"你和娜奥米在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xF858_25E4),
        portrait_tex_id: PHOTO_NAOMI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"怎么样帅哥 ;) Pester 的娜奥米。刚离开里科·赫胥黎的池畔包厢，出来玩吗？",
        chat_resp_cstr: c"和娜奥米见面！",
        chat_reply_crib_cstr: c"宝贝我已经在去你家的路上了 ;) 空调开好哦！",
        chat_reply_spot_cstr: c"在里科·赫胥黎酒店门口见，别迟到！",
    },
    // [28] Yuki — Asian, Rico Huxley Hotel (`ped_0xdf548b31`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "由纪",
        display_name_cstr: c"由纪",
        card_name_cstr: c"由纪, 23",
        occupation_cstr: c"泳装造型师  |  里科·赫胥黎酒店",
        bio_cstr: c"忙了一上午泳池拍摄现在无聊透了。快来把我从这群游客里救走，带我回你家吧。",
        matched_cstr: c"你和由纪在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x8818_463C_6FCC_6F56,
        outfit_id: Some(0x7571_8503),
        portrait_tex_id: PHOTO_YUKI,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小帅哥 ;) Pester 的由纪！刚拍完里科·赫胥黎泳池大片，现在有空吗？",
        chat_resp_cstr: c"和由纪见面！",
        chat_reply_crib_cstr: c"耶！我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我，我等着你呢！",
    },
    // [29] Carmen — Latina, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "卡门",
        display_name_cstr: c"卡门",
        card_name_cstr: c"卡门, 25",
        occupation_cstr: c"池畔女招待  |  里科·赫胥黎酒店",
        bio_cstr: c"日光浴晒痕、白色蕾丝泳衣，还有罪恶都市的滚烫热情。手劲大、车速快的直接右滑。",
        matched_cstr: c"你和卡门在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xE15D_6B24),
        portrait_tex_id: PHOTO_CARMEN,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的卡门！刚从里科·赫胥黎泳池甲板下来，要见个面吗？",
        chat_resp_cstr: c"和卡门见面！",
        chat_reply_crib_cstr: c"好呀 ;) 亲爱的我现在就过去找你！",
        chat_reply_spot_cstr: c"开到里科·赫胥黎酒店外头，我一眼就能认出你的车！",
    },
    // [30] Isabella — Latina, Rico Huxley Hotel (`ped_0x7e5c4925`, undies swimming, bra bikini)
    PesterProfile {
        display_name: "伊莎贝拉",
        display_name_cstr: c"伊莎贝拉",
        card_name_cstr: c"伊莎贝拉, 26",
        occupation_cstr: c"包船女招待  |  里科·赫胥黎酒店",
        bio_cstr: c"船上戴着遮阳帽装淑女，下船就是惹事精。甩开码头那群人，回你家吧。",
        matched_cstr: c"你和伊莎贝拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xE81F_045C_EE87_19B0,
        outfit_id: Some(0x1CFC_0749),
        portrait_tex_id: PHOTO_ISABELLA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的伊莎贝拉！刚在里科·赫胥黎附近靠岸，需要人陪吗？",
        chat_resp_cstr: c"和伊莎贝拉见面！",
        chat_reply_crib_cstr: c"嗯好呀 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店门口接我，我已经准备好了！",
    },
    // [31] Hannah — Caucasian, Rico Huxley Hotel (`ped_0xbc84385f`, swimsuit plunge)
    PesterProfile {
        display_name: "汉娜",
        display_name_cstr: c"汉娜",
        card_name_cstr: c"汉娜, 24",
        occupation_cstr: c"奢华礼宾  |  里科·赫胥黎酒店",
        bio_cstr: c"戴眼镜时知性优雅，摘掉眼镜坏得很。想找个熟悉罪恶都市每间套房的女孩就右滑。",
        matched_cstr: c"你和汉娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xBBF9_3053),
        portrait_tex_id: PHOTO_HANNAH,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨 ;) Pester 的汉娜！在里科·赫胥黎下班啦，要不要一起偷偷溜走？",
        chat_resp_cstr: c"和汉娜见面！",
        chat_reply_crib_cstr: c"太好了，我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"在里科·赫胥黎酒店门口见，一会儿见！",
    },
    // [32] Hana — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "花奈",
        display_name_cstr: c"花奈",
        card_name_cstr: c"花奈, 22",
        occupation_cstr: c"网红博主  |  里科·赫胥黎天台",
        bio_cstr: c"玫红比基尼，说话直接，绝不网聊当笔友。直接告诉我几点去你家就行。",
        matched_cstr: c"你和花奈在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xB77B_22D7),
        portrait_tex_id: PHOTO_HANA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨呀 ;) Pester 的花奈！还在里科·赫胥黎天台泳池边闲着呢，约不约？",
        chat_resp_cstr: c"和花奈见面！",
        chat_reply_crib_cstr: c"小帅哥，我这就去你家找你 ;)",
        chat_reply_spot_cstr: c"来里科·赫胥黎酒店正门接我吧！",
    },
    // [33] Mina — Asian, Rico Huxley Hotel (`ped_0xbc84385f`, skirt tube, undies swimming, tanktop cropped)
    PesterProfile {
        display_name: "米娜",
        display_name_cstr: c"米娜",
        card_name_cstr: c"米娜, 24",
        occupation_cstr: c"活动策划  |  里科·赫胥黎酒店",
        bio_cstr: c"办了一整周私人贵宾派对——现在我只想来一场属于两个人的私人续摊。主动发消息哦。",
        matched_cstr: c"你和米娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xF78B_B15D_0A04_C78B,
        outfit_id: Some(0xAD1E_0CA1),
        portrait_tex_id: PHOTO_MINA,
        pickup_pos: SPOT_RICO_HUXLEY_POS,
        pickup_area_name: "里科·赫胥黎酒店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的米娜！刚在里科·赫胥黎收完场，现在有空吗？",
        chat_resp_cstr: c"和米娜见面！",
        chat_reply_crib_cstr: c"完美 ;) 我现在就直接去你家！",
        chat_reply_spot_cstr: c"车开到里科·赫胥黎酒店门口，我直接上车！",
    },
    // [34] Roxy — Black, The Jack of Hearts (`cs_nastydimez_roxyrashad`, pants cargo, undies gstring, bra bikini, basetops tights)
    PesterProfile {
        display_name: "罗克茜",
        display_name_cstr: c"罗克茜",
        card_name_cstr: c"罗克茜, 25",
        occupation_cstr: c"Real Dimez  |  红心杰克贵宾区",
        bio_cstr: c"震耳低音、火辣身材，跨城区贵宾卡座常驻。顶得住真正罪恶都市气场的就右滑。",
        matched_cstr: c"你和罗克茜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x607D_06DA_3E30_8A2C,
        outfit_id: Some(0x0646_CDD4),
        portrait_tex_id: PHOTO_ROXY,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"哟帅哥 ;) Pester 的罗克茜！正在红心杰克贵宾区玩呢，想跟我溜出去吗？",
        chat_resp_cstr: c"和罗克茜见面！",
        chat_reply_crib_cstr: c"话不多说 ;) 宝贝我这就直接去你家！",
        chat_reply_spot_cstr: c"开到跨城区红心杰克门口，我这就出来！",
    },
    // [35] Bae-Luxe — Black, NINE1NINE Nightclub (`cs_nastydimez_baelux`, undies gstring, basebottoms tights, dress mini)
    PesterProfile {
        display_name: "贝露丝",
        display_name_cstr: c"贝露丝",
        card_name_cstr: c"贝露丝, 24",
        occupation_cstr: c"Real Dimez  |  NINE1NINE 贵宾区",
        bio_cstr: c"金属感短裙、过膝长靴，全场焦点就是我。夜店散场后，想找个真男人好好宠我。",
        matched_cstr: c"你和贝露丝在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x83B2_F7D6_6155_D398,
        outfit_id: Some(0x184A_4384),
        portrait_tex_id: PHOTO_BAE_LUXE,
        pickup_pos: crate::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE 夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) Pester 的贝露丝！在 NINE1NINE 玩得差不多了，要不要约个续摊？",
        chat_resp_cstr: c"和贝露丝见面！",
        chat_reply_crib_cstr: c"噢好嘞 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"来 NINE1NINE 门口接我，我就在红毯护栏边！",
    },
    // [36] Cerise — Black, The Vault Nightclub (`cs_cerise`, undies gstring, dress mini)
    PesterProfile {
        display_name: "瑟里斯",
        display_name_cstr: c"瑟里斯",
        card_name_cstr: c"瑟里斯, 26",
        occupation_cstr: c"贵宾接待  |  金库夜店",
        bio_cstr: c"长脏辫、修身牛仔，从不搞事。咱们逃离金库夜店震耳的音乐，找个安静地方吧。",
        matched_cstr: c"你和瑟里斯在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x7D47_5B71_31A0_25B2,
        outfit_id: Some(0x4580_13A6),
        portrait_tex_id: PHOTO_CERISE,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "金库夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的瑟里斯！在金库夜店刚好歇口气，今晚一起玩吗？",
        chat_resp_cstr: c"和瑟里斯见面！",
        chat_reply_crib_cstr: c"懂的 ;) 我现在就直接去你家！",
        chat_reply_spot_cstr: c"开到金库夜店外头，我在路边等你！",
    },
    // [37] Giselle — Latina, Doigt d'Or (VYB Club) (`cs_camila_fuentes`, swimsuit longsleeve)
    PesterProfile {
        display_name: "吉赛尔",
        display_name_cstr: c"吉赛尔",
        card_name_cstr: c"吉赛尔, 25",
        occupation_cstr: c"酒水侍应  |  金指夜店（VYB）",
        bio_cstr: c"纯白穿搭、过膝长靴，罪恶海滩夜生活达人。懂得伺候女王的帅哥直接右滑。",
        matched_cstr: c"你和吉赛尔在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xEBC2_6226_A6AC_6C9E,
        outfit_id: Some(0x745D_96BE),
        portrait_tex_id: PHOTO_GISELLE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB）",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"你好呀帅哥 ;) Pester 的吉赛尔！刚忙完金指夜店的贵宾台，来接我吗？",
        chat_resp_cstr: c"和吉赛尔见面！",
        chat_reply_crib_cstr: c"好嘞亲爱的 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来罪恶海滩金指夜店外头接我，我等着你呢！",
    },
    // [38] Sora — Asian, Shore Club (`cs_party_exassist`, undies swimming, dress cocktail)
    PesterProfile {
        display_name: "索拉",
        display_name_cstr: c"索拉",
        card_name_cstr: c"索拉, 24",
        occupation_cstr: c"贵宾礼宾  |  海岸俱乐部",
        bio_cstr: c"红色皮裙、精致眼镜，午夜过后坏主意多多。还没睡的话就给我发消息吧。",
        matched_cstr: c"你和索拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x6E4E_EF2F_33F4_1EEB,
        outfit_id: Some(0x775C_458B),
        portrait_tex_id: PHOTO_SORA,
        pickup_pos: crate::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "海岸俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨小帅哥 ;) Pester 的索拉！刚在海岸俱乐部收工，要回你家吗？",
        chat_resp_cstr: c"和索拉见面！",
        chat_reply_crib_cstr: c"嗯好呀 ;) 我现在就直接去你家！",
        chat_reply_spot_cstr: c"来海岸俱乐部门口接我，我直接上车！",
    },
    // [39] Bianca — Latina, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "比安卡",
        display_name_cstr: c"比安卡",
        card_name_cstr: c"比安卡, 23",
        occupation_cstr: c"贵宾舞者  |  愉悦夜总会",
        bio_cstr: c"祖母绿蕾丝、拉丁火辣曲线，愉悦夜总会午夜场常客。随时欢迎私人续摊。",
        matched_cstr: c"你和比安卡在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x2519_027D),
        portrait_tex_id: PHOTO_BIANCA,
        pickup_pos: crate::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "愉悦夜总会",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨亲爱的 ;) Pester 的比安卡！刚在愉悦夜总会跳完这一场，出来玩吗？",
        chat_resp_cstr: c"和比安卡见面！",
        chat_reply_crib_cstr: c"噢好呀 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"来愉悦夜总会门口接我，我随时准备开溜！",
    },
    // [40] Amber — Caucasian, Delights Cabaret (`ped_0x778938c0`, bra bikini, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "安珀",
        display_name_cstr: c"安珀",
        card_name_cstr: c"安珀, 24",
        occupation_cstr: c"贵宾表演者  |  愉悦夜总会",
        bio_cstr: c"草莓金波浪卷、霓虹青套装，从不害羞。想要难忘一夜的直接右滑吧。",
        matched_cstr: c"你和安珀在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x125F_61F6),
        portrait_tex_id: PHOTO_AMBER,
        pickup_pos: crate::fappages::CLUB_DELIGHTS_POS,
        pickup_area_name: "愉悦夜总会",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的安珀！今天在愉悦夜总会提前下台，现在有空吗？",
        chat_resp_cstr: c"和安珀见面！",
        chat_reply_crib_cstr: c"爽快 ;) 我已经在去你家的路上了！",
        chat_reply_spot_cstr: c"开到愉悦夜总会门口，我就在外头等你！",
    },
    // [41] Simone — Black, The Jack of Hearts (`ped_0x778938c0`, bra balcony, undies gstring)
    PesterProfile {
        display_name: "西蒙娜",
        display_name_cstr: c"西蒙娜",
        card_name_cstr: c"西蒙娜, 25",
        occupation_cstr: c"贵宾女招待  |  红心杰克夜店",
        bio_cstr: c"白色过膝袜、天鹅绒卡座，跨城区的深夜常客。准备好一起疯就给我发消息。",
        matched_cstr: c"你和西蒙娜在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0xDEDC_FAEE),
        portrait_tex_id: PHOTO_SIMONE,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) Pester 的西蒙娜！在红心杰克快收工了，想带我回家吗？",
        chat_resp_cstr: c"和西蒙娜见面！",
        chat_reply_crib_cstr: c"没问题宝贝 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"来跨城区红心杰克门口接我吧！",
    },
    // [42] Raven — Latina, The Vault Nightclub (`ped_0x778938c0`, bra balcony, undies gstring, basebottoms tights)
    PesterProfile {
        display_name: "瑞雯",
        display_name_cstr: c"瑞雯",
        card_name_cstr: c"瑞雯, 24",
        occupation_cstr: c"午夜接待  |  金库夜店",
        bio_cstr: c"乌黑长发、渔网袜、暗夜霓虹。想找个危险迷人的罪恶都市男人陪我通宵。",
        matched_cstr: c"你和瑞雯在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xFCEB_0D55_B80D_CC92,
        outfit_id: Some(0x0192_46EF),
        portrait_tex_id: PHOTO_RAVEN,
        pickup_pos: CLUB_THE_VAULT_POS,
        pickup_area_name: "金库夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨坏小子 ;) Pester 的瑞雯！刚从金库夜店下班，还没睡吧？",
        chat_resp_cstr: c"和瑞雯见面！",
        chat_reply_crib_cstr: c"嗯成交 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"在金库夜店外面碰头，我正从侧门出来！",
    },
    // [43] Jade — Asian, NINE1NINE Nightclub (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies gstring)
    PesterProfile {
        display_name: "杰德",
        display_name_cstr: c"杰德",
        card_name_cstr: c"杰德, 25",
        occupation_cstr: c"夜店造型师  |  NINE1NINE 夜店",
        bio_cstr: c"绸缎迷你裙、大腿纹身，手戴贵宾手环。离开吵闹的舞池，咱俩自己找乐子吧。",
        matched_cstr: c"你和杰德在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xC00A_13BA),
        portrait_tex_id: PHOTO_JADE,
        pickup_pos: crate::fappages::CLUB_NINE1NINE_POS,
        pickup_area_name: "NINE1NINE 夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_FAIR_ASIAN, AREO_WARM, 0, ITEM_GENITALS_FAIR_ASIAN),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的杰德！现在就在 NINE1NINE，想来把我拐走吗？",
        chat_resp_cstr: c"和杰德见面！",
        chat_reply_crib_cstr: c"太乐意了 ;) 我现在就直接去你家！",
        chat_reply_spot_cstr: c"开到 NINE1NINE 门口，我就在外头！",
    },
    // [44] Kendra — Black, Shore Club (`a_f_x_aa_tourist_nightlife_mixed_mid_00`, dress mini, undies swimming)
    PesterProfile {
        display_name: "肯德拉",
        display_name_cstr: c"肯德拉",
        card_name_cstr: c"肯德拉, 26",
        occupation_cstr: c"夜店推广  |  海岸俱乐部",
        bio_cstr: c"亮面黑皮裙配饱满曲线。知道怎么把罪恶都市辣妹伺候开心的直接右滑。",
        matched_cstr: c"你和肯德拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xD4CB_29AF_7A2C_9401,
        outfit_id: Some(0xD4C0_5EAD),
        portrait_tex_id: PHOTO_KENDRA,
        pickup_pos: crate::fappages::CLUB_SHORE_CLUB_POS,
        pickup_area_name: "海岸俱乐部",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"怎么样帅哥 ;) Pester 的肯德拉！在海岸俱乐部快结束了，约吗？",
        chat_resp_cstr: c"和肯德拉见面！",
        chat_reply_crib_cstr: c"宝贝我现在就在去你家的路上 ;)",
        chat_reply_spot_cstr: c"来海岸俱乐部门口接我，我已经好了！",
    },
    // [45] Nyla — Black, The Jack of Hearts (`a_f_x_aa_hiphop_nightlife_mixed_mid_00`, undies swimming, dress mini)
    PesterProfile {
        display_name: "奈拉",
        display_name_cstr: c"奈拉",
        card_name_cstr: c"奈拉, 23",
        occupation_cstr: c"贵宾派对女郎  |  红心杰克夜店",
        bio_cstr: c"烈焰橘波浪卷、炸裂音乐，直爽不藏着掖着。来跨城区接我，今晚一起嗨翻天。",
        matched_cstr: c"你和奈拉在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0xD7BE_F0BF_9AED_C957,
        outfit_id: Some(0x8AF0_8A54),
        portrait_tex_id: PHOTO_NYLA,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨呀 ;) Pester 的奈拉！刚离开红心杰克舞池，有空吗？",
        chat_resp_cstr: c"和奈拉见面！",
        chat_reply_crib_cstr: c"成交 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"来跨城区红心杰克门口接我吧！",
    },
    // [46] Paloma — Latina, The Jack of Hearts (`ped_0xfff7eaf4`, bra bikini, undies gstring)
    PesterProfile {
        display_name: "帕洛玛",
        display_name_cstr: c"帕洛玛",
        card_name_cstr: c"帕洛玛, 25",
        occupation_cstr: c"贵宾舞者  |  红心杰克夜店",
        bio_cstr: c"过膝长靴、纹身曲线，罪恶都市的热辣温度。想体验散场后的私人时光就右滑。",
        matched_cstr: c"你和帕洛玛在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0xAE54_EED9),
        portrait_tex_id: PHOTO_PALOMA,
        pickup_pos: crate::fappages::CLUB_JACK_OF_HEARTS_POS,
        pickup_area_name: "红心杰克夜店",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨亲爱的 ;) Pester 的帕洛玛！刚从红心杰克下班，想一起放松下吗？",
        chat_resp_cstr: c"和帕洛玛见面！",
        chat_reply_crib_cstr: c"好呀 ;) 宝贝我这就过去找你！",
        chat_reply_spot_cstr: c"开到跨城区红心杰克外头，我等着你呢！",
    },
    // [47] Celeste — Latina, Doigt d'Or (VYB Club) (`ped_0xfff7eaf4`, swimsuit halter, basebottoms tights)
    PesterProfile {
        display_name: "塞莱斯特",
        display_name_cstr: c"塞莱斯特",
        card_name_cstr: c"塞莱斯特, 24",
        occupation_cstr: c"热舞女郎  |  金指夜店（VYB）",
        bio_cstr: c"绯红过膝靴配渔网袜，火力全开。凌晨三点以后还撑得住的就发消息来。",
        matched_cstr: c"你和塞莱斯特在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x355C_5AF5_D2E8_76C4,
        outfit_id: Some(0x4254_241F),
        portrait_tex_id: PHOTO_CELESTE,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB）",
        nude_profile: FemaleNudeProfile::stripper(NIP_OLIVE_LATINA, AREO_WARM, 0, ITEM_GENITALS_OLIVE_LATINA),
        chat_opening_cstr: c"嗨帅哥 ;) Pester 的塞莱斯特！在金指夜店跳完啦，想带我回家吗？",
        chat_resp_cstr: c"和塞莱斯特见面！",
        chat_reply_crib_cstr: c"嗯好呀 ;) 我这就直接杀去你家！",
        chat_reply_spot_cstr: c"来罪恶海滩金指夜店门口接我吧！",
    },
    // [48] Chanel — Black, Doigt d'Or (VYB Club) (`ped_0x29847b11`, bra bikini, undies swimming)
    PesterProfile {
        display_name: "香奈儿",
        display_name_cstr: c"香奈儿",
        card_name_cstr: c"香奈儿, 26",
        occupation_cstr: c"贵宾开瓶女郎  |  金指夜店（VYB）",
        bio_cstr: c"金色项圈、丰满身段，罪恶海滩夜店开瓶女郎。随时准备为了真男人翘班离场。",
        matched_cstr: c"你和香奈儿在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x45A7_DDC1),
        portrait_tex_id: PHOTO_CHANEL,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB）",
        nude_profile: FemaleNudeProfile::stripper(NIP_DEEP_BROWN, AREO_DEEP_A, 0, ITEM_GENITALS_DEEP_BROWN),
        chat_opening_cstr: c"嗨大帅哥 ;) Pester 的香奈儿！刚从金指夜店下班，今晚一起玩吗？",
        chat_resp_cstr: c"和香奈儿见面！",
        chat_reply_crib_cstr: c"话不多说 ;) 我这就直接过去你家！",
        chat_reply_spot_cstr: c"就在罪恶海滩金指夜店门口见！",
    },
    // [49] Audrey — Caucasian, Doigt d'Or (VYB Club) (`ped_0x29847b11`, skirt pencil, undies swimming, bra bikini)
    PesterProfile {
        display_name: "奥黛丽",
        display_name_cstr: c"奥黛丽",
        card_name_cstr: c"奥黛丽, 24",
        occupation_cstr: c"酒廊女招待  |  金指夜店（VYB）",
        bio_cstr: c"在宾客名单前优雅端庄，关上门可放得开。想免排队直通贵宾通道就右滑吧。",
        matched_cstr: c"你和奥黛丽在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给她发消息",
        model_key: 0x88A5_307E_98ED_8A22,
        outfit_id: Some(0x20E8_151A),
        portrait_tex_id: PHOTO_AUDREY,
        pickup_pos: CLUB_DOIGT_DOR_POS,
        pickup_area_name: "金指夜店（VYB）",
        nude_profile: FemaleNudeProfile::stripper(NIP_LIGHT_CAU, AREO_LIGHT, 0, ITEM_GENITALS_LIGHT_CAU),
        chat_opening_cstr: c"嗨 ;) Pester 的奥黛丽！刚结完金指夜店的宾客单，今晚有空吗？",
        chat_resp_cstr: c"和奥黛丽见面！",
        chat_reply_crib_cstr: c"太棒了 ;) 我这就直接去你家！",
        chat_reply_spot_cstr: c"开到罪恶海滩金指夜店门口，马上见！",
    },
];

// =================================================================================================
// Lucia's 12-Man Vice City Gym & Ocean Beach Pester Roster (Real `a_m_x_*` `mr1` Models)
// =================================================================================================

pub const MALE_PROFILE_COUNT: usize = 12;

// Verified stock male `CONTACT_*` portraits in `ttdb_ui.ttpf` (`mm3_64` seed=0):
const TEX_PESTER_M_MATEO: u64 = 0xC19C_356A_95CF_B8EC; // contact_cesar
const TEX_PESTER_M_DEVON: u64 = 0x8A7E_BB31_A66F_5013; // contact_kordell
const TEX_PESTER_M_LUKE: u64 = 0x0D99_3CE6_8188_A297; // contact_danny
const TEX_PESTER_M_RAFA: u64 = 0xD182_B8F6_821F_BE9B; // contact_yago
const TEX_PESTER_M_DARIUS: u64 = 0x9C05_25B9_1669_3BEA; // contact_tyrone
const TEX_PESTER_M_KENJI: u64 = 0x7E42_37A6_EA01_B407; // contact_kai
const TEX_PESTER_M_COLE: u64 = 0x4A8E_76C1_7338_CF83; // contact_zach
const TEX_PESTER_M_SANTI: u64 = 0x6A59_47F1_F51D_2737; // contact_santino
const TEX_PESTER_M_MARCUS: u64 = 0x8354_75D2_46C0_D639; // contact_jalen
const TEX_PESTER_M_NICO: u64 = 0xA626_B444_5A94_76A5; // contact_mattia
const TEX_PESTER_M_TARIQ: u64 = 0x23B6_670B_CC44_84D0; // contact_karim
const TEX_PESTER_M_DYLAN: u64 = 0xD5D1_4631_0BE1_155C; // contact_levi

pub const PESTER_MALE_PROFILES: [PesterProfile; MALE_PROFILE_COUNT] = [
    // [0] Mateo — Latino, Ocean Beach Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x78E36BA3)
    PesterProfile {
        display_name: "马特奥",
        display_name_cstr: c"马特奥",
        card_name_cstr: c"马特奥, 26",
        occupation_cstr: c"冲浪教练  |  海洋海滩",
        bio_cstr: c"清晨冲浪、日落小酌，还有深夜陪伴。不介意一身海盐味和有力双手的话就右滑。",
        matched_cstr: c"你和马特奥在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x7138_15A9_15DB_4A0A, // a_m_x_aa_local_swim_mixed_high_00
        outfit_id: Some(0x78E3_6BA3),
        portrait_tex_id: TEX_PESTER_M_MATEO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"你好呀美女 ;) Pester 的马特奥！刚从海洋海滩冲浪上来，要出来聚聚吗？",
        chat_resp_cstr: c"和马特奥见面！",
        chat_reply_crib_cstr: c"拿条毛巾这就直接去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩海滨大道接我，我就在木栈道边！",
    },
    // [1] Devon — Black, Ajax Gym (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x1F9D7095)
    PesterProfile {
        display_name: "德文",
        display_name_cstr: c"德文",
        card_name_cstr: c"德文, 27",
        occupation_cstr: c"私人教练  |  阿贾克斯健身房",
        bio_cstr: c"身高一米八八的罪恶海滩私教。白天带你突破训练极限，晚上让你整夜合不拢眼。",
        matched_cstr: c"你和德文在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x4554_DD75_44D4_916D, // a_m_x_aa_activewear_sport_mixed_mid_00
        outfit_id: Some(0x1F9D_7095),
        portrait_tex_id: TEX_PESTER_M_DEVON,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美女 ;) Pester 的德文。刚结束阿贾克斯健身房最后一节课，今晚有空吗？",
        chat_resp_cstr: c"和德文见面！",
        chat_reply_crib_cstr: c"宝贝我现在就在去你家的路上 ;)",
        chat_reply_spot_cstr: c"开到罪恶海滩阿贾克斯健身房门口，我直接上车。",
    },
    // [2] Luke — Caucasian, Venus Fitness (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0xF5A157D8)
    PesterProfile {
        display_name: "卢克",
        display_name_cstr: c"卢克",
        card_name_cstr: c"卢克, 25",
        occupation_cstr: c"海滩救生员  |  南海滩",
        bio_cstr: c"小麦肤色、随和好相处，日落就下班。想找个火辣的罪恶都市本地辣妹带我逛逛。",
        matched_cstr: c"你和卢克在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x6711_F5AB_D530_E273, // a_m_x_aa_tourist_swim_mixed_high_00
        outfit_id: Some(0xF5A1_57D8),
        portrait_tex_id: TEX_PESTER_M_LUKE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "南海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) Pester 的卢克！刚在维纳斯健身房附近收工，要人陪吗？",
        chat_resp_cstr: c"和卢克见面！",
        chat_reply_crib_cstr: c"我现在就往你家赶 ;)",
        chat_reply_spot_cstr: c"我在南海滩维纳斯健身房正门，快来接我！",
    },
    // [3] Rafa — Latino, Dynamix Fitness (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0xA2A7F6AC)
    PesterProfile {
        display_name: "拉法",
        display_name_cstr: c"拉法",
        card_name_cstr: c"拉法, 28",
        occupation_cstr: c"拳击教练  |  活力健身房",
        bio_cstr: c"跨城区拳击手，重拳出击，唯独对火辣拉丁美人毫无抵抗力。别废话了，直接约吧。",
        matched_cstr: c"你和拉法在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0xA2A7_F6AC),
        portrait_tex_id: TEX_PESTER_M_RAFA,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"怎么样辣妹 ;) Pester 的拉法。刚在活力健身房对练完，出来聚聚吗？",
        chat_resp_cstr: c"和拉法见面！",
        chat_reply_crib_cstr: c"我现在就直奔你家门口 ;)",
        chat_reply_spot_cstr: c"开到跨城区活力健身房门口，我等着你。",
    },
    // [4] Darius — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xCEAA4480)
    PesterProfile {
        display_name: "达里厄斯",
        display_name_cstr: c"达里厄斯",
        card_name_cstr: c"达里厄斯, 29",
        occupation_cstr: c"音乐制作人  |  市中心",
        bio_cstr: c"深夜录音棚、跑车轰鸣，从不玩虚的。想要个真正懂怎么伺候你的真男人就右滑。",
        matched_cstr: c"你和达里厄斯在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x5811_C765_9F82_FBAB, // a_m_x_aa_hiphop_nightlife_mixed_mid_00
        outfit_id: Some(0xCEAA_4480),
        portrait_tex_id: TEX_PESTER_M_DARIUS,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美人 ;) Pester 的达里厄斯。刚从市中心录音棚出来，想放松下吗？",
        chat_resp_cstr: c"和达里厄斯见面！",
        chat_reply_crib_cstr: c"我这就溜去你家 ;)",
        chat_reply_spot_cstr: c"到市中心巅峰健身房门口找我就行。",
    },
    // [5] Kenji — Asian, Local Swim (`a_m_x_aa_local_swim_mixed_high_00`, outfit 0x239FC11D)
    PesterProfile {
        display_name: "健二",
        display_name_cstr: c"健二",
        card_name_cstr: c"健二, 26",
        occupation_cstr: c"游艇船长  |  罪恶海滩",
        bio_cstr: c"在海湾上飘了一整天，现在想找个人共度良宵。只图开心放松。",
        matched_cstr: c"你和健二在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: Some(0x239F_C11D),
        portrait_tex_id: TEX_PESTER_M_KENJI,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) Pester 的健二！刚在海洋海滩靠岸，要不要出来玩？",
        chat_resp_cstr: c"和健二见面！",
        chat_reply_crib_cstr: c"我这就走去你家 ;)",
        chat_reply_spot_cstr: c"我就在海洋海滩海滨大道上，过来吧！",
    },
    // [6] Cole — Caucasian, Local Swim Mid (`a_m_x_aa_local_swim_mixed_mid_00`, outfit 0x95D25BB2)
    PesterProfile {
        display_name: "科尔",
        display_name_cstr: c"科尔",
        card_name_cstr: c"科尔, 27",
        occupation_cstr: c"摩托艇向导  |  南海滩",
        bio_cstr: c"阳光、肾上腺素，不谈束缚。告诉我地点，我随叫随到。",
        matched_cstr: c"你和科尔在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x0054_1A38_2367_6E19, // a_m_x_aa_local_swim_mixed_mid_00
        outfit_id: Some(0x95D2_5BB2),
        portrait_tex_id: TEX_PESTER_M_COLE,
        pickup_pos: GYM_VENUS_POS,
        pickup_area_name: "南海滩维纳斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨大美女 ;) Pester 的科尔。今天提前上岸了，出来见个面吗？",
        chat_resp_cstr: c"和科尔见面！",
        chat_reply_crib_cstr: c"我现在就在去你家的路上 ;)",
        chat_reply_spot_cstr: c"来南海滩维纳斯健身房门口接我吧。",
    },
    // [7] Santi — Latino, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xD5933EE5)
    PesterProfile {
        display_name: "桑蒂",
        display_name_cstr: c"桑蒂",
        card_name_cstr: c"桑蒂, 30",
        occupation_cstr: c"夜店推广  |  罪恶海滩",
        bio_cstr: c"整晚贵宾卡座，私人续摊直到天亮。一起来做点疯狂的事吧。",
        matched_cstr: c"你和桑蒂在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x91D8_F38C_8213_4E06, // a_m_x_aa_tourist_nightlife_mixed_mid_00
        outfit_id: Some(0xD593_3EE5),
        portrait_tex_id: TEX_PESTER_M_SANTI,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"你好呀美人 ;) Pester 的桑蒂。准备好甩开人群回你家了吗？",
        chat_resp_cstr: c"和桑蒂见面！",
        chat_reply_crib_cstr: c"我现在就过去你家 ;)",
        chat_reply_spot_cstr: c"就在罪恶海滩阿贾克斯健身房外见。",
    },
    // [8] Marcus — Black, Hip-Hop Nightlife (`a_m_x_aa_hiphop_nightlife_mixed_mid_00`, outfit 0xDCF8E11D)
    PesterProfile {
        display_name: "马库斯",
        display_name_cstr: c"马库斯",
        card_name_cstr: c"马库斯, 28",
        occupation_cstr: c"调酒师  |  跨城区",
        bio_cstr: c"我调的酒够烈，人也绝不让你失望。今晚想被好好宠爱就右滑吧。",
        matched_cstr: c"你和马库斯在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x5811_C765_9F82_FBAB,
        outfit_id: Some(0xDCF8_E11D),
        portrait_tex_id: TEX_PESTER_M_MARCUS,
        pickup_pos: GYM_DYNAMIX_POS,
        pickup_area_name: "跨城区活力健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"怎么样美女 ;) Pester 的马库斯。刚下班，出来聚聚吗？",
        chat_resp_cstr: c"和马库斯见面！",
        chat_reply_crib_cstr: c"我这就去你家门口 ;)",
        chat_reply_spot_cstr: c"开到跨城区活力健身房外头就行。",
    },
    // [9] Nico — Caucasian/Med, Tourist Nightlife (`a_m_x_aa_tourist_nightlife_mixed_mid_00`, outfit 0xA3C15B42)
    PesterProfile {
        display_name: "尼科",
        display_name_cstr: c"尼科",
        card_name_cstr: c"尼科, 29",
        occupation_cstr: c"模特与摄影师  |  海洋海滩",
        bio_cstr: c"来罪恶都市待一周，想找位迷人的大美女陪我打发时间。",
        matched_cstr: c"你和尼科在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: Some(0xA3C1_5B42),
        portrait_tex_id: TEX_PESTER_M_NICO,
        pickup_pos: SPOT_OCEAN_BEACH_POS,
        pickup_area_name: "海洋海滩海滨大道",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) Pester 的尼科！正在海洋海滩散步呢，想见个面吗？",
        chat_resp_cstr: c"和尼科见面！",
        chat_reply_crib_cstr: c"我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"来海洋海滩海滨大道接我吧。",
    },
    // [10] Tariq — Middle Eastern/Tan, Activewear (`a_m_x_aa_activewear_sport_mixed_mid_00`, outfit 0x7C45A9E8)
    PesterProfile {
        display_name: "塔里克",
        display_name_cstr: c"塔里克",
        card_name_cstr: c"塔里克, 31",
        occupation_cstr: c"建筑师  |  市中心",
        bio_cstr: c"拼命工作、大重量撸铁，玩起来更疯狂。喝一杯还是直接回你家都随你。",
        matched_cstr: c"你和塔里克在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: Some(0x7C45_A9E8),
        portrait_tex_id: TEX_PESTER_M_TARIQ,
        pickup_pos: GYM_ZENITH_POS,
        pickup_area_name: "市中心巅峰健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨绝色美女 ;) Pester 的塔里克。刚在巅峰健身房练完，现在有空吗？",
        chat_resp_cstr: c"和塔里克见面！",
        chat_reply_crib_cstr: c"我现在就直接去你家 ;)",
        chat_reply_spot_cstr: c"开到市中心巅峰健身房门口，我马上出来。",
    },
    // [11] Dylan — Caucasian, Tourist Swim (`a_m_x_aa_tourist_swim_mixed_high_00`, outfit 0x23DD344F)
    PesterProfile {
        display_name: "迪伦",
        display_name_cstr: c"迪伦",
        card_name_cstr: c"迪伦, 24",
        occupation_cstr: c"职业尾波滑水手  |  罪恶海滩",
        bio_cstr: c"体力无限，随时奉陪临时起意的狂欢之夜。主动给我发消息哦 ;)",
        matched_cstr: c"你和迪伦在 Pester 上配对成功！按 X / A / 回车键在 WhatUp! 给他发消息",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: Some(0x23DD_344F),
        portrait_tex_id: TEX_PESTER_M_DYLAN,
        pickup_pos: GYM_AJAX_POS,
        pickup_area_name: "罪恶海滩阿贾克斯健身房",
        nude_profile: FemaleNudeProfile::lucia_default(),
        chat_opening_cstr: c"嗨 ;) Pester 的迪伦！刚从海滩回来，今晚想一起度过吗？",
        chat_resp_cstr: c"和迪伦见面！",
        chat_reply_crib_cstr: c"我现在就在去你家的路上 ;)",
        chat_reply_spot_cstr: c"来罪恶海滩阿贾克斯健身房门口接我吧！",
    },
];

const PESTER_MALE_NUDE_PROFILES: [MaleNudeProfile; MALE_PROFILE_COUNT] = [
    MaleNudeProfile::tan_latino(),  // [0] Mateo
    MaleNudeProfile::deep_brown(),  // [1] Devon
    MaleNudeProfile::caucasian(),   // [2] Luke
    MaleNudeProfile::tan_latino(),  // [3] Rafa
    MaleNudeProfile::deep_brown(),  // [4] Darius
    MaleNudeProfile::fair_asian(),  // [5] Kenji
    MaleNudeProfile::caucasian(),   // [6] Cole
    MaleNudeProfile::tan_latino(),  // [7] Santi
    MaleNudeProfile::deep_brown(),  // [8] Marcus
    MaleNudeProfile::caucasian(),   // [9] Nico
    MaleNudeProfile::tan_latino(),  // [10] Tariq
    MaleNudeProfile::caucasian(),   // [11] Dylan
];

static LUCIA_MODE: AtomicBool = AtomicBool::new(false);
/// The app was last opened from the Strangers tile: cards and chats come from the saved strangers.
static STRANGERS_MODE: AtomicBool = AtomicBool::new(false);
static STRANGERS_TILE_FOCUSED: AtomicBool = AtomicBool::new(false);
static REMOVE_ARMED_CARD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
static REMOVE_ARMED_MS: AtomicU64 = AtomicU64::new(0);

#[inline]
pub fn is_lucia_mode() -> bool {
    LUCIA_MODE.load(Ordering::Acquire)
}

#[inline]
pub fn active_profiles() -> std::sync::Arc<[PesterProfile]> {
    if !is_lucia_mode() && STRANGERS_MODE.load(Ordering::Acquire) {
        return crate::strangers::roster();
    }
    standard_profiles()
}

pub fn standard_profiles() -> std::sync::Arc<[PesterProfile]> {
    use std::sync::{Arc, OnceLock};
    static MEN: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    static WOMEN: OnceLock<Arc<[PesterProfile]>> = OnceLock::new();
    if is_lucia_mode() {
        MEN.get_or_init(|| Arc::from(PESTER_MALE_PROFILES)).clone()
    } else {
        WOMEN.get_or_init(|| Arc::from(PESTER_PROFILES)).clone()
    }
}

pub fn active_profile_to_companion_spec(idx: usize) -> CompanionSpec {
    let lucia = is_lucia_mode();
    let list = standard_profiles();
    let i = idx.min(list.len() - 1);
    let mut spec = list[i].to_companion_spec(i);
    if lucia {
        spec.male_nude_profile = Some(PESTER_MALE_NUDE_PROFILES[i]);
    }
    spec
}

// =================================================================================================
// DataModel Hashes & Transitions (Verified Against `data.rpf/7586dd004de05e68.rpf`)
// =================================================================================================

// Native `UiDatingApp` DataModel hashes (`3e82adb79cb1e9d6.zmt` & `28ae7611505eb49f.zmt`)
pub const HASH_UI_DATING_APP: u32 = 0x22B1_C328; // CS_JOAAT("UiDatingApp")
const HASH_BACK_PROMPT_TEXT_LABEL: u32 = 0x4B77_7F51; // CS_JOAAT("_backPromptTextLabel")
const HASH_PROFILE_NAME_TEXT: u32 = 0xA6DD_A3CB; // CS_JOAAT("_profileNameText")
const HASH_OCCUPATION_TEXT: u32 = 0xEDA8_58F3; // CS_JOAAT("_occupationText")
const HASH_BIO_TEXT: u32 = 0x47E9_4F01; // CS_JOAAT("_bioText")
const HASH_MATCHED_TEXT: u32 = 0xF480_14C6; // CS_JOAAT("_matchedText")
const HASH_PROFILE_TILED_TEX_ID: u32 = 0xFD5B_009D; // CS_JOAAT("_profileTiledTextureId")
const HASH_FRONT_PROFILE_TILED_TEX_ID: u32 = 0x857E_791E; // CS_JOAAT("_frontProfileTiledTextureId")
const HASH_REAR_PROFILE_TILED_TEX_ID: u32 = 0x319A_7625; // CS_JOAAT("_rearProfileTiledTextureId")

// Native `app_tile` fields
const HASH_CELLPHONE_APP_ID: u32 = 0x6F05_0917; // CS_JOAAT("_cellphoneAppId")
const HASH_APP_TILED_TEX_ID: u32 = 0xB650_AEA9; // CS_JOAAT("_appTiledTextureId")
const HASH_IS_APP_ENABLED: u32 = 0xEA35_08CA; // CS_JOAAT("_isAppEnabled")
const HASH_NOTIFICATION_VISIBLE: u32 = 0xF43E_B017; // CS_JOAAT("_notificationVisible")
const HASH_TRIGGER_PULSE_ANIM: u32 = 0x5FEF_3696; // CS_JOAAT("_triggerPulseAnimation")

// Our registered DataModel root & embedded `PAR_TYPE_STRUCT` children
pub const HASH_ROOT_PESTER: u32 = 0x37EE_DA44; // CS_JOAAT("PesterRoot")
const HASH_STRUCT_PESTER_TILE: u32 = 0x3CCC_0232; // CS_JOAAT("PesterHomeTile")
const HASH_STRUCT_PESTER_DATING: u32 = 0x9A36_E4DF; // CS_JOAAT("PesterDatingApp")
pub const HASH_FIELD_PESTER_TILE: u32 = 0xB9ED_868A; // CS_JOAAT("_pesterTile")
const HASH_FIELD_DATING: u32 = 0x1AA6_B381; // CS_JOAAT("_dating")

/// Unique app ID for Pester's home screen tile (`CI_JOAAT("PESTER") = 0xD6DF_6B4A`), disjoint from
/// Fappages (`0x8E8B_4A97`) and all stock home screen apps.
pub const PESTER_APP_ID: u32 = 0xD6DF_6B4A;
/// Home screen id of the Strangers tile: CI_JOAAT("STRANGERS").
const STRANGERS_APP_ID: u32 = 0xC36F_58B5;
const HASH_FIELD_STRANGERS_TILE: u32 = 0xF69B_A673; // CS_JOAAT("_strangersTile")
/// The mod supplies the Strangers artwork for this unused app icon in memory.
const TEX_APP_ICON_STRANGERS: u64 = 0x7F76_BAFA_77B6_7264;
const TXT_STRANGERS_APP_NAME: u32 = 0xBEBE_5402;
const STRANGER_LABEL_ROW: u32 = 128;

// Cellphone `UIScriptEvent` & transition hashes (verified in `d24831fcada6f813.zmt` & `3e82adb79cb1e9d6.zmt`)
const EV_TYPE_ITEM_FOCUSED: u32 = 0x9847_50E7;
const EV_TYPE_ITEM_SELECTED: u32 = 0xB841_988C;
const EV_LAUNCH_FOCUSED_CI: u32 = 0xE15D_E0A1; // CI_JOAAT("LaunchFocusedApp")
const EV_LAUNCH_FOCUSED_CS: u32 = 0x9C7D_AD63; // CS_JOAAT("LaunchFocusedApp")
const EV_LIKE_CI: u32 = 0xAA1C_8D48; // CI_JOAAT("LIKE")
const EV_LIKE_CS: u32 = 0x2AE6_3171; // CS_JOAAT("LIKE")
const EV_DISLIKE_CI: u32 = 0xE23D_65CC; // CI_JOAAT("DISLIKE")
const EV_DISLIKE_CS: u32 = 0xBC28_44A5; // CS_JOAAT("DISLIKE")
const EV_EXIT_CI: u32 = 0x728E_4B44;
const EV_EXIT_CS: u32 = 0xBF6F_79CF;
const EV_TEMP_EXIT_CI: u32 = 0xDE4D_21CB;
const EV_TEMP_EXIT_CS: u32 = 0x15CA_731E;

const TRANS_TO_APP_DATING: u32 = 0xC1B3_C5BE; // CI_JOAAT("to_app_dating")
const TRANS_TO_DATING_APP_MATCH: u32 = 0x2540_5B31; // CI_JOAAT("to_dating_app_match")
const TRANS_EXIT_APP: u32 = 0xF3D4_D121; // CI_JOAAT("exit_app")

// Disjoint custom label hash ranges (`0xBEBE_5400..5401` app UI + `0xBEBE_6000..64FF` 256-slot per-profile stride)
pub const TXT_PESTER_APP_NAME: u32 = 0xBEBE_5400;
const TXT_PESTER_BACK: u32 = 0xBEBE_5401;
const TXT_PESTER_NAME_BASE: u32 = 0xBEBE_6000; // +0..255 (WhatUp! / prompt display name)
const TXT_PESTER_CARD_NAME_BASE: u32 = 0xBEBE_6100; // +0..255 ("Valeria, 24")
const TXT_PESTER_OCC_BASE: u32 = 0xBEBE_6200; // +0..255
const TXT_PESTER_BIO_BASE: u32 = 0xBEBE_6300; // +0..255
const TXT_PESTER_MATCHED_BASE: u32 = 0xBEBE_6400; // +0..255

const PAR_TYPE_BOOL: u8 = 0x00;
const PAR_TYPE_INT32: u8 = 0x05;
const PAR_TYPE_STRING: u8 = 0x0B;
const PAR_TYPE_STRUCT: u8 = 0x0C;
const PAR_STR_SUBTYPE_HASH32: u8 = 0x07;
const PAR_STR_SUBTYPE_HASH64: u8 = 0x0E;
const PAR_STRUCT_SUBTYPE_EMBEDDED: u8 = 0x00;

// =================================================================================================
// Runtime State
// =================================================================================================

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PesterView {
    Closed = 0,
    Swiping = 1,
    Matched = 2,
}

static ENABLED: AtomicBool = AtomicBool::new(true);
static UNLOCKED_CACHED: AtomicBool = AtomicBool::new(false);
static REGISTERED: AtomicBool = AtomicBool::new(false);
static REGISTERING: AtomicBool = AtomicBool::new(false);
static LOGGED_REG_FAIL: AtomicBool = AtomicBool::new(false);

static TILE_FOCUSED: AtomicBool = AtomicBool::new(false);
static VIEW_STATE: AtomicU8 = AtomicU8::new(PesterView::Closed as u8);
static ACTIVE_PROFILE_IDX: AtomicI32 = AtomicI32::new(0);
static PENDING_CARD_NOTIFY: AtomicBool = AtomicBool::new(false);
static PENDING_MATCH_NOTIFY: AtomicBool = AtomicBool::new(false);
static PESTER_PROMPT_SHOWN: AtomicBool = AtomicBool::new(false);
static MATCH_OPENED_AT_MS: AtomicU64 = AtomicU64::new(0);
static SWIPE_RETURNED_AT_MS: AtomicU64 = AtomicU64::new(0);
static MSG_INPUT_ARMED: AtomicBool = AtomicBool::new(false);
static LOGGED_REDIRECTS: AtomicU32 = AtomicU32::new(0);
static LOGGED_UNHANDLED: AtomicU32 = AtomicU32::new(0);

// =================================================================================================
// `rage::parStructure` ABI (Identical to Live-Verified `fappages.rs`)
// =================================================================================================

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberSimpleData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    init_value: f64,
}

impl ParMemberSimpleData {
    const fn new(name_hash: u32, par_type: u8, init_value: f64) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type,
            par_subtype: 0,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            init_value,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStringData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    max_len: u32,
}

impl ParMemberStringData {
    const fn new(name_hash: u32, par_subtype: u8, extra_flags: u16) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRING,
            par_subtype,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags,
            max_len: 0,
        }
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct ParMemberStructData {
    extra_attributes: u64,
    extra_data: u64,
    offset: u64,
    name_hash: u32,
    par_type: u8,
    par_subtype: u8,
    flags: u16,
    visit_flags: u16,
    extra_flags: u16,
    structure_ptr: u64,
    _reserved: [u8; 20],
}

impl ParMemberStructData {
    const fn new_embedded(name_hash: u32) -> Self {
        Self {
            extra_attributes: 0,
            extra_data: 0,
            offset: 0,
            name_hash,
            par_type: PAR_TYPE_STRUCT,
            par_subtype: PAR_STRUCT_SUBTYPE_EMBEDDED,
            flags: 0x0001,
            visit_flags: 0xFFFF,
            extra_flags: 0,
            structure_ptr: 0,
            _reserved: [0u8; 20],
        }
    }
}

#[repr(C, packed)]
struct ParStructureStaticData<const N: usize> {
    par_struct: usize,
    blob_ptr: usize,
    struct_name_hash: u32,
    struct_size: u32,
    flags: u16,
    member_offsets: [u32; N],
}

#[repr(C, align(8))]
struct UiDataModelPathBuf {
    span_ptr: usize,
    span_len: usize,
    hashes: [u32; 48],
    count: i32,
    _pad: i32,
}

impl UiDataModelPathBuf {
    fn pair(h0: u32, h1: u32) -> Self {
        let mut hashes = [0u32; 48];
        hashes[0] = h0;
        hashes[1] = h1;
        Self {
            span_ptr: 0,
            span_len: 2,
            hashes,
            count: 2,
            _pad: 0,
        }
    }

    #[inline]
    fn fix_span_ptr(&mut self) {
        self.span_ptr = self.hashes.as_ptr() as usize;
    }
}

#[repr(C, align(8))]
struct PathDataContext {
    vtable: usize,
    refcount: u32,
    _pad: u32,
    path: UiDataModelPathBuf,
}

#[repr(C, align(8))]
struct UiItemDesc {
    _unused: [usize; 3],
    data_context: usize,
    template_hash: u32,
    _pad: u32,
    is_selected: u8,
    _pad2: [u8; 7],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct SharedPtr16 {
    ptr: usize,
    ctrl: usize,
}

struct SyncCell<T>(UnsafeCell<T>);
unsafe impl<T> Sync for SyncCell<T> {}
impl<T> SyncCell<T> {
    const fn new(v: T) -> Self {
        Self(UnsafeCell::new(v))
    }
    #[inline]
    fn get(&self) -> *mut T {
        self.0.get()
    }
}

// --- DataModel C++ structs ---

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct HomeTileData {
    cellphone_app_id: u32,
    is_app_enabled: i32,
    app_tiled_tex_id: u64,
    notification_visible: u8,
    trigger_pulse_anim: u8,
    _pad: [u8; 6],
}

#[repr(C, align(8))]
#[derive(Copy, Clone)]
struct DatingAppData {
    back_prompt_text_label: u32,
    profile_name_text: u32,
    occupation_text: u32,
    bio_text: u32,
    matched_text: u32,
    _pad: u32,
    profile_tiled_tex_id: u64,
    front_profile_tiled_tex_id: u64,
    rear_profile_tiled_tex_id: u64,
}

#[repr(C, align(8))]
struct PesterRootData {
    home_tile: HomeTileData,
    dating: DatingAppData,
    strangers_tile: HomeTileData,
}

// --- Packed `parStructure` member blobs ---

#[repr(C, packed)]
struct HomeTileBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 5],
    m_app_id: ParMemberStringData,
    m_tex_id: ParMemberStringData,
    m_enabled: ParMemberSimpleData,
    m_notif: ParMemberSimpleData,
    m_pulse: ParMemberSimpleData,
}

impl HomeTileBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 5,
            rel_offsets: [
                core::mem::offset_of!(Self, m_app_id) as u16,
                core::mem::offset_of!(Self, m_tex_id) as u16,
                core::mem::offset_of!(Self, m_enabled) as u16,
                core::mem::offset_of!(Self, m_notif) as u16,
                core::mem::offset_of!(Self, m_pulse) as u16,
            ],
            m_app_id: ParMemberStringData::new(HASH_CELLPHONE_APP_ID, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_tex_id: ParMemberStringData::new(HASH_APP_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_enabled: ParMemberSimpleData::new(HASH_IS_APP_ENABLED, PAR_TYPE_INT32, 1.0),
            m_notif: ParMemberSimpleData::new(HASH_NOTIFICATION_VISIBLE, PAR_TYPE_BOOL, 0.0),
            m_pulse: ParMemberSimpleData::new(HASH_TRIGGER_PULSE_ANIM, PAR_TYPE_BOOL, 0.0),
        }
    }
}

#[repr(C, packed)]
struct DatingAppBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 8],
    m_back_prompt: ParMemberStringData,
    m_profile_name: ParMemberStringData,
    m_occupation: ParMemberStringData,
    m_bio: ParMemberStringData,
    m_matched: ParMemberStringData,
    m_profile_tex: ParMemberStringData,
    m_front_tex: ParMemberStringData,
    m_rear_tex: ParMemberStringData,
}

impl DatingAppBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 8,
            rel_offsets: [
                core::mem::offset_of!(Self, m_back_prompt) as u16,
                core::mem::offset_of!(Self, m_profile_name) as u16,
                core::mem::offset_of!(Self, m_occupation) as u16,
                core::mem::offset_of!(Self, m_bio) as u16,
                core::mem::offset_of!(Self, m_matched) as u16,
                core::mem::offset_of!(Self, m_profile_tex) as u16,
                core::mem::offset_of!(Self, m_front_tex) as u16,
                core::mem::offset_of!(Self, m_rear_tex) as u16,
            ],
            m_back_prompt: ParMemberStringData::new(HASH_BACK_PROMPT_TEXT_LABEL, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_profile_name: ParMemberStringData::new(HASH_PROFILE_NAME_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_occupation: ParMemberStringData::new(HASH_OCCUPATION_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_bio: ParMemberStringData::new(HASH_BIO_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_matched: ParMemberStringData::new(HASH_MATCHED_TEXT, PAR_STR_SUBTYPE_HASH32, 0x0000),
            m_profile_tex: ParMemberStringData::new(HASH_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_front_tex: ParMemberStringData::new(HASH_FRONT_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
            m_rear_tex: ParMemberStringData::new(HASH_REAR_PROFILE_TILED_TEX_ID, PAR_STR_SUBTYPE_HASH64, 0x0002),
        }
    }
}

#[repr(C, packed)]
struct PesterRootBlob {
    blob_flags: u8,
    member_count: u16,
    rel_offsets: [u16; 3],
    m_home_tile: ParMemberStructData,
    m_dating: ParMemberStructData,
    m_strangers_tile: ParMemberStructData,
}

impl PesterRootBlob {
    const fn new() -> Self {
        Self {
            blob_flags: 0,
            member_count: 3,
            rel_offsets: [
                core::mem::offset_of!(Self, m_home_tile) as u16,
                core::mem::offset_of!(Self, m_dating) as u16,
                core::mem::offset_of!(Self, m_strangers_tile) as u16,
            ],
            m_home_tile: ParMemberStructData::new_embedded(HASH_FIELD_PESTER_TILE),
            m_dating: ParMemberStructData::new_embedded(HASH_FIELD_DATING),
            m_strangers_tile: ParMemberStructData::new_embedded(HASH_FIELD_STRANGERS_TILE),
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<ParMemberSimpleData>() == 44);
    assert!(core::mem::size_of::<ParMemberStringData>() == 40);
    assert!(core::mem::size_of::<ParMemberStructData>() == 64);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, hashes) == 0x10);
    assert!(core::mem::offset_of!(UiDataModelPathBuf, count) == 0xD0);
    assert!(core::mem::offset_of!(PathDataContext, path) == 0x10);
    assert!(core::mem::offset_of!(UiItemDesc, data_context) == 0x18);
    assert!(core::mem::offset_of!(UiItemDesc, template_hash) == 0x20);
};

// --- Static instances ---

static ROOT_DATA: SyncCell<PesterRootData> = SyncCell::new(PesterRootData {
    home_tile: HomeTileData {
        cellphone_app_id: PESTER_APP_ID,
        is_app_enabled: 1,
        app_tiled_tex_id: TEX_APP_ICON_DATING,
        notification_visible: 1,
        trigger_pulse_anim: 0,
        _pad: [0; 6],
    },
    dating: DatingAppData {
        back_prompt_text_label: TXT_PESTER_BACK,
        profile_name_text: TXT_PESTER_CARD_NAME_BASE,
        occupation_text: TXT_PESTER_OCC_BASE,
        bio_text: TXT_PESTER_BIO_BASE,
        matched_text: TXT_PESTER_MATCHED_BASE,
        _pad: 0,
        profile_tiled_tex_id: PHOTO_VALERIA,
        front_profile_tiled_tex_id: PHOTO_VALERIA,
        rear_profile_tiled_tex_id: TEX_CONTACT_JASON,
    },
    strangers_tile: HomeTileData {
        cellphone_app_id: STRANGERS_APP_ID,
        is_app_enabled: 1,
        app_tiled_tex_id: TEX_APP_ICON_STRANGERS,
        notification_visible: 0,
        trigger_pulse_anim: 0,
        _pad: [0; 6],
    },
});

static HOME_TILE_BLOB: SyncCell<HomeTileBlob> = SyncCell::new(HomeTileBlob::new());
static DATING_APP_BLOB: SyncCell<DatingAppBlob> = SyncCell::new(DatingAppBlob::new());
static ROOT_BLOB: SyncCell<PesterRootBlob> = SyncCell::new(PesterRootBlob::new());

static HOME_TILE_STATIC: SyncCell<ParStructureStaticData<5>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_PESTER_TILE,
    struct_size: core::mem::size_of::<HomeTileData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(HomeTileData, cellphone_app_id) as u32,
        core::mem::offset_of!(HomeTileData, app_tiled_tex_id) as u32,
        core::mem::offset_of!(HomeTileData, is_app_enabled) as u32,
        core::mem::offset_of!(HomeTileData, notification_visible) as u32,
        core::mem::offset_of!(HomeTileData, trigger_pulse_anim) as u32,
    ],
});

static DATING_APP_STATIC: SyncCell<ParStructureStaticData<8>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_STRUCT_PESTER_DATING,
    struct_size: core::mem::size_of::<DatingAppData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(DatingAppData, back_prompt_text_label) as u32,
        core::mem::offset_of!(DatingAppData, profile_name_text) as u32,
        core::mem::offset_of!(DatingAppData, occupation_text) as u32,
        core::mem::offset_of!(DatingAppData, bio_text) as u32,
        core::mem::offset_of!(DatingAppData, matched_text) as u32,
        core::mem::offset_of!(DatingAppData, profile_tiled_tex_id) as u32,
        core::mem::offset_of!(DatingAppData, front_profile_tiled_tex_id) as u32,
        core::mem::offset_of!(DatingAppData, rear_profile_tiled_tex_id) as u32,
    ],
});

static ROOT_STATIC: SyncCell<ParStructureStaticData<3>> = SyncCell::new(ParStructureStaticData {
    par_struct: 0,
    blob_ptr: 0,
    struct_name_hash: HASH_ROOT_PESTER,
    struct_size: core::mem::size_of::<PesterRootData>() as u32,
    flags: 0x0180,
    member_offsets: [
        core::mem::offset_of!(PesterRootData, home_tile) as u32,
        core::mem::offset_of!(PesterRootData, dating) as u32,
        core::mem::offset_of!(PesterRootData, strangers_tile) as u32,
    ],
});

static OWN_ROOT_SP: SyncCell<SharedPtr16> = SyncCell::new(SharedPtr16 { ptr: 0, ctrl: 0 });

// =================================================================================================
// Public Lifecycle & Labels
// =================================================================================================

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Release);
    if !on {
        close_pester_state();
    }
}

#[inline]
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Acquire) && crate::is_enabled()
}

#[inline]
pub fn should_expose_pester() -> bool {
    is_enabled() && UNLOCKED_CACHED.load(Ordering::Acquire)
}

#[inline]
pub fn clear_tile_focus() {
    TILE_FOCUSED.store(false, Ordering::Release);
}

#[inline]
pub fn is_open() -> bool {
    VIEW_STATE.load(Ordering::Acquire) != PesterView::Closed as u8
}

#[inline]
pub fn wants_match_message_prompt() -> bool {
    VIEW_STATE.load(Ordering::Acquire) == PesterView::Matched as u8 && is_cellphone_active()
}

#[inline]
pub fn has_prompt_work() -> bool {
    wants_match_message_prompt() || PESTER_PROMPT_SHOWN.load(Ordering::Acquire)
}

pub fn active_match_prompt_label() -> Option<String> {
    if !wants_match_message_prompt() {
        return None;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    let p = &list[idx];
    Some(format!("在 WhatUp! 给{}发消息", p.display_name))
}

pub fn is_strangers_deck_open() -> bool {
    crate::strangers::enabled() && !is_lucia_mode() && STRANGERS_MODE.load(Ordering::Acquire)
        && VIEW_STATE.load(Ordering::Acquire) == PesterView::Swiping as u8
        && is_cellphone_active()
}

/// Y / Delete on a stranger's card: the first press asks, the second one removes her.
pub fn on_remove_pressed(now_ms: u64) {
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    if list[idx].model_key == 0 {
        return;
    }
    // Second press within 4 s on the same card removes her; then it starts over, so one
    // confirmation never removes more than one person.
    let armed = REMOVE_ARMED_MS.swap(now_ms, Ordering::AcqRel);
    let armed_card = REMOVE_ARMED_CARD.swap(idx, Ordering::AcqRel);
    if armed == 0 || now_ms.saturating_sub(armed) > 4_000 || armed_card != idx || now_ms.saturating_sub(armed) < 250 {
        if armed != 0 && now_ms.saturating_sub(armed) < 250 && armed_card == idx {
            REMOVE_ARMED_MS.store(armed, Ordering::Release); // key repeat: ignore
            return;
        }
        let text = format!("再按一次即可移除{}。", list[idx].display_name);
        crate::undress::request_toast("陌生人", &text, 3.5);
        return;
    }
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    crate::strangers::forget(list[idx].portrait_tex_id);
    load_profile_into_card(idx.min(active_profiles().len() - 1));
}

/// Runs safely on the game's script thread under `RVA_NATIVES_LOCK` (`undress.rs::hook_unlock`) to
/// show/hide the native `"Message <Name> on WhatUp!"` `CUiPrompt` on `SCRN_App_Dating_Match`.
pub fn pump_prompt_script_thread_locked() {
    if let Some(lbl) = active_match_prompt_label() {
        crate::prompt::set_phone_book_prompt(Some(&lbl));
        PESTER_PROMPT_SHOWN.store(true, Ordering::Release);
    } else if PESTER_PROMPT_SHOWN.swap(false, Ordering::AcqRel) {
        if !crate::fappages::wants_book_prompt() {
            crate::prompt::set_phone_book_prompt(None);
        }
    }
}

/// Release-armed latch for messaging a match on `SCRN_App_Dating_Match` (KB+M & Controller).
pub fn step_match_message_input(now_ms: u64, any_held: bool, any_pressed: bool, prompt_triggered: bool) -> bool {
    if !wants_match_message_prompt() {
        MSG_INPUT_ARMED.store(false, Ordering::Release);
        return false;
    }
    let opened_at = MATCH_OPENED_AT_MS.load(Ordering::Acquire);
    if now_ms.saturating_sub(opened_at) < 260 {
        return false;
    }
    if !MSG_INPUT_ARMED.load(Ordering::Acquire) {
        if !any_held {
            MSG_INPUT_ARMED.store(true, Ordering::Release);
        }
        return false;
    }
    if any_pressed || prompt_triggered {
        MSG_INPUT_ARMED.store(false, Ordering::Release);
        return true;
    }
    false
}

fn sync_roster_for_protagonist(is_lucia: bool) {
    LUCIA_MODE.store(is_lucia, Ordering::Release);
    STRANGERS_MODE.store(false, Ordering::Release);
    ACTIVE_PROFILE_IDX.store(0, Ordering::Release);
    register_profile_labels(if is_lucia { &PESTER_MALE_PROFILES[..] } else { &PESTER_PROFILES[..] });
    load_profile_into_card(0);
}

pub fn register_profile_labels(list: &[PesterProfile]) {
    for (i, p) in list.iter().enumerate() {
        let idx = p.label_row(i);
        bbc_mods::pause_entries::set_label(TXT_PESTER_NAME_BASE + idx, Some(p.display_name_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_CARD_NAME_BASE + idx, Some(p.card_name_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_OCC_BASE + idx, Some(p.occupation_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_BIO_BASE + idx, Some(p.bio_cstr));
        bbc_mods::pause_entries::set_label(TXT_PESTER_MATCHED_BASE + idx, Some(p.matched_cstr));
    }
}

/// Registers all static Pester profile labels via `bbc_mods::pause_entries`.
pub fn register_labels() {
    bbc_mods::pause_entries::set_label(TXT_PESTER_APP_NAME, Some(c"Pester 交友"));
    bbc_mods::pause_entries::set_label(TXT_STRANGERS_APP_NAME, Some(c"陌生人"));
    bbc_mods::pause_entries::set_label(TXT_PESTER_BACK, Some(c"返回"));
    sync_roster_for_protagonist(is_lucia_mode());
}

fn close_pester_state() {
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    let was_open = VIEW_STATE.swap(PesterView::Closed as u8, Ordering::AcqRel) != PesterView::Closed as u8;
    PENDING_CARD_NOTIFY.store(false, Ordering::Release);
    PENDING_MATCH_NOTIFY.store(false, Ordering::Release);
    MSG_INPUT_ARMED.store(false, Ordering::Release);
    if was_open {
        tracing::info!("intimacy/pester: closed Pester app cleanly");
    }
}

// =================================================================================================
// DataModel Registration (Runs Once on the Xbox title UI Thread)
// =================================================================================================

fn get_ui_datamodel_mgr(b: usize) -> Option<usize> {
    let mgr = unsafe { rd::<usize>(b + RVA_UI_DATAMODEL_MGR_PTR)? };
    if !is_valid_ptr(mgr) {
        return None;
    }
    if unsafe { rd::<u8>(mgr + 0x82B10) } != Some(1) {
        return None;
    }
    Some(mgr)
}

unsafe fn register_par_structure<const N: usize>(
    b: usize,
    static_data: *mut ParStructureStaticData<N>,
    blob_ptr: *mut u8,
    rw_attr_ptr: usize,
) -> Option<usize> {
    unsafe {
        let count = core::ptr::read_unaligned(blob_ptr.add(1) as *const u16) as usize;
        debug_assert_eq!(count, N);
        for i in 0..count {
            let rel_off = core::ptr::read_unaligned(blob_ptr.add(3 + i * 2) as *const u16) as usize;
            core::ptr::write_unaligned(blob_ptr.add(rel_off) as *mut u64, rw_attr_ptr as u64);
        }
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*static_data).blob_ptr), blob_ptr as usize);
    }
    let register_static: unsafe extern "win64" fn(usize, usize) -> usize =
        unsafe { core::mem::transmute(b + RVA_PAR_REGISTER_STATIC) };
    let par_struct = unsafe { register_static(static_data as usize, 0) };
    is_valid_ptr(par_struct).then_some(par_struct)
}

unsafe fn bind_and_register_node(
    b: usize,
    ui_mgr: usize,
    root_hash: u32,
    par_struct: usize,
    cpp_struct: usize,
    own_slot: *mut SharedPtr16,
) -> bool {
    let create_node: unsafe extern "win64" fn(*mut SharedPtr16, *const u32) =
        unsafe { core::mem::transmute(b + RVA_CREATE_PAR_DATAMODEL_NODE) };
    let mut sp = SharedPtr16::default();
    let hash_val = root_hash;
    unsafe { create_node(&mut sp, &hash_val) };
    if !is_valid_ptr(sp.ptr) || !is_valid_ptr(sp.ctrl) {
        return false;
    }

    let bind_node: unsafe extern "win64" fn(usize, usize, usize, u32) =
        unsafe { core::mem::transmute(b + RVA_PAR_DATAMODEL_BIND) };
    unsafe { bind_node(sp.ptr, cpp_struct, par_struct, 0) };
    unsafe { *own_slot = sp };

    let strong_ref = unsafe { &*((sp.ctrl + 8) as *const AtomicI32) };
    strong_ref.fetch_add(1, Ordering::AcqRel);
    let mut sp_iface = SharedPtr16 {
        ptr: sp.ptr + 8,
        ctrl: sp.ctrl,
    };
    let register_root: unsafe extern "win64" fn(usize, *mut SharedPtr16) =
        unsafe { core::mem::transmute(b + RVA_UI_DATAMODEL_REGISTER_ROOT) };
    unsafe { register_root(ui_mgr, &mut sp_iface) };
    true
}

pub fn ensure_registered_ui_thread() -> bool {
    if REGISTERED.load(Ordering::Acquire) {
        return true;
    }
    let b = base();
    if b == 0 {
        return false;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return false;
    };
    let Some(par_mgr) = (unsafe { rd::<usize>(b + RVA_PAR_MANAGER_PTR) }) else {
        return false;
    };
    if !is_valid_ptr(par_mgr) {
        return false;
    }
    let rw_attr_ptr = b + RVA_PAR_ATTR_BINDING_RW;
    if unsafe { rd::<usize>(rw_attr_ptr) } != Some(b + RVA_PAR_ATTR_BINDING_RW_VTABLE) {
        if !LOGGED_REG_FAIL.swap(true, Ordering::Relaxed) {
            tracing::warn!("intimacy/pester: rw_attr vtable mismatch — aborting registration");
        }
        return false;
    }
    if REGISTERING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return REGISTERED.load(Ordering::Acquire);
    }

    let ok = unsafe {
        let Some(tile_ps) =
            register_par_structure(b, HOME_TILE_STATIC.get(), HOME_TILE_BLOB.get() as *mut u8, rw_attr_ptr)
        else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };
        let Some(dating_ps) = register_par_structure(
            b,
            DATING_APP_STATIC.get(),
            DATING_APP_BLOB.get() as *mut u8,
            rw_attr_ptr,
        ) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        let rb = ROOT_BLOB.get();
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_home_tile.structure_ptr), tile_ps as u64);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_dating.structure_ptr), dating_ps as u64);
        core::ptr::write_unaligned(core::ptr::addr_of_mut!((*rb).m_strangers_tile.structure_ptr), tile_ps as u64);

        let Some(root_ps) = register_par_structure(b, ROOT_STATIC.get(), rb as *mut u8, rw_attr_ptr) else {
            REGISTERING.store(false, Ordering::Release);
            return false;
        };

        bind_and_register_node(
            b,
            ui_mgr,
            HASH_ROOT_PESTER,
            root_ps,
            ROOT_DATA.get() as usize,
            OWN_ROOT_SP.get(),
        )
    };

    if ok {
        REGISTERED.store(true, Ordering::Release);
        tracing::info!("intimacy/pester: registered PesterRoot + UiDatingApp ({PROFILE_COUNT} Vice City profiles)");
    } else {
        tracing::warn!("intimacy/pester: failed to register PesterRoot DataModel");
    }
    REGISTERING.store(false, Ordering::Release);
    ok
}

fn notify_datamodel_property(path: &[u32]) {
    let b = base();
    if b == 0 || path.is_empty() {
        return;
    }
    let Some(ui_mgr) = get_ui_datamodel_mgr(b) else {
        return;
    };
    let mut pair = [0u32; 2];
    unsafe {
        let build_path: unsafe extern "win64" fn(*mut [u32; 2], *const u32, usize) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_BUILD_PATH);
        build_path(&mut pair, path.as_ptr(), path.len());
        let notify: unsafe extern "win64" fn(usize, *const [u32; 2]) =
            core::mem::transmute(b + RVA_UI_DATAMODEL_NOTIFY_PROP);
        notify(ui_mgr, &pair);
    }
}

// =================================================================================================
// Native Hooks Called Cleanly From `phone.rs`
// =================================================================================================

/// Injects our native Pester `app_tile` onto Jason's smartphone home screen (alongside Fappages!).
pub unsafe fn inject_homescreen_tile(b: usize, creator: usize, container: usize) {
    TILE_FOCUSED.store(false, Ordering::Release);
    if !should_expose_pester() || !ensure_registered_ui_thread() {
        return;
    }
    unsafe { inject_tile(b, creator, container, HASH_FIELD_PESTER_TILE) };
    if !is_lucia_mode() && crate::strangers::enabled() {
        unsafe { inject_tile(b, creator, container, HASH_FIELD_STRANGERS_TILE) };
    }
}

unsafe fn inject_tile(b: usize, creator: usize, container: usize, field: u32) {
    let count_before = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
    let mut ctx = PathDataContext {
        vtable: b + RVA_UI_PATH_DATA_CONTEXT_VTABLE,
        refcount: 1,
        _pad: 0,
        path: UiDataModelPathBuf::pair(HASH_ROOT_PESTER, field),
    };
    ctx.path.fix_span_ptr();
    let desc = UiItemDesc {
        _unused: [0; 3],
        data_context: (&ctx as *const PathDataContext) as usize,
        template_hash: 0, // DefaultType = phone/app_homescreen/controls/app_tile
        _pad: 0,
        is_selected: 0,
        _pad2: [0; 7],
    };
    let create_item: unsafe extern "win64" fn(usize, usize, *const UiItemDesc, u32) =
        unsafe { core::mem::transmute(b + RVA_UI_ITEM_CREATOR_CREATE_ITEM) };
    unsafe { create_item(creator, container, &desc, count_before) };
    let count_after = unsafe { rd::<u32>(container + 0x16C).unwrap_or(0) };
    tracing::info!("intimacy/pester: injected native home screen tile {field:#010x} (count {count_before} -> {count_after})");
}

#[inline]
fn is_pester_dating_prop(prop_hash: u32) -> bool {
    matches!(
        prop_hash,
        HASH_BACK_PROMPT_TEXT_LABEL
            | HASH_PROFILE_NAME_TEXT
            | HASH_OCCUPATION_TEXT
            | HASH_BIO_TEXT
            | HASH_MATCHED_TEXT
            | HASH_PROFILE_TILED_TEX_ID
            | HASH_FRONT_PROFILE_TILED_TEX_ID
            | HASH_REAR_PROFILE_TILED_TEX_ID
    )
}

/// Called from `phone.rs::hook_ui_datamodel_path_canonicalize`.
/// While Pester is open (`VIEW_STATE != Closed`), redirects `UiDatingApp.<prop>` to
/// `[PesterRoot, _dating, <prop>]` symmetrically for link & unlink.
pub unsafe fn maybe_redirect_dating_path(path_ptr: usize) -> bool {
    if !is_open() || !should_expose_pester() || !is_valid_ptr(path_ptr) {
        return false;
    }
    let Some(span_ptr) = (unsafe { rd::<usize>(path_ptr) }) else {
        return false;
    };
    let Some(span_len) = (unsafe { rd::<usize>(path_ptr + 0x08) }) else {
        return false;
    };
    if span_len != 2 || !is_valid_ptr(span_ptr) {
        return false;
    }
    let Some(h0) = (unsafe { rd::<u32>(span_ptr) }) else {
        return false;
    };
    if h0 != HASH_UI_DATING_APP {
        return false;
    }
    let Some(h1) = (unsafe { rd::<u32>(span_ptr + 4) }) else {
        return false;
    };
    if !is_pester_dating_prop(h1) || !ensure_registered_ui_thread() {
        return false;
    }

    unsafe {
        let hashes_ptr = (path_ptr + 0x10) as *mut u32;
        core::ptr::write(hashes_ptr.add(0), HASH_ROOT_PESTER);
        core::ptr::write(hashes_ptr.add(1), HASH_FIELD_DATING);
        core::ptr::write(hashes_ptr.add(2), h1);
        core::ptr::write(path_ptr as *mut usize, hashes_ptr as usize);
        core::ptr::write((path_ptr + 0x08) as *mut usize, 3usize);
        core::ptr::write((path_ptr + 0xD0) as *mut i32, 3i32);
    }

    if LOGGED_REDIRECTS.load(Ordering::Relaxed) < 32 {
        LOGGED_REDIRECTS.fetch_add(1, Ordering::Relaxed);
        tracing::info!("intimacy/pester: routed UiDatingApp.{h1:#010x} -> PesterRoot._dating.{h1:#010x}");
    }
    true
}

fn load_profile_into_card(idx: usize) {
    let list = active_profiles();
    let idx = idx % list.len();
    let p = &list[idx];
    let rear_tex = if is_lucia_mode() { TEX_CONTACT_LUCIA } else { TEX_CONTACT_JASON };
    if let Some(slot) = crate::strangers::slot_of_tex(p.portrait_tex_id) {
        if let Some(detail) = crate::strangers::details(slot) {
            bbc_mods::pause_entries::set_dynamic_label(TXT_PESTER_BIO_BASE + p.label_row(idx), Some(&detail));
        }
    }
    ACTIVE_PROFILE_IDX.store(idx as i32, Ordering::Release);
    unsafe {
        let root = &mut *ROOT_DATA.get();
        root.dating.back_prompt_text_label = TXT_PESTER_BACK;
        let row = p.label_row(idx);
        root.dating.profile_name_text = TXT_PESTER_CARD_NAME_BASE + row;
        root.dating.occupation_text = TXT_PESTER_OCC_BASE + row;
        root.dating.bio_text = TXT_PESTER_BIO_BASE + row;
        root.dating.matched_text = TXT_PESTER_MATCHED_BASE + row;
        root.dating.profile_tiled_tex_id = p.portrait_tex_id;
        root.dating.front_profile_tiled_tex_id = p.portrait_tex_id;
        root.dating.rear_profile_tiled_tex_id = rear_tex;
    }
    REMOVE_ARMED_MS.store(0, Ordering::Release);
    PENDING_CARD_NOTIFY.store(true, Ordering::Release);
}

#[inline]
fn is_exit_event_hash(h: u32) -> bool {
    matches!(h, EV_EXIT_CI | EV_EXIT_CS | EV_TEMP_EXIT_CI | EV_TEMP_EXIT_CS)
}

#[inline]
fn is_like_event_hash(h: u32) -> bool {
    matches!(h, EV_LIKE_CI | EV_LIKE_CS)
}

#[inline]
fn is_dislike_event_hash(h: u32) -> bool {
    matches!(h, EV_DISLIKE_CI | EV_DISLIKE_CS)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SwipeAction {
    Ignore,
    Like,
    Dislike,
    Exit,
}

#[inline]
pub fn is_own_app(app_id: u32) -> bool {
    app_id == PESTER_APP_ID || (app_id == STRANGERS_APP_ID && !is_lucia_mode() && crate::strangers::enabled())
}

/// Pester goes down its list; Strangers goes from the newest person back to the oldest.
fn next_card(cur: usize, len: usize) -> usize {
    let step = if STRANGERS_MODE.load(Ordering::Acquire) { len - 1 } else { 1 };
    (cur + step) % len
}

/// Pure classifier for `app_dating_main` (`PesterView::Swiping`) events (unit-tested offline).
fn classify_swipe_event(event_hash: u32, hash_param: u32) -> SwipeAction {
    if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
        return SwipeAction::Exit;
    }
    if is_like_event_hash(hash_param) || is_like_event_hash(event_hash) {
        return SwipeAction::Like;
    }
    if is_dislike_event_hash(hash_param) || is_dislike_event_hash(event_hash) {
        return SwipeAction::Dislike;
    }
    SwipeAction::Ignore
}

/// Handles `CELLPHONE` channel `UIScriptEvent`s for Pester home tile, swipe deck, and match screen.
/// Returns `true` if the event was consumed by Pester (caller should NOT pass it to vanilla).
pub fn handle_cellphone_event(event_hash: u32, hash_param: u32) -> bool {
    if !should_expose_pester() {
        return false;
    }

    let view = VIEW_STATE.load(Ordering::Acquire);

    // 1. Home screen focus & launch for our Pester tile (`PESTER_APP_ID`)
    if view == PesterView::Closed as u8 {
        if event_hash == EV_TYPE_ITEM_FOCUSED {
            if is_own_app(hash_param) {
                let strangers = hash_param == STRANGERS_APP_ID;
                crate::fappages::clear_tile_focus();
                STRANGERS_TILE_FOCUSED.store(strangers, Ordering::Release);
                TILE_FOCUSED.store(true, Ordering::Release);
                crate::fappages::set_custom_home_banner(Some(if strangers {
                    TXT_STRANGERS_APP_NAME
                } else {
                    TXT_PESTER_APP_NAME
                }));
                tracing::info!("intimacy/pester: home screen tile focused (Pester) -> refreshing native app name banner");
                return true;
            } else if TILE_FOCUSED.swap(false, Ordering::AcqRel) {
                // Only clear banner if focus did not jump directly to Fappages (Fappages will set its own banner).
                if hash_param != crate::fappages::FAPPAGES_APP_ID {
                    crate::fappages::set_custom_home_banner(None);
                }
            }
            return false;
        }
        let is_launch = hash_param == EV_LAUNCH_FOCUSED_CI
            || hash_param == EV_LAUNCH_FOCUSED_CS
            || event_hash == EV_LAUNCH_FOCUSED_CI
            || event_hash == EV_LAUNCH_FOCUSED_CS;
        let is_direct_click = event_hash == EV_TYPE_ITEM_SELECTED && is_own_app(hash_param);
        if (is_launch && TILE_FOCUSED.load(Ordering::Acquire)) || is_direct_click {
            if ensure_registered_ui_thread() {
                TILE_FOCUSED.store(false, Ordering::Release);
                crate::fappages::set_custom_home_banner(None);
                let strangers = !is_lucia_mode()
                    && if is_direct_click {
                        hash_param == STRANGERS_APP_ID
                    } else {
                        STRANGERS_TILE_FOCUSED.load(Ordering::Acquire)
                    };
                let switched = STRANGERS_MODE.swap(strangers, Ordering::AcqRel) != strangers;
                let list = active_profiles();
                let cur = if strangers {
                    list.len() - 1 // newest first
                } else if switched {
                    0
                } else {
                    ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize
                };
                load_profile_into_card(cur);
                VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
                let ok = request_cellphone_transition(TRANS_TO_APP_DATING);
                tracing::info!(
                    "intimacy/pester: launched Pester dating app on profile #{cur} '{}' via to_app_dating (ok={ok})",
                    list[cur].display_name
                );
                return true;
            }
        }
        return false;
    }

    // 2. Inside Pester Swipe Deck (`app_dating_main`)
    if view == PesterView::Swiping as u8 {
        let list = active_profiles();
        let cur = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
        match classify_swipe_event(event_hash, hash_param) {
            SwipeAction::Dislike => {
                let next = next_card(cur, list.len());
                load_profile_into_card(next);
                tracing::info!(
                    "intimacy/pester: DISLIKE '{}' -> showing profile #{next} '{}'",
                    list[cur].display_name,
                    list[next].display_name
                );
                return true;
            }
            SwipeAction::Like => {
                let now = crate::now_ms();
                if now.saturating_sub(SWIPE_RETURNED_AT_MS.load(Ordering::Acquire)) < 250 {
                    return true;
                }
                if list[cur].model_key == 0 {
                    return true; // "nobody yet" card
                }
                load_profile_into_card(cur);
                PENDING_MATCH_NOTIFY.store(true, Ordering::Release);
                MATCH_OPENED_AT_MS.store(now, Ordering::Release);
                MSG_INPUT_ARMED.store(false, Ordering::Release);
                VIEW_STATE.store(PesterView::Matched as u8, Ordering::Release);
                let ok = request_cellphone_transition(TRANS_TO_DATING_APP_MATCH);
                tracing::info!(
                    "intimacy/pester: IT'S A MATCH with #{cur} '{}' -> to_dating_app_match (ok={ok})",
                    list[cur].display_name
                );
                return true;
            }
            SwipeAction::Exit => {
                close_pester_state();
                let ok = request_cellphone_transition(TRANS_EXIT_APP);
                tracing::info!("intimacy/pester: exited Pester swipe deck -> exit_app (ok={ok})");
                return true;
            }
            SwipeAction::Ignore => {
                if LOGGED_UNHANDLED.fetch_add(1, Ordering::Relaxed) < 24 {
                    tracing::info!(
                        "intimacy/pester: swiping unhandled event ev={event_hash:#010x} param={hash_param:#010x}"
                    );
                }
                return false;
            }
        }
    }

    // 3. Inside Pester Match Screen (`app_dating_match`)
    if view == PesterView::Matched as u8 {
        if is_exit_event_hash(hash_param) || is_exit_event_hash(event_hash) {
            MSG_INPUT_ARMED.store(false, Ordering::Release);
            SWIPE_RETURNED_AT_MS.store(crate::now_ms(), Ordering::Release);
            let list = active_profiles();
            let cur = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
            let next = next_card(cur, list.len());
            load_profile_into_card(next);
            VIEW_STATE.store(PesterView::Swiping as u8, Ordering::Release);
            // Verified in `d24831fcada6f813.zmt`: `app_dating_match`'s LinkMap maps `to_dating_app_match` -> `^` (`app_dating_main`).
            let ok = request_cellphone_transition(TRANS_TO_DATING_APP_MATCH);
            tracing::info!(
                "intimacy/pester: back from match screen -> returning to swipe deck on #{next} '{}' (ok={ok})",
                list[next].display_name
            );
            return true;
        }
        return false;
    }

    false
}

/// Called from `lib.rs::tick_frame` when the player activates `"Message <Name> on WhatUp!"`
/// on `SCRN_App_Dating_Match`. Closes Pester cleanly and opens their free WhatUp! chatroom!
pub fn on_match_message_triggered() {
    if VIEW_STATE.load(Ordering::Acquire) != PesterView::Matched as u8 {
        return;
    }
    let list = active_profiles();
    let idx = ACTIVE_PROFILE_IDX.load(Ordering::Acquire).clamp(0, (list.len() - 1) as i32) as usize;
    close_pester_state();
    crate::phone::open_pester_match_chat(idx);
    tracing::info!(
        "intimacy/pester: 'Message on WhatUp!' triggered for match #{idx} '{}' -> opening native WhatUp! chat",
        list[idx].display_name
    );
}

/// Per-frame main-thread tick (called right after `fappages::tick()`).
pub fn tick() {
    if !is_enabled() {
        UNLOCKED_CACHED.store(false, Ordering::Release);
        close_pester_state();
        return;
    }

    let player_ped = local_player_ped().filter(|&p| is_ped_live(p));
    let protag = player_ped.and_then(|_| active_protagonist());
    let unlocked = protag.is_some() && !is_on_mission();
    if let Some(p) = protag {
        let want_lucia = p == ActiveProtagonist::Lucia;
        if want_lucia != LUCIA_MODE.load(Ordering::Acquire) {
            close_pester_state();
            sync_roster_for_protagonist(want_lucia);
            tracing::info!(
                "intimacy/pester: switched active roster -> {} ({} profiles)",
                if want_lucia { "Lucia (Men)" } else { "Jason (Women)" },
                active_profiles().len(),
            );
        }
    }
    let prev = UNLOCKED_CACHED.swap(unlocked, Ordering::AcqRel);
    if unlocked != prev {
        tracing::info!("intimacy/pester: gate state -> unlocked={unlocked}");
    }
    if !unlocked {
        TILE_FOCUSED.store(false, Ordering::Release);
        close_pester_state();
        return;
    }

    if !is_cellphone_active() {
        if TILE_FOCUSED.swap(false, Ordering::AcqRel) {
            crate::fappages::set_custom_home_banner(None);
        }
        if is_open() {
            close_pester_state();
        }
    }

    if PENDING_CARD_NOTIFY.swap(false, Ordering::AcqRel) && is_open() {
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_PROFILE_NAME_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_OCCUPATION_TEXT]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_BIO_TEXT]);
    }
    if PENDING_MATCH_NOTIFY.swap(false, Ordering::AcqRel) && is_open() {
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_FRONT_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_REAR_PROFILE_TILED_TEX_ID]);
        notify_datamodel_property(&[HASH_ROOT_PESTER, HASH_FIELD_DATING, HASH_MATCHED_TEXT]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joaat_cs(s: &str) -> u32 {
        let mut h = 0u32;
        for &b in s.as_bytes() {
            h = h.wrapping_add(b as u32);
            h = h.wrapping_add(h << 10);
            h ^= h >> 6;
        }
        h = h.wrapping_add(h << 3);
        h ^= h >> 11;
        h = h.wrapping_add(h << 15);
        h
    }

    fn joaat_ci(s: &str) -> u32 {
        joaat_cs(&s.to_ascii_lowercase())
    }

    #[test]
    fn pester_datamodel_and_transition_hashes_match_verified_game_strings() {
        assert_eq!(HASH_UI_DATING_APP, joaat_cs("UiDatingApp"));
        assert_eq!(HASH_BACK_PROMPT_TEXT_LABEL, joaat_cs("_backPromptTextLabel"));
        assert_eq!(HASH_PROFILE_NAME_TEXT, joaat_cs("_profileNameText"));
        assert_eq!(HASH_OCCUPATION_TEXT, joaat_cs("_occupationText"));
        assert_eq!(HASH_BIO_TEXT, joaat_cs("_bioText"));
        assert_eq!(HASH_MATCHED_TEXT, joaat_cs("_matchedText"));
        assert_eq!(HASH_PROFILE_TILED_TEX_ID, joaat_cs("_profileTiledTextureId"));
        assert_eq!(HASH_FRONT_PROFILE_TILED_TEX_ID, joaat_cs("_frontProfileTiledTextureId"));
        assert_eq!(HASH_REAR_PROFILE_TILED_TEX_ID, joaat_cs("_rearProfileTiledTextureId"));
        assert_eq!(HASH_ROOT_PESTER, joaat_cs("PesterRoot"));
        assert_eq!(HASH_STRUCT_PESTER_TILE, joaat_cs("PesterHomeTile"));
        assert_eq!(HASH_STRUCT_PESTER_DATING, joaat_cs("PesterDatingApp"));
        assert_eq!(HASH_FIELD_PESTER_TILE, joaat_cs("_pesterTile"));
        assert_eq!(HASH_FIELD_DATING, joaat_cs("_dating"));
        assert_eq!(PESTER_APP_ID, joaat_ci("PESTER"));
        assert_eq!(STRANGERS_APP_ID, joaat_ci("STRANGERS"));
        assert_eq!(HASH_FIELD_STRANGERS_TILE, joaat_cs("_strangersTile"));
        assert_eq!(TRANS_TO_APP_DATING, joaat_ci("to_app_dating"));
        assert_eq!(TRANS_TO_DATING_APP_MATCH, joaat_ci("to_dating_app_match"));
        assert_eq!(TRANS_EXIT_APP, joaat_ci("exit_app"));
        assert_eq!(EV_LIKE_CI, joaat_ci("LIKE"));
        assert_eq!(EV_LIKE_CS, joaat_cs("LIKE"));
        assert_eq!(EV_DISLIKE_CI, joaat_ci("DISLIKE"));
        assert_eq!(EV_DISLIKE_CS, joaat_cs("DISLIKE"));
        assert_ne!(PESTER_APP_ID, crate::fappages::FAPPAGES_APP_ID);
    }

    #[test]
    fn swipe_classifier_handles_like_dislike_and_exit_cleanly() {
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_LIKE_CI), SwipeAction::Like);
        assert_eq!(classify_swipe_event(EV_LIKE_CS, 0), SwipeAction::Like);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_DISLIKE_CI), SwipeAction::Dislike);
        assert_eq!(classify_swipe_event(EV_DISLIKE_CS, 0), SwipeAction::Dislike);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, EV_EXIT_CI), SwipeAction::Exit);
        assert_eq!(classify_swipe_event(EV_TYPE_ITEM_SELECTED, 0x1234_5678), SwipeAction::Ignore);
    }

    #[test]
    fn all_50_pester_profiles_are_free_and_unique() {
        assert_eq!(PESTER_PROFILES.len(), PROFILE_COUNT);
        assert_eq!(PROFILE_COUNT, 50);
        let mut seen_photos = std::collections::HashSet::new();
        let mut seen_outfits = std::collections::HashSet::new();
        let mut seen_names = std::collections::HashSet::new();
        let mut seen_labels = std::collections::HashSet::new();
        // Ensure zero overlap with Fappages' 10 dancers
        for esc in &crate::fappages::FAPPAGES_ADS {
            if let Some(oid) = esc.outfit_id {
                seen_outfits.insert((esc.model_key, oid));
            }
            seen_names.insert(esc.display_name);
        }
        for (i, p) in PESTER_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "profile {i} missing model_key");
            assert!(p.outfit_id.is_some(), "profile {i} missing outfit_id");
            assert!(seen_photos.insert(p.portrait_tex_id), "duplicate portrait tex on profile {i}");
            assert!(
                seen_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate ped/outfit on profile {i} '{}'",
                p.display_name
            );
            assert!(seen_names.insert(p.display_name), "duplicate name on profile {i} '{}'", p.display_name);
            let idx = i as u32;
            for lbl in [
                TXT_PESTER_NAME_BASE + idx,
                TXT_PESTER_CARD_NAME_BASE + idx,
                TXT_PESTER_OCC_BASE + idx,
                TXT_PESTER_BIO_BASE + idx,
                TXT_PESTER_MATCHED_BASE + idx,
            ] {
                assert!(seen_labels.insert(lbl), "duplicate label hash {lbl:#x} on profile {i}");
            }
            let spec = p.to_companion_spec(i);
            assert_eq!(spec.rate_usd, 0, "Pester date {} must be free ($0)", p.display_name);
            assert!(!spec.is_mandy_bootycall);
            assert!(!spec.requires_pipework);
        }
        assert_eq!(PESTER_MALE_PROFILES.len(), MALE_PROFILE_COUNT);
        let mut seen_male_outfits = std::collections::HashSet::new();
        for (i, p) in PESTER_MALE_PROFILES.iter().enumerate() {
            assert_ne!(p.model_key, 0, "male profile {i} missing model_key");
            assert_ne!(p.portrait_tex_id, 0, "male profile {i} missing portrait");
            assert!(p.outfit_id.is_some(), "male profile {i} missing outfit_id");
            assert!(
                seen_male_outfits.insert((p.model_key, p.outfit_id.unwrap())),
                "duplicate male ped/outfit on profile {i}"
            );
            let prof = PESTER_MALE_NUDE_PROFILES[i];
            assert!(!prof.is_jason && prof.genitals != 0, "male profile {i} missing male genital profile");
        }
    }
}
