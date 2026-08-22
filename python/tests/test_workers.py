from fastapi.testclient import TestClient
from shortforge_workers.services.runtime import app
from shortforge_workers.workers.tasks import parse_srt

def test_health(): assert TestClient(app).get("/health").json()=={"status":"ok"}
def test_parse_srt():
    items=parse_srt("1\n00:00:01,200 --> 00:00:03,500\nHello world\n")
    assert items[0].text=="Hello world" and items[0].start==1.2 and items[0].end==3.5
