import { useState, useEffect, useRef } from "react";
import axios from "axios";
import type { Message } from "./types";

function App() {
  const [messages, setMessages] = useState<Message[]>([]);
  const [username, setUsername] = useState("");
  const [body, setBody] = useState("");
  const wsRef = useRef<WebSocket | null>(null);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  // 自動捲到底
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages]);

  // 連線 WebSocket
  useEffect(() => {
    const ws = new WebSocket("ws://localhost:8080/ws");
    wsRef.current = ws;

    ws.onmessage = (e) => {
      const msg = JSON.parse(e.data) as Message;
      setMessages((prev) => [...prev, msg]);
    };
    ws.onclose = () => console.log("WS closed");
    ws.onerror = (err) => console.error("WS error:", err);

    return () => ws.close();
  }, []);

  // 送出訊息
  const sendMessage = async () => {
    if (!username || !body.trim()) return;
    try {
      // 後端會同時透過 WS 廣播，這裡回傳值可用來顯示即時提示
      const res = await axios.post("http://localhost:8080/send", { username, body });
      console.log("moderation result:", res.data); // { approved, reasons }
      setBody("");
    } catch (err) {
      console.error("send failed:", err);
    }
  };

  const onKey = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") sendMessage();
  };

  return (
    <div className="min-h-screen p-4 flex flex-col items-center bg-slate-100">
      <div className="w-full max-w-2xl bg-white shadow rounded-2xl p-6">
        <h1 className="text-2xl font-bold mb-4 text-center">MiniComms Chat</h1>

        <div className="border rounded p-3 h-80 overflow-y-auto bg-gray-50">
          {messages.map((m) => (
            <div key={m.id} className={`msg ${m.approved ? "ok" : "blocked"}`}>
              <div><strong>{m.username}:</strong> {m.body}</div>
              {!m.approved && m.reasons?.length > 0 && (
                <div className="reason">blocked: {m.reasons.join(", ")}</div>
              )}
            </div>
          ))}
          <div ref={bottomRef} />
        </div>

        <div className="flex gap-2 mt-4">
          <input
            className="border rounded px-2 py-2 w-40"
            placeholder="Username"
            value={username}
            onChange={(e) => setUsername(e.target.value)}
          />
          <input
            className="border rounded px-2 py-2 flex-1"
            placeholder="Type message… (Enter to send)"
            value={body}
            onChange={(e) => setBody(e.target.value)}
            onKeyDown={onKey}
          />
          <button
            onClick={sendMessage}
            className="bg-blue-600 text-white rounded px-4"
          >
            Send
          </button>
        </div>
      </div>
    </div>
  );
}

export default App;
