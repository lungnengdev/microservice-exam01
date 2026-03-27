// Exam1 — Event Driven Web Application (Go + chi router)
//
// โครงสร้าง: a. main.go  b. go mod  c. go.mod  d. native binary + net/http
// Event-driven: POST ส่ง event เข้า channel — goroutine worker รับจาก channel
package main

import (
	"encoding/json"
	"log"
	"net/http"
	"os"
	"time"

	"github.com/go-chi/chi/v5"
)

// EventPayload ตรงกับ JSON ของ POST /api/events
type EventPayload struct {
	EventType string          `json:"event_type"`
	Payload   json.RawMessage `json:"payload"`
}

func main() {
	log.SetFlags(log.LstdFlags | log.Lmicroseconds)
	// --- buffered channel + goroutine worker ---
	ch := make(chan EventPayload, 256)

	go eventWorker(ch)

	// --- chi: เส้นทาง API ร่วมกับภาษาอื่น ---
	r := chi.NewRouter()
	r.Get("/", health)
	r.Get("/api/status", status)
	r.Post("/api/events", postEvent(ch))

	port := os.Getenv("PORT")
	if port == "" {
		port = "3000"
	}
	addr := "0.0.0.0:" + port
	log.Printf("INFO HTTP server listening on %s", addr)
	log.Fatal(http.ListenAndServe(addr, r))
}

// eventWorker อ่านจาก channel จนกว่า channel จะถูกปิด (ตอนนี้ไม่มีการ close ใน main)
func eventWorker(ch <-chan EventPayload) {
	for ev := range ch {
		log.Printf("INFO worker event_type=%s", ev.EventType)
	}
}

// health — GET /
func health(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"status": "ok", "service": "exam1-app", "kind": "web_application", "runtime": "go",
	})
}

// status — GET /api/status (โครงสร้างโปรเจกต์)
func status(w http.ResponseWriter, _ *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"application": map[string]any{
			"name": "exam1-app", "version": "0.1.0", "architecture": "event_driven_web",
			"components": map[string]string{
				"source_code": ".", "package_manager": "go", "dependency_file": "go.mod", "app_runtime": "native",
			},
		},
	})
}

// structuredAcceptedResponse — body หลังคิว event (รูปแบบเดียวกับ events.json)
func structuredAcceptedResponse(body EventPayload) map[string]any {
	now := time.Now().UTC().Format(time.RFC3339Nano)
	traceID := "4bf92f3577b34da6a3ce929d0e0e4736"
	spanID := "00f067aa0ba902b7"
	if len(body.Payload) > 0 {
		var m map[string]any
		if json.Unmarshal(body.Payload, &m) == nil {
			if t, ok := m["trace_id"].(string); ok && t != "" {
				traceID = t
			}
			if s, ok := m["span_id"].(string); ok && s != "" {
				spanID = s
			}
		}
	}
	return map[string]any{
		"status":     "accepted",
		"message":    "Event queued for async processing",
		"event_type": body.EventType,
		"payload": map[string]any{
			"@timestamp": now,
			"level":      "INFO",
			"service":    map[string]any{"name": "exam1-app", "version": "0.1.0"},
			"message":    "Audit: business event accepted for async processing",
			"trace_id":   traceID,
			"span_id":    spanID,
			"log":        map[string]any{"logger": "exam1_app"},
			"labels":     map[string]any{"environment": "development", "queue_status": "accepted"},
		},
	}
}

// postEvent คืน closure ที่ส่งเข้า channel; select default = คิวเต็ม → 503
func postEvent(ch chan<- EventPayload) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		var body EventPayload
		if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
			writeJSON(w, http.StatusBadRequest, map[string]string{"status": "error", "message": "Invalid JSON"})
			return
		}
		if body.EventType == "" {
			writeJSON(w, http.StatusBadRequest, map[string]string{"status": "error", "message": "event_type is required"})
			return
		}
		select {
		case ch <- body:
			writeJSON(w, http.StatusAccepted, structuredAcceptedResponse(body))
		default:
			writeJSON(w, http.StatusServiceUnavailable, map[string]string{"status": "error", "message": "Channel full"})
		}
	}
}

// writeJSON ตอบ JSON พร้อม Content-Type
func writeJSON(w http.ResponseWriter, status int, v any) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(v)
}
