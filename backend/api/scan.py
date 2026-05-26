"""
POST /scan         — trigger a full library rescan (runs in background)
GET  /scan/status  — poll scan progress
"""
import asyncio

from fastapi import APIRouter, BackgroundTasks

from models.schemas import ScanStatusSchema
from scanner.scanner import scan_library, status

router = APIRouter()


@router.post("/scan", status_code=202)
async def trigger_scan(background_tasks: BackgroundTasks):
    """
    Kick off a background scan. Returns 202 immediately.
    Poll GET /scan/status for progress.
    """
    if status.running:
        return {"message": "Scan already in progress", "running": True}
    background_tasks.add_task(scan_library)
    return {"message": "Scan started", "running": True}


@router.get("/scan/status", response_model=ScanStatusSchema)
async def get_scan_status():
    return ScanStatusSchema(
        running=status.running,
        total=status.total,
        processed=status.processed,
        current_file=status.current_file,
        errors=status.errors,
        started_at=status.started_at,
    )
