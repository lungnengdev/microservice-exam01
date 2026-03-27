# Exam1 — Dart (shelf)

## รันด้วย Docker

```bash
docker-compose up --build
```

จากนั้นเรียก `http://localhost:3083/` และ `http://localhost:3083/api/status`

## แก้ปัญหา: 401 `Authorization header is required`

โค้ดใน `bin/exam1_app.dart` **ไม่ตรวจสอบ Authorization** — ถ้าเห็นข้อความนี้แปลว่า **คำขอไปถึงเซอร์วิสอื่นบนพอร์ตเดียวกัน** ไม่ใช่ container นี้

สาเหตุที่พบบ่อย:

- พอร์ต **3083** ถูกใช้แล้ว (เช่น **SSH port forward** `ssh -L 3083:...`) — `docker-compose` จะ bind ไม่ได้ หรือ container ไม่ได้รันจริง
- ตรวจสอบ: `lsof -i :3083` ว่ามี `ssh` หรือโปรแกรมอื่น LISTEN อยู่หรือไม่

**แนวทาง:** หยุด tunnel/โปรแกรมที่ใช้ 3083 แล้วรัน `docker-compose` ใหม่ **หรือ** แก้ `docker-compose.yml` เป็น `"13083:3000"` แล้วเรียก `http://localhost:13083/api/status`
