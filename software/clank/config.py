import os
import re
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"


def read_env(path):
    values = {}
    if path.exists():
        for line in path.read_text().splitlines():
            key, found, value = line.partition("=")
            if found and not line.lstrip().startswith("#"):
                values[key.strip()] = value.strip().strip("\"'")
    return values


@dataclass(frozen=True)
class Config:
    ai: str = "demo"
    model: str = ""
    keys: tuple = ()
    bots: tuple = ()
    whisper: str = "base.en"
    voice: str = "cosmo"
    port: int = 8765
    link_port: int = 8766
    rivals: bool = True

    def key(self, name):
        return dict(self.keys).get(name, "")


def read_bots(env):
    links = {}
    for name, url in env.items():
        match = re.fullmatch(r"GROK_BOT_([A-Z0-9_]+)_URL", name)
        key = env.get(f"GROK_BOT_{match[1]}_KEY", "") if match else ""
        if url and key:
            spoken = "grok bot" if match[1] == "WEBHOOK" else match[1].lower().replace("_", " ")
            links[spoken] = (url, key)
    return tuple(links.items())


def load(path=ROOT / ".env"):
    env = {**read_env(path), **{k: v for k, v in os.environ.items() if v}}
    names = {"grok": "XAI_API_KEY", "openai": "OPENAI_API_KEY", "claude": "ANTHROPIC_API_KEY"}
    keys = tuple((name, env[var]) for name, var in names.items() if env.get(var))
    ai = env.get("CLANK_AI", "grok").lower()
    if ai not in dict(keys):
        ai = "demo"
    return Config(
        ai=ai,
        model=env.get("CLANK_MODEL", ""),
        keys=keys,
        bots=read_bots(env),
        whisper=env.get("CLANK_WHISPER", "base.en"),
        voice=env.get("CLANK_VOICE", "cosmo"),
        port=int(env.get("CLANK_PORT") or 8765),
        rivals=env.get("CLANK_RIVALS", "on").lower() != "off",
        link_port=int(env.get("CLANK_LINK_PORT") or 8766),
    )
