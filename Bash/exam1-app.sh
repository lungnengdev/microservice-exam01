#!/usr/bin/env bash
#
# Exam1 — Event Driven OS Executable (Bash)
#
# โครงสร้างตามข้อกำหนด:
#   a. Source Code — สคริปต์นี้ (exam1-app.sh)
#   b. Package Manager — ไม่มี (สคริปต์ตรงๆ)
#   c. Dependency File — ใช้เครื่องมือ jq (ใน Docker ติดตั้งใน image)
#   d. App Runtime — shell + jq / รันด้วย bash
#
# ข้อ 2: โครงสร้าง JSON สำหรับอินพุต/เอาต์พุต; log ไป stderr ด้วย log_info / log_warn
#
# การรัน: ./exam1-app.sh [ไฟล์.json] หรือ pipe จาก stdin
#
set -euo pipefail

log_info() { echo "$(date -u +"%Y-%m-%dT%H:%M:%SZ") INFO $*" >&2; }
log_warn() { echo "$(date -u +"%Y-%m-%dT%H:%M:%SZ") WARN $*" >&2; }

log_info "Starting Event Driven OS Executable..."

if [[ -n "${1:-}" ]]; then
  log_info "Reading from file path=$1"
  INPUT="$(cat "$1")"
else
  log_info "Reading from stdin"
  INPUT="$(cat || true)"
fi

if [[ -z "${INPUT// }" ]]; then
  INPUT="[]"
fi

if ! jq -e . >/dev/null 2>&1 <<<"$INPUT"; then
  log_warn "Invalid JSON input"
  jq -n --arg m "Invalid JSON" '{status:"error",message:$m}'
  exit 1
fi

COUNT="$(jq 'length' <<<"$INPUT")"
log_info "Processing events count=$COUNT"

# Event driven: วนทีละแถวใน input array — สร้าง payload แบบ structured log
RESULTS="[]"
for ((i=0; i<COUNT; i++)); do
  EV="$(jq -c ".[$i]" <<<"$INPUT")"
  ET="$(jq -r '.event_type' <<<"$EV")"
  TS="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  log_info "Processing event event_type=$ET"
  # jq: ผสาน payload เดิม + ฟิลด์มาตรฐาน (@timestamp, service, trace_id, ...)
  ROW="$(jq -c --arg ts "$TS" '
    . as $in |
    {
      event_type: $in.event_type,
      processed: true,
      payload: (
        ($in.payload // {}) |
        .["@timestamp"] = $ts |
        .level = "INFO" |
        .service = {name: "exam1-app", version: "0.1.0"} |
        .message = "Audit: business event processed (CLI pipeline)" |
        .trace_id = (.trace_id // "4bf92f3577b34da6a3ce929d0e0e4736") |
        .span_id = (.span_id // "00f067aa0ba902b7") |
        .log = {logger: "exam1_app"} |
        .labels = ((.labels // {}) + {pipeline: "bash", queue_status: "processed"})
      )
    }
  ' <<<"$EV")"
  RESULTS="$(jq -c --argjson r "$ROW" '. + [$r]' <<<"$RESULTS")"
done

log_info "Completed processed=$COUNT"

# ข้อ 2: ผลลัพธ์ JSON → stdout (log ไป stderr ด้านบน)
jq -n \
  --argjson results "$RESULTS" \
  --argjson n "$COUNT" \
  '{status:"ok", processed:$n, results:$results}'
