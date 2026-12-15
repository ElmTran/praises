# Praises

[English](README.md) · 简体中文 · [下载 Windows 版](https://github.com/ElmTran/praises/releases/latest) · [反馈问题](https://github.com/ElmTran/praises/issues/new?labels=bug&template=bug-report---.md)

Praises 是一款 Windows 文字转语音应用。粘贴文稿，或在其他应用里选中文字，即可选择声音、试听并导出音频。界面支持简体中文和英文。

![Praises 语音工作台：文本编辑区、声音设置和播放器](image/README.zh-CN/homepage.png)

## 第一次使用

1. 在[最新版本](https://github.com/ElmTran/praises/releases/latest)中下载 Windows x64 的 **EXE 安装程序**或 **MSI 安装包**，任选其一安装。
2. 保持默认的 **Microsoft Edge** 引擎，无需配置密钥。点击「试用示例」，或粘贴自己的文稿。
3. 选择语言和发音人，点击「生成语音」或按 **Ctrl + Enter**。
4. 用底部播放器试听、前后跳转 5 秒或调节音量。点击「导出音频」，按服务返回的原始格式保存为 MP3 或 WAV，不进行转码。

## 选择语音引擎

| 引擎 | 使用条件 | 可用选项 |
| --- | --- | --- |
| Microsoft Edge | 无需密钥 | 语言、发音人、语速、音调和声音预设 |
| Azure Speech | [语音资源](https://learn.microsoft.com/en-us/azure/ai-services/speech-service/get-started-text-to-speech?tabs=windows%2Cterminal&pivots=programming-language-csharp#prerequisites)所在区域和订阅密钥 | 声音预设、语速、音调、SSML，部分发音人还支持风格和角色 |
| TikTok | 无需密钥，通过第三方服务调用 | 语言和发音人 |
| 千问 TTS | 适用于中国内地服务端点的百炼 DashScope API 密钥 | 模型和发音人 |

**纯文本和 SSML** 在应用运行期间各自保留草稿。切换到 SSML 后，发音人、语速和音调由标记控制。Edge 不支持列表中的所有声音，也可能拒绝自定义 SSML 请求并返回 HTTP 403。需要自定义标记时建议使用 Azure，或切回纯文本并尝试其他 Edge 声音。

## 设置与快捷操作

![设置页：界面语言、自动播放、划词朗读快捷键和服务密钥](image/README.zh-CN/setting.png)

- **划词朗读**：点击快捷键输入框，按下 Ctrl、Alt 或 Shift 加一个字母。在其他应用中选中文字，按下组合键即可合成语音，不会覆盖当前文稿。开启「生成后自动播放」即可直接收听。
- **保存声音预设**：使用 Edge 或 Azure 的纯文本模式时，选好发音人并调整参数，然后点击「声音预设」旁的「保存」，为预设命名后即可重复使用。
- **系统托盘**：点击标题栏的关闭按钮会将应用隐藏到托盘。双击托盘图标可恢复窗口，选择托盘菜单中的「Quit」可完全退出。

**隐私提示**：语音合成需要联网。提交的文本、SSML 和通过快捷键触发朗读的选中文本会发送到所选服务。TikTok 请求经第三方服务 `tiktok-tts.weilnet.workers.dev` 转发。API 密钥以明文存放在本机配置文件 `%APPDATA%\com.praises.app\.config.dat` 中，请勿分享该文件。

## 从源码运行

在 Windows 上安装 [Tauri 2 所需的开发环境](https://v2.tauri.app/start/prerequisites/)，包括 Rust、MSVC C++ 构建工具和 WebView2。使用 Node.js 24 LTS 或更新版本，以及 `package.json` 中指定的 pnpm 版本。

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

执行 `pnpm tauri build` 可生成 Windows 安装包。单独运行 `pnpm dev` 只能预览网页界面，不支持原生语音合成、全局快捷键和设置持久化。

## 许可与致谢

采用 [MIT 许可证](LICENSE)。设计参考 [tts-vue](https://github.com/LokerL/tts-vue)，使用 [Tauri](https://tauri.app/)、[Vue](https://vuejs.org/)、[Pinia](https://pinia.vuejs.org/) 和 [Element Plus](https://element-plus.org/en-US/) 构建。

联系方式：Mengqing · [Telegram](https://t.me/mzfbwu/) · [邮件](mailto:c897611977@gmail.com)
