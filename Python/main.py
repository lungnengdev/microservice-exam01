#!/usr/bin/env python3
"""Exam1 — Event Driven Web Application (FastAPI + Uvicorn)

โครงสร้าง: a. main.py  b. pip  c. requirements.txt  d. CPython (async)
Event-driven: POST ส่ง event เข้า asyncio.Queue — worker task รับจาก queue
"""
from __future__ import annotations

import asyncio
import logging
import os
import sys
from contextlib import asynccontextmanager
from datetime import datetime, timezone
from typing import Any

from fastapi import FastAPI, HTTPException
from fastapi.responses import JSONResponse
from pydantic import BaseModel

# สถานะแอป: คิว + task worker — ตั้งค่าใน lifespan
event_queue: asyncio.Queue[dict[str, Any]] | None = None
worker_task: asyncio.Task[None] | None = None


def setup_logging() -> None:
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)sZ %(levelname)s %(message)s",
        datefmt="%Y-%m-%dT%H:%M:%S",
        stream=sys.stderr,
    )
    logging.Formatter.converter = lambda *args: datetime.now(timezone.utc).timetuple()


async def event_worker() -> None:
    """ลูปถาวร: รอ event จาก queue แล้ว log (แยกจาก request handler)"""
    log = logging.getLogger("exam1_app.worker")
    assert event_queue is not None
    while True:
        ev = await event_queue.get()
        et = ev.get("event_type", "")
        log.info("worker event_type=%s", et)
        event_queue.task_done()


@asynccontextmanager
async def lifespan(_app: FastAPI):
    """เปิดแอป: สร้าง queue + worker | ปิดแอป: ยกเลิก worker"""
    global event_queue, worker_task
    setup_logging()
    event_queue = asyncio.Queue(maxsize=256)
    worker_task = asyncio.create_task(event_worker())
    logging.getLogger("exam1_app").info("Event worker started")
    yield
    if worker_task:
        worker_task.cancel()
        try:
            await worker_task
        except asyncio.CancelledError:
            pass


app = FastAPI(title="exam1-app", lifespan=lifespan)

# --- Pydantic: body ของ POST /api/events ---


class EventBody(BaseModel):
    event_type: str
    payload: dict[str, Any] | None = None


# --- HTTP endpoints (รูปแบบเดียวกับภาษาอื่นใน monorepo) ---


@app.get("/")
async def health() -> dict[str, Any]:
    logging.getLogger("exam1_app").info("GET /")
    return {
        "status": "ok",
        "service": "exam1-app",
        "kind": "web_application",
        "runtime": "cpython",
    }


@app.get("/api/status")
async def status() -> dict[str, Any]:
    logging.getLogger("exam1_app").info("GET /api/status")
    return {
        "application": {
            "name": "exam1-app",
            "version": "0.1.0",
            "architecture": "event_driven_web",
            "components": {
                "source_code": ".",
                "package_manager": "pip",
                "dependency_file": "requirements.txt",
                "app_runtime": "cpython",
            },
        }
    }


def _structured_accepted_response(body: EventBody) -> dict[str, Any]:
    """Response หลังคิว event — โครงสร้างสอดคล้อง events.json"""
    from datetime import datetime, timezone

    ts = datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")
    p = body.payload if isinstance(body.payload, dict) else {}
    trace_id = p.get("trace_id") or "4bf92f3577b34da6a3ce929d0e0e4736"
    span_id = p.get("span_id") or "00f067aa0ba902b7"
    return {
        "status": "accepted",
        "message": "Event queued for async processing",
        "event_type": body.event_type,
        "payload": {
            "@timestamp": ts,
            "level": "INFO",
            "service": {"name": "exam1-app", "version": "0.1.0"},
            "message": "Audit: business event accepted for async processing",
            "trace_id": trace_id,
            "span_id": span_id,
            "log": {"logger": "exam1_app"},
            "labels": {
                "environment": "development",
                "queue_status": "accepted",
            },
        },
    }


@app.post("/api/events")
async def post_event(body: EventBody) -> JSONResponse:
    if not body.event_type.strip():
        raise HTTPException(status_code=400, detail="event_type is required")
    assert event_queue is not None
    ev = body.model_dump()
    try:
        event_queue.put_nowait(ev)
    except asyncio.QueueFull:
        return JSONResponse(
            status_code=503,
            content={"status": "error", "message": "Queue full"},
        )
    logging.getLogger("exam1_app").info(
        "POST /api/events event_type=%s — queued", body.event_type
    )
    return JSONResponse(status_code=202, content=_structured_accepted_response(body))


def main() -> None:
    """รันด้วย `python main.py` — โหลดแอปจากสตริง "main:app" """
    import uvicorn

    port = int(os.environ.get("PORT", "3000"))
    uvicorn.run(
        "main:app",
        host="0.0.0.0",
        port=port,
        log_level="info",
    )


if __name__ == "__main__":
    main()
