package com.exam1;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import io.javalin.Javalin;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.time.Instant;
import java.util.Map;
import java.util.concurrent.BlockingQueue;
import java.util.concurrent.LinkedBlockingQueue;

/**
 * Exam1 — Event Driven <b>Web Application</b> (Java + Javalin)
 * <p>
 * โครงสร้าง: a. Source b. Maven c. pom.xml d. JVM
 * <p>
 * Event-driven: POST ส่ง event เข้า {@link BlockingQueue} — worker thread ประมวลผลแยก
 */
public final class App {
    private static final Logger log = LoggerFactory.getLogger(App.class);
    private static final ObjectMapper M = new ObjectMapper();

    public static void main(String[] args) {
        // --- คิว event (สูงสุด 256); worker ดึงแบบบล็อกด้วย take() ---
        BlockingQueue<JsonNode> queue = new LinkedBlockingQueue<>(256);

        Thread worker = new Thread(() -> {
            while (!Thread.currentThread().isInterrupted()) {
                try {
                    JsonNode ev = queue.take();
                    String et = ev.path("event_type").asText("");
                    log.info("Event worker: event_type={}", et);
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                    break;
                }
            }
        }, "event-worker");
        worker.setDaemon(true);
        worker.start();

        int port = Integer.parseInt(System.getenv().getOrDefault("PORT", "3000"));

        // --- Javalin: GET /, GET /api/status, POST /api/events ---
        Javalin app = Javalin.create();

        app.get("/", ctx -> {
            log.info("GET /");
            ctx.json(Map.of(
                    "status", "ok",
                    "service", "exam1-app",
                    "kind", "web_application",
                    "runtime", "jvm"
            ));
        });

        app.get("/api/status", ctx -> {
            log.info("GET /api/status");
            ObjectNode root = M.createObjectNode();
            ObjectNode application = root.putObject("application");
            application.put("name", "exam1-app");
            application.put("version", "0.1.0");
            application.put("architecture", "event_driven_web");
            application.putObject("components")
                    .put("source_code", "src/main/java/")
                    .put("package_manager", "maven")
                    .put("dependency_file", "pom.xml")
                    .put("app_runtime", "jvm");
            ctx.json(root);
        });

        app.post("/api/events", ctx -> {
            JsonNode body;
            try {
                body = M.readTree(ctx.body());
            } catch (Exception e) {
                log.warn("Invalid JSON body", e);
                ctx.status(400).json(Map.of("status", "error", "message", "Invalid JSON"));
                return;
            }
            String et = body.path("event_type").asText("");
            if (et == null || et.trim().isEmpty()) {
                log.warn("empty event_type");
                ctx.status(400).json(Map.of("status", "error", "message", "event_type is required"));
                return;
            }
            try {
                // put() อาจบล็อกถ้าคิวเต็ม — สอดคล้อง back-pressure
                queue.put(body);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                ctx.status(503).json(Map.of("status", "error", "message", "Interrupted"));
                return;
            }
            log.info("POST /api/events event_type={} — queued", et);
            ctx.status(202).json(acceptedResponse(body));
        });

        log.info("HTTP server listening on port {}", port);
        app.start(port);
    }

    /** Response หลังคิว event — โครงสร้างสอดคล้อง events.json (structured log) */
    private static ObjectNode acceptedResponse(JsonNode body) {
        String ts = Instant.now().toString();
        String traceId = body.path("payload").path("trace_id").asText("4bf92f3577b34da6a3ce929d0e0e4736");
        String spanId = body.path("payload").path("span_id").asText("00f067aa0ba902b7");
        ObjectNode root = M.createObjectNode();
        root.put("status", "accepted");
        root.put("message", "Event queued for async processing");
        root.put("event_type", body.path("event_type").asText(""));
        ObjectNode payload = root.putObject("payload");
        payload.put("@timestamp", ts);
        payload.put("level", "INFO");
        ObjectNode svc = payload.putObject("service");
        svc.put("name", "exam1-app");
        svc.put("version", "0.1.0");
        payload.put("message", "Audit: business event accepted for async processing");
        payload.put("trace_id", traceId);
        payload.put("span_id", spanId);
        payload.putObject("log").put("logger", "exam1_app");
        ObjectNode labels = payload.putObject("labels");
        labels.put("environment", "development");
        labels.put("queue_status", "accepted");
        return root;
    }
}
