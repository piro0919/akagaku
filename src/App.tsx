import { useState, useEffect } from "react";
import "./App.css";

const messages = [
  "こんにちは！",
  "今日もがんばろう",
  "何かお手伝いする？",
  "いい天気だね",
  "休憩も大事だよ",
];

function App() {
  const [message, setMessage] = useState(messages[0]);
  const [showBalloon, setShowBalloon] = useState(true);

  useEffect(() => {
    const interval = setInterval(() => {
      const randomMessage = messages[Math.floor(Math.random() * messages.length)];
      setMessage(randomMessage);
      setShowBalloon(true);

      setTimeout(() => setShowBalloon(false), 5000);
    }, 10000);

    return () => clearInterval(interval);
  }, []);

  const handleClick = () => {
    const randomMessage = messages[Math.floor(Math.random() * messages.length)];
    setMessage(randomMessage);
    setShowBalloon(true);
  };

  return (
    <div className="mascot-container" data-tauri-drag-region>
      <div className="mascot" onClick={handleClick}>
        {showBalloon && <div className="balloon">{message}</div>}
        <div className="eye-left" />
        <div className="eye-right" />
        <div className="mouth" />
      </div>
    </div>
  );
}

export default App;
