# Kabewe · Android ARM64

Kabewe 是支持本地图片、收藏、画册、横竖屏适配、在线发现和定时收集的动态壁纸应用。

[3.0.3 正式版下载](https://github.com/prolet1966/Kabewe/releases/tag/v3.0.3) · [3.0.3 验证记录](reports/3.0.3/README.md) · [3.0.2 历史测试](reports/README.md)

## 3.0.3 正式版

应用 ID 为 `app.kabewe.engine`，版本号 30018。仅支持 ARM64，最低 API 26，目标 API 35。从同签名的 3.0.2 或 3.0.3 候选版升级时，请直接覆盖安装以保留图库和设置。请勿卸载旧版。

- 本版在 rc.2 的镜像柔化基础上，将镜像补边限制为仅横屏使用；竖屏保留原图比例并使用模糊背景，避免竖屏留白镜像破坏画面。原图矩形和缩放规则不变。
- [src/android](src/android) 包含从原有 22 个 Java 文件迁移的 Rust 逻辑。界面、壁纸绘制、调度、图库、网络和文件读写入口通过 JNI 调用 Android 平台。沿用 SharedPreferences 中的 deck 和 kabewe_ui、位图索引、wall-槽号文件、画册与收藏格式。
- [android/bindings](android/bindings) 声明组件继承关系、字段、构造入口、原生方法和监听器适配。构建时由 JDK 的 ASM 和 D8 生成 DEX。APK 仍依赖 ART 与系统框架。生产目录没有 .java 文件，Java 测试仅用于对照和隔离验证。
- 迁移采用静态转换并手工调整，保留了一些底层控制流和寄存器式局部变量。方法签名见每个模块的注释。local 存放局部值，s 存放表达式中间结果，block 是跳转目标。所有业务方法编译到 libkabewe.so，无运行时字节码解释器。可直接编辑 Rust，无需读取旧版源码。
- [JNI 适配](src/android/jni.rs) 管理局部引用和异常。修改字段类型、参数或返回值时应同时检查绑定声明及 Rust JNI 类型。绑定必须保留构造顺序，由原生方法赋值的字段不能标记为 final。

## 构建

使用 Rust stable、JDK 21、Android SDK 35、Build Tools 35.0.0、zip、unzip 和 binutils。使用 JDK 内部 ASM 的构建工具以 JDK 21 为准。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
export JAVA_HOME="$HOME/tools/jdk21" SDK="$HOME/tools/android-sdk"
rustup target add aarch64-linux-android
bash build.sh
```

离线测试和构建成功后生成 `build/Kabewe-3.0.3-unsigned.apk`。仅原签名持有人可通过 `bash sign.sh` 生成同签名升级包。密钥与口令不在仓库中。

## 验证

针对已授权的专用测试设备，设置 ANDROID_SERIAL 指向 ADB 连接，并设置 KABEWE_TEST_SERIAL 为预期硬件序列号。BASELINE_APK 指向未修改的 3.0.2 正式包。签名后可执行下列检查。

```sh
python3 tests/audit.py "$BASELINE_APK"
python3 tests/compare.py
BASELINE_APK="$BASELINE_APK" bash tests/device.sh
bash tests/ui/run.sh
```

ARM64 对照需要 Python 的 [unicorn](https://pypi.org/project/unicorn/) 与 pyelftools；具备 pip 时可执行 `python3 -m pip install -r tests/requirements.txt`。设备测试在独立临时进程中读写合成数据。界面测试临时安装不同包名、不同签名的测试程序，结束后卸载。默认不联网。设置 LIVE_NETWORK=1 可增加真实系统调度和临时图库联网收集测试。

按需运行 `BASELINE_APK="$BASELINE_APK" DOWNLOAD=1 bash tests/sources.sh 5 9 4`，在平板独立进程对照图源查询，并下载临时样图验证内容去重。不设置 DOWNLOAD 时仅查询。

使用 `BASELINE_APK="$BASELINE_APK" COLLECT=1 bash tests/sources.sh 5` 在独立进程中执行两轮收集，验证下载、来源、完成回调和内容复用。该测试依赖图源两次返回的首项相同。

## USB / ADB 图源中转

部分图源在当前网络或平板上直连会超时。可先在平板设置中开启 USB 辅助，再在 ADB 主机运行随仓库提供的 [usb_sources.py](usb_sources.py)：

```sh
python3 usb_sources.py
```

脚本只监听 127.0.0.1，用 `adb reverse tcp:39481` 将请求转到主机，只转发允许列表内的公开查询和图片地址；连接建立后会在平板端走中转。ADB 可以是 USB 或无线调试。

隔离探针也可使用该中转：

```sh
USB=1 BASELINE_APK="$BASELINE_APK" bash tests/sources.sh 2 13
USB=1 DOWNLOAD=1 ITEM=1 BASELINE_APK="$BASELINE_APK" bash tests/sources.sh 2
```

`USB=1` 让测试进程把合成偏好中的 `usb` 设为开启，`ITEM=1` 选择第二条结果（用于测试超过传输上限的图源）。脚本默认行为不受影响。

## 无充电续航采样

[tests/endurance.sh](tests/endurance.sh) 在平板本地运行，不持有亮屏锁、不修改系统设置，等待拔线后按固定间隔记录整机供电状态、电量计、电量、温度、应用 PSS、壁纸可见性和最新帧：[tests/endurance.sh](tests/endurance.sh)。`tests/summarize_endurance.py` 可汇总样本，`tests/receive-endurance.sh` 可从平板回收日志。采样值是整机读数，不能直接归因于应用。

## 许可证

本项目采用 **MIT + NO CLAUDE License (MITNC-1.0)**，完整条款见 [LICENSE](LICENSE)。该许可证对 Anthropic, PBC 及其关联方保留全部权利并设置排除条款；它属于 source-available，不是 OSI 认可的开源许可证。
