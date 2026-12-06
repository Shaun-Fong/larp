//! The menu's words in Chinese. The settings file's tokens stay as they
//! are (`larp_game::settings::Choice::text`), so a file written by one
//! build is read by another: only what the menu shows is translated here.

use larp_game::settings::{Page, Setting, Target, When};

/// The menu's title.
pub(super) const TITLE: &str = "设置";
/// The row of an option the environment fixes.
pub(super) const ENVIRONMENT: &str = "环境变量";
/// Under the list: the change is being made.
pub(super) const HINT_EDIT: &str = "左右选择   A/回车 确定   B/Esc 取消";
/// Under the list: the cursor moves.
pub(super) const HINT: &str = "上下移动  左右翻页  A/回车 修改  B/Esc 关闭  F10 隐藏  [QQ群1128068673]";
/// In place of the run's line where the build has no hooks.
pub(super) const NO_HOOKS: &str = "此版本没有相应钩子：游戏设置不会被修改。";

/// The page's name on its tab.
pub(super) fn page_name(page: Page) -> &'static str {
    match page {
        Page::Picture => "画面",
        Page::Untested => "未测试",
    }
}

/// The page's line under the title.
pub(super) fn page_about(page: Page) -> &'static str {
    match page {
        Page::Picture => "按游戏代码中读取到的效果整理。",
        Page::Untested => "游戏会读取，但其在本机上的效果尚不明确。",
    }
}

/// The option's name in the list, its English one if this build does not
/// know it.
pub(super) fn label(def: &Setting) -> &'static str {
    option(def.key).map_or(def.label, |(label, _)| label)
}

/// The option's description, its English one if this build does not know
/// it.
pub(super) fn about(def: &Setting) -> &'static str {
    option(def.key).map_or(def.about, |(_, about)| about)
}

/// The same words, shorter, for the column of when a change takes effect.
pub(super) fn when_short(when: When) -> &'static str {
    match when {
        When::Now => "立即生效",
        When::Reset => "立即（重置）",
        When::Start(_) => "下次启动",
    }
}

/// A full sentence on when a change takes effect.
pub(super) fn when(when: When) -> String {
    match when {
        When::Now => "立即生效。".to_owned(),
        When::Reset => "立即生效：游戏会重建渲染器资源。".to_owned(),
        When::Start(why) => format!("下次启动时生效（{}）。", why_text(why)),
    }
}

/// Why a change waits for the next start.
fn why_text(why: &str) -> &str {
    match why {
        "no hook of the condition of the settings manager's update" => {
            "没有钩到设置管理器 update 的条件"
        }
        "neither DLSS nor FSR is there, or no hook of the title's frame reset" => {
            "DLSS/FSR 不可用，或没有钩到游戏的帧重置"
        }
        "the title makes its window and back buffers at this size once, at start" => {
            "游戏只在启动时按此尺寸创建窗口和后台缓冲"
        }
        other => other,
    }
}

/// The value the layer uses when the option is `default`, where it has
/// one.
pub(super) fn layer_default(target: Target) -> Option<&'static str> {
    match target {
        Target::Upscaler | Target::FrameGenerator => Some("自动"),
        Target::UpscalerScale => Some("性能"),
        Target::Sharpening => Some("关闭"),
        Target::Reflex => Some("开启"),
        Target::FrameGeneration => Some("关闭"),
        Target::TextureDetail => Some("完整"),
        _ => None,
    }
}

/// A choice's text as the menu shows it; the file's token as it is.
pub(super) fn choice(text: &str) -> &str {
    match text {
        "off" => "关",
        "on" => "开",
        "low" => "低",
        "medium" => "中",
        "high" => "高",
        "ultra" => "极高",
        "quality" => "质量",
        "balanced" => "均衡",
        "performance" => "性能",
        "ultra performance" => "超高性能",
        "boost" => "加速",
        "full" => "完整",
        "1 level down" => "降 1 级",
        "2 levels down" => "降 2 级",
        "dlss" => "DLSS",
        "fsr" => "FSR",
        "default" => "默认",
        other => other,
    }
}

