import React, { useEffect, useState } from "react";
import { Observer, notificadorVencimento } from "../patterns/Observer";

function NotificationToast() {
  const [notification, setNotification] = useState(null);

  useEffect(() => {
    let timeoutId;
    const observer = new Observer((nextNotification) => {
      setNotification(nextNotification);
      window.clearTimeout(timeoutId);
      timeoutId = window.setTimeout(() => setNotification(null), 5000);
    });
    const detach = notificadorVencimento.attach(observer);

    return () => {
      detach();
      window.clearTimeout(timeoutId);
    };
  }, []);

  if (!notification) return null;

  return (
    <div
      role="status"
      aria-live="polite"
      style={{
        position: "fixed",
        top: 20,
        right: 20,
        zIndex: 1000,
        display: "flex",
        alignItems: "center",
        gap: 16,
        maxWidth: "calc(100vw - 40px)",
        padding: "12px 16px",
        border: "1px solid #86a96b",
        borderRadius: 8,
        background: "#f0f7e9",
        color: "#2b3823",
        boxShadow: "0 4px 12px rgba(0, 0, 0, 0.12)",
      }}
    >
      <span>{notification.message}</span>
      <button
        type="button"
        aria-label="Fechar notificação"
        onClick={() => setNotification(null)}
        style={{
          border: 0,
          background: "transparent",
          color: "inherit",
          cursor: "pointer",
          fontSize: 18,
          lineHeight: 1,
        }}
      >
        ×
      </button>
    </div>
  );
}

export default NotificationToast;
