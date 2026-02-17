# Akagaku

伺か（Ukagaka）にインスパイアされたデスクトップマスコットアプリケーション。

## 技術スタック

- **Tauri 2** - Rust製デスクトップアプリフレームワーク
- **React 19** - フロントエンド
- **TypeScript** - 型安全なJavaScript
- **Vite 7** - ビルドツール
- **VOICEVOX** - 音声合成エンジン
- **Vosk** - オフライン音声認識
- **OpenAI API** - 会話生成

## 機能

- 透明ウィンドウでキャラクターがデスクトップに常駐
- ドラッグでウィンドウ移動
- クリックで吹き出し表示（AI生成メッセージ）
- 常に最背面に表示（他ウィンドウより背面、デスクトップより前面）
- 音声合成による読み上げ（VOICEVOX / 春日部つむぎ）
- 音声認識によるウェイクワード検出（「つむぎ」）
- マルチモニター対応（プライマリディスプレイ右下に配置）
- Dock非表示（アクセサリーアプリとして動作）
- 多重起動防止（既に起動中なら既存ウィンドウをフォーカス）
- 音声の多重再生防止

## セットアップ

### 必要なもの

1. **Node.js** (v18以上)
2. **Rust** (rustup経由でインストール)
3. **VOICEVOX** - [公式サイト](https://voicevox.hiroshiba.jp/)からインストール
4. **OpenAI API Key** - 環境変数 `OPENAI_API_KEY` に設定

### 環境変数

プロジェクトルートに `.env` ファイルを作成：

```env
OPENAI_API_KEY=sk-your-api-key-here
```

### インストール

```bash
# 依存関係インストール
npm install

# 開発サーバー起動
npm run tauri:dev

# プロダクションビルド
npm run tauri:build
```

## 使い方

1. VOICEVOX を起動（アプリ起動時に自動起動も試みます）
2. アプリを起動
3. キャラクターをクリックすると話しかけてくれます
4. 「つむぎ」と呼びかけると音声で会話できます

## プロジェクト構成

```text
akagaku/
├── src/                      # React フロントエンド
│   ├── App.tsx               # マスコットコンポーネント
│   ├── App.css               # マスコットスタイル
│   ├── assets/               # キャラクター画像
│   └── index.css             # グローバルスタイル
├── src-tauri/                # Tauri (Rust) バックエンド
│   ├── src/lib.rs            # Rustコマンド実装
│   ├── capabilities/         # Tauri 権限設定
│   ├── resources/vosk/       # Voskモデル・ライブラリ
│   ├── icons/                # アプリアイコン
│   └── tauri.conf.json       # Tauri 設定
└── package.json
```

## キャラクター

**春日部つむぎ** - VOICEVOX キャラクター（Speaker ID: 8）

- 18歳のハイパー埼玉ギャル
- 一人称は「あーし」
- 明るく元気で人懐っこい

## ライセンス

MIT
