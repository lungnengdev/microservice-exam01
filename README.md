# Exam1 — หลายภาษา

- **Web Application (Event Driven)** — ทุกภาษา **ยกเว้น Bash** รันเป็น HTTP server รูปแบบเดียวกัน
- **Bash** — ยังเป็น **CLI** (อ่าน JSON จากไฟล์/stdin) ตามเดิม

## พอร์ต Docker (host → container 3000)

| โฟลเดอร์ | พอร์ต host | หมายเหตุ |
|-----------|-------------|----------|
| `Rust/` | **3080** | |
| `Java/` | **3081** | |
| `Go/` | **3082** | |
| `Dart/` | **3083** | |
| `JavaScript/` | **3084** | |
| `Python/` | **3085** | |
| `PHP/` | **3086** | |
| `CSharp/` | **3087** | |
| `Bash/` | — | ไม่มี HTTP — ใช้ `docker-compose run --rm app /app/events.json` |

## API ร่วม (Web)

| Method | Path | คำอธิบาย |
|--------|------|----------|
| GET | `/` | Health (JSON) |
| GET | `/api/status` | โครงสร้างโปรเจกต์ (JSON) |
| POST | `/api/events` | Body: `{"event_type":"...","payload":{}}` → คิว event แล้วตอบ **202** |

ตัวอย่าง:

```bash
curl -s http://localhost:3080/api/status
curl -s -X POST http://localhost:3080/api/events \
  -H "Content-Type: application/json" \
  -d '{"event_type":"test","payload":{}}'
```

## ตารางโครงสร้าง (ข้อ 1) + Runtime

| ภาษา | โฟลเดอร์ | Package / Dependency | App Runtime | Web stack |
|------|-----------|---------------------------|----------------|-----------|
| Rust | `Rust/` | Cargo, `Cargo.toml` | Tokio | Axum |
| Java | `Java/` | Maven, `pom.xml` | JVM | Javalin |
| Go | `Go/` | `go.mod` | native | chi + net/http |
| Dart | `Dart/` | `pubspec.yaml` | Dart VM | shelf |
| JavaScript | `JavaScript/` | npm, `package.json` | Node (V8) | Express |
| Python | `Python/` | pip, `requirements.txt` | CPython | FastAPI + Uvicorn |
| PHP | `PHP/` | Composer, `composer.json` | PHP + React loop | ReactPHP HTTP |
| C# | `CSharp/` | `exam1-app.csproj` | .NET | ASP.NET Core (Kestrel) |
| Bash | `Bash/` | jq | bash | *(ไม่มี — CLI เท่านั้น)* |

## รัน Web ด้วย Docker

```bash
cd Rust   # หรือ Java, Go, Dart, JavaScript, Python, PHP, CSharp
docker-compose up --build
```

## รัน Bash (CLI)

```bash
cd Bash
docker-compose build
docker-compose run --rm app /app/events.json
```
