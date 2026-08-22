from fastapi import APIRouter, HTTPException
from ..schemas.models import ScriptRequest, VoiceRequest, CaptionRequest
from ..workers.tasks import generate_script, generate_voice, generate_captions
from ..providers.interface import ProviderError

router=APIRouter()
@router.get("/health")
async def health(): return {"status":"ok"}

@router.post("/script")
async def script(req:ScriptRequest):
    try: return await generate_script(req)
    except ProviderError as exc: raise HTTPException(status_code=502,detail={"code":exc.code,"message":exc.message,"retryable":exc.retryable})

@router.post("/voice")
async def voice(req:VoiceRequest):
    try: return await generate_voice(req)
    except Exception as exc: raise HTTPException(status_code=500,detail={"code":"voice_failed","message":str(exc),"retryable":False})

@router.post("/captions")
async def captions(req:CaptionRequest):
    try: return await generate_captions(req)
    except Exception as exc: raise HTTPException(status_code=500,detail={"code":"captions_failed","message":str(exc),"retryable":False})