/// The environment's value in the effect's line.
pub(super) fn env_effect(var: &str, text: &str) -> String {
    format!("由环境变量 {var}={text} 固定；不使用文件中的值。")
}

/// The environment's value beside an option's name.
pub(super) fn env_note(var: &str) -> String {
    format!("由环境变量 {var} 固定：此处不能修改。")
}

/// The value this run uses, under the description.
pub(super) fn run_line(text: &str) -> String {
    format!("本次运行：{text}。")
}

/// `key`'s name and description.
// One key to a line: the table is easier to check against the settings.
#[rustfmt::skip]
fn option(key: &str) -> Option<(&'static str, &'static str)> {
    let pair = match key {
        "resolution" => ("分辨率", "游戏渲染的输出尺寸：窗口、后台缓冲以及按输出尺寸创建的目标；渲染尺寸是它的一部分。"),
        "frame_rate" => ("帧率上限", "游戏每秒目标帧数：它请求的帧间隔，以及游戏时钟的最小步长。"),
        "upscaler" => ("超分辨率", "放大画面的技术：NVIDIA DLSS 或 AMD FSR（支持的 A 卡用 FSR 4，否则 3.1），替代游戏自带超分；关闭时游戏按输出尺寸的三分之二渲染。"),
        "upscaler_mode" => ("超分模式", "DLSS/FSR 放大时的渲染尺寸（每边占输出尺寸的比例）：质量 0.667、均衡 0.58、性能 0.5、超高性能 0.333，取 16 像素的整数倍。"),
        "upscaler_sharpening" => ("超分锐化", "放大后画面的锐化：FSR 用自带锐化，DLSS 用 NVIDIA Image Scaling，游戏自带超分时不锐化；启用超分后游戏自带锐化不会运行。"),
        "frame_generation" => ("帧生成", "在游戏帧之间生成的画面：每帧 1 至 3 张（2x 至 4x；FSR 只生成 1 张）。需要开启 DLSS 或 FSR 超分。"),
        "frame_generator" => ("帧生成器", "生成游戏帧之间画面的技术：DLSS 帧生成（经 Streamline；官方限 RTX 40/50，本整合也支持 RTX 20/30）或 FSR（任意卡）。两者可与任一超分配合。"),
        "reflex" => ("NVIDIA Reflex", "驱动在显卡能接受该帧的最后一刻才开始游戏逻辑，让手柄操作更快显示；加速模式还会让显卡保持最高频率。需要 NVIDIA 显卡。"),
        "texture_detail" => ("纹理细节", "流式纹理比游戏请求的精度低 1 至 2 级：每降 1 级，最近处纹理的显存约减少四分之三。适用于显存吃紧的显卡（见 F9 的显存行）。"),
        "scaling_mode" => ("渲染比例（游戏）", "游戏自带的渲染比例（占输出尺寸）；开启 DLSS/FSR 时改用超分的渲染尺寸。"),
        "taa" => ("时间抗锯齿", "游戏的时间抗锯齿：0 关闭，大于 0 开启（1 为游戏默认值）。"),
        "motion_blur" => ("运动模糊", "游戏的运动模糊。"),
        "motion_blur_limit" => ("模糊长度上限", "模糊长度的上限（游戏默认值为 16）。"),
        "motion_blur_scale" => ("模糊强度", "运动模糊的强度，作为模糊长度的系数（游戏默认值为 1）。"),
        "gamma" => ("伽马", "画面伽马值；游戏默认值 15 对应 2.4（伽马 x 0.0533 + 1.6）。"),
        "sync_interval" => ("垂直同步间隔", "一帧画面显示刷新几次；仅在帧率上限为 0 时决定帧率。"),
        "desired_fps" => ("期望帧率", "游戏在帧率上限之外保存的帧率；未找到读取它的代码。"),
        "directional_shadow_quality" => ("太阳阴影质量", "太阳阴影的质量。"),
        "global_illumination_quality" => ("全局光照质量", "全局光照的质量。"),
        "graphics_quality_preset" => ("画质预设", "游戏的画质预设编号；未找到读取它的代码。"),
        "lighting_quality" => ("光照质量", "光照的质量。"),
        "local_shadow_quality" => ("局部阴影质量", "局部光源阴影的质量。"),
        "mirror_quality" => ("镜面反射质量", "镜面反射的质量。"),
        "particle_quality" => ("粒子质量", "粒子的质量。"),
        "reflection_quality" => ("反射质量", "反射的质量。"),
        "subsurface_scatter_quality" => ("次表面散射", "次表面散射的质量（皮肤等材质）。"),
        "tessellation" => ("曲面细分", "曲面细分的级别。"),
        "texture_quality" => ("纹理质量", "纹理质量；未找到读取它的代码。"),
        "volumetrics_quality" => ("体积效果质量", "体积效果的质量（雾、光束）。"),
        "water_quality" => ("水面质量", "水面的质量。"),
        "async_compute_enabled" => ("异步计算", "允许游戏在异步计算队列上运行任务。"),
        "alpha_transmission" => ("薄面透光", "薄表面（树叶、布料）透光效果的质量。"),
        "bvh_quality" => ("光追结构质量", "光线追踪结构的质量。"),
        "damage_models_enabled" => ("损伤模型", "车辆和物体的损伤模型。"),
        "decal_quality" => ("贴花质量", "贴花的质量。"),
        "decoration_resolution_shift" => ("装饰纹理精度", "装饰纹理的分辨率，按 2 的幂降低。"),
        "deepsurface_quality" => ("深层表面质量", "深层表面（会变形的雪、泥、沙）的质量。"),
        "directional_screen_space_shadow_quality" => ("太阳屏幕空间阴影", "太阳屏幕空间阴影的质量。"),
        "fur_display_quality" => ("毛发显示质量", "毛发的显示质量。"),
        "grass_lod" => ("草地细节距离", "草地细节的显示距离系数。"),
        "hair_gpu_memory_budget" => ("头发显存预算", "头发在显卡上的显存预算。"),
        "hair_simulation_quality" => ("头发模拟质量", "头发模拟的质量。"),
        "lod_scale" => ("物体细节距离", "物体细节的显示距离系数。"),
        "tex_lod_scale_global" => ("纹理距离（全部）", "所有纹理的纹理细节距离系数。"),
        "tex_lod_scale_mat_high" => ("纹理距离（高精度材质）", "高精度材质的纹理细节距离系数。"),
        "tex_lod_scale_mat_med" => ("纹理距离（中精度材质）", "中精度材质的纹理细节距离系数。"),
        "tex_lod_scale_mat_low" => ("纹理距离（低精度材质）", "低精度材质的纹理细节距离系数。"),
        "tex_lod_scale_buildings" => ("纹理距离（建筑）", "建筑的纹理细节距离系数。"),
        "tex_lod_scale_objects" => ("纹理距离（物体）", "物体的纹理细节距离系数。"),
        "tex_lod_scale_hd" => ("纹理距离（高清模型）", "高清模型的纹理细节距离系数。"),
        "tex_lod_scale_orphan_hd" => ("纹理距离（独立高清）", "无父级的独立高清模型纹理细节距离系数。"),
        "tex_lod_scale_lod" => ("纹理距离（远景）", "远景模型的纹理细节距离系数。"),
        "tex_lod_scale_slod1" => ("纹理距离（远景 1）", "远景 1 级模型的纹理细节距离系数。"),
        "tex_lod_scale_slod2" => ("纹理距离（远景 2）", "远景 2 级模型的纹理细节距离系数。"),
        "tex_lod_scale_slod3" => ("纹理距离（远景 3）", "远景 3 级模型的纹理细节距离系数。"),
        "tex_lod_scale_slod4" => ("纹理距离（远景 4）", "远景 4 级模型的纹理细节距离系数。"),
        "small_cull_threshold" => ("小物件剔除尺寸", "小于此尺寸的小物件不会被绘制。"),
        "max_tex_upgrades_per_frame" => ("每帧纹理升级数", "纹理流送器每帧最多执行的纹理精度升级次数。"),
        "texture_streaming_quality" => ("纹理流送质量", "纹理流送的质量。"),
        "lens_flares_screen_res_div_exponent" => ("镜头光晕分辨率", "镜头光晕的分辨率，按屏幕尺寸的 2 的幂缩小。"),
        "ped_max_texture_quality" => ("人物纹理上限", "人物可用的最高纹理质量。"),
        "ped_prop_max_texture_quality" => ("人物道具纹理上限", "人物道具可用的最高纹理质量。"),
        "pom_quality" => ("视差遮蔽质量", "视差遮蔽贴图的质量。"),
        "rt_directional_shadows" => ("光追太阳阴影", "太阳的光线追踪阴影。"),
        "rt_local_shadows" => ("光追局部阴影", "局部光源的光线追踪阴影。"),
        "rt_lod_light_shadows" => ("光追远景灯光", "远景灯光的光线追踪阴影。"),
        "rt_dynamic_shadows" => ("光追动态阴影", "移动物体的光线追踪阴影。"),
        "shadow_alpha_shadow_quality" => ("半透明阴影质量", "半透明表面阴影的质量。"),
        "shadow_alpha_tinted_shadows" => ("半透明彩色阴影", "半透明表面的彩色阴影。"),
        "shadow_grass_shadows" => ("草地阴影", "草地阴影的质量。"),
        "shadow_long_shadows" => ("长阴影", "长阴影。"),
        "shadow_particle_shadows" => ("粒子阴影", "粒子的阴影。"),
        "shadow_soft_shadows" => ("柔和阴影", "柔和阴影。"),
        "sharpen_intensity" => ("锐化强度（高级）", "高级设置中的第二个锐化强度；未找到读取它的代码。"),
        "ssro_sample_count" => ("屏幕空间采样", "屏幕空间反射与遮蔽的采样数。"),
        "transfer_queues_enabled" => ("传输队列", "允许游戏使用传输队列。"),
        "tree_quality" => ("树木质量", "树木的质量。"),
        "tree_tessellation_enabled" => ("树木曲面细分", "树木的曲面细分。"),
        "imposter_quality" => ("替代模型质量", "替代模型（远景物体的平面替身）的质量。"),
        "vehicle_lod_bias" => ("车辆细节偏移", "车辆细节的偏移量。"),
        "vehicle_max_texture_quality" => ("车辆纹理上限", "车辆可用的最高纹理质量。"),
        "vehicle_hd_count" => ("高细节车辆数", "同时以高细节显示的车辆数。"),
        "volumetrics_lighting_quality" => ("体积光照质量", "体积效果光照的质量。"),
        "volumetrics_raymarch_resolution_unclamped" => ("体积全分辨率", "体积效果的射线步进使用不受限制的分辨率。"),
        "water_lighting_quality" => ("水面光照质量", "水面光照的质量。"),
        "water_reflection_res_x" => ("水面反射宽度", "水面反射的宽度。"),
        "water_reflection_res_y" => ("水面反射高度", "水面反射的高度。"),
        "water_reflection_ssr" => ("水面屏幕空间反射", "水面上的屏幕空间反射。"),
        "water_simulation_quality" => ("水面模拟质量", "水面模拟的质量。"),
        "water_surface_wave_sim_quality" => ("水面波浪模拟", "水面波浪模拟的质量。"),
        "water_tessellation_quality" => ("水面曲面细分", "水面的曲面细分。"),
        "weapon_max_texture_quality" => ("武器纹理上限", "武器可用的最高纹理质量。"),
        "world_height_shadow_quality" => ("高度图阴影质量", "世界高度图阴影的质量。"),
        "map_msaa" => ("地图多重采样", "地图的多重采样。"),
        "vrs_enabled" => ("可变速率着色", "可变速率着色。"),
        "timecycle_quality" => ("时段效果质量", "昼夜时段效果的质量。"),
        "manual_mip_bias" => ("纹理层级偏移", "手动添加的纹理层级偏移（小于 0 更锐利，大于 0 更模糊）。"),
        _ => return None,
    };
    Some(pair)
}
