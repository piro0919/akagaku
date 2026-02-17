# CLAUDE.md

このファイルは Claude Code がこのリポジトリを扱う際のガイダンスを提供します。

## プロジェクト概要

Akagaku は、伺か（Ukagaka）にインスパイアされた Tauri 2 製デスクトップマスコットアプリケーション。
キャラクターは「春日部つむぎ」（VOICEVOX）。

## 技術スタック

- Tauri 2.x（Rust バックエンド）
- React 19 + TypeScript（フロントエンド）
- Vite 7.x（ビルドツール）
- VOICEVOX（音声合成 / localhost:50021）
- Vosk（オフライン音声認識）
- OpenAI API（会話生成 / gpt-4o-mini）

## よく使うコマンド

```bash
# 開発サーバー起動
npm run tauri:dev

# プロダクションビルド
npm run tauri:build

# フロントエンドのみビルド
npm run build

# Lint
npm run lint
```

## アーキテクチャ

### フロントエンド (`src/`)

- `App.tsx` - メインのマスコットコンポーネント
  - 状態管理（メッセージ表示、リスンモード）
  - ウェイクワード検出（「つむぎ」）
  - 音声再生（多重再生防止付き）
  - 起動時のウィンドウ配置（`primaryMonitor()` + `PhysicalPosition`）
- `App.css` - マスコットのスタイリング
  - キャラクターは右寄せ配置
  - 吹き出しはキャラクターの左側に表示
- `index.css` - グローバルスタイル（透明背景設定）
- `assets/` - キャラクター画像

### バックエンド (`src-tauri/`)

- `src/lib.rs` - Rust コマンド実装
  - `speak` - VOICEVOX で音声合成（Base64 WAV を返す）
  - `generate_message` - OpenAI でランダムメッセージ生成
  - `chat` - OpenAI でユーザー発話に返答
  - `start_stt` / `stop_stt` - Vosk 音声認識の開始・停止
  - `is_stt_available` - Vosk モデルの存在確認
  - `position_on_main_screen` - プライマリディスプレイへのウィンドウ配置
- `build.rs` - Vosk ライブラリのリンク設定
- `tauri.conf.json` - Tauri 設定
- `capabilities/default.json` - API 権限設定
- `resources/vosk/` - Vosk モデルとライブラリ
  - `libvosk.dylib` - Vosk ネイティブライブラリ
  - `vosk-model-small-ja-0.22/` - 日本語音声認識モデル

## 主要な実装詳細

### VOICEVOX 連携

- エンドポイント: `http://localhost:50021`
- Speaker ID: 8（春日部つむぎ）
- macOS: `/Applications/VOICEVOX.app/Contents/Resources/vv-engine/run` を自動起動
- フロー: `audio_query` → `synthesis` → Base64 WAV

### Vosk 音声認識

- cpal でマイク入力をキャプチャ（デバイスのデフォルト設定を使用）
- macOS のサンプルレートは通常 48000Hz / f32
- f32 → i16 変換 + ステレオ → モノラル変換
- 認識結果は Tauri イベント `stt-result` でフロントエンドに送信
- ウェイクワード: 「つむぎ」

### ウィンドウ配置

- 起動時にメインディスプレイの右下に配置
- `primaryMonitor()` で取得した座標は**物理ピクセル**
- `window.outerSize()` も**物理ピクセル**を返す
- 配置には `PhysicalPosition` を使用（`LogicalPosition` だとスケールファクターでずれる）
- Retina ディスプレイ（scale_factor: 2.0）を考慮

### Dock 非表示（macOS）

- `NSApplicationActivationPolicyAccessory` でアクセサリーアプリとして動作
- Dock にアイコンが表示されない
- `cocoa` crate の `NSApp().setActivationPolicy_()` を使用

### 多重起動防止

- `tauri-plugin-single-instance` を使用
- 2回目の起動時は既存ウィンドウをフォーカス

### OpenAI 連携

- モデル: gpt-4o-mini
- 環境変数: `OPENAI_API_KEY`（プロジェクトルートの `.env` で設定）
- `dotenvy` crate で `.env` ファイルを読み込み
- キャラクター設定はシステムプロンプトで定義

## 重要な設定

### 透明ウィンドウ（macOS）

`tauri.conf.json` で以下が必要：

- `app.macOSPrivateApi: true`
- `app.windows[].transparent: true`
- `app.windows[].decorations: false`

### ドラッグ移動

- `@tauri-apps/api/window` の `getCurrentWindow().startDragging()` を使用
- `capabilities/default.json` に `core:window:allow-start-dragging` 権限が必要

### リソースバンドル

`tauri.conf.json` の `bundle.resources`:

```json
"resources": ["resources/vosk"]
```

## 注意点

- Tauri 2 では `data-tauri-drag-region` 属性ではなく API 経由でドラッグを実装
- capabilities の変更は Rust 再ビルドが必要（ホットリロードでは反映されない）
- macOS で透明ウィンドウを使うには Private API の有効化が必須
- Vosk モデルは約 48MB（配布時にバンドルされる）
- 音声入力は 16000Hz を要求するが macOS は 48000Hz を返すため変換が必要
- `NSScreen.mainScreen` はフォーカス画面を返す。プライマリは `screens[0]` を使用
- ウィンドウ座標は `PhysicalPosition` を使う（`LogicalPosition` だと Retina でずれる）
- `pkill` でアプリを終了するとMacが不安定になる場合がある。`TaskStop` を使用推奨
