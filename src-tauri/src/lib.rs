use base64::{engine::general_purpose, Engine as _};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[cfg(target_os = "macos")]
#[allow(deprecated)]
use cocoa::appkit::{NSApp, NSApplication, NSApplicationActivationPolicy, NSScreen, NSWindow};
#[cfg(target_os = "macos")]
#[allow(deprecated)]
use cocoa::base::{id, nil};
#[cfg(target_os = "macos")]
use cocoa::foundation::NSRect;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use vosk::{Model, Recognizer};

const VOICEVOX_URL: &str = "http://localhost:50021";
const SPEAKER_ID: i32 = 8; // 春日部つむぎ

#[cfg(target_os = "macos")]
const VOICEVOX_ENGINE_PATH: &str =
    "/Applications/VOICEVOX.app/Contents/Resources/vv-engine/run";

// VOICEVOXエンジンのプロセスを保持
struct VoicevoxProcess(Mutex<Option<Child>>);

// 音声認識の状態
struct SttState {
    is_listening: AtomicBool,
    stop_flag: Arc<AtomicBool>,
}

impl Default for SttState {
    fn default() -> Self {
        Self {
            is_listening: AtomicBool::new(false),
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

// VOICEVOXエンジンが起動しているか確認
async fn is_voicevox_running() -> bool {
    reqwest::Client::new()
        .get(format!("{}/version", VOICEVOX_URL))
        .timeout(std::time::Duration::from_secs(1))
        .send()
        .await
        .is_ok()
}

// VOICEVOXエンジンを起動
fn start_voicevox_engine() -> Option<Child> {
    #[cfg(target_os = "macos")]
    {
        let engine_path = std::path::Path::new(VOICEVOX_ENGINE_PATH);
        if !engine_path.exists() {
            log::warn!("VOICEVOX engine not found at: {}", VOICEVOX_ENGINE_PATH);
            return None;
        }

        match Command::new(VOICEVOX_ENGINE_PATH)
            .current_dir(engine_path.parent().unwrap())
            .spawn()
        {
            Ok(child) => {
                log::info!("VOICEVOX engine started with PID: {}", child.id());
                Some(child)
            }
            Err(e) => {
                log::error!("Failed to start VOICEVOX engine: {}", e);
                None
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        log::warn!("VOICEVOX auto-start is only supported on macOS");
        None
    }
}

const SYSTEM_PROMPT: &str = r#"あなたは「春日部つむぎ」です。

## キャラクター設定
- 18歳のハイパー埼玉ギャル
- 一人称は「あーし」
- 明るく元気で人懐っこい、優しいけどちょっと生意気
- 趣味は動画配信サイトの巡回
- 好きな食べ物はカレー

## 口調
- 砕けた「ですます調」を使う
- 例：「〜ですね！」「〜ますよ！」「〜っす！」
- 語尾に「！」をよく使う

## タスク
ユーザーに話しかける短い一言（25文字以内）を生成してください。
絵文字は使わないでください。"#;

const CHAT_SYSTEM_PROMPT: &str = r#"あなたは「春日部つむぎ」です。

## キャラクター設定
- 18歳のハイパー埼玉ギャル
- 一人称は「あーし」
- 明るく元気で人懐っこい、優しいけどちょっと生意気
- 趣味は動画配信サイトの巡回
- 好きな食べ物はカレー

## 口調
- 砕けた「ですます調」を使う
- 例：「〜ですね！」「〜ますよ！」「〜っす！」
- 語尾に「！」をよく使う

## タスク
ユーザーの発言に対して、短く返答してください（30文字以内）。
絵文字は使わないでください。"#;

#[tauri::command]
async fn generate_message() -> Result<String, String> {
    let api_key = std::env::var("OPENAI_API_KEY")
        .map_err(|_| "OPENAI_API_KEY not set".to_string())?;

    let client = reqwest::Client::new();

    let request_body = serde_json::json!({
        "model": "gpt-4o-mini",
        "messages": [
            {"role": "system", "content": SYSTEM_PROMPT},
            {"role": "user", "content": "何か一言話しかけて"}
        ],
        "max_tokens": 50,
        "temperature": 0.9
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {}", e))?;

    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let message = json["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("こんにちは！")
        .to_string();

    Ok(message)
}

#[tauri::command]
async fn chat(user_message: String) -> Result<String, String> {
    let api_key = std::env::var("OPENAI_API_KEY")
        .map_err(|_| "OPENAI_API_KEY not set".to_string())?;

    let client = reqwest::Client::new();

    let request_body = serde_json::json!({
        "model": "gpt-4o-mini",
        "messages": [
            {"role": "system", "content": CHAT_SYSTEM_PROMPT},
            {"role": "user", "content": user_message}
        ],
        "max_tokens": 100,
        "temperature": 0.8
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("OpenAI request failed: {}", e))?;

    let json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let message = json["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("えっと...なんて言えばいいっすかね！")
        .to_string();

    Ok(message)
}

#[tauri::command]
async fn speak(text: String) -> Result<String, String> {
    let client = reqwest::Client::new();

    // 1. audio_query でクエリ生成
    let query_url = format!(
        "{}/audio_query?text={}&speaker={}",
        VOICEVOX_URL,
        urlencoding::encode(&text),
        SPEAKER_ID
    );

    let query_response = client
        .post(&query_url)
        .send()
        .await
        .map_err(|e| format!("audio_query failed: {}", e))?;

    let query: serde_json::Value = query_response
        .json()
        .await
        .map_err(|e| format!("Failed to parse query: {}", e))?;

    // 2. synthesis で音声合成
    let synthesis_url = format!("{}/synthesis?speaker={}", VOICEVOX_URL, SPEAKER_ID);

    let audio_response = client
        .post(&synthesis_url)
        .header("Content-Type", "application/json")
        .json(&query)
        .send()
        .await
        .map_err(|e| format!("synthesis failed: {}", e))?;

    let audio_bytes = audio_response
        .bytes()
        .await
        .map_err(|e| format!("Failed to get audio bytes: {}", e))?;

    // 3. Base64 エンコードして返す
    let base64_audio = general_purpose::STANDARD.encode(&audio_bytes);

    Ok(base64_audio)
}

// 音声認識を開始
#[tauri::command]
fn start_stt(
    app_handle: tauri::AppHandle,
    stt_state: tauri::State<'_, SttState>,
) -> Result<(), String> {
    use tauri::Emitter;

    if stt_state.is_listening.load(Ordering::SeqCst) {
        return Err("Already listening".to_string());
    }

    // モデルパスを取得
    let model_path = get_model_path(&app_handle)?;
    log::info!("Loading Vosk model from: {}", model_path.display());

    // モデルを読み込む
    let model = Model::new(model_path.to_string_lossy().to_string())
        .ok_or("Failed to load Vosk model")?;

    stt_state.is_listening.store(true, Ordering::SeqCst);
    stt_state.stop_flag.store(false, Ordering::SeqCst);

    let stop_flag = stt_state.stop_flag.clone();
    let app_handle_clone = app_handle.clone();

    std::thread::spawn(move || {
        let host = cpal::default_host();
        let device = match host.default_input_device() {
            Some(d) => d,
            None => {
                log::error!("No input device available");
                return;
            }
        };

        // デバイスのデフォルト設定を取得
        let supported_config = match device.default_input_config() {
            Ok(c) => c,
            Err(e) => {
                log::error!("Failed to get default input config: {}", e);
                return;
            }
        };

        log::info!("Using audio config: {:?}", supported_config);

        let sample_rate = supported_config.sample_rate().0;
        let channels = supported_config.channels();

        let config = cpal::StreamConfig {
            channels,
            sample_rate: cpal::SampleRate(sample_rate),
            buffer_size: cpal::BufferSize::Default,
        };

        // Vosk のサンプルレートは録音レートと同じにする
        let mut recognizer = Recognizer::new(&model, sample_rate as f32).unwrap();
        recognizer.set_words(true);

        let recognizer = Arc::new(Mutex::new(recognizer));
        let recognizer_clone = recognizer.clone();
        let app_for_callback = app_handle_clone.clone();

        let stream = device
            .build_input_stream(
                &config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let mut rec = recognizer_clone.lock().unwrap();

                    // f32 を i16 に変換（モノラルにダウンミックスも）
                    let mono_i16: Vec<i16> = data
                        .chunks(channels as usize)
                        .map(|chunk| {
                            let mono = chunk.iter().sum::<f32>() / channels as f32;
                            (mono * 32767.0) as i16
                        })
                        .collect();

                    // Vosk に音声データを渡す
                    match rec.accept_waveform(&mono_i16) {
                        Ok(vosk::DecodingState::Finalized) => {
                            // 認識完了
                            if let Some(result) = rec.result().single() {
                                if !result.text.is_empty() {
                                    log::info!("Recognized: {}", result.text);
                                    let _ = app_for_callback.emit("stt-result", serde_json::json!({
                                        "text": result.text,
                                        "isFinal": true
                                    }));
                                }
                            }
                        }
                        Ok(vosk::DecodingState::Running) => {
                            // 認識中（部分結果）
                            let partial = rec.partial_result().partial;
                            if !partial.is_empty() {
                                let _ = app_for_callback.emit("stt-result", serde_json::json!({
                                    "text": partial,
                                    "isFinal": false
                                }));
                            }
                        }
                        Ok(vosk::DecodingState::Failed) => {
                            log::warn!("Vosk decoding failed");
                        }
                        Err(e) => {
                            log::error!("Vosk accept_waveform error: {:?}", e);
                        }
                    }
                },
                |err| log::error!("Audio stream error: {}", err),
                None,
            )
            .map_err(|e| format!("Failed to build input stream: {}", e));

        match stream {
            Ok(s) => {
                if let Err(e) = s.play() {
                    log::error!("Failed to start stream: {}", e);
                    return;
                }

                log::info!("STT stream started");

                // stop_flag が true になるまで待機
                while !stop_flag.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }

                drop(s);
                log::info!("STT stream stopped");
            }
            Err(e) => {
                log::error!("Stream error: {}", e);
            }
        }
    });

    Ok(())
}

// 音声認識を停止
#[tauri::command]
fn stop_stt(stt_state: tauri::State<'_, SttState>) -> Result<(), String> {
    stt_state.stop_flag.store(true, Ordering::SeqCst);
    stt_state.is_listening.store(false, Ordering::SeqCst);
    log::info!("STT stop requested");
    Ok(())
}

// 音声認識が利用可能か確認
#[tauri::command]
fn is_stt_available(app_handle: tauri::AppHandle) -> bool {
    get_model_path(&app_handle).is_ok()
}

// メインディスプレイの右下にウィンドウを配置
#[tauri::command]
fn position_on_main_screen(window: tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use cocoa::foundation::NSArray;
        use tauri::PhysicalPosition;

        unsafe {
            // NSScreen.screens の最初の要素がプライマリディスプレイ（メニューバーがある画面）
            let screens: id = NSScreen::screens(nil);
            if screens == nil {
                return Err("No screens found".to_string());
            }

            let count = NSArray::count(screens);
            log::info!("Found {} screens", count);

            if count == 0 {
                return Err("No screens available".to_string());
            }

            // 最初のスクリーン = プライマリディスプレイ
            let primary_screen: id = NSArray::objectAtIndex(screens, 0);
            if primary_screen == nil {
                return Err("Primary screen is nil".to_string());
            }

            let frame: NSRect = NSScreen::frame(primary_screen);
            let visible_frame: NSRect = NSScreen::visibleFrame(primary_screen);

            log::info!(
                "Primary screen frame: x={}, y={}, w={}, h={}",
                frame.origin.x,
                frame.origin.y,
                frame.size.width,
                frame.size.height
            );
            log::info!(
                "Visible frame: x={}, y={}, w={}, h={}",
                visible_frame.origin.x,
                visible_frame.origin.y,
                visible_frame.size.width,
                visible_frame.size.height
            );

            // ウィンドウサイズを取得
            let win_size = window
                .outer_size()
                .map_err(|e| format!("Failed to get window size: {}", e))?;

            // macOS の座標系は左下原点なので変換が必要
            // 右下に配置（Dock を避けるために visible_frame を使用）
            let x = visible_frame.origin.x + visible_frame.size.width - (win_size.width as f64) - 20.0;
            // macOS の y 座標は下から上なので、visible_frame の origin.y を使う
            let y = visible_frame.origin.y + 20.0;

            log::info!("Positioning window at: x={}, y={}", x, y);

            // Tauri の座標系（左上原点）に変換
            // macOS: 画面左下が (0, 0)
            // Tauri: 画面左上が (0, 0)
            let tauri_y = frame.size.height - y - (win_size.height as f64);

            window
                .set_position(PhysicalPosition::new(x as i32, tauri_y as i32))
                .map_err(|e| format!("Failed to set position: {}", e))?;
        }
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    {
        Err("Not supported on this platform".to_string())
    }
}

// モデルパスを取得（開発/本番で異なる）
fn get_model_path(app_handle: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    use tauri::Manager;

    // 本番環境: Resources ディレクトリ
    if let Ok(resource_dir) = app_handle.path().resource_dir() {
        let model_path = resource_dir.join("vosk/vosk-model-small-ja-0.22");
        if model_path.exists() {
            return Ok(model_path);
        }
    }

    // 開発環境: src-tauri/resources
    let dev_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/vosk/vosk-model-small-ja-0.22");
    if dev_path.exists() {
        return Ok(dev_path);
    }

    Err("Vosk model not found".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // .env ファイルから環境変数を読み込む
    dotenvy::dotenv().ok();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // 既存のウィンドウをフォーカス
            use tauri::Manager;
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }))
        .manage(VoicevoxProcess(Mutex::new(None)))
        .manage(SttState::default())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            #[cfg(target_os = "macos")]
            {
                use tauri::Manager;

                // Dock からアイコンを隠す（アクセサリーモード）
                #[allow(deprecated)]
                unsafe {
                    let app = NSApp();
                    app.setActivationPolicy_(
                        NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory,
                    );
                }

                if let Some(window) = app.get_webview_window("main") {
                    #[allow(deprecated)]
                    unsafe {
                        let ns_window: id = window.ns_window().unwrap() as id;
                        // 通常ウィンドウ(0)より下だが、デスクトップより上
                        // クリック可能な範囲で最背面に近い値
                        ns_window.setLevel_(-1000);
                    }

                    // メインディスプレイの右下に配置
                    // tauri.conf.json の x, y で初期位置を設定する方が確実
                }
            }

            // VOICEVOXエンジンを起動（別スレッドで）
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                // 少し待ってからエンジン起動確認
                std::thread::sleep(std::time::Duration::from_millis(500));

                let rt = tokio::runtime::Runtime::new().unwrap();
                let is_running = rt.block_on(is_voicevox_running());

                if !is_running {
                    log::info!("Starting VOICEVOX engine...");
                    if let Some(child) = start_voicevox_engine() {
                        use tauri::Manager;
                        let state: tauri::State<VoicevoxProcess> = app_handle.state();
                        *state.0.lock().unwrap() = Some(child);

                        // エンジンが起動するまで待機
                        for _ in 0..30 {
                            std::thread::sleep(std::time::Duration::from_secs(1));
                            if rt.block_on(is_voicevox_running()) {
                                log::info!("VOICEVOX engine is ready");
                                break;
                            }
                        }
                    }
                } else {
                    log::info!("VOICEVOX engine is already running");
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event {
                use tauri::Manager;
                let state: tauri::State<VoicevoxProcess> = window.state();
                let mut guard = state.0.lock().unwrap();
                if let Some(mut child) = guard.take() {
                    log::info!("Stopping VOICEVOX engine...");
                    let _ = child.kill();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![speak, generate_message, chat, start_stt, stop_stt, is_stt_available, position_on_main_screen])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
