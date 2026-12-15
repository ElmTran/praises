# Praises

English · [简体中文](README.zh-CN.md) · [Download for Windows](https://github.com/ElmTran/praises/releases/latest) · [Report a bug](https://github.com/ElmTran/praises/issues/new?labels=bug&template=bug-report---.md)

Praises is a Windows text-to-speech app. Paste a script or select text in another app, choose a voice, then listen and export the audio. The interface is available in English and Simplified Chinese.

![Praises speech studio with the text editor, voice controls and audio player](image/README/homepage.png)

## Get started

1. Download the **x64 setup EXE** or **MSI** from the [latest release](https://github.com/ElmTran/praises/releases/latest). Install just one of them.
2. Leave **Microsoft Edge** selected to try it without an API key. Click **Try a sample** or paste your own text.
3. Choose a language and speaker. Click **Generate speech** or press **Ctrl + Enter**.
4. Use the player to listen, skip five seconds in either direction or adjust the volume. **Export audio** saves the returned MP3 or WAV file without converting it.

## Choose an engine

| Engine | What you need | Controls |
| --- | --- | --- |
| Microsoft Edge | No API key | Language, speaker, rate, pitch and voice presets |
| Azure Speech | [Speech resource](https://learn.microsoft.com/en-us/azure/ai-services/speech-service/get-started-text-to-speech?tabs=windows%2Cterminal&pivots=programming-language-csharp#prerequisites) region and subscription key | Voice presets, rate, pitch, SSML, and styles or roles where supported |
| TikTok | No API key; uses a third-party service | Language and speaker |
| Qwen TTS | DashScope API key for the China endpoint | Model and speaker |

**Text and SSML** keep separate drafts while the app is open. In SSML mode the markup controls the voice and prosody. Edge may reject custom SSML with HTTP 403, and not all listed voices are available. Use Azure for custom markup, or switch back to Text and try another Edge voice.

## Settings and shortcuts

![Settings for interface language, autoplay, the selection shortcut and API credentials](image/README/setting.png)

- **Read selected text:** click the shortcut field, then press a modifier (Ctrl, Alt or Shift) and a letter. Select text in another app and press that shortcut to generate speech without replacing your draft. Enable **Play audio after generation** to listen immediately.
- **Save a voice:** in Edge or Azure text mode, choose a speaker, adjust the controls and click **Save** next to **Voice presets**. Name the preset to reuse it later.
- **System tray:** the title bar's close button hides Praises. Double-click its tray icon to restore it, or choose **Quit** from the tray menu to exit.

**Privacy:** synthesis requires an internet connection. Praises sends the text or SSML you submit, including selections triggered by your shortcut, to the chosen service. TikTok requests go through `tiktok-tts.weilnet.workers.dev`. API keys are stored in the local configuration file (`%APPDATA%\com.praises.app\.config.dat`) in plain text. Do not share that file.

## Run from source

On Windows, install the [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), including Rust, the MSVC C++ build tools and WebView2. Use Node.js 24 LTS or newer and the pnpm version pinned in `package.json`.

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

Use `pnpm tauri build` to create Windows installers. `pnpm dev` alone is a browser preview without native speech synthesis, global shortcuts or persistent settings.

## License and credits

[MIT](LICENSE) · Inspired by [tts-vue](https://github.com/LokerL/tts-vue). Built with [Tauri](https://tauri.app/), [Vue](https://vuejs.org/), [Pinia](https://pinia.vuejs.org/) and [Element Plus](https://element-plus.org/en-US/).

Contact: Mengqing · [Telegram](https://t.me/mzfbwu/) · [Email](mailto:c897611977@gmail.com)
