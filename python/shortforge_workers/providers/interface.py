from abc import ABC, abstractmethod
from dataclasses import dataclass
import asyncio
import httpx

@dataclass
class ProviderError(Exception):
    code: str
    message: str
    retryable: bool
    retry_after: float | None = None

class ScriptProvider(ABC):
    @abstractmethod
    async def generate(self, prompt: str, api_key: str, model: str) -> str: ...

class GroqProvider(ScriptProvider):
    async def generate(self, prompt: str, api_key: str, model: str) -> str:
        delays = (1, 2, 4)
        async with httpx.AsyncClient(timeout=60) as client:
            for attempt in range(4):
                try:
                    response = await client.post("https://api.groq.com/openai/v1/chat/completions", headers={"Authorization": f"Bearer {api_key}"}, json={"model": model, "messages": [{"role":"user","content":prompt}]})
                except (httpx.TimeoutException, httpx.NetworkError) as exc:
                    if attempt == 3: raise ProviderError("connection_failed", str(exc), True)
                    await asyncio.sleep(delays[attempt]); continue
                if response.status_code == 200:
                    return response.json()["choices"][0]["message"]["content"]
                retryable = response.status_code in (429, 500, 503)
                if not retryable or attempt == 3:
                    codes={401:"authentication_failed",403:"access_denied",404:"endpoint_not_found",429:"rate_limited"}
                    raise ProviderError(codes.get(response.status_code,"provider_failed"), f"Provider returned HTTP {response.status_code}", retryable)
                delay=float(response.headers.get("Retry-After", delays[attempt])); await asyncio.sleep(delay)
        raise ProviderError("provider_failed", "Provider request failed", False)

def provider_for(name: str) -> ScriptProvider:
    if name.lower() == "groq": return GroqProvider()
    raise ProviderError("unsupported_provider", f"Unsupported provider: {name}", False)
