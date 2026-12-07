use ruffle_core::backend::log::LogBackend;
use std::cell::RefCell;
use std::fs::File;
use std::io::{LineWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// ★ v5.37:场景切换信号 —— 游戏的"离开地图"(CmdID:402)消息是旧场景资源
///   刚被标记为垃圾的精确时机。此时做完整 GC = 旧资源立即释放,
///   新场景分配时内存是干净的。这比"加载爆发检测"准确得多:
///   - 离开地图时做 = 释放旧场景(最佳时机)
///   - 加载爆发时做 = 新资源已开始分配(太迟,可能已峰值翻倍)
///   原子标志,任何线程都能设置(avm_trace 在 AVM 脚本线程被调用)。
static SCENE_LEAVE_GC: AtomicBool = AtomicBool::new(false);

/// 读并清除"需要场景 GC"标志(壳的 tick 循环每帧检查)。
pub fn take_scene_leave_gc() -> bool {
    SCENE_LEAVE_GC.swap(false, Ordering::Relaxed)
}

pub struct FileLogBackend {
    writer: Option<RefCell<LineWriter<File>>>,
}

impl FileLogBackend {
    pub fn new(path: Option<&Path>) -> Self {
        Self {
            writer: path
                .map(|path| File::create(path).unwrap())
                .map(LineWriter::new)
                .map(RefCell::new),
        }
    }
}

impl LogBackend for FileLogBackend {
    fn avm_trace(&self, message: &str) {
        // ★ v5.37:检测"离开地图"消息 → 标记需要场景 GC。
        //   这是游戏层的明确信号:旧场景资源刚被标记为垃圾。
        if message.contains("离开地图") {
            SCENE_LEAVE_GC.store(true, Ordering::Relaxed);
        }
        log::info!("avm_trace: {message}");
        if let Some(writer) = &self.writer {
            writer.borrow_mut().write_all(message.as_bytes()).unwrap();
            writer.borrow_mut().write_all("\n".as_bytes()).unwrap();
        }
    }

    fn avm_warning(&self, message: &str) {
        log::info!("avm_warning: {message}");
        if let Some(writer) = &self.writer {
            writer.borrow_mut().write_all(message.as_bytes()).unwrap();
            writer.borrow_mut().write_all("\n".as_bytes()).unwrap();
        }
    }
}
