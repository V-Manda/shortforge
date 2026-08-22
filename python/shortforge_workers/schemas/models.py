from pydantic import BaseModel, Field

class ScriptRequest(BaseModel):
    topic: str = Field(min_length=1)
    target_duration: int = Field(gt=0, le=600)
    provider: str
    api_key: str = Field(min_length=1, exclude=True)
    model: str = "llama-3.3-70b-versatile"

class ScriptResult(BaseModel):
    provider: str
    prompt: str
    content: str
    summary: str | None = None
    keywords: list[str] = []

class VoiceRequest(BaseModel):
    text: str = Field(min_length=1)
    output_path: str
    engine_path: str

class CaptionRequest(BaseModel):
    audio_path: str
    output_path: str
    engine_path: str

class FileResult(BaseModel):
    filepath: str
    duration: float | None = None

class CaptionItem(BaseModel):
    text: str
    start: float
    end: float
    style: str = "default"

class CaptionResult(BaseModel):
    filepath: str
    captions: list[CaptionItem]

class ErrorResult(BaseModel):
    code: str
    message: str
    retryable: bool = False
