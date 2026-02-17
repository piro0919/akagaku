import { useState, useEffect, useCallback, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import "./App.css";
import tsumugiImage from "./assets/tsumugi.png";

const WAKE_WORD = "つむぎ";

const fallbackMessages = [
  "こんにちは！",
  "今日もがんばろう",
  "何かお手伝いする？",
  "いい天気だね",
  "休憩も大事だよ",
];

// AI でメッセージ生成（失敗時はフォールバック）
async function getAIMessage(): Promise<string> {
  try {
    const message = await invoke<string>("generate_message");
    return message;
  } catch (error) {
    console.log("AI generation failed, using fallback:", error);
    return fallbackMessages[Math.floor(Math.random() * fallbackMessages.length)];
  }
}

// AI でチャット返答
async function chatWithAI(userMessage: string): Promise<string> {
  try {
    const message = await invoke<string>("chat", { userMessage });
    return message;
  } catch (error) {
    console.log("Chat failed:", error);
    return "ごめんなさい、聞き取れなかったっす！";
  }
}

// Base64 → ArrayBuffer 変換
function base64ToArrayBuffer(base64: string): ArrayBuffer {
  const binaryString = atob(base64);
  const bytes = new Uint8Array(binaryString.length);
  for (let i = 0; i < binaryString.length; i++) {
    bytes[i] = binaryString.charCodeAt(i);
  }
  return bytes.buffer;
}

// 現在再生中の音声
let currentAudio: HTMLAudioElement | null = null;

// VOICEVOX で音声再生（多重再生防止）
async function speakWithVoicevox(text: string): Promise<void> {
  try {
    // 再生中の音声を停止
    if (currentAudio) {
      currentAudio.pause();
      currentAudio = null;
    }

    const base64Audio = await invoke<string>("speak", { text });
    const arrayBuffer = base64ToArrayBuffer(base64Audio);
    const blob = new Blob([arrayBuffer], { type: "audio/wav" });
    const audio = new Audio(URL.createObjectURL(blob));
    currentAudio = audio;
    audio.onended = () => {
      currentAudio = null;
    };
    audio.play();
  } catch (error) {
    console.log("VOICEVOX not available:", error);
  }
}

interface SttResult {
  text: string;
  isFinal: boolean;
}

type ListenMode = "idle" | "wake" | "listening";

function App() {
  const [message, setMessage] = useState(fallbackMessages[0]);
  const [showBalloon, setShowBalloon] = useState(true);
  const [listenMode, setListenMode] = useState<ListenMode>("idle");
  const [sttAvailable, setSttAvailable] = useState(false);
  const balloonTimeoutRef = useRef<number | null>(null);
  const listenModeRef = useRef<ListenMode>("idle");

  // listenModeの変更をrefに同期
  useEffect(() => {
    listenModeRef.current = listenMode;
  }, [listenMode]);

  // 吹き出しを表示してメッセージをセット
  const showMessage = useCallback((text: string) => {
    setMessage(text);
    setShowBalloon(true);
    speakWithVoicevox(text);

    if (balloonTimeoutRef.current) {
      clearTimeout(balloonTimeoutRef.current);
    }
    balloonTimeoutRef.current = window.setTimeout(() => setShowBalloon(false), 5000);
  }, []);

  // AI メッセージ生成して表示
  const sayMessage = useCallback(async () => {
    const newMessage = await getAIMessage();
    showMessage(newMessage);
  }, [showMessage]);

  // ユーザーの発話に返答
  const respondToUser = useCallback(async (userText: string) => {
    const response = await chatWithAI(userText);
    showMessage(response);
  }, [showMessage]);

  // 音声認識の初期化
  useEffect(() => {
    let unlisten: UnlistenFn | null = null;

    const initSTT = async () => {
      try {
        console.log("Checking STT availability...");
        const available = await invoke<boolean>("is_stt_available");
        console.log("STT available:", available);
        setSttAvailable(available);

        if (!available) {
          console.log("STT not available - Vosk model might not be installed");
          return;
        }

        // STT結果のイベントリスナーを登録
        console.log("Registering STT result listener...");
        unlisten = await listen<SttResult>("stt-result", (event) => {
          const { text, isFinal } = event.payload;
          console.log("Recognized:", text, "isFinal:", isFinal);

          if (!isFinal) return;

          const currentMode = listenModeRef.current;

          if (currentMode === "idle" || currentMode === "wake") {
            // ウェイクワード検出
            if (text.includes(WAKE_WORD)) {
              console.log("Wake word detected!");
              setListenMode("listening");
              showMessage("はいはい、なんですか？");
            }
          } else if (currentMode === "listening") {
            // ユーザーの発話を処理
            if (text.length > 0 && !text.includes(WAKE_WORD)) {
              respondToUser(text);
              setListenMode("wake");
            }
          }
        });
        console.log("STT result listener registered");

        // 音声認識を開始
        console.log("Starting STT...");
        await invoke("start_stt");
        setListenMode("wake");
        console.log("STT started successfully");

      } catch (error) {
        console.log("Failed to initialize STT:", error);
      }
    };

    initSTT();

    return () => {
      if (unlisten) {
        unlisten();
      }
      invoke("stop_stt").catch(() => {});
    };
  }, [showMessage, respondToUser]);

  // ウィンドウをメインディスプレイの右下に配置（Rust側で処理）
  useEffect(() => {
    const positionWindow = async () => {
      try {
        await invoke("position_on_main_screen");
        console.log("Window positioned on main screen");
      } catch (error) {
        console.log("Failed to position window:", error);
      }
    };
    positionWindow();
  }, []);

  // 初回レンダリング時
  useEffect(() => {
    sayMessage();
  }, [sayMessage]);

  // 定期的に話しかける
  useEffect(() => {
    const interval = setInterval(sayMessage, 30000);
    return () => clearInterval(interval);
  }, [sayMessage]);

  const handleClick = () => {
    sayMessage();
  };

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.button === 0) {
      getCurrentWindow().startDragging();
    }
  };

  return (
    <div className="mascot-container" onMouseDown={handleMouseDown}>
      <div className="mascot" onClick={handleClick}>
        {showBalloon && <div className="balloon">{message}</div>}
        <img src={tsumugiImage} alt="春日部つむぎ" className="mascot-image" />
        {listenMode === "listening" && (
          <div className="listening-indicator">聞いてるよ...</div>
        )}
        {!sttAvailable && (
          <div className="stt-unavailable">音声認識準備中...</div>
        )}
      </div>
    </div>
  );
}

export default App;
