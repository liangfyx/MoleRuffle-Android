# 引擎侧修改(ruffle-src)

编译时 `android/Cargo.toml` 以 path 依赖指向 `../../ruffle-src`(对官方
ruffle-rs/ruffle 的本地 clone)。官方仓库无 push 权限,引擎侧修改**只能
以 patch 形式在此留档**。

## 基线
- 官方提交:e092c78c26fa419d1ebf8601c9a0a9b761638e94
  (avm2: Ignore invalid goto targets inside frame scripts)

## 应用方式
```bash
cd ruffle-src        # 官方 clone,checkout 到上述提交
git apply engine-patches/v5.36-engine-changes.patch
```

## 修改内容(v5.29~v5.36)
| 文件 | 修改 |
|---|---|
| core/src/player.rs | GC 激进 pacing(sleep 0.25/工作因子×2)、周期完整回收、强制帧率 setter、场景前置 GC |
| core/src/avm2/function.rs | AVM2 函数执行(执行时限相关) |
| core/src/frame_lifecycle.rs | 帧生命周期(场景切换) |
| render/wgpu/src/backend.rs | fence 延迟回收(防 GPU 还在读时释放→Adreno memset 崩)、纹理池 240 帧重置 |
| frontend-utils/.../navigator.rs | MOLEFETCH 磁盘缓存(stale-while-revalidate/并发去重/官服兜底)、socket 放行 |
| core/src/tessellation_cache.rs | 曲线细分缓存 |
| core/src/display_object.rs | 显示对象微调 |
