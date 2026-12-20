# Kabewe 引擎 3.0.2 · ARM64

Kabewe 是一款 Android 动态壁纸应用，支持本地图库、画册、横竖屏适配和定时轮播。调度与图像计算使用 Rust，Android 界面及系统服务使用 Java。

[下载 v3.0.2 签名 APK 和 SHA-256 校验文件](https://github.com/prolet1966/Kabewe/releases/tag/v3.0.2)

2026-12-20 构建。版本号 30014，包名 app.kabewe.engine，最低 Android API 26，目标 API 35。签名包使用与平板 alpha.11 相同的证书。已在一台 ARM64 平板上完成覆盖升级、图库完整性核验、45 分钟自然轮播和熄屏恢复测试。尚未上架应用商店。

[发布验证报告](reports/README.md) · [签名记录](reports/signature.txt) · [设备验证](reports/device.txt)

## 3.0.2 变更

- src/discovery.rs 统一处理图源和榜单下标、空页更新和全选状态，恢复异常偏好时回退到有效选项。
- 切换搜索关键词立即清除旧查询结果。首次查询为空时清空过期缩略图和选择，下一页为空时保留当前页并提示。全选后的按钮显示“清空”。
- 新增 tests/ui/run.sh。它用独立证书、临时包名和受限清单加载发布版 DEX 与 ARM64 库，另加独立测试 DEX。通过 Android Instrumentation 调用实际控件。需要已授权的目标平板在桌面，测试完成后卸载临时包。

## 3.0.1 变更

- 还原 149 个反编译回调类，移除生产源码中的测试服务。保留 22 个 Java 源文件。后台解码、图库删除和网络查询仍在工作线程执行，结果传回界面线程。
- Rust 统一计算当前队列位置和下一次换图时间。绘制跨过切换边界时，16 毫秒后重新检查。原始时间起点和 deck 键名不变。
- Rust 处理收藏、画册和添加模式的组合筛选，忽略已删除图片的残留引用。

## Rust 重写范围

- src/playback.rs 从原工程 alpha.7 源码恢复调度、顺序、洗牌、随机、图像降采样和动画公式。已用 alpha.11 的库对照测试。
- src/gallery.rs 负责自定义队列去重、收藏与画册优先级、横竖屏筛选、空队列回退、锚点和成员运算。失效的收藏项会跳过，损坏的自定义列表字段不会导致整个列表解析失败。
- src/runtime.rs 和 src/network.rs 负责重试策略、输入大小和超时、响应完整性、图源路由、收集任务的周期与停止条件、渲染动作及省电策略。
- src/display.rs 和 src/pixels.rs 负责画面适配、手势位移、画布重试、模糊、背景取色、山脊批量计算和分页。每帧六层山脊的 1,206 个点由一次原生调用生成。
- src/lib.rs 和 src/platform.rs 连接 Android。数据仍使用 deck 偏好和原有图片槽位，未引入新数据库或启动时数据转换。

当前是 Rust 核心与 Android Java 混合实现。Android 页面、部分交互状态、图源 JSON 与 HTML 解析、网络和文件读写、SharedPreferences 持久化、JobService 与 WallpaperService 回调、Bitmap 和 Canvas 操作仍有 Java 代码。完整的纯 Rust 改写尚未完成。android 目录是独立的构建输入，旧目录 releases-alpha11 和第一阶段的 bridge 均不参与构建。

## 构建

使用 Rust stable（本次 1.100.1）、aarch64-linux-android 标准库、JDK 21、Android SDK 35、Build Tools 35.0.0、zip、unzip 和 binutils。Rust 端使用 no_std 和 rust-lld，没有第三方运行时依赖。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export JAVA_HOME="$HOME/tools/jdk21" SDK="$HOME/tools/android-sdk"
rustup target add aarch64-linux-android
bash build.sh
```

build.sh 运行离线测试，生成 build/Kabewe-3.0.2-unsigned.apk。只有本机配置原签名材料后才可用 bash sign.sh 生成签名包。密钥和密码文件不在归档内。tests/baseline/alpha11.so 仅用于 Python 对照测试，不会打包到 APK。tests/compare.py 使用 unicorn 2.1.4 和 pyelftools 0.33。tests/device.sh 是指定平板的临时进程测试，依赖已连接的无线 ADB、签名包及 reports/sha256.txt，不安装应用。测试只在独立目录使用合成图片和模拟偏好。

设备测试前，将发布页中的签名 APK 放入 build/，设置 ANDROID_SERIAL 指向已授权的 ADB 设备，并设置 KABEWE_TEST_SERIAL 为预期的硬件序列号。仅在专用测试设备上执行。
