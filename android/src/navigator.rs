use ruffle_frontend_utils::backends::navigator::NavigatorInterface;
use std::fs::File;
use std::path::Path;
use url::Url;

#[derive(Clone)]
pub struct AndroidNavigatorInterface;

// TODO: Prompt the user for these things!
impl NavigatorInterface for AndroidNavigatorInterface {
    fn navigate_to_website(&self, url: Url) {
        // ★ v5.31:游戏内 navigateToURL 分流 ——
        //   掉线后游戏弹"重新登录"按钮,点击走 navigateToURL(原版网页行为:跳浏览器
        //   重新登录)。在安卓壳里弹"用浏览器打开链接"选择框毫无用处。
        //   拦截游戏域名(平行服/官网)的跳转 → 直接重启 App:
        //   重新加载 Client.swf 走完整登录流程,进程级重置还顺带清内存。
        //   非游戏域名的 URL(如真正的"打开官网"外链)保持浏览器行为。
        let host = url.host_str().unwrap_or_default();
        let is_game_domain = host.contains("61player.com")
            || host.contains("61.com")
            || host.contains("taomee.com");
        if is_game_domain {
            log::info!("MoleRuffle: navigateToURL 指向游戏域名({host})→ 拦截并重启游戏");
            if let Ok((jvm, activity)) = crate::get_jvm() {
                if let Ok(mut env) = jvm.attach_current_thread() {
                    crate::java::JavaInterface::restart_game(&mut env, &activity);
                    return;
                }
            }
            // JNI 通道失败时兜底:仍走浏览器(总比没反应好)。
            log::warn!("MoleRuffle: 重启通道不可用,退回浏览器打开");
        }
        let _ = webbrowser::open(url.as_ref());
    }

    async fn open_file(&self, path: &Path) -> std::io::Result<File> {
        File::open(path)
    }

    async fn confirm_socket(&self, host: &str, port: u16) -> bool {
        // MoleRuffle:记录游戏实际连了哪(诊断卡进度条/白屏用,logcat 过滤 ruffle)。
        log::info!("MoleRuffle: 放行 socket 连接 {host}:{port}");
        true
    }
}
