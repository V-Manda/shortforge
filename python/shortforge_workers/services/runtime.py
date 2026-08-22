import argparse
import uvicorn
from fastapi import FastAPI
from ..api.routes import router

app=FastAPI(title="ShortForge Internal Worker",docs_url=None,redoc_url=None,openapi_url=None)
app.include_router(router)

def main():
    parser=argparse.ArgumentParser(); parser.add_argument("--port",type=int,required=True); args=parser.parse_args()
    uvicorn.run(app,host="127.0.0.1",port=args.port,access_log=False)

if __name__ == "__main__": main()
