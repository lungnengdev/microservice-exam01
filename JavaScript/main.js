#!/usr/bin/env node
/**
 * Exam1 — Event Driven Web Application (Node.js + Express)
 *
 * โครงสร้าง: a. main.js  b. npm  c. package.json  d. Node (V8)
 * Event-driven: POST ส่ง event เข้า queue — worker ประมวลผลด้วย setImmediate
 */
import express from "express";
import { createServer } from "http";

// คิว in-memory + worker แบบง่าย (setImmediate ไม่บล็อก event loop นาน)
const queue = [];
let processing = false;

function logInfo(msg) {
  console.error(`${new Date().toISOString()} INFO ${msg}`);
}

function logWarn(msg) {
  console.error(`${new Date().toISOString()} WARN ${msg}`);
}

/** ร่าง response หลังคิว event — สอดคล้อง events.json */
function structuredAcceptedResponse(body) {
  const p = body.payload && typeof body.payload === "object" ? body.payload : {};
  const traceId = p.trace_id || "4bf92f3577b34da6a3ce929d0e0e4736";
  const spanId = p.span_id || "00f067aa0ba902b7";
  return {
    status: "accepted",
    message: "Event queued for async processing",
    event_type: body.event_type,
    payload: {
      "@timestamp": new Date().toISOString(),
      level: "INFO",
      service: { name: "exam1-app", version: "0.1.0" },
      message: "Audit: business event accepted for async processing",
      trace_id: traceId,
      span_id: spanId,
      log: { logger: "exam1_app" },
      labels: { environment: "development", queue_status: "accepted" },
    },
  };
}

/** ดึง event จาก queue แล้ว log (รันหลัง push แต่ละครั้ง) */
function processQueue() {
  if (processing) return;
  processing = true;
  setImmediate(() => {
    while (queue.length > 0) {
      const ev = queue.shift();
      logInfo(`worker event_type=${ev.event_type}`);
    }
    processing = false;
  });
}

const app = express();
app.use(express.json());

// --- Routes ---
app.get("/", (_req, res) => {
  logInfo("GET /");
  res.json({
    status: "ok",
    service: "exam1-app",
    kind: "web_application",
    runtime: "nodejs",
  });
});

app.get("/api/status", (_req, res) => {
  logInfo("GET /api/status");
  res.json({
    application: {
      name: "exam1-app",
      version: "0.1.0",
      architecture: "event_driven_web",
      components: {
        source_code: ".",
        package_manager: "npm",
        dependency_file: "package.json",
        app_runtime: "nodejs",
      },
    },
  });
});

app.post("/api/events", (req, res) => {
  const body = req.body;
  if (!body || typeof body !== "object") {
    return res.status(400).json({ status: "error", message: "Invalid JSON" });
  }
  const et = body.event_type ?? "";
  if (!String(et).trim()) {
    return res
      .status(400)
      .json({ status: "error", message: "event_type is required" });
  }
  queue.push(body);
  logInfo(`POST /api/events event_type=${et} — queued`);
  processQueue();
  return res.status(202).json(structuredAcceptedResponse(body));
});

const port = Number(process.env.PORT) || 3000;
createServer(app).listen(port, "0.0.0.0", () => {
  logInfo(`HTTP server listening on 0.0.0.0:${port}`);
});
